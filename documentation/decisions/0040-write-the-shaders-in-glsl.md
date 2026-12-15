---
status: accepted
date: 2026-12-15
---

# Write the shaders in GLSL

## Context and Problem Statement

The adapter `vulkan` draws through shaders compiled to SPIR-V
([ADR 0025](0025-program-the-graphics-card-through-vulkan.md)).
Its first shaders draw two bodies and a trail.
Later, the card generates the galaxy from member keys
([ADR 0033](0033-draw-the-galaxy-on-the-graphics-card-from-member-keys.md)),
and that generator then exists in Rust and in a shader,
the two agreeing within TOLERANCE-CENTROID, not to the bit.
In which language are the shaders written?

## Decision Drivers

- A mature compiler, maintained by the body that defines SPIR-V.
- One Rust toolchain, the stable one of the development shell.
- No concept that two bodies and a trail do not need.
- The generator of ADR 0033, written twice once the card draws it.

## Considered Options

1. GLSL, compiled by glslang
2. Slang
3. Rust, compiled by rust-gpu

## Decision Outcome

Chosen option: "GLSL, compiled by glslang",
because it is the most mature of the three,
its compiler is the reference front end of Khronos
([glslang][glslang]),
and two bodies and a trail need no concept that it lacks.

The development shell declares glslang,
and so does the build in Nix if a build script calls it.

### Consequences

- Good, because the shaders build with the stable Rust toolchain
  and one compiler from nixpkgs.
- Bad, because a shader shares no code with Rust:
  each type that crosses to the card is declared twice,
  and a test checks that the offsets and strides agree.

### Confirmation

The adapter `vulkan` holds its shaders as GLSL sources,
and no other shading language appears in the repository.

## Pros and Cons of the Options

### GLSL, compiled by glslang

- Good, because glslang is the reference front end of Khronos
  for GLSL ([glslang][glslang]).
- Bad, because GLSL has no modules and no generics.

### Slang

- Good, because Slang has modules, generics
  and automatic differentiation ([Slang][slang]).
- Good, because Khronos hosts it
  under multi-company governance since November 2024
  ([Khronos, Slang initiative][khronos-slang]).
- Bad, because it adds a language and a compiler
  that two bodies and a trail do not need.

### Rust, compiled by rust-gpu

- Good, because the processor and the card
  could share one generator, written once.
- Bad, because rust-gpu is "not yet production-ready"
  ([rust-gpu][rust-gpu]).
- Bad, because it requires its own nightly toolchain,
  `nightly-2026-09-25` on 15 December 2026
  ([rust-gpu, rust-toolchain.toml][rust-gpu-toolchain]),
  a second toolchain beside the stable one.

## More Information

Revisit when the generator of ADR 0033 moves into a shader,
since it is then written in Rust and in a shader
and the two agree only within TOLERANCE-CENTROID,
or when rust-gpu declares itself ready for production.

- [glslang, the Khronos reference front end for GLSL][glslang]
- [Khronos Group, Slang initiative, 21 November 2024][khronos-slang]
- [Slang][slang]
- [rust-gpu][rust-gpu]

[glslang]: https://github.com/KhronosGroup/glslang
[khronos-slang]: https://www.khronos.org/news/press/khronos-group-launches-slang-initiative-hosting-open-source-compiler-contributed-by-nvidia
[rust-gpu]: https://github.com/Rust-GPU/rust-gpu
[slang]: https://github.com/shader-slang/slang
[rust-gpu-toolchain]: https://github.com/Rust-GPU/rust-gpu/blob/main/rust-toolchain.toml
