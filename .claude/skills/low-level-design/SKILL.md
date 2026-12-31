---
name: low-level-design
description: Derives the low-level design of a change from its requirements before any code is read. States the property behind each requirement, compares candidate shapes that have those properties, predicts where each one breaks, and only then assigns owners and implements. Use before planning or implementing a feature slice or any change that adds types or alters how types work together, and when the user says a design lacks cohesion or that something about its shape is missing. Not for renames, documentation, formatting, or a fix inside a function whose design holds.
---

# Low-level design

Signatures, scaffolds, and API lists are answers. An agent that reads them first tends to repair them, and not
to ask whether they fit the problem. So derive the shape of the problem from its requirements, before you open any code.

A **property** is what a requirement says about how the parts of the problem relate to each other, independent of code.
A **shape** is a structure that has those properties. A **shared step** is a step, or a fixed order of steps, that this
change has in common with a similar operation in the specification. An **owner** is the part of the shape that is
responsible for a requirement or a shared step. It is not a file, a module, or a crate.

## Workflow

1. **Collect the two sources.** Find the specification that governs the change. Save the request to a file: what the
   change must achieve, in the words of whoever asked for it. If the request points to another text, add that text.
   Leave out any list of APIs, types, source files, or tests, and any shape that the user has already described. Change
   nothing else, and tell the user what you left out. The request may omit or narrow part of the specification. The
   specification wins.
2. **Derive the shape in a fresh agent.** Send it the brief below, with the two paths filled in and nothing added: no
   type names, no file names, no idea of your own. If the user has already described a shape, keep it out of the brief
   and compare it with the answer. If you cannot start an agent, follow the brief yourself before you open any source
   file, and say that you did.
3. **Show the shape and stop.** First check the derived shape against the specification. If fixing a flaw would give
   a requirement a different owner, derive again. Do not apply any other fix yet. Give the user:
   - the summary, the choice, and what would prove it wrong, as they were derived;
   - each flaw that you found, with the fix that you propose, so that the user can accept or reject each fix. Include a
     flaw that made you derive again, and say so;
   - the candidates rejected, and why;
   - each place where the request and the specification differ, because the specification will be followed;
   - each requirement or shared step that does not have exactly one owner;
   - the decisions that the specification left open.

   Wait for approval, unless the user, or the agent that started you, said to continue without it. A request to
   implement the change does not say so. After approval, apply only the fixes that the user accepted. If you continue
   without approval, apply all of them and report them as unconfirmed decisions. If the user finds that a shape is
   missing, derive again.
4. **Read the code against the shape.** Open the source and the project's design documents now, and not earlier. Use the
   lists that you left out of the request here: their tests are planned, and their signatures are provisional. An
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
   evidence that would prove the shape wrong appears, do not work around it: derive again. Write a decision about
   observable behavior into the specification only after the user has confirmed it. Until then it belongs in the report
   and the pull request, even if the code already follows it. Then run every check that the project requires.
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
>    to each other, independent of any code. Then do the same for the requirements taken together. Last, find the
>    operations in the specification that are closest to this change. List each step, and each fixed order of steps,
>    that they share with it.
> 3. **Shapes.** From the properties, not from habit, propose candidate shapes: structures that have those properties,
>    whether known from software engineering, mathematics, or elsewhere. Use the established name where one exists.
>    Compare at least two candidates for the problem as a whole, and for each property that is hard to satisfy.
> 4. **Predictions.** For each candidate, say what it makes easy or impossible, which mistakes it rules out, which known
>    anti-pattern it risks, and which requirement would break it. Try to break the one you prefer.
> 5. **Choice.** Choose, say why, and say what evidence during implementation would show that the choice is wrong.
> 6. **Owners.** Say which part of the chosen shape owns each requirement, each shared step, and each shared order. A
>    shared step or order needs one owner that every operation with it can use. If each operation would repeat it, it
>    does not have one. Report anything on these lists that has no owner, or has two.
> 7. **Open decisions.** List what the specification leaves open that this change must decide, with your decision and
>    your reason.
>
> Do not write signatures or code. Separate what the text states from what you infer. Open with a summary of at most 150
> words. Use at most 1,600 words in all, and end with the list of files you read.

## Report

1. Unconfirmed decisions: every open decision of the shape, and every fix to it, that the user has not confirmed, with
   the choice you made.
2. Each part of the shape, and the file and line where it lives.
3. Every exception to the shape, and why.
4. What changed from the approved shape, and why.
5. Each existing signature that was changed or deleted, and the requirement that made it necessary.
6. The tables of both audits, and what you changed because of them.
7. The places that would change for the most likely next addition.
8. The result of each required check, and the known gaps.

This order replaces the rule of both audits that a reply opens with their table.

Do not commit the request's file, the brief, its answer, or the plan. Put a short version of the shape in the pull
request: the shape, the candidates rejected, and the unconfirmed decisions, marked as unconfirmed, under Decisions Made,
and what would prove the shape wrong in the Review guide. If there is no pull request, put it in the report. Put a
reason that the code cannot show where the project keeps design reasons.
