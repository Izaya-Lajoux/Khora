---
status: accepted
date: 2026-12-13
---

# Select vector kernels at run time in one binary

## Context and Problem Statement

The direct evaluation of gravity runs much faster
when one source feeds several targets at once
through the vector instructions of the processor.
The machines that run Khôra differ in the instructions they offer,
and one build of Khôra goes to every player
on Linux and on Windows.
How does Khôra use the vector instructions that a machine offers?

## Decision Drivers

- One binary that runs on every x86-64 machine.
- The fastest kernel that each machine supports.
- A portable kernel that stays the reference.
- Tests that cover every kernel.

## Considered Options

1. Code compiled for the processor of the host
2. Code compiled for one fixed set of features
3. One generic binary that detects the features at run time
   and selects its kernel

## Decision Outcome

Chosen option: "One generic binary that detects the features
at run time and selects its kernel",
because it alone runs everywhere while using the fastest kernel
on each machine.

### Consequences

- Good, because the standard library of Rust detects a feature
  at run time and calls a function compiled for it,
  with a fallback on the portable kernel
  ([Rust, `std::arch`][std-arch]),
  which also stays as the reference
  that every vector kernel answers to.
- Good, because a 256-bit register holds eight binary32 numbers
  against four binary64 ([Rust, `core::arch::x86_64`][rust-x86-64]),
  and positions and forces live in binary32
  ([ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md)).
- Bad, because calling a function compiled for a feature
  that the processor lacks is undefined behaviour
  ([Rust reference, `target_feature`][target-feature]),
  so each call sits behind a detection and inside unsafe code.
- Bad, because each kernel needs its own tests,
  on a machine that has its features,
  since a call without them is undefined behaviour
  ([Rust reference, `target_feature`][target-feature]).

### Confirmation

The same build passes its tests on a machine with the feature
and on a machine without it, and both reach the same results
within the tolerances.

## Pros and Cons of the Options

### Code compiled for the processor of the host

- Good, because the compiler then generates code
  for the processor of the host machine
  ([rustc, codegen options][target-cpu]).
- Bad, because such a binary runs only on systems
  that have the features it was built with
  ([Rust, `std::arch`][std-arch]).

### Code compiled for one fixed set of features

- Good, because the compiler uses the features everywhere,
  with no detection ([rustc, `target-cpu`][target-cpu]).
- Bad, because a machine without one of those features
  cannot run the binary ([Rust, `std::arch`][std-arch]).

## More Information

- [Rust reference, `target_feature`][target-feature]
- [Rust, `core::arch::x86_64`][rust-x86-64]
- [Rust, `std::arch`][std-arch]
- [rustc, codegen options, `target-cpu`][target-cpu]

[rust-x86-64]: https://doc.rust-lang.org/core/arch/x86_64/index.html
[std-arch]: https://doc.rust-lang.org/std/arch/index.html
[target-cpu]: https://doc.rust-lang.org/rustc/codegen-options/index.html
[target-feature]: https://doc.rust-lang.org/reference/attributes/codegen.html
