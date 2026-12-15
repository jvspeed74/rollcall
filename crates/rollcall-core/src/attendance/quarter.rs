#![expect(unused_variables, reason = "scaffold")]

use crate::calendar::DateRange;
use crate::time::CalendarDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum QuarterNumber {
    First,
    Second,
    Third,
    Fourth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Quarter {
    year: i16,
    number: QuarterNumber,
}

impl Quarter {
    #[must_use]
    pub fn containing(date: CalendarDate) -> Self {
        todo!()
    }

    #[must_use]
    pub fn year(self) -> i16 {
        self.year
    }

    #[must_use]
    pub fn number(self) -> QuarterNumber {
        self.number
    }

    #[must_use]
    pub fn first(self) -> CalendarDate {
        todo!()
    }

    #[must_use]
    pub fn last(self) -> CalendarDate {
        todo!()
    }

    #[must_use]
    pub fn range(self) -> DateRange {
        todo!()
    }

    #[must_use]
    pub fn days_left(self, today: CalendarDate) -> u8 {
        todo!()
    }
}
