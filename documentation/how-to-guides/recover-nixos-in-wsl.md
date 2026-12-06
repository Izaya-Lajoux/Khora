# Recover NixOS in WSL

This guide shows you how to get a root shell in NixOS in WSL
when NixOS does not start.

## Steps

1. In PowerShell, open the recovery shell.
   The command loads the WSL system distribution,
   activates the NixOS configuration,
   then opens a root shell in NixOS.

   ```powershell
   wsl --distribution NixOS --system --user root -- /mnt/wslg/distro/bin/nixos-wsl-recovery
   ```

2. If the current generation does not work,
   list the system generations in the recovery shell,
   then exit it.

   ```bash
   nix-env --list-generations --profile /nix/var/nix/profiles/system
   exit
   ```

3. If the current generation does not work,
   open the recovery shell on a generation that works:
   in PowerShell, pass its link with `--system`,
   and replace `42` with its number.

   ```powershell
   wsl --distribution NixOS --system --user root -- /mnt/wslg/distro/bin/nixos-wsl-recovery --system /nix/var/nix/profiles/system-42-link
   ```

## Related guides

- [Install NixOS in WSL](install-nixos-in-wsl.md)
- [Remove NixOS from WSL](remove-nixos-from-wsl.md)

## References

- [NixOS-WSL documentation](https://nix-community.github.io/NixOS-WSL/)
- [Nix 2.35: `nix-env --list-generations`](https://nix.dev/manual/nix/2.35/command-ref/nix-env/list-generations)
