# Remove NixOS from WSL

This guide shows you how to remove NixOS from WSL.
WSL itself stays installed.

## Steps

1. If the distribution holds work that exists nowhere else,
   such as unpushed commits, push or copy that work first.

2. In PowerShell, unregister the distribution.
   This deletes all its data.

   ```powershell
   wsl --unregister NixOS
   ```

3. If `nixos.wsl` remains in your Downloads folder, delete it.

   ```powershell
   Remove-Item "$env:USERPROFILE\Downloads\nixos.wsl"
   ```

4. If you imported the file and the folder `$env:USERPROFILE\NixOS`
   remains, delete it.

   ```powershell
   Remove-Item -Recurse "$env:USERPROFILE\NixOS"
   ```

## Verification

```powershell
wsl --list --verbose
```

The output no longer contains `NixOS`.

## Related guides

- [Install NixOS in WSL](install-nixos-in-wsl.md)

## References

- [WSL basic commands](https://learn.microsoft.com/en-us/windows/wsl/basic-commands)
