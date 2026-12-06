# What the project delivers.
{
  # From the composition.
  rust,
}:
{
  game = rust.craneLib.buildPackage (
    rust.commonArguments
    // {
      inherit (rust) cargoArtifacts;
      # Verification runs the tests.
      doCheck = false;
    }
  );
}
