---
name: rust-comments
description: Standards and method for writing comments in Rust source, covering doc comments (`///`, `//!`, `#[doc]` attributes), rustdoc sections (`# Errors`, `# Panics`, `# Safety`, `# Aborts`, `# Examples`), intra-doc links, doctest examples, ordinary `//` comments including `SAFETY:` comments, and which items need documentation and how much. Use whenever you write or change a comment in a `.rs` file yourself, including the comments on code you are adding or changing, even when the task does not mention documentation. Not for Markdown files, the content of command-line help text, or deciding what an API's contract should be.
---

# Comments in Rust source

**Before you open a Rust file whose doc comments you will write or change, run this from the repository root:**

```sh
uv run --no-project python -I .claude/skills/rust-comments/scripts/blank_slate.py start src/file.rs
```

A comment you have already read becomes the comment you write. The command saves a copy of the file and removes its doc comments, so you can open and edit the file without seeing them. It keeps the comments in test modules and the comments on functions that are still `todo!()`. Do not read the saved copy or the file's diff until step 6 of the method.

If you are also changing the code, finish the code before you run the command. The final check reports any change to the code.

If you only review comments, or you change one comment in passing, skip the command. It is for writing.

The unit of work is the comment. A doc comment tells an engineer what an item does that its declaration does not show. An ordinary comment explains code that a maintainer would otherwise misread. The reader is a systems programmer who has the signature in front of them and wants to know what it does not say. They see your text in the raw source, in an editor's hover popup, and in rendered rustdoc HTML. Write for all three.

One belief stands above the others: **a sentence earns its place only if a reader who already has the signature would otherwise get something wrong, or would have to read the body to find out.** Spend your words on what the reader lacks. Deleting a sentence is as legitimate an edit as writing one.

## Where facts come from

A comment documents behavior and does not decide it. Take every fact from the code, its tests, the project's documentation, or a specification supplied with the task. The reason for a choice is a fact when you made that choice in this change, or when the user stated it.

Label each fact as *observed* or *inferred*:

- An *observed* fact is visible in the code or promised by a dependency. A loop that visits every element is observed. A dependency's documented contract that the body relies on is also observed, such as `str::trim` removing leading and trailing Unicode whitespace. Write these facts.
- A fact is also observed when the project's documentation records a measurement, a test result, or a decision that establishes it. This covers what the code relies on and cannot show, such as how an operating system behaves. A plan, an assumption, or a description of intended behavior establishes nothing. Where a document and the code disagree, follow the code and report the difference.
- An *inferred* fact feels obvious but nothing establishes it. Report it with the sentence you would write, and let someone who knows confirm it.

Inferred facts are easy to miss. These three are common:

- A unit suggested by a name. A `u64` field named `timeout` is not known to be milliseconds.
- A purpose suggested by the crate's name.
- Behavior that a dependency exhibits without promising it, such as a cost that its documentation qualifies with "in the current implementation".

A claim about state across calls needs more care. An example is whether a handle is still valid after another handle to the same file is closed. Trace that state through every method that changes it, or run the sequence of calls. Reading one method in isolation is how such a claim comes out false.

## What this covers

- Doc comments on every kind of item. Crates and modules use `//!`. Functions, types, traits, fields, variants, constants, statics, macros, and re-exports use `///`.
- The `#[doc]` attributes `alias`, `hidden`, `inline`, and `include_str!` includes.
- Rustdoc sections, intra-doc links, and doctest examples.
- Ordinary `//` comments, including implementation comments, `SAFETY:` comments, and TODO comments.
- Triage, which decides which items need documentation and how much each needs.

These belong elsewhere:

- What an API's contract should be. When the contract is unclear, ask.
- What command-line help text promises. A `///` comment on a type that derives `clap::Parser`, `Args`, `Subcommand`, or `ValueEnum` becomes `--help` output. You may correct its prose.
- Markdown files outside source code.

Before you write, read `AGENTS.md`, `CLAUDE.md`, and `CONTRIBUTING.md` at the repository root, if present. Where one of them conflicts with a rule here, follow the project.

A name that needs a comment to explain it is a problem in the code, and so is behavior that is hard to state. If you are adding or changing that code in this task, fix it. Otherwise report the problem with the change that would remove it. Read "report" in the same way wherever a rule below applies it to code.

## Unfinished code

Leave an item undocumented while its body is `todo!()` or `unimplemented!()`. Documentation describes behavior, and this item has none yet. Do not fill the gap from the project's documentation, a plan, or the item's name. A comment written that way is a guess, and nothing fails when the finished code does something else. The project's documentation is evidence for finished code only.

- Skip a type when every method that gives it meaning is unfinished. Skip a module that holds only such items.
- Leave an existing comment on an unfinished item as it is. It can record a decision that the finished code must follow.
- When a lint demands documentation for an unfinished item, report the `#[expect(...)]` attribute that would silence it until the body exists.
- List the items you skipped in your report. The change that implements an item also documents it.

## Method

1. **Read the code without its doc comments**, after you run the command at the top of this skill.

   Read each item's body, its error types, its tests, and its call sites (`grep -rnw 'name' --include='*.rs' . | grep -vE ':[[:space:]]*//[/!]'`). Comments elsewhere in the project are not a style guide, and neither is their structure. Record the lint configuration, which can be in any of these places:
   - `[workspace.lints]` and `[lints]` in manifests
   - `#![warn(...)]` and `#![deny(...)]` attributes such as `missing_docs`
   - `doc-valid-idents` in `clippy.toml`
   - `comment_width` and `wrap_comments` in `rustfmt.toml`
