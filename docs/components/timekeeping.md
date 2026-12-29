# Timekeeping

Timekeeping hides how an instant acquires an offset and a local date. The [proposal](../technical-proposal.md#121-components) states its responsibility. An
observation stores the instant and the offset permanently, so an error in either cannot be corrected later.

## Reasons

- **One rule determines the local date.** Every part of Rollcall that needs the local date of an instant obtains it from
  the same rule, so no two parts can derive different dates from one instant and offset.
- **A date never becomes an instant.** An instant and its offset determine a date, but a date does not identify an
  instant, so no rule converts in that direction.
- **The weekend test belongs to the date.** No other component needs the time library in order to tell a weekday from a
  weekend date.
- **A year has four digits.** The store sorts dates as text, and text in the form `YYYY-MM-DD` sorts in date order only
  while every year has four digits. This is why the [time model](../technical-proposal.md#8-time-model) limits the dates that Rollcall accepts.
- **The `TZ` variable is refused and not honored.** [Decision 002](../decisions/002-jiff-chosen-for-time.md) records what the time library does with the variable,
  and why refusing it is the safer start: a later release can begin to accept the variable, but an offset stored under a
  wrong one cannot be corrected.
