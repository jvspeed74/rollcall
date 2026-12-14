//! The Reports slice adds the precedence rule.

/// The status applied to a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttendanceStatus {
    InPerson,
    Remote,
}
