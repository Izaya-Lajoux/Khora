# Development

## Development environment

Development requires one thing: a machine running Nix
with the `nix-command` and `flakes` experimental features enabled.
Above that boundary, everything that this repository declares
comes from the same locked inputs on every machine.
Only the way to reach the boundary depends on the host.
See [ADR 0001](decisions/0001-abstraction-boundary-nix-with-flakes.md).

### Reach the boundary

| Host | Get Nix | Enable flakes |
| --- | --- | --- |
| Windows | [Install NixOS in WSL](how-to-guides/install-nixos-in-wsl.md) | [Enable flakes on NixOS](how-to-guides/enable-flakes-on-nixos.md) |

To recover or remove NixOS in WSL,
see [Recover NixOS in WSL](how-to-guides/recover-nixos-in-wsl.md)
and [Remove NixOS from WSL](how-to-guides/remove-nixos-from-wsl.md).

## Documentation map

This documentation follows [Diátaxis](https://diataxis.fr/)
and keeps project records beside it.
See [ADR 0000](decisions/0000-document-with-diataxis-and-keep-project-records.md).

| Kind | Directory | Format |
| --- | --- | --- |
| How-to guides (Diátaxis) | [how-to-guides](how-to-guides) | Diátaxis how-to guide |
| Reference (Diátaxis) | [reference](reference) | Diátaxis reference |
| Decisions (project record) | [decisions](decisions) | MADR 4.0 |
