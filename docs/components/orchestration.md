# Orchestration

Orchestration hides which work each operation requires, and in what order. The [proposal](../technical-proposal.md#102-order-of-work) states the stages.

## Reasons

- **The clock and the network must be read in one place.** An inspection uses nothing from the captured instant, so
  nothing but the order of two statements makes the clock come first. Sample and diagnose must therefore share one
  reading step, so that the order exists once.
- **For that step, a failed inspection is a result, and a failed clock is an error.** Diagnose ends when an inspection
  fails. Sample must continue, because it stores the failure first. The step cannot decide for both, so it must return
  the failure as a value.
- **The report of a failed sample names its observation.** The observation has a number only after it is stored, which
  is a second reason to store the failure before reporting it.
- **Diagnose must never be given the store.** It receives the clock, the network, and the detection profile. What it
  cannot reach, it cannot touch.
