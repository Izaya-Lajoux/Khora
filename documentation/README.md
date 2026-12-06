# Development

## Development environment

Development requires one thing: a machine running Nix
with the `nix-command` and `flakes` experimental features enabled.
Above that boundary, everything that this repository declares
comes from the same locked inputs on every machine.
Only the way to reach the boundary depends on the host.
See [ADR 0001](decisions/0001-abstraction-boundary-nix-with-flakes.md).

| Host | Guide |
| --- | --- |
| Windows | [Set up a Windows workstation](how-to-guides/set-up-a-windows-workstation.md) |

## Hosts

On NixOS, this repository also declares the host itself.
See [ADR 0003](decisions/0003-declare-nixos-hosts-in-the-repository-flake.md).

| Host | Configuration | Platform |
| --- | --- | --- |
| `workstation` | [`hosts/workstation/configuration.nix`](../hosts/workstation/configuration.nix) | NixOS in WSL |

## Checks

`nix fmt` applies the formatters
that [`flake.nix`](../flake.nix) declares.
`nix flake check` builds every host
and fails if `nix fmt` would change a tracked file
or report an error that it cannot fix,
such as a line longer than 72 characters.

## Documentation map

This documentation follows [Diátaxis](https://diataxis.fr/)
and keeps project records beside it.
See [ADR 0000](decisions/0000-document-with-diataxis-and-keep-project-records.md).

| Kind | Directory | Format |
| --- | --- | --- |
| How-to guides (Diátaxis) | [how-to-guides](how-to-guides) | Diátaxis how-to guide |
| Reference (Diátaxis) | [reference](reference) | Diátaxis reference |
| Decisions (project record) | [decisions](decisions) | MADR 4.0 |