2. **Write down what the declaration hides.** Do this before you think about wording. Look in the body and the tests for the conditions that decide a result, the order in which things happen, the guarantees a value carries, and the behavior that would surprise someone. Write them in the file that `start` named, one line for each fact, and begin each line with the item. Put any scratch file in the same folder, because `finish` deletes that folder. These notes become the comment. An item with no such notes is a candidate for T0.
3. **Collect facts.** For each function and method that has a contract to state, walk the list under "Contract facts a systems programmer checks" one entry at a time. Skipping the walk is how a cost such as one system call per item goes unstated. For each type and trait, answer the questions under "Describing a type". For each crate and module, answer the questions under "Crate and module docs". Search the project's documentation for what the code relies on and cannot show. Record the `path:line` that shows each observed fact.
4. **Triage.** Assign each item in scope the tier that fits its facts (see Documentation tiers). Record the reason.
5. **Draft** in reading order. Start with the summary line, then write explanatory paragraphs, sections, and an example if the item earns one.
6. **Compare with the old comments.** Replace `start` with `old` in the command to print the path of the saved copy. Take from it only facts that the code cannot show, such as a decision or a warning, and check each one. Write each fact in your own words. If an old comment belongs to a type or a module that is unfinished, put it back as it was.
7. **Edit.** These rules are requirements, and the only exceptions are the ones written here. Every item must meet these:
   - Give every function that returns a `Result` an `# Errors` section, and every function that can panic a `# Panics` section. Name each condition that the body can reach. For a trait method, name each condition that an implementation can report. Link to another item's section only if every condition there applies here too. Otherwise list the conditions. The exceptions are an unfinished function, an impl of a trait method that the trait documents, and test code.
   - Put every hidden fact from your notes in exactly one comment, on the item that owns it.

   Every sentence must meet these:
   - Do not say what an item is not, or what it does not do. Delete the sentence. The exceptions are a warning that prevents damage, and a condition that decides a result or an error.
   - Do not state a fact twice. If a change to the code would force you to edit two sentences, merge them into one.
   - Do not repeat the name, the signature, or the fields.
   - Do not write a fact that the reader would guess from the API.
   - Do not send the reader to another item. Cover every name that the sentence links to, and delete the sentence if what remains says nothing.
   - Do not mention code that the item has no relation to.
   - Do not write a fact that you have not observed. Search the project's documentation for it, and report it if nothing there establishes it. State the fact itself in the comment, and do not name the document. Check the nouns too, because "a byte count" or "a log record" can carry a fact that nothing establishes.
   - Do not use a term that the project coined unless the comment defines it or links to its definition.
   - Do not write volatile information. A detail is volatile if someone can change it in another place, or inside the body, and leave this comment false while the contract stays the same. Examples are the value of a constant, the number of calls, variants, or callers, the steps that the body takes, and the contents of another item. Write the rule that stays true: "A list that exceeds the limit is unreadable."
   - Do not write a heading that is a clause, a question, or a general word. Use the established technical term for the topic, as "Sections" describes.
   - Do not use a vague quantity. Give a condition or a bound. Give a number only if this item defines it.

   One exception applies to crate and module comments, because they explain a subject to a reader who has not read the items. They may name the module's own items, and they may explain in general terms a behavior whose exact contract is on one of those items.

   Then read each comment aloud, with only the item's name and declaration beside it. Rewrite any sentence that an engineer would not say to a colleague.
8. **Challenge every one-sentence comment.** List them all. Keep a lone sentence when it states a fact that the declaration hides. Delete it when it rearranges the name. Do not pad it with directions to other items.
9. **Review the finished comments.** Replace `start` with `show` in the command, and name every file that you changed. It prints each comment you wrote with the item it belongs to. Review that output, and not your memory of the draft.

   - Take one rule from step 7 at a time. Check every sentence against it before you go to the next rule.
   - Then look for what is missing. `show` prints your notes after the comments. Find the comment that states each fact, and add each fact that has none. Find every function that returns a `Result` or can panic, and add each section that is missing.
   - Then look across items. Find each fact that appears on more than one of them, and keep it on the item that owns it. A general explanation in a crate or module comment is not a second copy.
   - Then check every claim against the code again. Open the lines that establish it.
   - Fix what you found, run `show` again, and repeat the whole review. Stop when one full pass changes nothing. A fix can break a rule that the sentence passed before. The last line of the output is a review code, which `finish` needs. Read the whole output before you use the code.
   - Report each pass with the sentences that it changed or deleted, and the rule that each one broke.
10. **Verify.** Run the commands that the project documents for building documentation, testing, and linting. For any of the three that it does not document, use its command below:
   - `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked` builds with no new warning. Broken intra-doc links surface here.
   - `cargo test --doc --locked` passes every example you wrote.
   - `cargo clippy --all-targets --locked -- -D warnings` shows no new warning.

   If the formatter asks to change the layout of code because a comment is gone, make that change. Never write a comment to keep the old layout. If any check makes you edit a file, go back to step 9.

   Run `finish` last, as a command of its own, after every check above has passed. Replace `start` with `finish` in the command, and put the code from the last `show` before the files. It checks that the code is the same and that you reviewed the final text. Then it deletes the saved copies, the notes, and your scratch files. Do not edit a file after it. To abandon the work, use `restore`, which puts the old comments back.

## Documentation tiers

Let the facts choose the tier. Collect what the declaration hides, then assign the tier that has room for every fact you found. The tier says what the documentation must contain. It does not limit the length, and any further sentence belongs if it passes the sentence test.

A fact is *hidden* when an engineer who can see the whole API could not work it out. The API includes the item's name, its signature, the types it uses, and the names of its methods. A `HolidayList` with a method that returns dates obviously holds holiday dates. A comment that says so has no reason to exist, even though it is true. Do not write a fact that the reader would have guessed.

