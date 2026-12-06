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
in
rec {
  # Shared by the use cases below.
  rust = callPackage ./shared/rust.nix {
    inherit root;
    inherit (inputs) crane;
  };

  # One use case each, and one output of flake.nix each.
  delivery = callPackages ./delivery.nix { inherit rust; };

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
      delivery
      formatting
      ;
    inherit (inputs) advisory-db;
    inherit (inputs.self) nixosConfigurations;
  };
}
