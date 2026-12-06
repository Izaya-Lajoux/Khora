{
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

  # Release of the first installation of this host.
  # Read the documentation of this option before changing it.
  system.stateVersion = "26.05";
}
