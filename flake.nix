{
  description = "Khôra";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";
    nixos-wsl = {
      url = "github:nix-community/NixOS-WSL/release-26.05";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      nixos-wsl,
    }:
    let
      system = "x86_64-linux";
      pkgs = nixpkgs.legacyPackages.${system};

      # `nix fmt` applies these formatters.
      # `nix flake check` fails if they change a tracked file or report an error.
      treefmt = pkgs.treefmt.withConfig {
        runtimeInputs = [
          pkgs.dos2unix
          pkgs.markdownlint-cli2
          pkgs.nixfmt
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
        };
      };
    in
    {
      nixosConfigurations.workstation = nixpkgs.lib.nixosSystem {
        modules = [
          nixos-wsl.nixosModules.default
          ./hosts/workstation/configuration.nix
          { system.configurationRevision = self.rev or self.dirtyRev or null; }
        ];
      };

      formatter.${system} = treefmt;

      checks.${system} = {
        workstation = self.nixosConfigurations.workstation.config.system.build.toplevel;
        format = treefmt.check self;
      };
    };
}