When the best summary you can write only rearranges the item's name, write no comment. A comment that says nothing is worse than no comment, because it costs the reader a moment and teaches them to skip the comments that matter. A crate or a module is different, because its comment explains a subject and always has more to say than the name.

T0 is a conclusion that you reach after looking. It is never available for a type that callers can misuse, or for a function that needs an `# Errors` or `# Panics` section by the rules in step 7 of the method. Before you settle on it, check that no real fact is hiding in the call sites, in the body, or in an ordinary comment nearby.

### Types and traits

This table covers structs, enums, unions, traits, and type aliases. The question is how much the API hides:

| Tier | What the API hides | What to write |
|---|---|---|
| T0 | Nothing | No comment |
| T1 | A fact, a rule, a guarantee, or behavior that would surprise someone | The whole explanation. One fact can be simple or complex, and the comment is as long as the explanation needs. Use a list if there are conditions. |
| T2 | Two or more topics that a reader would look up separately | A summary and a section for each topic |

A type needs no invariant to earn a comment. An excluded adapter whose suffixes are still checked is a surprise, and a type that holds the result of that check should say so. Look at what the methods return in the unusual case before you decide that a type hides nothing.

### Functions, members, and modules

| Tier | Content | Typical items |
|---|---|---|
| T0 | Nothing | A variant, a field, or a getter whose name and declaration already tell the whole story. A derived trait impl, or an impl whose behavior is the trait's documented contract. |
| T1 | A summary, the hidden contract facts, and the required sections | A fallible or panicking function. A field with a unit. A getter, a constructor, or a variant that hides something. |
| T2 | T1, plus explanatory paragraphs or examples | A call sequence the reader must follow. A result that surprises. A protocol. |
| T3 | A full explanation of the subject, as "Crate and module docs" describes | A crate root (`//!` in `lib.rs`). Every other module. |

Raise the tier of any item for these reasons:

- **Reach.** An item used across crates needs more than one used in a single function.
- **Hidden contract.** The types cannot express a fact that the caller needs.
- **Cost of misuse.** A mistake can lose data, panic in production, or cause undefined behavior.

When a lint such as `missing_docs` applies to an item, the item cannot be T0.

## Contract facts a systems programmer checks

These facts matter most for functions and methods:

- **Failure:** errors and their conditions, panics, and aborts.
- **Cost:** time and space complexity in terms of a named input, and allocation, including whether it is proportional to an input.
- **I/O:** blocking and system calls, and the input that their number grows with. One `write_all` per item reaches the operating system once per item when the writer is unbuffered.
- **Input:** units (bytes or elements, seconds or milliseconds), valid ranges, and behavior on empty, zero, or maximum input.
- **State:** ordering guarantees, idempotence, whether arguments are retained after the call returns, and side effects on global state, the file system, or the environment.
- **Concurrency:** thread safety, the reason for a manual `Send` or `Sync` implementation, and cancellation safety of an `async fn`.
- **Platform:** behavior that differs between platforms.

## Describing a type

Most types have few of the facts above. Their comment answers a different question. **What is true of this type that its declaration does not show?**

This comment answers it well:

```rust
/// The verdict on one snapshot and the reasons for it.
///
/// Call [`verdict`](Self::verdict) for the yes-or-no answer and
/// [`provenance`](Self::provenance) for what produced a detection.
///
/// The *match* is the first suffix candidate that satisfies all of these conditions:
///
/// - The profile admits its source.
/// - Its adapter is not excluded.
/// - It matches an office pattern.
///
/// Adapters are searched in snapshot order, and each adapter's candidates are searched in the
/// order the adapter lists them. If the candidate matches several patterns, the match records
/// the first one.
pub struct Classification {
    traces: Vec<AdapterTrace>,
    provenance: Option<Provenance>,
}
```

The fields say that there are traces and perhaps a provenance. They do not say what makes a suffix count, and that rule is the reason the type exists. The comment states the rule in full. A reader can take their own snapshot, walk the three conditions, and predict the answer without opening another file. The list gives each condition its own line, and the last paragraph settles what happens when two candidates qualify. The methods it names are its own. They answer different questions, and the comment says which is which.

### Make the comment stand on its own

Compare these sentences, all written for types in the same crate:

- "Pass it to `DetectionProfile::new` with the office patterns."
- "Build one with `new` and call `classify` for each snapshot."
- "Classification reports these."

Each one is true, and each one is useless. They describe the wiring between items. The signatures already show it, and an editor finds it with one keystroke. The reader came to learn about this type and was sent to read about another.

To test a sentence, cover every name that it links to and read what is left. "Pass it to ▇ with ▇" says nothing. "Its adapter is not excluded" still states a condition. When only directions survive, delete the sentence. When the fact lives on another item, document it there and leave it out here.

Name another item only when the reader would otherwise make a mistake, and say what the mistake is. "Holds all of the records in memory at once. For a file larger than memory, use `Reader::records` to process one at a time." passes, because the reader learns when this function is the wrong choice.

### Define a shared rule once

Several items often depend on one rule. Give the rule a name, define it on the type that owns it, and link the name from the other items:

```rust
/// The *deciding candidate* is the first suffix candidate that meets all of these conditions:
///
/// - The profile admits its source.
/// - Its adapter is not excluded.
/// - It matches an office pattern.
pub struct DiagnoseReport

/// Returns `true` if this is the [deciding candidate](DiagnoseReport).
pub fn is_match(self) -> bool
```

The conditions appear in one place. A change to the rule changes one comment. A copy on each method would leave the others wrong.

