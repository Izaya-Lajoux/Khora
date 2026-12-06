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
  delivery,
  formatting,
  advisory-db,
  nixosConfigurations,
}:
let
  inherit (rust) craneLib commonArguments cargoArtifacts;

  # Each host builds as a check of its own system.
  hosts = lib.filterAttrs (
    _: host: host.config.nixpkgs.hostPlatform.system == stdenv.hostPlatform.system
  ) nixosConfigurations;
in
{
  # The game.
  inherit (delivery) game;

  tests = craneLib.cargoTest (commonArguments // { inherit cargoArtifacts; });

  lints = craneLib.cargoClippy (
    commonArguments
    // {
      inherit cargoArtifacts;
      cargoClippyExtraArgs = "--all-targets -- --deny warnings";
    }
  );

  # bans, licenses and sources, as deny.toml sets them.
  dependencies = craneLib.cargoDeny { inherit (commonArguments) src; };

  # Known vulnerabilities in Cargo.lock, against the advisory database that flake.lock pins.
  advisories = craneLib.cargoAudit {
    inherit (commonArguments) src;
    inherit advisory-db;
  };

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
