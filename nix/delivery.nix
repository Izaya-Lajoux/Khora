# What the project delivers.
{
  # From Nixpkgs.
  lib,
  cargo-about,
  # From the composition.
  root,
  rust,
  rustWindows,
}:
let
  # The game for the platform of a toolchain. Verification runs the tests.
  gameFor =
    platformRust: arguments:
    platformRust.craneLib.buildPackage (
      platformRust.commonArguments
      // {
        inherit (platformRust) cargoArtifacts;
        doCheck = false;
      }
      // arguments
    );

  # The name of the game, as Cargo.toml gives it.
  inherit (rust.craneLib.crateNameFromCargoToml rust.commonArguments) pname;

  # The page of third-party licenses, as about.toml and about.hbs set it.
  licenses = rust.craneLib.mkCargoDerivation (
    rust.commonArguments
    // {
      # cargo-about compiles nothing.
      cargoArtifacts = null;
      pnameSuffix = "-licenses";
      src = lib.fileset.toSource {
        inherit root;
        fileset = lib.fileset.unions [
          (rust.craneLib.fileset.commonCargoSources root)
          (root + "/about.hbs")
          (root + "/about.toml")
        ];
      };
      nativeBuildInputs = [ cargo-about ];
      # --frozen keeps cargo-about off the network; --fail stops on a license that it cannot read.
      buildPhaseCargoCommand = ''
        cargo about generate about.hbs --frozen --fail --output-file licenses.html
      '';
      installPhaseCommand = "install -D --mode=444 licenses.html $out/licenses.html";
      doInstallCargoArtifacts = false;
    }
  );
in
{
  game = gameFor rust { };

  # A game that leaves the Nix store carries the licenses of what it contains.
  game-windows = gameFor rustWindows {
    postInstall = "install -D --mode=444 ${licenses}/licenses.html $out/licenses.html";
    # `nix run` looks for the program under this name.
    meta.mainProgram = "${pname}.exe";
  };
}
