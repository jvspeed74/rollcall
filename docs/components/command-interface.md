# Command interface

The Command interface hides how a caller states a request and receives its outcome. The [proposal](../technical-proposal.md#14-failure-handling-principles) states the principles
of failure handling.

## Reasons

- **A failure remains a value until it is presented.** It must keep the underlying error of the component that failed,
  and not a text. The wording is then decided in one place, and a test can check which failure occurred without reading
  a message.
- **A request for help or for the version is a success.** The caller receives what it asked for. Such a request names no
  operation, so it is answered before the environment and the configuration are examined.
- **A defect must not be caught.** Catching it would present a defect in Rollcall as an ordinary failure of the
  operation.

## Rule that nothing enforces

- **The presentation must handle every failure by name.** It may have no case for all remaining failures, and no error
  type may be marked `#[non_exhaustive]`, which would require such a case. A new kind of failure then does not compile
  until its presentation is decided.
