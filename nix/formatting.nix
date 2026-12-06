# What gives every file its format: `nix fmt` and the Git hook apply these formatters,
# and `nix flake check` fails if they change a tracked file or report an error.
{
  # From Nixpkgs.
  treefmt,
  dos2unix,
  editorconfig-checker,
  markdownlint-cli2,
  nixfmt,
  taplo,
  # From the composition.
  rust,
}:
treefmt.withConfig {
  runtimeInputs = [
    dos2unix
    editorconfig-checker
    markdownlint-cli2
    nixfmt
    taplo
    rust.toolchain
  ];
  settings.formatter = {
    line-endings = {
      command = "dos2unix";
      # --keepdate lets treefmt count only the files whose content changes.
      options = [
        "--keepdate"
        "--quiet"
      ];
      includes = [ "*" ];
      # Before nixfmt, which keeps carriage returns inside strings.
      priority = -1;
    };
    # Fixes nothing: fails on a file that breaks a rule of .editorconfig, such as a missing
    # final newline, which no other formatter looks at in every file.
    editorconfig = {
      command = "editorconfig-checker";
      includes = [ "*" ];
    };
    nixfmt = {
      command = "nixfmt";
      includes = [ "*.nix" ];
    };
    markdownlint = {
      command = "markdownlint-cli2";
      # Fixes what it can and fails on the rest, such as long lines.
      options = [ "--fix" ];
      includes = [ "*.md" ];
    };
    taplo = {
      command = "taplo";
      options = [ "format" ];
      includes = [ "*.toml" ];
    };
    rustfmt = {
      command = "rustfmt";
      # Unlike `cargo fmt`, rustfmt does not read the edition from Cargo.toml.
      options = [
        "--edition"
        rust.edition
      ];
      includes = [ "*.rs" ];
    };
  };
}
