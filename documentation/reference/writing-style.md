# Writing style

This page states the rules for every page in `documentation/`.
The line-break rules also apply to every Markdown file
in the repository.

## Requirement levels

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY",
and "OPTIONAL" in this documentation
are to be interpreted as described in BCP 14 [RFC2119] [RFC8174]
when, and only when, they appear in all capitals, as shown here.

## Register per page type

| Page type | Voice | Pattern |
| --- | --- | --- |
| Landing page (`README.md`) | Neutral, present tense | Short orientation, then links. |
| How-to guide | Imperative, second person | "To do X, run Y." "If X, do Y." |
| Reference | Neutral description, present tense | "X is Y." No instructions, no opinions. |
| Decision | Third person, present tense | Context, options, then "Chosen option: X, because Y." |

## How-to guides

- A how-to guide MUST serve one goal, which its title states.
- Its sections MUST appear in this order:
  Prerequisites, Steps, Verification, optional sections, Undo,
  Related guides, References.
  A section that does not apply MUST be left out.
- The heading of an optional section MUST start with "Optional:".

## Sentences

- Pages MUST use the active voice and the present tense.
- How-to guides MUST use the imperative
  and address the reader as "you".
- A condition MUST precede the instruction it applies to.
- Headings MUST use sentence case.
- Sequences MUST use numbered lists; other lists MUST use bullets.
- Normative statements MUST use the BCP 14 key words.
  Lowercase "must" SHOULD NOT appear.
- Fixed text from a standard or a template,
  such as the BCP 14 boilerplate and the MADR section names,
  is exempt from these rules.

## Terms, claims and commands

- A term that the [glossary](glossary.md) defines
  MUST keep that definition.
  A concept MUST NOT have two names.
- Every statement about an external tool
  MUST link to a primary source
  (official documentation, specification
  or the project's issue tracker),
  with the version when behavior depends on it.
- An unverified statement MUST start with "Unverified:".
- Commands MUST use long option names when the tool provides them.
- A code block MUST parse in the language that its fence names.
- Dates MUST use ISO 8601 (`YYYY-MM-DD`).
- Links MUST have descriptive text.
  Bare URLs MUST NOT appear outside code blocks.
- Words that imply ease ("simply", "just", "easy") SHOULD NOT appear.

## Line breaks

Markdown sources follow [Semantic Line Breaks][SemBr],
with a ceiling of 72 characters,
the line width of plain-text RFCs [RFC7994].
The ceiling keeps sources readable on narrow screens,
such as a phone.
[`.markdownlint.yaml`](../../.markdownlint.yaml) checks the ceiling.

- Each sentence MUST start on a new line.
- A line MUST NOT exceed 72 characters.
- A break inside a sentence MUST fall at a clause or phrase boundary.
- Tables, code blocks and lines where no space follows column 72,
  such as a long URL, are exempt.

## References

- [RFC 2119][RFC2119]
- [RFC 7994][RFC7994]
- [RFC 8174][RFC8174]
- [Semantic Line Breaks][SemBr]
- [Google developer documentation style guide](https://developers.google.com/style)
- [Diátaxis](https://diataxis.fr/)

[RFC2119]: https://www.rfc-editor.org/rfc/rfc2119
[RFC7994]: https://www.rfc-editor.org/rfc/rfc7994
[RFC8174]: https://www.rfc-editor.org/rfc/rfc8174
[SemBr]: https://sembr.org/