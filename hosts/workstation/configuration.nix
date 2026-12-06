# The workstation: NixOS in WSL, with what a clone of this repository needs before its
# development shell loads: Nix with flakes, Git and direnv.
{ inputs, ... }:
{
  imports = [ inputs.nixos-wsl.nixosModules.default ];

  nixpkgs.hostPlatform = "x86_64-linux";

  wsl.enable = true;
  wsl.defaultUser = "nixos";

  nix.settings.experimental-features = [
    "nix-command"
    "flakes"
  ];

  # flake.lock alone chooses the Nixpkgs revision of this host.
  nix.channel.enable = false;

  programs.git.enable = true;

  # Also enables nix-direnv and the hook of each shell.
  programs.direnv.enable = true;

  # Release of the first installation of this host.
  # Read the documentation of this option before changing it.
  system.stateVersion = "26.05";
}
