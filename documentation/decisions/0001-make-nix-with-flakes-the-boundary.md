---
status: accepted
date: 2026-12-06
---

# Target one boundary: a machine running Nix with flakes

## Context and Problem Statement

Development, checks and delivery of Khôra
happen on several kinds of machine
(Windows workstation, any Linux distribution, macOS, CI, Codespaces),
with any editor.
Which layer can all of them share?

## Considered Options

1. Ansible
2. Dev Containers only
3. Nix, Nixpkgs and flakes

## Decision Outcome

Chosen option: "Nix, Nixpkgs and flakes",
because a flake evaluates in pure evaluation mode:
what Nix builds depends only on the flake's own files
and on the inputs that `flake.lock` locks,
whatever state the host starts from.

### Consequences

- Good, because the toolchain, devShells, checks and CI
  come from the same locked inputs on every host.
- Good, because every change to a profile creates a generation,
  and a rollback returns to an earlier one.
- Bad, because flakes are an experimental feature,
  and their interface can change.
- Bad, because Nix does not run natively on Windows
  and needs a Linux layer ([ADR 0002](0002-host-the-linux-layer-on-windows-with-nixos-in-wsl.md)).

## Pros and Cons of the Options

### Ansible

- Good, because it configures hosts that Nix cannot reach,
  such as Windows and network devices.
- Bad, because it converges an existing system
  through tasks specific to each operating system;
  the result depends on the starting state.
- Bad, because package versions come from each host's package manager
  unless every task pins them.
- Bad, because it has no built-in rollback.

### Dev Containers only

- Good, because many editors and Codespaces support them.
- Bad, because they need a container engine
  and do not describe the host.

## More Information

Revisit if a Nix release removes or breaks flakes
without a migration path.

- [nix.dev glossary](https://nix.dev/reference/glossary)
- [Nix 2.35 experimental features](https://nix.dev/manual/nix/2.35/development/experimental-features)
- [Nix 2.35 supported platforms](https://nix.dev/manual/nix/2.35/installation/supported-platforms)
- [NixOS Wiki: Flakes](https://wiki.nixos.org/wiki/Flakes)
- [Ansible documentation](https://docs.ansible.com/)
- [Development Containers specification](https://containers.dev/)
