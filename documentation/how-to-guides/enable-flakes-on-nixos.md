# Enable flakes on NixOS

This guide shows you how to enable
the `nix-command` and `flakes` experimental features on NixOS.
Rationale: [ADR 0001](../decisions/0001-abstraction-boundary-nix-with-flakes.md).

## Prerequisites

- NixOS, with a user that can run `sudo`.
- On Windows, the steps of [Install NixOS in WSL](install-nixos-in-wsl.md).

## Steps

1. As root, open `/etc/nixos/configuration.nix` in a text editor,
   for example with `sudo nano /etc/nixos/configuration.nix`.

2. If the file already sets `nix.settings.experimental-features`,
   add `"nix-command"` and `"flakes"` to that list.
   Otherwise, add the line that the following excerpt shows
   above the line that sets `system.stateVersion`:

   ```nix
   {
     nix.settings.experimental-features = [ "nix-command" "flakes" ];
   }
   ```

3. Save the file, then apply the configuration.

   ```bash
   sudo nixos-rebuild switch
   ```

## Verification

```bash
nix config show experimental-features
```

The command prints a list that contains `flakes` and `nix-command`.

## Undo

To disable the features, remove them from the file,
then apply the configuration again:

```bash
sudo nixos-rebuild switch
```

## Related guides

- [Install NixOS in WSL](install-nixos-in-wsl.md)

## References

- [NixOS Wiki: Flakes](https://wiki.nixos.org/wiki/Flakes)
- [Nix 2.35 experimental features](https://nix.dev/manual/nix/2.35/development/experimental-features)
- [Nix 2.35: `nix config show`](https://nix.dev/manual/nix/2.35/command-ref/new-cli/nix3-config-show)