---
status: accepted
date: 2026-12-13
---

# Program the graphics card through Vulkan

## Context and Problem Statement

Khôra draws a galaxy of hundreds of millions of stars
and may hand parts of its physics to the graphics card.
Its positions and its evaluation of forces live in binary32
([ADR 0031](0031-store-the-state-in-single-precision-velocities-in-double-precision.md)),
and it runs on Linux and Windows.
Through which interface does Khôra program the graphics card?

## Decision Drivers

- Control of memory, queues and synchronisation.
- A device whose loss the program detects and answers.
- One interface for drawing and for computation.
- No framework that owns the program.

## Considered Options

1. Vulkan, through a thin binding
2. wgpu
3. Bevy, with its renderer

## Decision Outcome

Chosen option: "Vulkan, through a thin binding",
because it gives one explicit interface for drawing and computation
and leaves the program to Khôra.
The binding lives in the closed lists of the two adapters `vulkan`
and of the configurator `interactive`
([packages](../reference/architecture/packages.md)).

### Consequences

- Good, because one interface specifies shader programs,
  compute kernels and the operations that produce images
  ([Khronos, Vulkan 1.0 quick reference][vulkan-reference]).
- Good, because 64-bit floating point in shaders
  is available on Vulkan ([wgpu, Features][wgpu-features]).
- Bad, because a logical device can be lost,
  and cannot be reset to a state that is not lost
  ([Vulkan, lost device][vulkan-lost]),
  which [ADR 0026](0026-keep-a-complete-processor-path-for-the-physics.md)
  answers.
- Bad, because a thin binding such as ash performs no validation
  and marks every call unsafe ([ash][ash]),
  so each `vulkan` adapter needs an exception, with its reason,
  to the workspace lint that denies unsafe code.

### Confirmation

Only the two adapters `vulkan` and the configurator `interactive`
list a binding of Vulkan among their external packages.

## Pros and Cons of the Options

### wgpu

- Good, because it is a safe interface in Rust
  that runs on Vulkan, Metal, Direct3D 12 and OpenGL ES
  ([wgpu][wgpu]).
- Bad, because 64-bit floating point in shaders
  is a native extension available on Vulkan alone
  ([wgpu, Features][wgpu-features]).

### Bevy, with its renderer

- Good, because a renderer, an entity component system
  and plugins come ready ([Bevy, RenderPlugin][bevy-render]).
- Bad, because its renderer is built on wgpu
  ([Bevy, RenderPlugin][bevy-render]),
  with the limit of wgpu on 64-bit floating point.
- Bad, because the framework owns the store of entities
  and the main loop
  ([ADR 0023](0023-keep-the-store-of-entities-private-to-its-module.md)).

## More Information

Since the evaluation of forces lives in binary32,
64-bit floating point in shaders no longer weighs
in the choice between Vulkan and wgpu:
the choice rests on explicit control
and on one interface for drawing and computation.

The hexagonal template keeps the binding inside the packages
that list it, so replacing ash by another thin binding,
such as vulkanalia ([vulkanalia][vulkanalia]),
changes those packages alone.

- [ash][ash]
- [Bevy, RenderPlugin][bevy-render]
- [Khronos, Vulkan 1.0 quick reference][vulkan-reference]
- [Vulkan, devices and queues, lost device][vulkan-lost]
- [vulkanalia][vulkanalia]
- [wgpu, Features][wgpu-features]
- [wgpu][wgpu]

[ash]: https://github.com/ash-rs/ash
[bevy-render]: https://docs.rs/bevy/latest/bevy/render/struct.RenderPlugin.html
[vulkan-lost]: https://docs.vulkan.org/spec/latest/chapters/devsandqueues.html
[vulkan-reference]: https://registry.khronos.org/vulkan/specs/1.0/refguide/Vulkan-1.0-web.pdf
[vulkanalia]: https://github.com/KyleMayes/vulkanalia
[wgpu-features]: https://docs.rs/wgpu/latest/wgpu/struct.Features.html
[wgpu]: https://wgpu.rs/
