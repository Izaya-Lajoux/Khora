# What every change must pass, on a workstation and in continuous integration.
{
  lib,
  stdenv,
  runCommand,
  cacert,
  lychee,
  rust,
  formatting,
  delivery,
  root,
  nixosConfigurations,
  advisory-db,
}:
let
  inherit (rust) craneLib commonArguments cargoArtifacts;

  # Each host builds as a check of its own platform.
  hosts = lib.filterAttrs (
    _: host: host.config.nixpkgs.hostPlatform.system == stdenv.hostPlatform.system
  ) nixosConfigurations;
in
{
  inherit (delivery) game;

  tests = craneLib.cargoTest (commonArguments // { inherit cargoArtifacts; });

  clippy = craneLib.cargoClippy (
    commonArguments
    // {
      inherit cargoArtifacts;
      cargoClippyExtraArgs = "--all-targets -- --deny warnings";
    }
  );

  format = formatting.check root;

  # bans, licenses and sources, as deny.toml sets them.
  deny = craneLib.cargoDeny { inherit (commonArguments) src; };

  # Known vulnerabilities in Cargo.lock, against the advisory database that flake.lock pins.
  audit = craneLib.cargoAudit {
    inherit (commonArguments) src;
    inherit advisory-db;
  };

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
        lychee --offline --no-progress --include-fragments '**/*.md'
        touch $out
      '';
}
// lib.mapAttrs' (
  name: host: lib.nameValuePair "host-${name}" host.config.system.build.toplevel
) hosts
