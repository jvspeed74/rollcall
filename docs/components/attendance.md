# Attendance

Attendance hides how observations and declarations determine the status of a date. The [proposal](../technical-proposal.md#7-attendance-model) states the rules.

## Reasons

- **What the user asserts is kept apart from what Rollcall concludes.** A manual override and an effective attendance
  each hold an attendance status. Only the precedence of [Section 2.5](../technical-proposal.md#25-attendance) derives the second from the first, so an assertion
  cannot be mistaken for a conclusion. The cost is that the values office and remote are written twice.
- **Observations and declarations meet only by date.** An observation is identified by its number, and a manual override
  or a holiday by its date. Neither refers to the other. A declaration keeps only its current state and has no history.
- **The reporting policy has no default value in code.** A default would let a missing setting pass as a quota or a
  threshold that the user never chose.

## Defects and failures

An invalid value from the user or from the store is a failure, and is reported. The following can arise only from a
defect in Rollcall, so they interrupt the invocation ([Section
14](../technical-proposal.md#14-failure-handling-principles) item 5):

- a set of records that contains one outside its range of dates, or two observations with one number;
- counts for the date of a sample that include an observation of another date, or that omit the sample itself;
- a quarter summary over a range that is not exactly one quarter.