This link is different from a direction such as "Pass it to `new`". Cover the link target and the sentence still says what the method returns. The name carries the meaning, and the link holds the detail for a reader who wants it.

### Explain type parameters

Type parameters need the same care, because a declaration names them without explaining them:

```rust
/// The result of a check that reports every problem it finds.
///
/// `T` is the type of the value when the check passes. A failed check holds one violation for
/// each problem.
///
/// The `?` operator returns at the first failed check. Use it when the next check needs the
/// value.
type Checked<T> = Result<T, Vec<Violation>>;
```

"A parsed value, or the violations that prevented it" was the first attempt at this comment. It reads the declaration aloud. It does not explain `T`, why the error is a list, or when to use the operator that every Rust engineer reaches for.

### Choosing the summary

The summary still has to say what the type is. The standard library does it for `Vec` in one line: "A contiguous growable array type, written as `Vec<T>`, short for 'vector'." Each part of the description does work:

- **"Array type"** is something the reader already knows. From that noun alone they expect elements of one type, access by index, and iteration. The documentation does not have to say any of it.
- **"Contiguous"** describes the memory layout. The reader learns that the elements can be borrowed as one slice, which a linked list does not allow.
- **"Growable"** separates it from `[T; N]`. The reader learns that the length can change, and that adding an element can reallocate.

The description is a fragment, and it works. It uses words the reader knew before opening the project, and it does not restate the name. Remove any part and the reader loses a fact that affects the code they write.

That line is also only the beginning. The documentation of `Vec` goes on to explain indexing, slicing, and capacity, with examples of each. A good summary earns the reader's attention, and the rest of the comment uses it.

The noun does the most work, because it tells the reader what to predict:

- "RAII guard" promises that a resource is released on drop.
- "Owned copy" promises that the value does not borrow from its source.
- "Calendar date" promises a year, a month, and a day.
- "Settings", "result", and "data" promise nothing.

A useful noun can come from Rust, from the platform, or from the domain. Some types have no such noun, and a forced or invented one misleads. For those, say what the type lets the caller do. This enum has one variant for each operating-system call that a network inspection makes:

```rust
/// Identifies the Win32 call that failed during an inspection.
///
/// Never change a string that [`as_str`](Self::as_str) returns once a release has shipped it.
/// The store keeps these strings in its failure records permanently.
pub(crate) enum Step
```

An earlier version read "A host call, as a stored inspection failure names it." That line is short and hard to call wrong, which is how such lines survive review. Its noun predicts nothing, and it misleads, because a `Step` identifies a call and does not make one. The rest defines the type by its relationship to another project type, which the reader has to look up first. After reading it, they still do not know what a `Step` is for.

### Finding the useful detail

The useful detail is usually the one that the declaration cannot show. These questions tend to find it:

- Which conditions decide the value, and in what order are they applied?
- What does holding a value guarantee?
- What does each type parameter stand for?
- What happens in the case that the name does not mention, such as empty, repeated, or partial input?
- Which behavior would surprise someone who has read only the declaration?
- Does something outside this code, such as stored data or another process, limit how it can change?

A hover popup shows one comment with nothing around it. A phrase such as "fails the reader's checks" means nothing there if "reader" is a word that the project coined somewhere else. Link the term, define it in the comment, or use ordinary words.

## The sentence test

Keep a sentence when it does one of these things:

- It changes what a caller would do. Without it, they would write different code, handle a different case, or expect a different result. "Returns `None` if the key was evicted" passes.
- It states a rule, a condition, or a guarantee of this item that the name and declaration do not show.
- In a crate or module comment, it explains the subject. It defines a term, follows a step of the work, or gives a reason that the reader needs to follow the code.

Delete a sentence that does none of these. The left column lists sentences that you must not write. If one of them is covering for a real fact, write what the right column says:

| Do not write a sentence that | Write instead |
|---|---|
| Repeats the signature, as `# Arguments` and `# Returns` lists do | The range, unit, or edge case that the types leave out |
| Rearranges the item's name | The property that the name leaves out, or no comment |
| Lists the fields, as "the patterns and the policy" does | What is true of them together, or no comment |
| Directs the reader to another item, as "Pass it to `new`" does | The fact itself, or no sentence |
| Opens with "This function" or "This struct" | The verb or noun that follows it |
| Names a call inside the body, such as "parsed with `u32::from_str_radix`" | The rule the caller can observe, such as "accepts lowercase and uppercase hexadecimal digits" |
| Opens with "Note that", "Basically", or "Simply" | The statement on its own |
| Uses a vague quantity, such as "may be slow for large inputs" | A condition or a bound, such as "runs in O(n²) time in `items.len()`" |
| Gives a value that another item defines, such as "reads at most 4,096 entries" | The rule that holds for any value, such as "a list that exceeds the limit is unreadable" |
| Describes history, such as "now" or "no longer" | What is true. Version control records what changed. |

Mention a mechanism in the documentation only when the caller must satisfy it or rely on it, as with a trait bound. Any other mechanism goes in a `//` comment inside the item, when the code does not already make it clear.

If a lint demands a `# Panics` section for a panic that cannot happen, report the code change that would satisfy the lint. An `unwrap` that the code has already made unreachable is the usual cause.

## Sentences and paragraphs

**Sound like an engineer.** Write what you would say to a colleague who asked about the code. "Identifies the Win32 call that failed" is how an engineer talks. "The Windows call at which an inspection failed" says the same thing and reads like a legal definition. Prefer an established term to a description of it.

**Write the way a person explains something.** Read the comment aloud. If you would not say it that way to a colleague, rewrite it. These three versions state the same facts about one part of a file path:

