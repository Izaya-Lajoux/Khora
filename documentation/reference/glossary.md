# Glossary

This page defines the terms that this repository uses.
Product names without a project-specific meaning,
such as Ansible or Mesa, have no entry.

| Term | Definition |
| --- | --- |
| ADR | Architecture decision record: one decision, with its context, options and consequences. |
| BCP 14 | IETF Best Current Practice 14 (RFC 2119, RFC 8174): requirement key words such as MUST and SHOULD. |
| Boundary | Layer that every machine shares: Nix with the `nix-command` and `flakes` experimental features enabled. The repository declares everything above it. |
| Channel | Mechanism older than flakes: a named Nixpkgs revision that `nix-channel --update` replaces with a newer one. |
| devShell | Flake output `devShells.<system>.<name>`; `nix develop` enters it. |
| Diátaxis | Documentation framework with four types of documentation: tutorials, how-to guides, reference and explanation. |
| Experimental feature | Nix feature that the user enables in the `experimental-features` setting; its interface can change. |
| Flakes | Experimental feature: `flake.nix` declares inputs and outputs, and `flake.lock` locks the inputs. |
| Generation | One numbered version of a profile; a rollback returns to an earlier generation. |
| MADR | Markdown template for decision records; this repository uses version 4.0. |
| New CLI | The `nix` command and its subcommands, such as `nix build` and `nix develop`; `nix-command` enables it. |
| Nix | Build system and package manager: the Nix store (`/nix/store`), the `nix-daemon` and the commands. |
| Nix installer | Official script that installs Nix on Linux and macOS. |
| Nix language | Language that declares packages and configurations for Nix; a `.nix` file contains a Nix expression. |
| `nix-command` | Experimental feature that enables the new CLI. |
| NixOS | Linux distribution based on Nix and Nixpkgs, configured with NixOS modules. |
| NixOS-WSL | nix-community project that provides NixOS modules and a `.wsl` image for WSL. |
| Nixpkgs | Software distribution built with Nix (`NixOS/nixpkgs`): packages, `lib` and NixOS modules. |
| Profile | Symbolic link to the current generation of a user environment; NixOS also has a system profile. |
| Project record | Document that records the project's own work: decision, vision, specification, experiment report or architecture description. |
| WSL | Windows Subsystem for Linux: runs Linux distributions on Windows. |

## References

- [nix.dev glossary](https://nix.dev/reference/glossary)
- [Nix 2.35 glossary](https://nix.dev/manual/nix/2.35/glossary)
- [Nix 2.35 experimental features](https://nix.dev/manual/nix/2.35/development/experimental-features)
- [Nix installer](https://nixos.org/download/)
- [NixOS-WSL documentation](https://nix-community.github.io/NixOS-WSL/)
- [Install WSL](https://learn.microsoft.com/en-us/windows/wsl/install)
- [Diátaxis](https://diataxis.fr/)
- [MADR](https://adr.github.io/madr/)
- [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174)
