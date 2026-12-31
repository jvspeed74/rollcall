---
name: low-level-design
description: Derives the low-level design of a change from its requirements before any code is read. States the property behind each requirement, compares candidate shapes that have those properties, predicts where each one breaks, and only then assigns owners and implements. Use before planning or implementing a feature slice or any change that adds types or alters how types work together, and when the user says a design lacks cohesion or that something about its shape is missing. Not for renames, documentation, formatting, or a fix inside a function whose design holds.
---

# Low-level design

Signatures, scaffolds, and API lists are answers. An agent that reads them first tends to repair them, and not
to ask whether they fit the problem. So derive the shape of the problem from its requirements, before you open any code.

Rely on published practice. Most design problems have a known shape, whose limits are known too. A shape invented here
has been tested by nobody. So read the sources before you judge a design, name the precedent of each shape, and treat an
invented shape as a last resort that must say which requirement the known ones fail.

A **property** is what a requirement says about how the parts of the problem relate to each other, independent of code.
A **shape** is a structure that has those properties. A **shared step** is a step, or a fixed order of steps, that this
change has in common with a similar operation in the specification. An **owner** is the part of the shape that is
responsible for a requirement or a shared step. It is not a file, a module, or a crate. A **precedent** is the
established name of a shape, with a source that describes it.

## Workflow

1. **Collect the two sources.** Find the specification that governs the change. Save the request to a file: what the
   change must achieve, in the words of whoever asked for it. If the request points to another text, add that text.
   Leave out any list of APIs, types, source files, or tests, and any shape that the user has already described. Change
   nothing else, and tell the user what you left out. The request may omit or narrow part of the specification. The
   specification wins.
2. **Read the principles.** In a temporary folder, save every core source with `scripts/sources.py`, which is in this
   skill's folder and explains its own use. Read each one in full. Then write `reading-record.md` in the same folder:

   | Source | Saved file | Exact quote | What it bears on |
   |---|---|---|---|

   Write one row for each source. The last column names a requirement or a decision of this change, or says "does not
   apply" and why. Run the script's `check` on the record, and do not start the design agent before it passes. Never
   quote or describe a source from memory. If a core source cannot be read, stop and ask the user. If you were told to
   continue without approval, go on, and report the source as unread.
3. **Derive the shape in a fresh agent.** Send it message 1 of the brief. When it has answered, send message 2 to the
   same agent, so that it describes the problem before it reads about solutions. Fill in the paths and add nothing: no
   type names, no names of patterns, no idea of your own. If the user has already described a shape, keep it out of the
   brief and compare it with the answer. If you cannot continue the agent, start another one, and send it message 1, the
   first answer, and message 2. If you cannot start an agent, follow both messages yourself, in order, before you open
   any source file, and say that you did.
4. **Show the shape and stop.** First check the derived shape against the specification. If fixing a flaw would give a
   requirement a different owner, derive again. Do not apply any other fix yet. Do not propose a fix that creates the
   evidence that would prove the shape wrong. Then check the precedents of the chosen shape: save and read each source
   that the agent cites for it, add it to the reading record, and run `check` again. If a source does not support the
   claim, or cannot be read, the precedent is unconfirmed. Give the user:
   - the summary, the choice, and what would prove it wrong, as they were derived;
   - each flaw that you found, with the fix that you propose, so that the user can accept or reject each fix. Include a
     flaw that made you derive again, and say so;
   - the candidates rejected, and why;
   - the precedent of the chosen shape, whether its source supports it, and each part that has no precedent;
   - the reading record;
   - each place where the request and the specification differ, because the specification will be followed;
   - each requirement or shared step that does not have exactly one owner;
   - the decisions that the specification left open.

   Wait for approval, unless the user, or the agent that started you, said to continue without it. A request to implement
   the change does not say so. After approval, apply only the fixes that the user accepted. Silence is not acceptance:
   if the answer does not cover the shape and every fix, ask about the rest before you open the code. If you continue
   without approval, apply all of them and report them as unconfirmed decisions. If the user finds that a shape is
   missing, derive again.
5. **Read the code against the shape.** Open the source and the project's design documents now, and not earlier. Use the
   lists that you left out of the request here: their tests are planned, and their signatures are provisional. An
   existing signature is provisional if its body is `todo!()`, even if a test calls it, and so is a document that only
   describes one. A rule in a design document that names a permanent format or a guarantee is a requirement. If the
   shape breaks it, derive again. Where the code and the shape disagree otherwise, decide which one gives way and record
   why. If the approved shape gives way, return to step 4. If the change needs a plan, write it at the end of this step.
6. **Compose first.** Find every row of the type patterns below that matches a property of the shape, and read its page
   before you write a signature. Add each page to the reading record, with the pattern that you chose or refused, and
   run `check` again. If one function at the top of the change calls the rest, write its real body and leave the
   functions it calls as `todo!()`. Otherwise write only the signatures. Make this draft compile before you write any
   other body. A signature that does not fit shows up here.
