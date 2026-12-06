# What the project delivers.
{ rust }:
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
