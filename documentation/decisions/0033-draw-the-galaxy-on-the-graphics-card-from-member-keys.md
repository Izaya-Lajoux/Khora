---
status: accepted
date: 2026-12-13
---

# Draw the galaxy on the graphics card from member keys

## Context and Problem Statement

A frame at 1 920 × 1 080 pixels has 33.3 ms
([PERFORMANCE-8](../reference/specification/performance.md)),
a step or a frame reaches only the visible populations,
the bright landmarks and what a cause affects
([POPULATION-9](../reference/specification/galaxy.md)),
and the galaxy is generated from member keys, not stored
([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).
On one core of a 2.1 GHz Xeon,
generating one star from its key took 167 ns,
95 times the 1.76 ns of reading its 12 bytes from memory,
so one core generates about 200 000 stars in one frame.
Where are the visible stars generated,
and how often are they drawn?

## Decision Drivers

- Frames on time with the whole visible galaxy.
- Few bytes across the bus between the processor and the card.
- No work for what has not changed on screen.
- The identity of every star that the player can select.

## Considered Options

1. The processor generates the visible stars and uploads them
2. The processor generates once, keeps them and uploads changes
3. The card generates and draws from keys, and redraws on change
4. Images of the sky computed in advance and shipped

## Decision Outcome

Chosen option: "The card generates and draws from keys,
and redraws on change",
because the card holds the arithmetic that generation needs,
only keys, ranges and the camera cross the bus,
and a layer is drawn again only when it moves
beyond TOLERANCE-CENTROID or TOLERANCE-FLUX.
A compute pass culls the populations, generates their stars
and writes the draw commands that the card then executes.
The processor stays the authority for physics, selection
and landmarks ([LIGHT-3](../reference/specification/galaxy.md)).
The view presents a new frame only when something that it shows
has changed beyond those tolerances
([PERFORMANCE-18](../reference/specification/performance.md)).

### Consequences

- Good, because a compute shader can cull on the card
  and write any number of draw commands
  that the card executes without the host,
  through `vkCmdDrawIndirectCount`, core since Vulkan 1.2
  ([Vulkan, `VK_KHR_draw_indirect_count`][vulkan-indirect-count]).
- Good, because GPU-driven pipelines already cull clusters on the card
  and write the arguments of their own draws
  ([Haar and Aaltonen, 2015][gpu-driven]).
- Good, because a DRAM access costs 1 to 2 nJ
  against about 20 pJ for a cache fetch
  and less for an arithmetic operation, in 45 nm
  ([Horowitz, 2014][horowitz]),
  so a star generated where it is drawn spends less energy
  than a star read and carried across the bus.
- Good, because draws computed from keys need no shared state
  ([Salmon and others, 2011][random123]),
  so the card and the processor give a member the same identity.
- Good, because the FIFO mode of presentation,
  the only one that every surface supports,
  waits for the display, so no frame is drawn
  that the display cannot show
  ([Vulkan, `VkPresentModeKHR`][vulkan-present-mode]).
- Bad, because the generator then exists twice,
  in Rust for the processor and in a shader for the card,
  and the two agree within TOLERANCE-CENTROID, not to the bit
  ([LIGHT-4](../reference/specification/galaxy.md)).
- Bad, because Unverified: the number of stars
  that the card of the qualification machine generates per frame
  waits for CRITERION-PERFORMANCE-23
  ([test strategy](../reference/test-strategy/performance.md)).

### Confirmation

Per frame, the processor uploads no position of a star
that the card draws from its key;
a landmark drawn by the card stays within TOLERANCE-CENTROID
of its position on the processor;
and a still view presents no new frame
(CRITERION-PERFORMANCE-21 and CRITERION-PERFORMANCE-22,
[test strategy](../reference/test-strategy/performance.md)).

## Pros and Cons of the Options

### The processor generates the visible stars and uploads them

- Good, because one generator serves physics and drawing
  ([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).
- Bad, because one core then generates about 200 000 stars per frame,
  at the 167 ns measured for one star
  ([PERFORMANCE-8](../reference/specification/performance.md)).

### The processor generates once, keeps them and uploads changes

- Good, because reading a kept star costs 1.76 ns
  against 167 ns to generate it,
  on the processor of the measurement
  ([PERFORMANCE-2](../reference/specification/performance.md)).
- Bad, because every star that moves on screen crosses the bus again,
  and a DRAM access costs 1 to 2 nJ ([Horowitz, 2014][horowitz]).

### Images of the sky computed in advance and shipped

- Good, because a frame then only samples an image,
  as the FIFO mode presents it at the pace of the display
  ([Vulkan, `VkPresentModeKHR`][vulkan-present-mode]).
- Bad, because the sky of a galaxy whose motion depends on the date
  and on the player cannot be computed in advance
  ([ADR 0032](0032-generate-the-galaxy-from-its-seed-and-save-only-what-the-player-knows.md)).

## More Information

The measurement of 167 ns and 1.76 ns ran on one core
of a 2.1 GHz Xeon, not the qualification machine,
with a Kepler orbit as the cheapest stand-in for a torus.

Revisit if the card of the qualification machine
cannot generate the visible stars within the frame,
or if the two generators drift beyond TOLERANCE-CENTROID.

- [Haar and Aaltonen, 2015, GPU-driven pipelines, SIGGRAPH course][gpu-driven]
- [Horowitz, 2014, Computing's energy problem][horowitz]
- [Salmon and others, 2011,
  Parallel random numbers: as easy as 1, 2, 3][random123]
- [Vulkan, `VK_KHR_draw_indirect_count`][vulkan-indirect-count]
- [Vulkan, `VkPresentModeKHR`][vulkan-present-mode]

[gpu-driven]: https://advances.realtimerendering.com/s2015/aaltonenhaar_siggraph2015_combined_final_footer_220dpi.pdf
[horowitz]: https://pages.cs.wisc.edu/~markhill/restricted/isscc2014_horowitz_power_scaling.pdf
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[vulkan-indirect-count]: https://docs.vulkan.org/refpages/latest/refpages/source/VK_KHR_draw_indirect_count.html
[vulkan-present-mode]: https://registry.khronos.org/vulkan/specs/1.3-extensions/man/html/VkPresentModeKHR.html
