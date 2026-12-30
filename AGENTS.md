## Commands

| Purpose                                                   | Command                                                                              |
|-----------------------------------------------------------|--------------------------------------------------------------------------------------|
| Build                                                     | `cargo build --workspace --locked`                                                   |
| Test                                                      | `cargo test --workspace --locked`                                                    |
| Count the `todo!()` sites left, in library code and tests | `cargo clippy --workspace --tests -- -W clippy::todo`                                |
| Run only the scaffolded tests                             | `cargo test --workspace -- --ignored`                                                |
| Format check                                              | `cargo fmt --all --check`                                                            |
| Lint, with warnings denied                                | `cargo clippy --workspace --all-targets --locked -- -D warnings`                     |
| Documentation build, with warnings denied                 | `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --all-features` |
| Enable the pre-commit hook, once per clone                | `git config core.hooksPath .githooks`                                                |

---

## Documents

- **Write only what the code cannot say:** reasons, measurements, rejected options, and rules that nothing enforces. Do
  not copy signatures, fields, error variants, schema text, or test lists into a document. If a change to the code would
  force an edit to a document that only repeats it, delete that text.
- **State each fact once, in the document that owns it,** and link to it from elsewhere.

  | Document                     | Owns                                                                                  |
  |------------------------------|---------------------------------------------------------------------------------------|
  | `docs/technical-proposal.md` | All observable behavior, the components, and their dependencies. If another document disagrees with it, the proposal wins; to change a behavior, change the proposal |
  | `docs/system-diagram.md`     | Diagrams of the components, the crates that realize them, the data that crosses them, and each operation's flow. It draws what the proposal and the code state and decides nothing; redraw it when they change |
  | `docs/components/persistence.md` | The design of the store and its backups. No other component has a document: a reason or rule that the code cannot show goes in a comment beside the code |
  | `docs/decisions/`            | A choice between real alternatives                                                    |
  | `docs/testing.md`            | The testing policy                                                                    |
  | `docs/test-plan.md`          | Tests that do not exist yet. Delete a row when its test exists                        |

- Do not add another kind of document unless asked. Outside the proposal, do not number decisions, objections, or
  questions. Report an open question to the user instead of giving it a document.
- Write everything under `docs/` as current fact: state the rule as it holds, never the change that produced it or a
  pending one (no "now", "no longer", "until X merges", "retired", "resolved"). Git history and commit messages record
  the change. Evidence tied to a date, such as a repository state "as read on" a date, keeps that date.
- When a question, objection, or decision is settled, delete the entry if it only records the settlement, along with
  references to it; otherwise state the decision or mechanism it carries, without a "resolved" label. Keep the IDs
  of entries that remain, so cross-references hold.

---

## Design

- **Derive the shape of a change before you read its code.** Run the `low-level-design` skill before you plan or
  implement an issue, or any change that adds types or alters how types work together. The APIs that an issue names, and
  signatures whose body is `todo!()`, are provisional.

---

## Comments

- **Load the `rust-comments` skill before you write or change a comment in Rust source.** It holds the standards for doc
  comments and ordinary comments. The rules below are this project's own, and they win where the two differ.
- **Never name a document identifier in a comment:** not a decision, requirement, or question number (`D16`, `SC-1`,
  `Q-2`), not a section number, and not a path under `docs/`. State the fact itself. A reader of the code must not need a
  document to understand a comment, and a deleted document must not leave a comment behind.
- The same rule covers doc comments, error messages, and any other text that the program shows.

---

## Naming

- Give a new or renamed error type the `Error` suffix. An enum variant that wraps it drops the suffix.

---

## Commits and pull requests

**Pull requests.**

- Never commit to `main`. Every change reaches it through a pull request.
- The body follows [`.github/PULL_REQUEST_TEMPLATE.md`](.github/PULL_REQUEST_TEMPLATE.md), with its sections in order.
  `gh pr create --body` does not apply the template.
- The user chooses how each pull request is merged. Recommend a merge commit when each commit stands on its own, and a
  squash when the commits only make sense together. Either way, write each commit message, and the pull request title,
  in the format below: a merge commit keeps the messages, and a squash uses the title.

**Commit messages** follow [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/):

    <type>(<scope>): <description>

| Type       | Reach for it when                                                                      |
|------------|----------------------------------------------------------------------------------------|
| `feat`     | The change adds user-facing behavior that did not exist before.                        |
| `fix`      | The change corrects defective behavior (i.e., a bug).                                  |
| `refactor` | The change restructures code without altering user-facing behavior.                    |
| `test`     | The change adds or corrects tests only.                                                |
| `docs`     | The change touches documentation or comments only.                                     |
| `build`    | The change affects `Cargo.toml`, dependencies, the toolchain, or the workspace layout. |
| `chore`    | The change is maintenance that fits no other type (e.g., `.gitignore`, tooling).       |
| `perf`     | The change improves a measured resource cost without user-facing observable behavior.  |
| `style`    | The change alters formatting only, such as `cargo fmt` output.                         |
| `ci`       | The change touches continuous-integration configuration only.                          |

- **Breaking change:** put `!` after the scope and add a `BREAKING CHANGE:` footer.
