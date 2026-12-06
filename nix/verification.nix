# What every change must pass, on a workstation and in continuous integration.
{
  # From Nixpkgs.
  lib,
  stdenv,
  runCommand,
  cacert,
  lychee,
  # From the composition.
  root,
  rust,
  rustWindows,
  delivery,
  development,
  formatting,
  advisory-db,
  nixosConfigurations,
}:
let
  inherit (rust) craneLib commonArguments cargoArtifacts;

  # Clippy for the platform of a toolchain. It checks the tests and the examples too,
  # and a warning fails the check.
  lintsFor =
    platformRust:
    platformRust.craneLib.cargoClippy (
      platformRust.commonArguments
      // {
        inherit (platformRust) cargoArtifacts;
        cargoClippyExtraArgs = "--all-targets -- --deny warnings";
      }
    );

  # Each host builds as a check of its own system.
  hosts = lib.filterAttrs (
    _: host: host.config.nixpkgs.hostPlatform.system == stdenv.hostPlatform.system
  ) nixosConfigurations;
in
{
  # The game.
  inherit (delivery) game game-windows;

  tests = craneLib.cargoTest (commonArguments // { inherit cargoArtifacts; });

  # cargo runs the tests of another platform with the runner that crane sets: Wine for Windows.
  # Nixpkgs never runs the check phase of a cross-compiled package, so they run in the build phase.
  tests-windows = rustWindows.craneLib.mkCargoDerivation (
    rustWindows.commonArguments
    // {
      inherit (rustWindows) cargoArtifacts;
      pnameSuffix = "-test";
      # Wine writes its prefix on first use, and the home directory of a build does not exist.
      preBuild = "export WINEPREFIX=$TMPDIR/wine";
      # Without this, Wine logs every device that a sandbox lacks.
      WINEDEBUG = "-all";
      buildPhaseCargoCommand = "cargoWithProfile test --locked";
    }
  );

  lints = lintsFor rust;

  # The code that only Windows compiles.
  lints-windows = lintsFor rustWindows;

  # bans, licenses and sources, as deny.toml sets them.
  dependencies = craneLib.cargoDeny { inherit (commonArguments) src; };

  # Known vulnerabilities in Cargo.lock, against the advisory database that flake.lock pins.
  advisories = craneLib.cargoAudit {
    inherit (commonArguments) src;
    inherit advisory-db;
  };

  # The development shell, with its scripts.
  development-shell = development;

  # The files of the repository.
  format = formatting.check root;

  # Links between files of the repository; links to the web need the network, which a check lacks.
  links =
    runCommand "links"
      {
        # lychee loads certificates even when it stays offline.
        nativeBuildInputs = [
          cacert
          lychee
        ];
      }
      ''
        cd ${root}
        lychee --offline --no-progress .
        touch $out
      '';
}
# The hosts.
// lib.mapAttrs' (
  name: host: lib.nameValuePair "host-${name}" host.config.system.build.toplevel
) hosts
