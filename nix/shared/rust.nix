# Shared by every use case: the toolchain of rust-toolchain.toml, and crane,
# which builds the dependencies once for the package and every check.
{
  # From Nixpkgs, with the overlay of rust-overlay.
  lib,
  pkgs,
  rust-bin,
  # From the composition.
  root,
  crane,
}:
let
  # rustup reads the same file, so both name the same toolchain.
  toolchain = rust-bin.fromRustupToolchainFile (root + "/rust-toolchain.toml");
  craneLib = (crane.mkLib pkgs).overrideToolchain (_: toolchain);
  manifest = lib.importTOML (root + "/Cargo.toml");
  commonArguments = {
    src = craneLib.cleanCargoSource root;
    strictDeps = true;
  };
in
{
  inherit toolchain craneLib commonArguments;
  cargoArtifacts = craneLib.buildDepsOnly commonArguments;
  # A workspace declares it in [workspace.package].
  edition = manifest.package.edition or manifest.workspace.package.edition;
}
