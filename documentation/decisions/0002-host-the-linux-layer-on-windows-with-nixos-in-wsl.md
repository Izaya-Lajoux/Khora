---
status: accepted
date: 2026-12-06
---

# Run Nix on Windows through NixOS-WSL

## Context and Problem Statement

Windows remains the main operating system.
Nix does not run natively on Windows.
Which Linux layer hosts Nix?

## Considered Options

1. Another distribution in WSL, with the Nix installer
2. NixOS-WSL
3. NixOS in a Hyper-V virtual machine
4. NixOS on bare metal, on a second disk

## Decision Outcome

Chosen option: "NixOS-WSL",
because the Nix language then declares the Linux layer itself,
and Windows stays the running operating system.

### Consequences

- Good, because the Nix language declares the whole Linux layer,
  from the distribution to the project.
- Bad, because dzn, the Mesa Vulkan driver available in WSL,
  reports itself as not conformant and for testing use only;
  the game therefore runs on native Windows.
- Bad, because it depends on the nix-community/NixOS-WSL project.

## Pros and Cons of the Options

### Another distribution in WSL, with the Nix installer

- Good, because it adds Nix to a mainstream distribution,
  such as Ubuntu.
- Bad, because the distribution itself stays outside Nix:
  its own package manager installs its packages and services.

### NixOS in a Hyper-V virtual machine

- Good, because the virtual machine runs apart from Windows
  and supports checkpoints.
- Bad, because it adds a virtual machine to manage
  (memory, disk, network) next to Windows.

### NixOS on bare metal, on a second disk

- Good, because it is the only considered option
  with direct GPU access on Linux.
- Bad, because switching from Windows needs a reboot.

## More Information

Revisit if the game needs to run on Linux with direct GPU access:
a new ADR then adds NixOS on bare metal.

Unverified: whether current Mesa releases still report dzn
as not conformant.

Unverified: how much setup GPU access needs in a Hyper-V Linux guest.

- [NixOS-WSL documentation](https://nix-community.github.io/NixOS-WSL/)
- [Nix 2.35 supported platforms](https://nix.dev/manual/nix/2.35/installation/supported-platforms)
- [Nix installer](https://nixos.org/download/)
- [Hyper-V checkpoints](https://learn.microsoft.com/en-us/windows-server/virtualization/hyper-v/checkpoints)
- [Mesa issue 7255, showing the dzn conformance warning](https://gitlab.freedesktop.org/mesa/mesa/-/issues/7255)