- "One path component: nonempty, never `.` or `..`, with no separator." This is a label with facts hung on it. The parts after the colon are not sentences, and the reader has to assemble them.
- "One name in a path. It is never empty. It has no separator." This is a telegram. Each sentence is complete, and together they sound like a machine reading a list.
- "One name in a path. It can be any text except `.`, `..`, an empty text, and a text with a separator." This is how an engineer would say it.

**Use conjunctions to show how facts relate.** "And", "but", "because", "so", "if", "unless", and "even after" each tell the reader something that two separate sentences leave out. "The payment has cleared and the order is waiting to ship" describes one situation. "The payment has cleared. The order is waiting to ship." leaves the reader to connect the two. Choose the word that names the real relationship. When there is no relationship, the facts belong in separate sentences.

**Finish each clause.** A clause needs a subject and a verb to stand beside another one. "A pattern's position in the list, counted from 0" ends in a scrap that belongs to nothing. "Positions in the list start at 0" says it whole. Vary the length of your sentences, as speech does.

**Put the action before the reason.** Start with what the reader must do or know. Give the reason after it. "The caller must ensure that `date` is `MIN` or later. This function trusts it." puts the obligation first. "Wraps `date` without checking it, so `date` must not be before `MIN`" leaves the obligation in a trailing clause, where a skimming reader misses it. "So" is a fine word when what follows it is a result and not an instruction.

**Do not say what an item is not.** Say what it is and does, and stop there. "Spaces and commas separate the names." is complete. It already tells the reader how a tab is treated. A second sentence that rules out the other characters repeats the first one from the other side, and the two can drift apart. Someone who adds a separator will edit the first sentence and leave the second one false.

Write the positive form. "Accepts dates from `MIN` onward" covers every date before `MIN`. There are two exceptions. A warning that prevents damage can be negative, such as "Never change a string that a release has shipped". So can a condition that decides a result or an error, such as "its adapter is not excluded" or "if the text contains no NUL".

**Be direct.** Give the sentence a subject that acts and a verb that says what it does. "Owns the settings and frees them on drop" is direct. "Settings that Windows allocated, which are freed on drop" has the same facts, but the reader has to work out who does what. When two versions carry the same facts, choose the shorter one.

**Let the layout show the structure.** When a sentence packs a series behind a colon, or stacks conditions between commas, the reader has to rebuild a list in their head. Write the list for them. Number it when order matters. Use bullets when three or more items include one with its own condition or explanation. A short series such as "`s`, `m`, and `h`" stays in the sentence.

**Use a colon to introduce.** It can introduce a list or a short definition. Separate two complete sentences with a period.

**Allow one aside per sentence.** Phrases such as "if any" and "in order" each interrupt the sentence. Give the second one a sentence of its own.

**Start from what the reader has.** Open a sentence with the item's name, a parameter, or something from the previous sentence, and end it with the new fact. This is Clark and Haviland's given-new contract. A sentence whose subject the reader has not met forces a reread.

**Define a term where it first appears.** Put the defining occurrence in italics. Define it with other words, because "a *handle* is the handle returned by `open`" explains nothing. Define only the terms that a later sentence uses, and leave common words alone.

**State a condition before the behavior it governs.** "If `buf` is empty, returns `Ok(0)` without reading."

**Give each paragraph one claim.** Open with the claim, and use every later sentence to support or qualify it. Keep a paragraph to 150 words or fewer (digital.gov plain language). After the summary, a function's paragraphs usually follow this order:

1. What it does and what it returns.
2. The input it accepts, and the edge cases it treats specially.
3. Its cost in time, allocation, or I/O calls.

A one-sentence paragraph is better than one that mixes these. On a type, define its terms in one paragraph and describe its behavior in another. Document a method's behavior on the method.

**State a consequence when it is news.** After "Calls `write` once per item", the sentence "An unbuffered writer makes at least one system call per item" tells the reader something. "The writer is called once per item" does not. State each fact once on an item.

**Write complete sentences** in active voice and present tense, and end them with a period. The summary of a type, a trait, a module, a field, or a variant may be a noun phrase, as `Vec`'s is.

**Keep parallel items parallel.** Items in one list use the same grammatical form, and so do the sections of one item.

**Name things exactly.** Use the identifier in a code span. Write "`Vec` values", because an inflected identifier such as "`Vec`s" is not a name that exists.

## Rustdoc conventions

### Summary line

The first paragraph is the summary. It must stand alone, because rustdoc reuses it in module item lists and search results. It must also be true on its own, and later paragraphs may narrow it but never correct it. If a function also accepts hostnames, "Parses an IPv4 address or a hostname" is true and "Parses an IPv4 address" is false.

For a function, say what it does for the caller in the third-person present, such as "Returns the number of bytes read." Use plain words and as many sentences as the point takes. Two facts that both matter do not have to share one sentence. "Computes the CRC-32 checksum of `data`." is a summary. A formula or a code expression belongs in a later paragraph. For a type, see "Describing a type".

Rustdoc shows the whole first paragraph in its item lists, where the reader is scanning many items at once. Put the main point there, and give conditions and edge cases a paragraph of their own below it. If the project enables clippy's `too_long_first_doc_paragraph`, keep the first paragraph to 200 characters or fewer.

### Sections

Sections let a reader find one topic without reading the rest. The documentation of `Vec` has sections named "Indexing", "Slicing", and "Capacity and reallocation". Someone who wants to know when a `Vec` reallocates goes straight to the third.

Write your own sections when a comment covers two or more topics that a reader would look up separately. Keep the summary and the main idea above the first heading. A comment with one topic needs no heading.

