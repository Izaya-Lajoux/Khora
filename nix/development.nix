# What a developer works in: the build environment of the game, the toolchain,
# the formatters, and a Git hook that fails a commit if the formatters change a staged file.
{
  root,
  rust,
  formatting,
  delivery,
  run,
}:
let
  gitHooks = run {
    src = root;
    hooks.treefmt = {
      enable = true;
      package = formatting;
    };
  };
in
rust.craneLib.devShell {
  inputsFrom = [ delivery.game ];
  packages = [ formatting ];
  inherit (gitHooks) shellHook;
}
