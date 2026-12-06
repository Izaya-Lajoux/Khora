# Set up a Windows workstation

This guide shows you how to turn a Windows machine
into a host that this repository declares.
Rationale: [ADR 0002](../decisions/0002-host-the-linux-layer-on-windows-with-nixos-in-wsl.md)
and [ADR 0003](../decisions/0003-declare-the-hosts-in-the-project-repository.md).

## Prerequisites

- NixOS in WSL, installed with the
  [NixOS-WSL installation guide](https://nix-community.github.io/NixOS-WSL/install.html).
- A clone of this repository in NixOS, owned by your user.
  `nix-shell --packages git` provides Git for the clone.

## Steps

1. In NixOS, in the repository root, set the name of the host,
   such as `workstation`.
   Run the next commands in the same shell.

   ```bash
   HOST_NAME=workstation
   ```

2. If you created files for the host, add them to the Git index,
   because Nix only sees the files that Git tracks.

   ```bash
   git add "hosts/$HOST_NAME"
   ```

3. If the host ran NixOS before this repository declared it,
   compare `system.stateVersion` in both files:

   ```bash
   grep stateVersion /etc/nixos/configuration.nix "hosts/$HOST_NAME/configuration.nix"
   ```

   If the values differ,
   copy the value of `/etc/nixos/configuration.nix`
   into `hosts/$HOST_NAME/configuration.nix`.

4. As your user, not as root, build and activate the configuration.
   Nix refuses to read as root a repository that your user owns;
   `--sudo` runs only the activation as root.
   Always pass `--flake`:
   without it, `nixos-rebuild` uses the configuration in `/etc/nixos`.

   ```bash
   nixos-rebuild switch --flake ".#$HOST_NAME" --sudo
   ```

## Verification

```bash
nixos-version --configuration-revision
nix config show experimental-features
```

The commands print, in order:

1. the Git commit of the repository,
   with the suffix `-dirty` if the working tree had uncommitted changes;
2. a list that contains `flakes` and `nix-command`.

If NixOS no longer starts, follow the
[NixOS-WSL troubleshooting guide](https://nix-community.github.io/NixOS-WSL/troubleshooting/index.html).

## Undo

To return to the previous generation, run:

```bash
nixos-rebuild switch --rollback --sudo
```

To remove NixOS from WSL,
first push the work that exists only in NixOS,
then unregister the distribution with the
[WSL basic commands](https://learn.microsoft.com/en-us/windows/wsl/basic-commands).

## References

- [NixOS-WSL documentation](https://nix-community.github.io/NixOS-WSL/)
- [NixOS manual: `system.stateVersion`](https://nixos.org/manual/nixos/stable/options.html#opt-system.stateVersion)
- [Nix manual: `nix flake`](https://nix.dev/manual/nix/stable/command-ref/new-cli/nix3-flake)
- [`nixos-rebuild` manual page](https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/ni/nixos-rebuild-ng/nixos-rebuild.8.scd)
- [Nix issue 6443](https://github.com/NixOS/nix/issues/6443)
