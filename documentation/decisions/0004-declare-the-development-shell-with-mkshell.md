---
status: accepted
date: 2026-12-06
---

# Declare the development shell with `mkShell` in the repository flake

## Context and Problem Statement

Above the boundary,
every machine needs the same toolchain and tools to work on the game.
Which mechanism declares the development shell?

## Considered Options

1. `pkgs.mkShell` in the repository flake
2. devenv, with its own command and lock file
3. devenv, through its flake integration

## Decision Outcome

Chosen option: "`pkgs.mkShell` in the repository flake",
because it keeps pure evaluation and a single lock file,
and needs nothing beyond the boundary.

### Consequences

- Good, because `nix develop` starts the shell
  on any machine that reaches the boundary.
- Good, because the shell takes the build inputs of the game package,
  so the shell and `nix build` use the same toolchain.
- Bad, because nothing declares services or processes,
  such as a database or a file watcher;
  each one needs its own solution.

### Confirmation

On a machine that only reaches the boundary,
`nix develop --command cargo run` builds and runs the game.

## Pros and Cons of the Options

### devenv, with its own command and lock file

- Good, because its modules declare languages, services, processes
  and Git hooks.
- Bad, because `devenv.lock` pins inputs apart from `flake.lock`,
  so the hosts and the game can use two Nixpkgs revisions.
- Bad, because every machine needs the `devenv` command
  on top of the boundary.

### devenv, through its flake integration

- Good, because `flake.lock` replaces `devenv.lock`.
- Bad, because the shell needs `--no-pure-eval`,
  which gives up the pure evaluation
  that [ADR 0001](0001-abstraction-boundary-nix-with-flakes.md) relies on.

## More Information

Rules:

- The development shell MUST be `devShells.<system>.default`
  in `flake.nix`.
- It MUST take the build inputs of the game with `inputsFrom`
  instead of listing them again.
- A tool that only development needs MUST go in its `packages`.

Revisit if development needs services or processes.

- [Nixpkgs manual: `pkgs.mkShell`](https://nixos.org/manual/nixpkgs/stable/#sec-pkgs-mkShell)
- [Nix 2.34: `nix develop`](https://nix.dev/manual/nix/2.34/command-ref/new-cli/nix3-develop)
- [devenv: using with flakes](https://devenv.sh/guides/using-with-flakes/)
