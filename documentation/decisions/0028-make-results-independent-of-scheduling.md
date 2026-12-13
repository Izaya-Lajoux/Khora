---
status: accepted
date: 2026-12-13
---

# Make results independent of scheduling

## Context and Problem Statement

A universe resumed from a save and advanced
reaches the same state as the same universe advanced without a save,
on the same executable with the same numerical settings
([SAVE-3](../reference/specification/save.md)).
The initial attributes of a member of a population
depend only on its key, its recipe and its generator
([POPULATION-5](../reference/specification/galaxy.md)).
Several workers compute the physics,
and the view loads regions in any sequence.
How does the simulation keep its results
independent of the way its work is scheduled?

## Decision Drivers

- The same results whatever the number of workers.
- The same star whatever the sequence in which regions load.
- A failure that a test can reproduce.
- The four processor cores of the qualification machine at work.

## Considered Options

1. Results that vary with scheduling
2. Fixed partitions, reductions in a fixed sequence,
   and random draws computed from the key of their subject
3. One thread for the physics

## Decision Outcome

Chosen option: "Fixed partitions, reductions in a fixed sequence,
and random draws computed from the key of their subject",
because it keeps the results of one executable identical
with any number of workers and in any sequence of loading,
while every core still works.

### Consequences

- Good, because floating-point addition is not associative
  ([Goldberg, 1991][goldberg]),
  and a fixed sequence of reductions removes that source of divergence.
- Good, because a counter-based generator obtains
  its n-th number directly from n and a key, with no shared state
  ([Salmon and others, 2011][random123]),
  so a member draws the same attributes from any tile and any worker.
- Bad, because a fixed partition gives up work stealing,
  which rebalances threads during a pass
  ([rayon, FAQ][rayon-faq]),
  so an uneven pass waits for its slowest worker.
- Bad, because identical results on different machines
  remain a separate requirement, which this decision does not meet
  ([save](../reference/specification/save.md)).

### Confirmation

The same universe advanced with one, two and three workers
reaches identical bits on the same executable,
and a member generated from two different tiles is the same member.

## Pros and Cons of the Options

### Results that vary with scheduling

- Good, because reductions in any sequence and one shared random stream
  let work stealing balance the threads freely
  ([rayon, FAQ][rayon-faq]).
- Bad, because a parallel reduction of floating-point numbers
  in an unspecified sequence gives results
  that are not fully deterministic ([rayon][rayon]).

### One thread for the physics

- Good, because one thread fixes the sequence of every reduction
  ([Goldberg, 1991][goldberg]).
- Bad, because it leaves three of the four processor cores
  of the qualification machine without physics
  ([PERFORMANCE-1](../reference/specification/performance.md)).

## More Information

- [Goldberg, 1991, What Every Computer Scientist Should Know
  About Floating-Point Arithmetic][goldberg]
- [rayon, FAQ][rayon-faq]
- [rayon, the trait ParallelIterator][rayon]
- [Salmon, Moraes, Dror and Shaw, 2011,
  Parallel random numbers: as easy as 1, 2, 3][random123]

[goldberg]: https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[rayon-faq]: https://docs.rs/crate/rayon/latest/source/FAQ.md
[rayon]: https://docs.rs/rayon/latest/rayon/iter/trait.ParallelIterator.html
