# Install NixOS in WSL

This guide shows you how to install NixOS in WSL on Windows.
Rationale: [ADR 0002](../decisions/0002-nixos-wsl-on-windows.md).

## Prerequisites

- Windows 10 version 2004 (build 19041) or later, or Windows 11.
- Administrator rights.

## Steps

1. In PowerShell as administrator, enable WSL without a distribution.
   If Windows asks you to restart, restart.

   ```powershell
   wsl --install --no-distribution
   ```

2. In PowerShell, update WSL, then display its version.

   ```powershell
   wsl --update
   wsl --version
   ```

3. Download `nixos.wsl` from the latest NixOS-WSL release.

   ```powershell
   curl.exe --location --output "$env:USERPROFILE\Downloads\nixos.wsl" https://github.com/nix-community/NixOS-WSL/releases/latest/download/nixos.wsl
   ```

4. Install the file.
   WSL registers the distribution as `NixOS`.
   If WSL is 2.4.4 or later, run:

   ```powershell
   wsl --install --from-file "$env:USERPROFILE\Downloads\nixos.wsl"
   ```

   If WSL is older, or if `wsl --version` failed,
   import the file instead:

   ```powershell
   wsl --import NixOS "$env:USERPROFILE\NixOS" "$env:USERPROFILE\Downloads\nixos.wsl" --version 2
   ```

5. Start NixOS.
   If NixOS does not start,
   see [Recover NixOS in WSL](recover-nixos-in-wsl.md).

   ```powershell
   wsl --distribution NixOS
   ```

6. In NixOS, set a password for the default user, `nixos`.

   ```bash
   sudo passwd nixos
   ```

7. Update the channels once.
   `nixos-rebuild` needs this before its first run.

   ```bash
   sudo nix-channel --update
   ```

## Verification

In NixOS, run:

```bash
nixos-version
nix --version
systemctl is-system-running
```

The commands print, in order:

1. a NixOS version;
2. `nix (Nix) 2.x`;
3. `running` or `degraded`.

The value `starting` means that systemd is still booting:
run the last command again.

## Optional: make NixOS the default distribution

```powershell
wsl --set-default NixOS
```

## Undo

To undo this guide,
follow [Remove NixOS from WSL](remove-nixos-from-wsl.md).

## Related guides

- [Apply a host configuration](apply-a-host-configuration.md)
- [Recover NixOS in WSL](recover-nixos-in-wsl.md)

## References

- [Install WSL](https://learn.microsoft.com/en-us/windows/wsl/install)
- [WSL basic commands](https://learn.microsoft.com/en-us/windows/wsl/basic-commands)
- [NixOS-WSL documentation](https://nix-community.github.io/NixOS-WSL/)
