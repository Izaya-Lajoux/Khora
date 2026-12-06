# What a developer works in: the build environment of the game, the toolchain,
# the formatters, and a Git hook that fails a commit if the formatters change a staged file.
{
  cargo-about,
  cargo-deny,
  lychee,
  root,
  rust,
  formatting,
  delivery,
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
in
rust.craneLib.devShell {
  inputsFrom = [ delivery.game ];
  packages = [
    cargo-about
    cargo-deny
    formatting
    lychee
  ];
  inherit (gitHooks) shellHook;
}
