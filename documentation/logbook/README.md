# Logbook

The logbook records what the work on Khôra tried and measured,
one entry per file, in the form of
[ADR 0036](../decisions/0036-keep-the-roadmap-the-backlog-and-the-logbook-as-three-project-records.md).
An entry is a measurement, which a program established,
or a note, which states a fact of the project on the date that it bears.
An entry never changes after its commit:
a correction is a new entry that links the one that it corrects.
The [roadmap](../roadmap.md) and the [backlog](../backlog.md)
say what comes next.

## Template

The name of an entry is its date in ISO 8601, then its title.
Its front matter gives its `date` and its `kind`,
`measurement` or `note`.

| Section | What it states |
| --- | --- |
| Title and first lines | The result, in a few sentences |
| Question | What the entry set out to know |
| Conditions | What RECORD-1 lists: the commit, the configuration, the fixture, the seeds, the units, the numerical settings, the repetitions, the date and the machine |
| Result | The values, in the units of the conditions |
| Consequences | The decisions, rules, criteria and items of the backlog that the result changed |
| Evidence | The program and its raw output, by path in the repository, or the item of the backlog that brings them in |

A note keeps the title, the date, the consequences and the evidence,
and states its fact in place of a question and a result.

## Entries

| Date | Entry | Kind |
| --- | --- | --- |
| 2026-12-12 | [What Cargo accepts](2026-12-12-what-cargo-accepts.md) | Measurement |
| 2026-12-13 | [The repository against the derived tree](2026-12-13-the-repository-against-the-derived-tree.md) | Measurement |
| 2026-12-13 | [The coupling predicted between the modules](2026-12-13-the-coupling-predicted-between-the-modules.md) | Measurement |
| 2026-12-13 | [Reference orbits run again](2026-12-13-reference-orbits-run-again.md) | Measurement |
| 2026-12-13 | [Light arrivals and the local orbit run again](2026-12-13-light-arrivals-and-the-local-orbit-run-again.md) | Measurement |
| 2026-12-13 | [Velocities in single precision lose the phase](2026-12-13-velocities-in-single-precision-lose-the-phase.md) | Measurement |
| 2026-12-13 | [The size of the state and of a save](2026-12-13-the-size-of-the-state-and-of-a-save.md) | Measurement |
| 2026-12-13 | [Generating a star against reading it](2026-12-13-generating-a-star-against-reading-it.md) | Measurement |
| 2026-12-13 | [Dispersion, refraction and colour of light](2026-12-13-dispersion-refraction-and-colour-of-light.md) | Measurement |
| 2026-12-13 | [Every measurement run again](2026-12-13-every-measurement-run-again.md) | Measurement |
| 2026-12-13 | [Choices that close six questions](2026-12-13-choices-that-close-six-questions.md) | Note |
| 2026-12-13 | [The Fourier terms that an orbit needs](2026-12-13-the-fourier-terms-that-an-orbit-needs.md) | Measurement |
| 2026-12-13 | [The measurements ported to Rust](2026-12-13-the-measurements-ported-to-rust.md) | Measurement |
| 2026-12-14 | [Planar tori on their orbits](2026-12-14-planar-tori-on-their-orbits.md) | Measurement |
| 2026-12-14 | [The tori in three dimensions](2026-12-14-the-tori-in-three-dimensions.md) | Measurement |
| 2026-12-14 | [Small additions to a binary32 offset](2026-12-14-small-additions-to-a-binary32-offset.md) | Measurement |
| 2026-12-14 | [The disc before its renderer](2026-12-14-the-disc-before-its-renderer.md) | Measurement |
| 2026-12-14 | [Pulls in double precision hold the century](2026-12-14-pulls-in-double-precision-hold-the-century.md) | Measurement |
| 2026-12-15 | [The window draws under validation](2026-12-15-the-window-draws-under-validation.md) | Measurement |
| 2026-12-15 | [The window takes the fences of presentation](2026-12-15-the-window-takes-the-fences-of-presentation.md) | Measurement |
