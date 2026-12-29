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
3. **Show the shape and stop.** Give the user the summary, the choice, what would prove it wrong, and the decisions that
   the specification left open. Wait for approval, unless the user has already told you to continue. If the user names a
   shape that is missing, return to the properties and derive again. Do not add it to the existing answer. If the change
   needs a plan, write the plan from the approved shape.
4. **Read the code against the shape.** A signature that nothing calls yet is provisional, and so is a document that
   only describes one. Where the code and the shape disagree, decide which one gives way and record why.
5. **Compose first.** If one function at the top of the change calls the rest, write its real body and leave the
   functions it calls as `todo!()`. Make it compile before you write any of them. A signature that does not fit shows up
   here. The compiler does not check the order of effects, so give that a test.
6. **Fill in the parts.** You may adapt a scaffolded test to new types, but do not weaken what it checks. If the
   evidence that would prove the shape wrong appears, do not work around it. Tell the user what appeared, and derive
   again.
7. **Audit last.** Run `data-model-audit`, then `fluent-api-design`. They check a design. They cannot produce one.
8. **Report** with the list at the end of this file.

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

1. Each part of the shape, and the file and line where it lives.
2. Every exception to the shape, and why.
3. What changed from the approved shape, and why.
4. Each existing signature that was changed or deleted, and the requirement that made it necessary.
5. The places that would change for the most likely next addition.
6. The result of each required check, and the known gaps.

Do not commit the brief or its answer. Put a reason that the code cannot show where the project keeps design reasons.
