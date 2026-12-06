# What every change must pass, on a workstation and in continuous integration.
{
  lib,
  stdenv,
  rust,
  formatting,
  delivery,
  root,
  nixosConfigurations,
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
}
// lib.mapAttrs' (
  name: host: lib.nameValuePair "host-${name}" host.config.system.build.toplevel
) hosts
