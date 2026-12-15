# What a developer works in: the Rust toolchain of rust-toolchain.toml, the tools that the commands
# run, and the commands that documentation/README.md lists. Nothing here builds the project:
# the toolchain of source/modules/toolchain/ runs the tools in this shell.
{
  config,
  lib,
  pkgs,
  inputs,
  root,
  ...
}:
let
  # The verbs of the toolchain: source/configurators/development parses their arguments,
  # and each one describes itself with --help.
  verbs = [
    "build"
    "run"
    "check"
    "fix"
    "bench"
    "switch"
  ];

  width = lib.foldl' lib.max 0 (map lib.stringLength verbs);

  # The machine itself, then each target of rust-toolchain.toml.
  hostTarget = pkgs.stdenv.hostPlatform.rust.rustcTarget;
  targets = [ hostTarget ] ++ (lib.importTOML (root + "/rust-toolchain.toml")).toolchain.targets;

  # The C toolchain that links for Windows, as the example of crane takes it:
  # https://crane.dev/examples/cross-windows.html
  windows = pkgs.pkgsCross.mingw-msvcrt-x86_64;
in
{
  # require_version in devenv.yaml already stops a devenv of another version. This warning compares
  # with src/modules/latest-version instead, which reads 2.3.1 at tag v2.4.0, so it warns on each load.
  # https://github.com/cachix/devenv/blob/v2.4.0/src/modules/update-check.nix
  devenv.warnOnNewVersion = false;

  languages.rust = {
    enable = true;
    toolchainFile = ../rust-toolchain.toml;
    # The linker of nixpkgs, as the C toolchain for Windows also is.
    clangLinker.enable = false;
  };

  # The tools of the checks, their fixes and the Git hooks; treefmt.toml names the formatters.
  # bacon reruns a command of Cargo at each change of a file: https://dystroy.org/bacon/
  # gh reads the runs of the workflows, their logs included: https://cli.github.com/manual/gh_run_view
  packages = [
    pkgs.actionlint
    pkgs.bacon
    pkgs.cargo-about
    pkgs.cargo-audit
    pkgs.cargo-deny
    pkgs.cargo-machete
    pkgs.cargo-nextest
    pkgs.deadnix
    pkgs.dos2unix
    pkgs.editorconfig-checker
    pkgs.gh
    # glslang compiles the shaders of the adapter vulkan of the presentation, from its build
    # script (ADR 0040); spirv-val, of spirv-tools, validates what it produces, in `check`.
    pkgs.glslang
    pkgs.lychee
    pkgs.markdownlint-cli2
    pkgs.nixfmt
    pkgs.shellcheck
    pkgs.spirv-tools
    pkgs.statix
    pkgs.taplo
    pkgs.treefmt
    pkgs.typos
    pkgs.zizmor
    windows.stdenv.cc
  ];

  env = {
    # Cargo links for Windows with MinGW, and runs its tests and binaries under Wine:
    # https://doc.rust-lang.org/cargo/reference/config.html#targettriplelinker
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${windows.stdenv.cc.targetPrefix}cc";
    # The standard library of Rust links libpthread, which MinGW leaves out.
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${windows.windows.pthreads}/lib";
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER = lib.getExe' pkgs.wine64 "wine";
    # Without this, Wine logs every device that it lacks.
    WINEDEBUG = "-all";

    # winit opens X11 and Wayland at run time rather than linking them, so the window of
    # configurator-interactive finds their libraries here: the feature wayland-dlopen and the crate
    # x11-dl, https://docs.rs/crate/winit/0.30.13/features
    # ash opens the Vulkan loader at run time too, its feature `loaded`; the loader then finds the
    # drivers that the host installs: https://docs.rs/ash/0.38.0/ash/struct.Entry.html#method.load
    LD_LIBRARY_PATH = lib.makeLibraryPath [
      pkgs.libx11
      pkgs.libxcursor
      pkgs.libxi
      pkgs.libxkbcommon
      pkgs.libxrandr
      pkgs.vulkan-loader
      pkgs.wayland
    ];

    # The validation layers of Khronos, which a debug build of configurator-interactive enables
    # when the loader finds them: VK_LAYER_PATH names where the loader looks for explicit layers,
    # https://github.com/KhronosGroup/Vulkan-Loader/blob/main/docs/LoaderInterfaceArchitecture.md#table-of-debug-environment-variables
    VK_LAYER_PATH = "${pkgs.vulkan-validation-layers}/share/vulkan/explicit_layer.d";
    # lavapipe, the processor of Mesa that emulates a graphics card, beside the drivers of the
    # host: the tests of the adapter vulkan draw through it with no window and no card.
    # VK_ADD_DRIVER_FILES adds to the drivers that the loader finds, rather than replace them:
    # https://github.com/KhronosGroup/Vulkan-Loader/blob/main/docs/LoaderInterfaceArchitecture.md#table-of-debug-environment-variables
    VK_ADD_DRIVER_FILES = "${pkgs.mesa}/share/vulkan/icd.d/lvp_icd.${pkgs.stdenv.hostPlatform.parsed.cpu.name}.json";

    # The advisory database that devenv.lock pins, for `check dependencies.advisories`.
    ADVISORY_DATABASE = inputs.advisory-db;

    # What the toolchain accepts, from the declarations rather than a list kept by hand.
    TOOLCHAIN_TARGETS = lib.concatStringsSep " " targets;
    TOOLCHAIN_HOST_TARGET = hostTarget;
    TOOLCHAIN_HOSTS = lib.concatStringsSep " " (lib.attrNames config.machines);
  };

  # The Git hooks, which the shell installs on entry: https://devenv.sh/git-hooks/
  # `--no-verify` skips a hook, so none of them is the only guard of a rule that `check` can
  # verify: a hook runs a check earlier, or stops what cannot be undone.
  git-hooks.hooks = {
    # Before a commit, on the staged files only, so that a commit stays fast:
    # it fails if the formatters change a staged file.
    format = {
      enable = true;
      name = "format";
      entry = "treefmt --fail-on-change";
    };
    # A large file or a secret stays in the history for good.
    check-added-large-files.enable = true;
    ripsecrets.enable = true;
    # Two names that differ only in case cannot coexist on Windows or macOS.
    check-case-conflicts.enable = true;

    # The message of a commit: https://www.conventionalcommits.org/en/v1.0.0/
    commitizen.enable = true;

    # Before a push: every check, once, when the work leaves the workstation.
    # It runs in the development shell, as every command of the toolchain does.
    check = {
      enable = true;
      name = "check";
      entry = "check";
      pass_filenames = false;
      always_run = true;
      stages = [ "pre-push" ];
    };
  };

  # A command for each verb: https://devenv.sh/scripts/
  # Cargo builds the toolchain on its first use, and again after a change, then runs it
  # from the root of the repository, whatever the directory of the command.
  scripts =
    lib.genAttrs verbs (verb: {
      exec = ''
        cd "$DEVENV_ROOT"
        exec cargo run --quiet --locked --package configurator-development -- ${verb} "$@"
      '';
    })
    // {
      # Each verb, with the first line of its --help: the description that the command line holds.
      menu = {
        description = "Lists the commands of the toolchain.";
        exec = ''
          for verb in ${lib.escapeShellArgs verbs}; do
            printf '%-${toString width}s  %s\n' "$verb" "$("$verb" --help | head -n 1)"
          done
          echo "Each command prints its usage with --help."
        '';
      };
    };
}
