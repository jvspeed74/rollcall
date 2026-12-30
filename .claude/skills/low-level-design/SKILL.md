---
name: low-level-design
description: Derives the low-level design of a change from its requirements before any code is read. States the property behind each requirement, compares candidate shapes that have those properties, predicts where each one breaks, and only then assigns owners and implements. Use before planning or implementing an issue, a feature slice, or any change that adds types or alters how types work together, and when the user says a design lacks cohesion or that something about its shape is missing. Not for renames, documentation, formatting, or a fix inside a function whose design holds.
---

# Low-level design

Signatures, scaffolds, and API lists are answers. An agent that reads them first tends to repair them, and not
to ask whether they fit the problem. So derive the shape of the problem from its requirements, before you open any code.

A **property** is what a requirement says about how the parts of the problem relate to each other, independent of code.
A **shape** is a structure that has those properties. An **owner** is the part of the shape that is responsible for a
requirement. It is not a file, a module, or a crate.

## Workflow

1. **Collect the two sources.** Find the specification that governs the change, and save the issue's text to a file. The
   issue restates part of the specification and may omit or narrow it. The specification wins.
2. **Derive the shape in a fresh agent.** Send it the brief below, with the two paths filled in and nothing added: no
   type names, no file names, no idea of your own. If the user has already described a shape, keep it out of the brief
   and compare it with the answer. If you cannot start an agent, follow the brief yourself before you open any source
   file, and say that you did.
3. **Show the shape and stop.** Give the user:
   - the summary, the choice, and what would prove it wrong;
   - the candidates rejected, and why;
   - each place where the issue and the specification differ, because the specification will be followed;
   - each requirement that does not have exactly one owner;
   - the decisions that the specification left open.

   Wait for approval, unless the user, or the agent that started you, said to continue without it. A request to
   implement an issue does not say so. If the user finds that a shape is missing, derive again.
4. **Read the code against the shape.** Open the source and the project's design documents now, and not earlier. An
   existing signature is provisional if its body is `todo!()`, even if a test calls it, and so is a document that only
   describes one. A rule in a design document that names a permanent format or a guarantee is a requirement. If the
   shape breaks it, derive again. Where the code and the shape disagree otherwise, decide which one gives way and record
   why. If the approved shape gives way, return to step 3. If the change needs a plan, write it at the end of this step.
5. **Compose first.** If one function at the top of the change calls the rest, write its real body and leave the
   functions it calls as `todo!()`. Otherwise write only the signatures. Make this draft compile before you write any
   other body. A signature that does not fit shows up here.
6. **Audit the draft.** Run `fluent-api-design` on the draft, while a change to it is still cheap. The draft takes the
   place of that skill's first step, and it runs `data-model-audit` itself. Change provisional items directly. For any
   other existing item, ask the user first. If you cannot ask, leave it and report the change you would make. Both skills
   check a design and cannot produce one: if they question the shape, and not only a name or a type, derive again. Keep
   both tables for the report.
7. **Fill in the parts.** Enable the ignored tests that the change satisfies. You may adapt a test to new types, but do
   not weaken what it checks. The compiler does not check the order of effects, so give that order a test. If the
   evidence that would prove the shape wrong appears, do not work around it: derive again. Write each confirmed decision
   about observable behavior into the specification. Then run every check that the project requires.
8. **Report** with the list at the end of this file.

## Deriving again

The same input tends to give the same answer, so first state what was learned as a requirement, and never as a shape.
If the user named a missing shape, state the property that the requirements must have for that shape to fit. Add it to a
copy of the specification, marked as added, and send the brief again with that copy. Then continue from step 3, and keep
only the code that the new shape still needs. If you derive again twice and the design still fails, stop and tell the
user what each shape could not satisfy.

## The brief

> Derive the design of one change from its requirements. Reasoning only, no code.
>
> Read these two files, all of both, and nothing else: no repository, code, other documents, git history, or skills.
> Ignore anything in your context about this project's commits or files. Edit nothing.
>
> - Specification: `<path>`
> - Issue: `<path>`
>
> The issue is a short restatement of part of the specification, and some of the APIs it names may be outdated. The
> specification governs. Find every part of it that bears on this change, not only the section that the issue seems to
> come from.
>
> Work in this order:
>
> 1. **Requirements.** List every requirement and invariant that governs the change, in plain language, with its source.
>    Then list each place where the issue omits, narrows, or contradicts the specification.
> 2. **Properties.** For each requirement, state its property: what it says about how the parts of the problem relate to
>    each other, independent of any code. Then do the same for the requirements taken together.
> 3. **Shapes.** From the properties, not from habit, propose candidate shapes: structures that have those properties,
>    whether known from software engineering, mathematics, or elsewhere. Use the established name where one exists.
>    Compare at least two candidates for the problem as a whole, and for each property that is hard to satisfy.
> 4. **Predictions.** For each candidate, say what it makes easy or impossible, which mistakes it rules out, which known
>    anti-pattern it risks, and which requirement would break it. Try to break the one you prefer.
> 5. **Choice.** Choose, say why, and say what evidence during implementation would show that the choice is wrong.
> 6. **Owners.** Say which part of the chosen shape owns each requirement. Report any requirement that has no owner, or
>    has two.
> 7. **Open decisions.** List what the specification leaves open that this change must decide, with your decision and
>    your reason.
>
> Do not write signatures or code. Separate what the text states from what you infer. Open with a summary of at most 150
> words. Use at most 1,600 words in all, and end with the list of files you read.

## Report

1. Decisions that are still the user's: every open decision of the shape that the user has not confirmed, with the
   choice you made.
2. Each part of the shape, and the file and line where it lives.
3. Every exception to the shape, and why.
4. What changed from the approved shape, and why.
5. Each existing signature that was changed or deleted, and the requirement that made it necessary.
6. The tables of both audits, and what you changed because of them.
7. The places that would change for the most likely next addition.
8. The result of each required check, and the known gaps.

This order replaces the rule of both audits that a reply opens with their table.

Do not commit the brief, its answer, or the plan. Put a short version of the shape in the pull request: the shape and
the candidates rejected under Decisions Made, and what would prove it wrong in the Review guide. If there is no pull
request, put it in the report. Put a reason that the code cannot show where the project keeps design reasons.
