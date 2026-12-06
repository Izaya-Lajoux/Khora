# What a developer works in: the build environment of the game, the toolchain, the formatters,
# the tools that a developer runs by hand, and a Git hook that fails a commit
# if the formatters change a staged file.
{
  # From Nixpkgs.
  cargo-about,
  cargo-deny,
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
