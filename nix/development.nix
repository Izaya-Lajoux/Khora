# What a developer works in: the build environment of the game, the toolchain, the formatters,
# the tools that a developer runs by hand, a script for each command of documentation/README.md,
# and a Git hook that fails a commit if the formatters change a staged file.
{
  # From Nixpkgs.
  lib,
  writeShellApplication,
  writeText,
  cargo-about,
  cargo-deny,
  git,
  lychee,
  # From the composition.
  root,
  rust,
  delivery,
  formatting,
  runGitHooks,
}:
let
  gitHooks = runGitHooks {
    src = root;
    hooks.treefmt = {
      enable = true;
      package = formatting;
    };
  };

  # A short name for each command, shaped like the scripts of devenv: https://devenv.sh/scripts/
  # Each script runs in the root of the repository, from any of its directories,
  # and passes its arguments on to its command.
  # Keep in step with the table of commands in documentation/README.md.
  scripts = {
    build-game-for-windows = {
      description = "Builds the game for Windows in result/, with its third-party licenses.";
      exec = ''nix build .#game-windows "$@"'';
    };
    check = {
      description = "Runs every check, as continuous integration does.";
      exec = ''nix flake check "$@"'';
    };
    check-dependencies = {
      description = "Checks the dependencies with cargo-deny, advisories included.";
      exec = ''cargo deny check "$@"'';
    };
    check-links = {
      description = "Checks the links of the documents, links to the web included.";
      exec = ''lychee . "$@"'';
    };
    format = {
      description = "Applies the formatters.";
      exec = ''nix fmt "$@"'';
    };
    run-game = {
      description = "Builds the game and runs it.";
      exec = ''nix run . -- "$@"'';
    };
    run-game-for-windows = {
      description = "Builds the game for Windows and runs it on Windows, from WSL.";
      exec = ''nix run .#game-windows -- "$@"'';
    };
    write-licenses = {
      description = "Writes the page of third-party licenses to licenses.html.";
      exec = ''cargo about generate about.hbs --output-file licenses.html "$@"'';
    };
  };

  scriptPackages = lib.mapAttrsToList (
    name: script:
    writeShellApplication {
      inherit name;
      runtimeInputs = [ git ];
      text = ''
        cd "$(git rev-parse --show-toplevel)"
        ${script.exec}
      '';
    }
  ) scripts;

  # Lists the scripts, one line each. The shell runs it on entry.
  menu =
    let
      width = lib.foldl' lib.max 0 (map lib.stringLength (lib.attrNames scripts));
      padding = name: lib.strings.replicate (width - lib.stringLength name + 2) " ";
      line = name: script: name + padding name + script.description;
    in
    writeShellApplication {
      name = "menu";
      text = "cat ${writeText "menu" (lib.concatLines (lib.mapAttrsToList line scripts))}";
    };
in
rust.craneLib.devShell {
  inputsFrom = [ delivery.game ];
  packages = [
    cargo-about
    cargo-deny
    formatting
    lychee
    menu
  ]
  ++ scriptPackages;
  shellHook = ''
    ${gitHooks.shellHook}
    menu
  '';
}
