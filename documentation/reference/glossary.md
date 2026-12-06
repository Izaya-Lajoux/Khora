# Glossary

This page defines the terms that this repository gives
a meaning of its own.
Nix terms keep the meaning that the Nix and NixOS manuals give them.

| Term | Definition |
| --- | --- |
| Boundary | Layer that every machine shares: Nix with the `nix-command` and `flakes` experimental features enabled. The repository declares everything above it. |
| Host configuration | NixOS configuration of one host: `hosts/<name>/configuration.nix`, exposed as `nixosConfigurations.<name>` in `flake.nix`. |
| Project record | Document that records the project's own work: decision, vision, specification, experiment report or architecture description. |

## References

- [Nix 2.35 glossary](https://nix.dev/manual/nix/2.35/glossary)
- [nix.dev glossary](https://nix.dev/reference/glossary)
- [NixOS manual](https://nixos.org/manual/nixos/stable/)
- [Architecture decision records](https://adr.github.io/)
- [Diátaxis](https://diataxis.fr/)
