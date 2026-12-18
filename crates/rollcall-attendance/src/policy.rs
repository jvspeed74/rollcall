use std::num::NonZeroU32;

/// The number of office days required in every quarter, from 0 to 92 inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct QuarterlyQuota(u8);

/// The number of office observations a date needs to qualify, from 1 to `u32::MAX` inclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DailyThreshold(NonZeroU32);

/// The quarterly quota and the daily threshold, which the configuration document sets as
/// `reporting.quarterly_quota` and `reporting.daily_threshold`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ReportingPolicy {
    quarterly_quota: QuarterlyQuota,
    daily_threshold: DailyThreshold,
}

/// An integer that is outside the range of the setting it was meant for.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValueError {
    /// The rejected quota, which is not from 0 to 92.
    #[error("quarterly quota must be from 0 to 92, got {0}")]
    QuotaOutOfRange(i64),
    /// The rejected threshold, which is not from 1 to `u32::MAX`.
    #[error("daily threshold must be from 1 to 4294967295, got {0}")]
    ThresholdOutOfRange(i64),
}

impl QuarterlyQuota {
    /// Returns the quota as a number of office days.
    #[must_use]
    pub fn get(self) -> u8 {
        self.0
    }

    /// Creates a quota of `quota` office days.
    ///
    /// # Errors
    ///
    /// Returns [`ValueError::QuotaOutOfRange`] if `quota` is not from 0 to 92.
    pub fn new(quota: i64) -> Result<Self, ValueError> {
        // `quota as u8` would keep only the low 8 bits, so 256 would pass as 0.
        let quota_u8 = u8::try_from(quota).map_err(|_| ValueError::QuotaOutOfRange(quota))?;
        if !(0..=92).contains(&quota_u8) {
            return Err(ValueError::QuotaOutOfRange(quota));
        }

        Ok(Self(quota_u8))
    }
}

impl DailyThreshold {
    /// Returns the threshold as a number of office observations.
    #[must_use]
    pub fn get(self) -> u32 {
        self.0.get()
    }

    /// Creates a threshold of `threshold` office observations.
    ///
    /// # Errors
    ///
    /// Returns [`ValueError::ThresholdOutOfRange`] if `threshold` is not from 1 to `u32::MAX`.
    pub fn new(threshold: i64) -> Result<Self, ValueError> {
        // `threshold as u32` would keep only the low 32 bits, so 4294967297 would pass as 1.
        let threshold_u32 =
            u32::try_from(threshold).map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;
        let threshold_nzu32 = NonZeroU32::try_from(threshold_u32)
            .map_err(|_| ValueError::ThresholdOutOfRange(threshold))?;

        Ok(Self(threshold_nzu32))
    }
}

impl ReportingPolicy {
    /// Creates a policy from a quota and a threshold.
    #[must_use]
    pub fn new(quarterly_quota: QuarterlyQuota, daily_threshold: DailyThreshold) -> Self {
        Self {
            quarterly_quota,
            daily_threshold,
        }
    }

    /// Returns the quarterly quota.
    #[must_use]
    pub fn quarterly_quota(self) -> QuarterlyQuota {
        self.quarterly_quota
    }

    /// Returns the daily threshold.
    #[must_use]
    pub fn daily_threshold(self) -> DailyThreshold {
        self.daily_threshold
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
