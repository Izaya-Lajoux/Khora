# Shared by every use case: the toolchain of rust-toolchain.toml, and crane,
# which builds the dependencies once for the package and every check.
# The composition calls this file once for each platform that the game ships to.
{
  # From Nixpkgs, with the overlay of rust-overlay.
  lib,
  pkgs,
  # From the composition.
  root,
  crane,
}:
let
  # rustup reads the same file, so both name the same toolchain.
  toolchainOf = packages: packages.rust-bin.fromRustupToolchainFile (root + "/rust-toolchain.toml");
  # The toolchain runs on the system that builds, whatever platform it builds for:
  # crane gives toolchainOf the package set of that system.
  craneLib = (crane.mkLib pkgs).overrideToolchain toolchainOf;
  manifest = lib.importTOML (root + "/Cargo.toml");
  commonArguments = {
    src = craneLib.cleanCargoSource root;
    strictDeps = true;
  };
in
{
  inherit craneLib commonArguments;
  toolchain = toolchainOf pkgs.pkgsBuildHost;
  cargoArtifacts = craneLib.buildDepsOnly commonArguments;
  # A workspace declares it in [workspace.package].
  edition = manifest.package.edition or manifest.workspace.package.edition;
}
