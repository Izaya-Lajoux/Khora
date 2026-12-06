---
status: accepted
date: 2026-12-06
---

# Declare NixOS hosts in the repository flake

## Context and Problem Statement

NixOS in WSL reads its configuration from `/etc/nixos`,
outside the repository:
nothing versions or locks that configuration.
Where does the configuration of a NixOS host live?

## Considered Options

1. `/etc/nixos` on each host
2. A separate configuration repository
3. The repository flake, with one directory per host under `hosts/`

## Decision Outcome

Chosen option: "The repository flake,
with one directory per host under `hosts/`",
because one lock file then pins the hosts and the project
to the same Nixpkgs revision,
and one commit can change both.

### Consequences

- Good, because each host configuration is versioned and locked.
- Good, because `nixos-version --configuration-revision`
  prints the commit that the running system comes from.
- Bad, because the game repository also carries machine configuration.
- Bad, because Nix only sees the files that Git tracks:
  a new file needs `git add` before a build.
- Bad, because Nix refuses to read as root a repository
  that another user owns,
  so `nixos-rebuild` runs as that user
  and runs only the activation as root, with `--sudo`.

### Confirmation

On each host, `nixos-version --configuration-revision`
prints a commit of this repository.

## Pros and Cons of the Options

### `/etc/nixos` on each host

- Good, because it is the NixOS default and needs no repository.
- Bad, because nothing versions it,
  and channels choose its Nixpkgs revision.

### A separate configuration repository

- Good, because it keeps machine configuration
  out of the game repository.
- Bad, because two lock files can pin two Nixpkgs revisions,
  and a change across both needs two commits.

## More Information

Rules:

- A host MUST have its configuration
  in `hosts/<name>/configuration.nix`,
  exposed as `nixosConfigurations.<name>` in `flake.nix`.
- The `nixpkgs` and `nixos-wsl` inputs MUST track the same NixOS release,
  with the branches `nixos-YY.MM` and `release-YY.MM`.
- A host MUST disable channels (`nix.channel.enable = false`),
  so that `flake.lock` alone chooses its Nixpkgs revision.
- `system.stateVersion` MUST keep the release
  of the first installation of the host.

Revisit if the hosts need a release cycle apart from the project.

- [NixOS-WSL documentation](https://nix-community.github.io/NixOS-WSL/)
- [NixOS-WSL 2505.7.0 release notes, on matching release branches](https://github.com/nix-community/NixOS-WSL/releases/tag/2505.7.0)
- [NixOS manual: `system.stateVersion`](https://nixos.org/manual/nixos/stable/options.html#opt-system.stateVersion)
- [NixOS manual: `nix.channel.enable`](https://nixos.org/manual/nixos/stable/options.html#opt-nix.channel.enable)
- [Nix 2.35: `nix flake`, on files that Git tracks](https://nix.dev/manual/nix/2.35/command-ref/new-cli/nix3-flake)
- [Nix issue 6443, on repositories that another user owns](https://github.com/NixOS/nix/issues/6443)