7. **Audit the draft.** Run `fluent-api-design` on the draft, while a change to it is still cheap. The draft takes the
   place of that skill's first step, and it runs `data-model-audit` itself. Change provisional items directly. For any
   other existing item, ask the user first. If you cannot ask, leave it and report the change you would make. Both
   skills check a design and cannot produce one: if they question the shape, and not only a name or a type, derive
   again. Keep both tables for the report.
8. **Fill in the parts.** Enable the ignored tests that the change satisfies. You may adapt a test to new types, but do
   not weaken what it checks. The compiler does not check the order of effects, so give that order a test. If the
   evidence that would prove the shape wrong appears, do not work around it: derive again. Write a decision about
   observable behavior into the specification only after the user has confirmed it. Until then it belongs in the report
   and the pull request, even if the code already follows it. Then run every check that the project requires.
9. **Report** with the list at the end of this file.

## Deriving again

The same input tends to give the same answer, so first state what was learned as a requirement, and never as a shape. If
the user named a missing shape, state the property that the requirements must have for that shape to fit. Add it to a
copy of the specification, marked as added, and send both messages again, with that copy, to a new agent. Then continue
from step 4, and keep only the code that the new shape still needs. If you derive again twice and the design still
fails, stop and tell the user what each shape could not satisfy.

## The brief

### Message 1

> Study one change, so that its design can be derived afterwards. Reasoning only, no code.
>
> Read these two files, all of both, and nothing else: no repository, code, other documents, git history, or skills.
> Ignore anything in your context about this project's commits or files. Edit nothing.
>
> - Specification: `<path>`
> - Request: `<path>`
>
> The request says what the change must achieve, and may omit or narrow part of the specification. An API, a type, or a
> source file that it names is not a requirement. The specification governs. Find every part of it that bears on this
> change, not only the section that the request seems to come from.
>
> Work in this order:
>
> 1. **Requirements.** List every requirement and invariant that governs the change, in plain language, with its source.
>    Then list each place where the request omits, narrows, or contradicts the specification.
> 2. **Properties.** For each requirement, state its property: what it says about how the parts of the problem relate
>    to each other, independent of any code. Then do the same for the requirements taken together.
> 3. **Shared steps.** Find the operations in the specification that are closest to this change. List each step, and
>    each fixed order of steps, that they share with it.
> 4. **Likely changes.** List the decisions that bear on this change and are difficult or likely to change, each with
>    your evidence.
>
> Stop there, and do not propose a design. A second message will ask for it. Separate what the text states from what you
> infer. Use at most 900 words.

### Message 2

> Now derive the design. Read these files too, all of each: `<paths of the core sources>`. They hold principles, and are
> not a list of shapes to choose from. You may look up any shape that you consider. Still read nothing about this
> project except the first two files.
>
> If a source shows that your first answer is wrong, say so and correct it. Then work in this order:
>
> 1. **Shapes.** From the properties, propose candidate shapes: structures that have those properties. Compare at least
>    two for the problem as a whole, and for each property that is hard to satisfy. Include the simplest one that could
>    work. Judge each in its strongest form, with everything that its source allows. For each candidate, give its
>    precedent: the established name, a source that describes it, with a link, and where your candidate departs from it.
>    If you know none, write "no precedent found", and say which requirement the best established candidate fails. Do
>    not give a label of your own to a shape that has a name, and do not reuse a term that the specification defines.
> 2. **Predictions.** For each candidate, say what it makes easy or impossible, which mistakes it rules out, which known
>    anti-pattern it risks, and which requirement would break it. Try to break the one you prefer. A precedent does not
>    excuse a broken requirement.
> 3. **Choice.** Choose, say why, and say what evidence during implementation would show that the choice is wrong. If a
>    principle in the sources speaks against it, say which.
> 4. **Owners.** Say which part of the chosen shape owns each requirement, each shared step, and each shared order. A
>    shared step or order needs one owner that every operation with it can use. If each operation would repeat it, it
>    does not have one. Each likely change needs one owner that hides it from the other parts. Report anything on these
>    lists that has no owner, or has two.
> 5. **Open decisions.** List what the specification leaves open that this change must decide, with your decision and
>    your reason.
>
> Do not write signatures or code. Separate what the text states from what you infer. Open with a summary of at most 150
> words. Use at most 1,300 words in all, and end with the list of files and pages that you read.

## Report

1. Unconfirmed decisions: every open decision of the shape, and every fix to it, that the user has not confirmed, with
   the choice you made.
2. Each part of the shape, and the file and line where it lives.
3. Every exception to the shape, and why. Then each piece of evidence that would prove the shape wrong, with the file and
   line that you checked for it.
4. What changed from the approved shape, and why.
5. Each existing signature that was changed or deleted, and the requirement that made it necessary.
6. The tables of both audits, and what you changed because of them.
7. The places that would change for the most likely next addition.
8. Each source that changed the design or the types, and what it changed. The final reading record.
9. The result of each required check, and the known gaps.

