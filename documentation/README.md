# Development

## Boundary

Development requires one thing: a machine running Nix
with the `nix-command` and `flakes` experimental features enabled.
Above that boundary, everything that this repository declares
comes from the same locked inputs on every machine.
Only the way to reach the boundary depends on the host.
See [ADR 0001](decisions/0001-make-nix-with-flakes-the-boundary.md).

| Host | Guide |
| --- | --- |
| Windows | [Set up a Windows workstation](how-to-guides/set-up-a-windows-workstation.md) |

## Hosts

On NixOS, this repository also declares the host itself.
Each directory in [`hosts/`](../hosts) is a host.
See [ADR 0003](decisions/0003-declare-the-hosts-in-the-project-repository.md).

| Host | Configuration | Platform |
| --- | --- | --- |
| `workstation` | [`hosts/workstation/configuration.nix`](../hosts/workstation/configuration.nix) | NixOS in WSL |

## Commands

Run these commands in the repository root.
[`flake.nix`](../flake.nix) wires each `nix` command
to its use case in [`nix/`](../nix).
The other commands come from the development shell.

| Command | Effect |
| --- | --- |
| `direnv allow` | Loads the development shell whenever a terminal or an editor enters the repository. Run it once per clone, and again after a change to [`.envrc`](../.envrc). |
| `nix develop` | Starts the development shell without direnv. |
| `nix run` | Builds and runs the game. |
| `nix run .#game-windows` | Builds the game for Windows and runs it on Windows, from WSL. |
| `nix build .#game-windows` | Builds the game for Windows in `result/`, with the page of third-party licenses. |
| `nix fmt` | Applies the formatters. |
| `nix flake check` | Builds every host, the development shell and the game for Linux and for Windows, runs the tests of the game and Clippy for both, the tests for Windows under Wine, checks the dependencies and the links between files of the repository, and fails if `nix fmt` would change a tracked file or report an error that it cannot fix. |
| `cargo deny check` | Checks the dependencies with [cargo-deny](https://embarkstudios.github.io/cargo-deny/), as [`deny.toml`](../deny.toml) sets: advisories, bans, licenses and sources. Needs the network, for the advisory database. |
| `lychee .` | Checks the links of the tracked documents with [lychee](https://lychee.cli.rs/), links to the web included, as [`lychee.toml`](../lychee.toml) sets. Needs the network. |
| `cargo about generate about.hbs --output-file licenses.html` | Writes the page of third-party licenses with [cargo-about](https://embarkstudios.github.io/cargo-about/), from [`about.hbs`](../about.hbs) and the licenses that [`about.toml`](../about.toml) accepts. |

The development shell holds the build environment of the game,
the formatters, the tools of the commands above and the Git hooks.
A commit fails if the formatters change a staged file,
if it adds a large file, a secret
or a name that differs from another only in case,
or if its message does not follow
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/).
A push fails if `nix flake check` fails.
It also holds a script for each command above,
except the two that enter the shell:
`menu` lists them,
and each one runs from any directory of the repository.
[`rust-toolchain.toml`](../rust-toolchain.toml) names the Rust toolchain.
Continuous integration runs `nix flake check`
on each push and each pull request,
with [`check.yml`](../.github/workflows/check.yml).
See [ADR 0004](decisions/0004-derive-the-development-shell-from-the-build-of-the-game.md),
[ADR 0005](decisions/0005-declare-the-rust-toolchain-apart-from-the-operating-system.md),
[ADR 0006](decisions/0006-load-the-development-shell-with-direnv.md),
[ADR 0007](decisions/0007-build-the-rust-code-with-crane.md),
[ADR 0008](decisions/0008-build-with-a-dated-nightly-rust-toolchain.md)
and [ADR 0009](decisions/0009-cross-compile-the-game-for-windows-from-linux.md).

## Documentation map

This documentation follows [Diátaxis](https://diataxis.fr/)
and keeps project records beside it.
See [ADR 0000](decisions/0000-separate-living-documentation-from-project-records.md).

| Kind | Directory | Format |
| --- | --- | --- |
| How-to guides (Diátaxis) | [how-to-guides](how-to-guides) | Diátaxis how-to guide |
| Reference (Diátaxis) | [reference](reference) | Diátaxis reference |
| Decisions (project record) | [decisions](decisions) | MADR |
