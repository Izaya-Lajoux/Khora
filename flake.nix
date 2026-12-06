{
  description = "Khôra";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.11";
    nixos-wsl = {
      # release-YY.MM of the NixOS release of nixpkgs, or main until NixOS-WSL publishes it.
      url = "github:nix-community/NixOS-WSL/main";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
    advisory-db = {
      url = "github:rustsec/advisory-db";
      flake = false;
    };
    git-hooks = {
      url = "github:cachix/git-hooks.nix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  # This file maps each output to a use case: the machines in hosts/,
  # the rest in nix/, which nix/composition.nix assembles for each platform.
  outputs =
    inputs@{ self, nixpkgs, ... }:
    let
      inherit (nixpkgs) lib;

      # Platforms that build the game, its development shell and its checks.
      systems = [ "x86_64-linux" ];

      # Every directory in hosts/ is a host.
      hosts = lib.attrNames (lib.filterAttrs (_: type: type == "directory") (builtins.readDir ./hosts));

      project = lib.genAttrs systems (system: import ./nix/composition.nix { inherit inputs system; });
      forEachSystem = function: lib.mapAttrs (_: function) project;
    in
    {
      nixosConfigurations = lib.genAttrs hosts (
        name:
        lib.nixosSystem {
          specialArgs = { inherit inputs; };
          modules = [
            ./hosts/${name}/configuration.nix
            { system.configurationRevision = self.rev or self.dirtyRev or null; }
          ];
        }
      );

      packages = forEachSystem (project: project.delivery // { default = project.delivery.game; });

      devShells = forEachSystem (project: {
        default = project.development;
      });

      formatter = forEachSystem (project: project.formatting);

      checks = forEachSystem (project: project.verification);
    };
}