**Use an established technical term as the heading.** Write a short noun phrase in the vocabulary of professional API documentation. The standard library uses "Provenance", "Path normalization", "Memory model for atomic accesses", and "Platform-specific behavior". A reader who sees only the heading in a table of contents must be able to tell what the section covers.

| Do not write | Write instead | Why |
|---|---|---|
| "The calls" | "Windows API usage" | The heading is vague. It does not say which calls. |
| "How far the memory is trusted" | "Memory safety" | The heading is a clause. The established term is shorter, and a reader would search for it. |
| "From adapters to a snapshot" | "Snapshot construction" | The heading narrates. It does not name the operation. |
| "Why some paths are rejected" | "Rejected paths" | The heading is a clause. The heading names the topic, and the section gives the reasons. |

Your own sections come first. The standard sections follow them as level-one headings, in this order when present: `# Errors`, `# Panics`, `# Safety`, `# Aborts`, `# Examples`. Use the plural `# Examples` and `# Aborts` even for one. Explain parameters in prose.

- `# Errors` lists each error condition for a function that returns `Result` (clippy `missing_errors_doc`), including trait methods whose implementations may fail.
- `# Panics` lists each reachable panic (clippy `missing_panics_doc`). A panic raised by caller-supplied code, such as a closure argument, needs no entry.
- `# Safety` lists every condition the caller of an `unsafe fn` must uphold (clippy `missing_safety_doc`). A safe function never has one (clippy `unnecessary_safety_doc`).

### Crate and module docs

Module documentation goes in `//!` at the top of `lib.rs` or of the module file. For an inline `mod name { ... }`, it goes in `///` on the `mod` line.

The comment on an item states its contract. The comment on a crate or a module explains a *subject*: the problem that the code solves, and how it solves it. Write it for an engineer who has not read any of the items. After reading it, they should be able to predict what the items do, follow the code, and change it without breaking a rule that no single item shows.

Give every crate and every module this comment, unless all of its items are unfinished. Read the module's callers before you write, because they show what it is for. Then explain the subject in full. Answer each of these questions that applies:

- **Purpose.** What does this code do for the rest of the program? What makes that harder than it looks?
- **Concepts.** Which ideas and terms is the code built on? Define each term, and show a real value.
- **Processing.** What happens to an input from start to finish? Which decisions are made on the way, and in what order?
- **Guarantees.** What is always true of a result? How is invalid input handled?
- **External dependencies.** Which system calls, files, or formats does the code rely on, and what does it assume about them?
- **Design rationale.** Which choice would a maintainer undo if nobody explained it?
- **Alternatives.** Could a reader choose the wrong module? What would go wrong?

Open with a summary of what the module does. A rule does not replace it. Then write paragraphs that build on each other, and give each topic a section if there are two or more. The labels above are prompts for you. Name each section after its own topic.

**Explain the subject, and not the items.** "`Amount` holds cents, `split` divides an amount, and `Rate` converts one, but nothing here formats text" goes through the items one by one. Rustdoc already lists them, and the reader still does not know how any of it works. To test a passage, remove the item names and read what is left. An explanation still teaches the reader something. A tour falls apart. Name an item at the point where the explanation reaches it, so that the reader knows where to look.

Leave exact conditions, error lists, and limits on the item that owns them, because a reader who hovers over it does not see the module.

If all you have is a summary, or a summary and one rule, go through the questions again before you keep it.

### Links

- Use an intra-doc link (``[`Name`]``) at the first mention of another item in each comment. Use a plain code span after that, and for the item itself.
- Disambiguate a name shared across namespaces with a prefix (`struct@`, `fn@`, `macro@`) or a suffix (`name()`, `name!`).
- Write external URLs as Markdown links or `<https://...>`. A bare URL triggers `rustdoc::bare_urls`.

### Examples

Write an example when it shows something the prose cannot, such as a call sequence, a surprising result, or setup the reader would get wrong. Each one is a doctest that must pass.

- Use `?`, and end the block with a hidden `# Ok::<(), ErrorType>(())` line. Reserve `unwrap` and `expect` for examples about panicking.
- End with `assert!` or `assert_eq!` to make the expected result visible.
- Mark examples that touch the file system, network, clock, or environment `no_run`. Label non-Rust blocks `text`. Never use `ignore`.
- Hide setup lines with `# `, except lines the reader needs to reproduce the example.
- Give examples to public items only. Doctests compile against the public API, and the behavior of private items belongs in unit tests.

### Attributes

