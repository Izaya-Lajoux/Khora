# Run the measurements of the logbook again

This guide shows you how to run again the programs
of the measured entries of the [logbook](../logbook/README.md),
and how to compare their new outputs with those in the repository.
Each entry has a folder of the same name in
[`documentation/logbook/evidence/`](../logbook/evidence),
which holds its programs in one Cargo package
and the raw output of each program beside them.
That folder is a Cargo workspace apart from the one of Khôra,
so that the dependencies of the measurements stay out of the product.

## Prerequisites

- A clone of this repository,
  in the development shell that [Development](../README.md) loads.
- About five minutes of a machine with no other heavy work,
  since some programs measure times.

## Steps

1. In the repository root, enter the workspace of the measurements.

   ```bash
   cd documentation/logbook/evidence
   ```

2. Run each program.
   Each command rewrites the raw output that the repository holds.

   ```bash
   cargo run --release --quiet --bin cargo-cases \
     > 2026-12-12-what-cargo-accepts/cargo-cases.txt
   cargo run --release --quiet --bin dispersion \
     > 2026-12-13-dispersion-refraction-and-colour-of-light/dispersion.txt
   cargo run --release --quiet --bin sampling \
     > 2026-12-13-dispersion-refraction-and-colour-of-light/sampling.txt
   cargo run --release --quiet --bin light-arrivals \
     > 2026-12-13-light-arrivals-and-the-local-orbit-run-again/light-arrivals.csv
   cargo run --release --quiet --bin light-scene \
     > 2026-12-13-light-arrivals-and-the-local-orbit-run-again/light-scene.txt
   cargo run --release --quiet --bin local-orbit \
     > 2026-12-13-light-arrivals-and-the-local-orbit-run-again/local-orbit.csv
   (cd 2026-12-13-light-arrivals-and-the-local-orbit-run-again \
     && cargo run --release --quiet --bin compare-runs -- \
       light-arrivals-first-run.csv light-arrivals.csv \
       local-orbit-first-run.csv local-orbit.csv > compare-runs.txt)
   cargo run --release --quiet --bin reference-orbits \
     > 2026-12-13-reference-orbits-run-again/reference-orbits.txt
   cargo run --release --quiet --bin predicted-coupling \
     > 2026-12-13-the-coupling-predicted-between-the-modules/predicted-coupling.txt
   cargo run --release --quiet --bin fourier-terms \
     > 2026-12-13-the-fourier-terms-that-an-orbit-needs/fourier-terms.txt
   cargo run --release --quiet --bin derived-tree \
     > 2026-12-13-the-repository-against-the-derived-tree/derived-tree.txt
   cargo run --release --quiet --bin state-memory \
     > 2026-12-13-the-size-of-the-state-and-of-a-save/state-memory.txt
   cargo run --release --quiet --bin storage \
     > 2026-12-13-the-size-of-the-state-and-of-a-save/storage.txt
   cargo run --release --quiet --bin compact-save \
     > 2026-12-13-the-size-of-the-state-and-of-a-save/compact-save.txt
   cargo run --release --quiet --bin offset-step-and-stagnation-spread \
     > 2026-12-13-velocities-in-single-precision-lose-the-phase/offset-step-and-stagnation-spread.txt
   cargo run --release --quiet --bin precision \
     > 2026-12-13-velocities-in-single-precision-lose-the-phase/precision.txt
   ```

3. Run the program that compares generating a star with reading it.
   It builds for the processor of the machine,
   as its first run in C did with `-march=native`.
   See [`-C target-cpu`](https://doc.rust-lang.org/rustc/codegen-options/index.html#target-cpu).

   ```bash
   RUSTFLAGS="-C target-cpu=native" cargo run --release --quiet --bin generate-or-read \
     > 2026-12-13-generating-a-star-against-reading-it/generate-or-read.txt
   ```

4. Render the disc of the galaxy before its renderer.
   The image is not kept in the repository,
   so it goes to a temporary directory,
   and the raw output gives the CRC-32 of its file.

   ```bash
   cargo run --release --quiet --bin disc -- "${TMPDIR:-/tmp}/disc.png" \
     > 2026-12-14-the-disc-before-its-renderer/disc.txt
   ```

5. `derived-tree` checks the repository that holds it.
   To check the repository at another commit,
   pass the root of a clone at that commit:

   ```bash
   cargo run --release --quiet --bin derived-tree -- /path/to/the/clone
   ```

## Verification

```bash
git diff --stat -- .
git diff -- .
```

Only the values that depend on the machine change:
the times, the speeds and their ratios
in `light-arrivals.csv`, `compare-runs.txt`, `storage.txt`,
`precision.txt`, `generate-or-read.txt` and `disc.txt`,
and the version of Cargo in `cargo-cases.txt`.
Any other change is a new result:
record it in a new entry of the logbook,
which links the entry that it corrects.

## Undo

To give back the outputs that the repository holds, run:

```bash
git restore -- .
```

## References

- [Cargo: workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html)
- [Cargo: `cargo run`](https://doc.rust-lang.org/cargo/commands/cargo-run.html)
- [The rustc book: codegen options](https://doc.rust-lang.org/rustc/codegen-options/index.html)
