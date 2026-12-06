# Composition root of one system: builds each use case and gives it what it depends on.
{ inputs, system }:
let
  pkgs = import inputs.nixpkgs {
    inherit system;
    overlays = [ inputs.rust-overlay.overlays.default ];
  };
  # callPackages, for a file that returns a set of derivations.
  inherit (pkgs) callPackage callPackages;

  # The root of the repository, so that no file depends on where it lives.
  root = ../.;

  # The Rust toolchain and crane for the platform of a package set.
  rustFor =
    packages:
    packages.callPackage ./shared/rust.nix {
      inherit root;
      inherit (inputs) crane;
    };
in
rec {
  # Shared by the use cases below: one for each platform that the game ships to.
  # Keep in step with `targets` in deny.toml.
  rust = rustFor pkgs;
  # The package set of crane's example: https://crane.dev/examples/cross-windows.html
  rustWindows = rustFor pkgs.pkgsCross.mingw-msvcrt-x86_64;

  # One use case each, and one output of flake.nix each.
  delivery = callPackages ./delivery.nix { inherit root rust rustWindows; };

  development = callPackage ./development.nix {
    inherit
      root
      rust
      delivery
      formatting
      ;
    runGitHooks = inputs.git-hooks.lib.${system}.run;
  };

  formatting = callPackage ./formatting.nix { inherit rust; };

  verification = callPackages ./verification.nix {
    inherit
      root
      rust
      rustWindows
      delivery
      development
      formatting
      ;
    inherit (inputs) advisory-db;
    inherit (inputs.self) nixosConfigurations;
  };
}