- `#[doc(alias = "...")]` is for a name that a reader would plausibly search for, with one obvious target (std's alias policy).
- `#[doc(hidden)]` is for public items that callers must not use, such as macro internals.
- `#[doc(inline)]` is for `pub use` of the crate's own items, not of external ones.

## Markup that works raw and rendered

| Device | Use |
|---|---|
| Code span | Every identifier, path, literal, type, and placeholder (clippy `doc_markdown`) |
| *Italics* | The defining occurrence of a term, once |
| **Bold** | At most one consequence-critical warning per item, or the run-in labels of a term list. Signaling helps readers remember the text it marks, and the effect weakens as more text is marked (Lorch). |
| Underline | Never. CommonMark has no syntax for it, and readers take underlined text for a link. |
| Bulleted list | Two to seven parallel, unordered items, introduced by a complete sentence |
| Numbered list | Items whose order matters, such as steps, precedence, or the order of a result |
| Table | Two-dimensional data with three or more rows, such as an input-to-result mapping. Pipes cost readability in raw source. Use prose or a list otherwise. |
| Headings | The standard sections, and a section for each topic in a comment that covers several (see Sections) |

Indent list continuation lines to align with the item's text (clippy `doc_lazy_continuation`, `doc_overindented_list_items`). Wrap lines at the width the crate already uses, or 100 columns if it has none.

## Ordinary comments

An ordinary comment states what the code cannot. It can say why this approach was taken, why the obvious alternative was not, which invariant a line relies on, or where a surprising value comes from. Delete a comment that restates the line below it. When a comment apologizes for a name or explains a tangle, report the rename or refactor that would remove the need for it.

**`SAFETY:` comments** sit directly above each `unsafe` block and say why the operation is sound. Name the invariant or the check relied on, as in "SAFETY: `idx < self.len` was checked on the previous line." Invariants that callers of an `unsafe fn` must uphold go in its `# Safety` section. Invariants that only the body relies on go in `SAFETY:` comments.

**TODO comments** follow the project's format if it has one. Otherwise they name what remains and the condition that ends the TODO. When a TODO names nothing, and neither the code nor the history reveals its intent, keep it and report the question for its author. Deleting it could lose a marker, and rewriting it would invent one.

**Section comments** inside a long function, such as "// Parse the header", earn their place when they mark a step that no function boundary marks.

## Questions to ask yourself

The rules in step 7 of the method are requirements. These questions are for judgment, and they are a starting set. **They are not exhaustive, and answering all of them is not evidence that the documentation is sound.** Ask also what this particular code raises that the list does not.

1. What would a reader get wrong with only the declaration? Does the comment prevent it?
2. Which contract facts can the types not express? Which of them are *observed*, and which only *inferred*?
3. Would an example show the reader something the prose cannot?
4. Would a better name, a newtype, or an enum make a sentence unnecessary? Make or report that change.
5. Is this hard to explain because the behavior is complicated? Then the difficulty is a finding about the design.
6. Does the markup help in both the raw and the rendered form?

## Worked examples

Each example shows the version to write, then what a weaker version did. The facts are illustrative. In real work, each fact comes from the code. Take the reasoning from these examples and leave the sentences behind. A sentence that was right for one of these types is rarely the most useful one for yours.

**A fallible function.** The documentation gives the accepted input and the error conditions, which the signature lacks:

```rust
/// Parses a duration written as an integer followed by a unit.
///
/// The unit is `s`, `m`, or `h`, and it follows the number directly, as in `90s` or `15m`.
///
/// # Errors
///
/// - [`ParseError::UnknownUnit`] if the suffix is not an accepted unit.
/// - [`ParseError::Overflow`] if the total exceeds `u64::MAX` seconds.
pub fn parse_duration(input: &str) -> Result<Duration, ParseError>
```

The weaker version said "This function parses the given string and returns the result", then listed `input` under `# Arguments`. The reader could see all of that in the signature.

**A function with a cost.** The reader learns when memory becomes a problem and what to use instead:

```rust
/// Reads every record from the current position to the end of the file.
///
/// Holds all of the records in memory at once. For a file larger than memory, use
/// [`Reader::records`] to process one at a time.
```

The weaker version said "Efficiently reads all records. May be slow for large files."

**A method that needs a term.** The term is defined where it first appears, and the next paragraph uses it:

```rust
/// Returns the session's *epoch*.
///
/// The epoch counts how many times the store had been opened when the session began.
///
/// [`Store::commit`] rejects a session whose epoch is lower than the store's current
/// epoch. This happens when the store is reopened after the session begins.
```

The weaker version mentioned stale epochs first and defined the word two sentences later.

**A function with an order of precedence.** The list shows the order, and each item has room for its own condition:

```rust
/// Returns the log level from the first of these sources that sets one:
///
/// 1. The `--log-level` argument.
/// 2. The `LOG_LEVEL` environment variable. An empty value counts as unset.
/// 3. The `log.level` key of the configuration file.
///
/// If none of them sets a level, returns [`Level::Info`].
```

The weaker version was one sentence: "Returns the log level from the argument if given, else the environment variable, ignoring it if empty, else the configuration file, if any, else `Info`."

**A domain type.** The summary names something every engineer has seen, and the body warns about the comparison they would get wrong:

```rust
/// An instant paired with a UTC offset, such as `2026-03-01T09:30:00-05:00`.
///
/// To compare two moments, compare their [`timestamp`](Self::timestamp) values. `==` also
/// compares the offsets, so it treats the same moment at two offsets as different.
pub struct OffsetTimestamp
```

**An error type.** The summary names the operation that failed. The body tells the caller what they can do about it:

```rust
/// An error from reading the host's clock or resolving its timezone.
///
/// The caller can safely retry, because every operation reads the clock before it stores
/// anything.
pub enum ClockError
```

The weaker version said "Why `ClockSource::now` returned no reading." The reader had to know that method first.

**A trait.** The body gives the guarantee behind the unusual signature:

```rust
/// A clock that can be read once.
///
/// [`now`](Self::now) consumes the clock, so the compiler limits code that is generic over
/// `ClockSource` to a single read.
pub trait ClockSource {
    fn now(self) -> Result<ClockReading, ClockError>;
}
```

**A type with more than one topic.** One reader wants to write a pattern. Another wants to know why a suffix did not match. Each has a section:

```rust
/// A pattern for the DNS suffixes of the office network.
///
/// # Forms
///
/// - An *exact* pattern is a domain name, and it matches only that name.
/// - A *subdomain* pattern is `*.` followed by a domain name. It matches every name that adds one
///   or more labels in front of that domain name.
///
/// `*.corp.example` matches `host.corp.example` and `a.b.corp.example`.
///
/// # Matching
///
/// Matching first removes one trailing dot from the suffix. ASCII letters match in either case,
/// but every other character must be identical.
///
/// The suffix must have at least one character and be valid UTF-16 to match a pattern.
pub struct OfficePattern(String);
```

**A type made of other types.** The fields already list the parts. The comment states what holds for them together:

```rust
/// The settings that decide whether a snapshot shows the office network.
///
/// A profile keeps using the matching rules that its patterns were checked under, even after a
/// newer version of the rules is released.
pub struct DetectionProfile {
    patterns: PatternList,
    admission: AdmissionPolicy,
}
```

The weaker version said "The office patterns and the admission policy. Build one with `new` and call `classify`." It listed the fields and then the methods.

**A module.** The reader learns how the arithmetic works, and why, before meeting any of the items:

```rust
//! Exact money arithmetic for invoices.
//!
//! An amount is a whole number of its currency's smallest unit, such as cents, so adding and
//! subtracting never round. Dividing an amount and converting it to another currency can both
//! leave a fraction of a cent. An invoice is rejected if its lines do not add up to its total, so
//! this module decides where every fraction goes.
//!
//! # Splitting
//!
//! Splitting 10.00 three ways gives 3.34, 3.33, and 3.33. Each part starts as the amount divided
//! by the number of parts, rounded down to a cent. The cents that remain go to the first parts,
//! one each. The parts therefore always add up to the original amount, and no two of them differ
//! by more than one cent.
//!
//! # Conversion
//!
//! A conversion multiplies an amount by a [`Rate`] and rounds the result once, with a half going
//! to the even cent. To convert through a third currency, combine the two rates and then apply
//! the result. Converting twice would round twice.
//!
//! # Overflow
//!
//! An operation whose result does not fit in an `i64` returns an error. A wrapped total would
//! look like a valid amount, and an invoice could be sent with it.
```

The weaker version said "`Amount` holds cents, `split` divides an amount, and `Rate` converts one. Nothing here formats text." It went through the items, and the reader still did not know where the remaining cent goes.

**A type that needs no summary.** "The status of an order" would only rearrange the name. One variant leaves out a fact, and it gets the only comment:

```rust
pub enum OrderStatus {
    Pending,
    /// The payment has cleared and the order is waiting to ship.
    Paid,
    Shipped,
}
```

## Lints

Groups as of clippy 0.1.100. A project enables a group or lint in `[lints]` or with an attribute.

| Default | Lints |
|---|---|
| rustdoc, warn | `broken_intra_doc_links`, `private_intra_doc_links`, `bare_urls`, `invalid_codeblock_attributes`, `invalid_rust_codeblocks`, `invalid_html_tags`, `redundant_explicit_links` |
| rustdoc, allow | `missing_crate_level_docs`, `private_doc_tests`, `unescaped_backticks`; rustc `missing_docs` |
| clippy style or suspicious, warn | `missing_safety_doc`, `doc_lazy_continuation`, `doc_overindented_list_items`, `needless_doctest_main`, `empty_docs`, `suspicious_doc_comments`, `tabs_in_doc_comments` |
| clippy pedantic | `missing_errors_doc`, `missing_panics_doc`, `doc_markdown`, `doc_link_with_quotes`, `doc_broken_link` |
| clippy nursery | `too_long_first_doc_paragraph` |
| clippy restriction | `undocumented_unsafe_blocks`, `unnecessary_safety_comment`, `unnecessary_safety_doc`, `missing_docs_in_private_items`, `doc_paragraphs_missing_punctuation` |

## Sources

- The rustdoc book: "How to write documentation", "What to include", "Documentation tests", "Linking to items by name", "The `#[doc]` attribute", and "Lints". https://doc.rust-lang.org/rustdoc/
- RFC 1574, "More API documentation conventions". https://rust-lang.github.io/rfcs/1574-more-api-documentation-conventions.html
- Rust API Guidelines, "Documentation" (C-CRATE-DOC, C-EXAMPLE, C-QUESTION-MARK, C-FAILURE, C-LINK, C-HIDDEN). https://rust-lang.github.io/api-guidelines/documentation.html
- Rust standard library developers guide, "Writing documentation", "Doc alias policy", and "Safety comments". https://std-dev-guide.rust-lang.org/
- Microsoft, Pragmatic Rust Guidelines, "Documentation" (M-MODULE-DOCS, M-CANONICAL-DOCS, M-DOC-INLINE). https://microsoft.github.io/rust-guidelines/guidelines/docs/
- Clippy lint list. https://rust-lang.github.io/rust-clippy/master/index.html
- Ousterhout, *A Philosophy of Software Design*, 2nd ed., 2021, chapters 12–16 on comments; and his CS 190 notes on writing comments. https://web.stanford.edu/~ouster/cgi-bin/cs190-spring15/lecture.php?topic=comments
- Clark and Haviland, "Comprehension and the Given-New Contract," in Freedle (ed.), *Discourse Production and Comprehension*, 1977. https://web.stanford.edu/~clark/1970s/
- Lorch, "Text-signaling devices and their effects on reading and memory processes," Educational Psychology Review 1(3), 1989. https://doi.org/10.1007/BF01320135
- Google developer documentation style guide: "Text formatting", "Code in text", "Lists". https://developers.google.com/style
- Microsoft Writing Style Guide, "Scannable content". https://learn.microsoft.com/en-us/style-guide/scannable-content/
- Nielsen Norman Group, "F-Shaped Pattern of Reading on the Web" and "How Users Read on the Web". https://www.nngroup.com/articles/f-shaped-pattern-reading-web-content/
- digital.gov, Federal plain language guidelines. https://digital.gov/guides/plain-language/
- Procida, Diátaxis, "Reference". https://diataxis.fr/reference/

Fetch a source when a rule you are applying depends on a claim you are not certain it makes. Check lint names and groups against the project's installed clippy with `clippy-driver -W help`.