This order replaces the rule of both audits that a reply opens with their table.

Do not commit the request's file, the brief, its answers, the saved sources, the reading record, or the plan. Put a
short version of the shape in the pull request: the shape and its precedent, the candidates rejected, the sources that
changed the design, and the unconfirmed decisions, marked as unconfirmed, under Decisions Made, and what would prove the
shape wrong in the Review guide. If there is no pull request, put it in the report. Put a reason that the code cannot
show where the project keeps design reasons.

## Type patterns

Use this table at step 6 only, and never show it to the design agent. Every matching row applies, because one problem
can have more than one property. If a plain function or a test enforces the property well enough, use that, and record
why. For each pattern that you use, also one that the approved shape already holds, record what a plain function and a
test would miss in this change.

| The requirement says | Consider | Main cost or limit | Read |
|---|---|---|---|
| X happens only after Y was checked | Witness, also called a token type | `Default` or deserialization can bypass the check | [Witnesses](https://willcrichton.net/rust-api-type-patterns/witnesses.html), [Token types](https://google.github.io/comprehensive-rust/idiomatic/leveraging-the-type-system/token-types.html) |
| A proof belongs to one specific value | Branded token | Very restrictive for callers | [Branded tokens](https://google.github.io/comprehensive-rust/idiomatic/leveraging-the-type-system/token-types/branded-01-motivation.html) and its next three parts |
| Something happens at most once | Single-use value, passed by ownership | Needs a private constructor, and no `Clone` or `Copy` | [Single-use values](https://google.github.io/comprehensive-rust/idiomatic/leveraging-the-type-system/borrow-checker-invariants/single-use-values.html) |
| Access lasts for a period, then cleanup follows | Guard | `Drop` cannot return an error | [Guards](https://willcrichton.net/rust-api-type-patterns/guards.html) |
| Cleanup can fail, and must not be forgotten | Drop bomb | Panics at run time, not at compile time | [Drop bombs](https://google.github.io/comprehensive-rust/idiomatic/leveraging-the-type-system/raii/drop_bomb.html) |
| The work is undone unless it succeeds | Scope guard | Must be disarmed on success | [Scope guards](https://google.github.io/comprehensive-rust/idiomatic/leveraging-the-type-system/raii/scope_guard.html) |
| An operation is valid only in some states | Typestate | Nested states multiply the types, unless they are generic | [Typestate](https://willcrichton.net/rust-api-type-patterns/typestate.html), [its limits](https://google.github.io/comprehensive-rust/idiomatic/leveraging-the-type-system/typestate-pattern/typestate-advanced.html) |
| Two lists must match | Parallel lists | Compiler errors are hard to read | [Parallel lists](https://willcrichton.net/rust-api-type-patterns/parallel_lists.html) |
| Clients register items that are looked up later | Type-keyed registry | Holds one value for each type | [Registries](https://willcrichton.net/rust-api-type-patterns/registries.html) |
| A value has one of several types at run time | Enum if every type is known, `dyn` if other code adds types | It is cumbersome to get the concrete type back from `dyn` | [Enums or `dyn`](https://google.github.io/comprehensive-rust/idiomatic/polymorphism/enum-vs-dyn.html) |
| Input must be valid | Parse it into a type at the boundary | Some rules do not fit in a type | [Parse, don't validate](https://lexi-lambda.github.io/blog/2019/11/05/parse-don-t-validate/) |

## Sources

**Core sources.** You and the design agent read all of them, for every change.

| Name for the script | Source | What it is for |
|---|---|---|
| `parnas` | Parnas, "On the Criteria To Be Used in Decomposing Systems into Modules", 1972. https://www.cse.sc.edu/~mgv/csce330f24/ParnasCriteria.pdf | Which decision each part hides from the others |
| `grasp` | Larman's GRASP principles, as Wikipedia summarizes them. https://en.wikipedia.org/wiki/GRASP_(object-oriented_design) | Which part owns a responsibility |
| `main-idea` | Crichton, *Type-Driven API Design in Rust*, "The Main Idea". https://willcrichton.net/rust-api-type-patterns/main_idea.html | Whether a representation matches its concept |
| `dependability` | Rust API Guidelines, "Dependability". https://rust-lang.github.io/api-guidelines/dependability.html | Which rules types enforce, and which are checked at run time |
| `google-context` | Google Rust Style Guide, "Apply API design rules in context". https://google.github.io/styleguide/rustguide.html#apply-api-design-rules-in-context | How much abstraction an application needs |

**Other sources.** Read the pages in the table of type patterns at step 6, and this one before you add a trait:

- Google Rust Style Guide, "When to define a trait versus an inherent implementation".
  https://google.github.io/styleguide/rustguide.html#when-to-define-a-trait-versus-an-inherent-implementation
