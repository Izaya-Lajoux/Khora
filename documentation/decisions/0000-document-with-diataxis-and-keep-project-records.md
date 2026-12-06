---
status: accepted
date: 2026-12-06
---

# Document with Diátaxis and keep project records beside it

## Context and Problem Statement

Code states how.
It does not state why, how to bootstrap a host before Nix exists,
or what the terms mean.
The repository also needs project records:
decisions now, and later a vision, specifications, experiment reports
and an architecture description.
How does this repository document all of these?

## Considered Options

1. A single README
2. Diátaxis for every page, with decisions as explanation
3. Diátaxis for documentation,
   with project records in their own directories
4. An external wiki

## Decision Outcome

Chosen option: "Diátaxis for documentation,
with project records in their own directories",
because Diátaxis types serve readers of the product,
while project records keep the history of the project's own work,
and neither has to bend to fit the other.

### Consequences

- Good, because each Diátaxis page keeps a single purpose.
- Good, because each kind of project record
  gets one directory and one template.
- Good, because decisions keep their history
  next to the code they explain.
- Bad, because the repository holds more files than a single README.

### Confirmation

Before each commit, the author checks that the commit contains
both the code and the documentation that it affects.

## Pros and Cons of the Options

### A single README

- Good, because one file is the smallest possible structure.
- Bad, because one page then mixes the showcase,
  the guides, the reference and the decisions.

### Diátaxis for every page, with decisions as explanation

- Good, because one framework covers every page.
- Bad, because a decision record stays frozen once accepted,
  while an explanation changes with the product.

### An external wiki

- Good, because it allows edits without a commit.
- Bad, because a clone of the repository does not contain it.
- Bad, because one commit cannot change both the code
  and its documentation.

## More Information

Rules:

- The root `README.md` MUST remain the project's showcase.
  Development documentation starts in `documentation/README.md`.
- Every page except `README.md` landing pages
  MUST belong to exactly one Diátaxis type
  or one kind of project record.
  This documentation has no tutorials,
  because it has no learner audience.
- Decisions MUST use the MADR 4.0 template,
  in `documentation/decisions/`.
- A new kind of project record MUST come with an ADR
  that sets its directory and its template.
- Documentation MUST link to code instead of copying it.
- Accepted decisions MUST stay unchanged, except for their status.
  A new ADR supersedes them (`status: superseded by ADR-NNNN`).
- Pages MUST follow the [writing style](../reference/writing-style.md)
  and the [glossary](../reference/glossary.md).

Revisit if the documentation drifts from the code despite these rules.

- [Diátaxis](https://diataxis.fr/)
- [MADR 4.0](https://adr.github.io/madr/)
