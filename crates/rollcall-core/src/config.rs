use std::num::NonZeroU32;

/// The number of in-person days required to have in every quarter.
#[derive(Debug, PartialEq, Eq)]
pub struct QuarterlyQuota(u8);

/// The number of office samples a date needs before it counts as an in-person day.
#[derive(Debug, PartialEq, Eq)]
pub struct DailyThreshold(NonZeroU32);
#[expect(dead_code, reason = "scaffold")]
#[derive(Debug)]
pub struct ReportingPolicy {
    quarterly_quota: QuarterlyQuota,
    daily_threshold: DailyThreshold,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    #[error("quarterly quota must be from 0 to 92, got {0}")]
    QuotaOutOfRange(i64),
    #[error("daily threshold must be from 1 to 4294967295, got {0}")]
    ThresholdOutOfRange(i64),
}

impl QuarterlyQuota {
    /// # Errors
    ///
    /// Returns `ValueError::QuotaOutOfRange` if `quota` is not from 0 to 92.
    pub fn new(quota: i64) -> Result<Self, ValueError> {
        // using `as u8` would return bad values
        let quota_u8 = u8::try_from(quota).map_err(|_| ValueError::QuotaOutOfRange(quota))?;
        if !(0..=92).contains(&quota_u8) {
            return Err(ValueError::QuotaOutOfRange(quota));
        }

        Ok(Self(quota_u8))
    }
}

impl DailyThreshold {
    /// # Errors
    ///
    /// Returns `ValueError::ThresholdOutOfRange` if `threshold` is not from 1 to `u32::MAX`.
    pub fn new(threshold: i64) -> Result<Self, ValueError> {
        // using `as u32` would return bad values
        let threshold_u32 =
            u32::try_from(threshold).map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;
        let threshold_nzu32 = NonZeroU32::try_from(threshold_u32)
            .map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;

        Ok(Self(threshold_nzu32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use proptest::prelude::*;
    use proptest::prop_oneof;

    const MAX_THRESHOLD: i64 = u32::MAX as i64;

    // Random sampling does not guarantee the edges, so they are listed here.
    #[test]
    fn quarterly_quota_new_checks_the_boundaries() {
        assert!(QuarterlyQuota::new(0).is_ok());
        assert!(QuarterlyQuota::new(92).is_ok());
        for input in [-1, 93] {
            assert_eq!(
                QuarterlyQuota::new(input),
                Err(ValueError::QuotaOutOfRange(input))
            );
        }
    }

    #[test]
    fn daily_threshold_new_checks_the_boundaries() {
        assert!(DailyThreshold::new(1).is_ok());
        assert!(DailyThreshold::new(MAX_THRESHOLD).is_ok());
        for input in [0, MAX_THRESHOLD + 1] {
            assert_eq!(
                DailyThreshold::new(input),
                Err(ValueError::ThresholdOutOfRange(input))
            );
        }
    }

    proptest! {
        #[test]
        fn quarterly_quota_new_keeps_values_in_range(input in 0..=92_i64) {
            let quota = QuarterlyQuota::new(input);
            prop_assert_eq!(quota.map(|q| i64::from(q.0)), Ok(input));
        }

        #[test]
        fn quarterly_quota_new_rejects_values_out_of_range(
            input in prop_oneof![i64::MIN..0, 93..=i64::MAX]
        ) {
            prop_assert_eq!(
                QuarterlyQuota::new(input),
                Err(ValueError::QuotaOutOfRange(input))
            );
        }

        #[test]
        fn daily_threshold_new_keeps_values_in_range(input in 1..=MAX_THRESHOLD) {
            let threshold = DailyThreshold::new(input);
            prop_assert_eq!(threshold.map(|t| i64::from(t.0.get())), Ok(input));
        }

        #[test]
        fn daily_threshold_new_rejects_values_out_of_range(
            input in prop_oneof![i64::MIN..1, MAX_THRESHOLD + 1..=i64::MAX]
        ) {
            prop_assert_eq!(
                DailyThreshold::new(input),
                Err(ValueError::ThresholdOutOfRange(input))
            );
        }
    }
}
