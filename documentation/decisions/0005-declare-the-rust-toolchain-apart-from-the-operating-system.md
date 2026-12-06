---
status: accepted
date: 2026-12-06
---

# Take the Rust toolchain from rust-overlay

## Context and Problem Statement

The game is written in Rust and builds with a nightly toolchain.
NixOS 26.05 provides Rust 1.95.0 and no nightly.
Which source provides the toolchain,
and which file names its version?

## Considered Options

1. Nixpkgs `rustc` and `cargo`
2. rustup
3. fenix
4. rust-overlay

## Decision Outcome

Chosen option: "rust-overlay",
because it builds the toolchain that `rust-toolchain.toml` names,
for any upstream version, with its components and targets,
without a hash to maintain,
and rustup reads the same file.

### Consequences

- Good, because `rust-toolchain.toml` alone chooses the toolchain
  of the development shell, the package and the formatters.
- Good, because a component or a target is one line in that file.
- Bad, because the toolchain comes from `static.rust-lang.org`
  and not from `cache.nixos.org`:
  each machine downloads each version once.
- Bad, because rust-overlay declares only its overlay output stable,
  so the flake imports Nixpkgs again with that overlay.
- Bad, because a version newer than the locked rust-overlay revision
  needs `nix flake update rust-overlay` first.

### Confirmation

In the development shell,
`rustc --version` prints the version that `rust-toolchain.toml` names.

## Pros and Cons of the Options

### Nixpkgs `rustc` and `cargo`

- Good, because `cache.nixos.org` serves them.
- Bad, because the NixOS release chooses the version,
  and Nixpkgs provides no nightly.
- Bad, because they ignore `rust-toolchain.toml`.

### rustup

- Good, because it is the upstream installer
  and reads `rust-toolchain.toml`.
- Bad, because it installs the toolchain in the home directory,
  outside the Nix store and outside `flake.lock`.

### fenix

- Good, because it also builds the toolchain
  that `rust-toolchain.toml` names,
  and provides a nightly `rust-analyzer`.
- Bad, because in pure evaluation mode,
  each version needs the hash of its manifest.

## More Information

Rules:

- `rust-toolchain.toml` MUST name a dated toolchain,
  such as `nightly-2026-12-05`, and not a bare channel such as `nightly`:
  rustup and Nix would resolve a bare channel at different times.
- The flake MUST take every Rust tool from that file.

Revisit if Nixpkgs ships each Rust release within weeks.

- [rustup book: the toolchain file](https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file)
- [rust-overlay](https://github.com/oxalica/rust-overlay)
- [fenix](https://github.com/nix-community/fenix)
- [Nixpkgs manual: using community maintained Rust toolchains](https://nixos.org/manual/nixpkgs/stable/#using-community-maintained-rust-toolchains)
- [Nixpkgs 26.05: default Rust version, `rust`](https://github.com/NixOS/nixpkgs/blob/nixos-26.05/pkgs/top-level/all-packages.nix)
- [Rust release announcements](https://blog.rust-lang.org/releases/)
