//! The toolchain of the repository, with the tools of the development shell, Git and the terminal,
//! behind its command line.
//! The scripts of the development shell run it from the root of the repository:
//! nix/development.nix.

use std::process::ExitCode;
use toolchain_application::Toolchain;
use toolchain_domain::Declarations;
use toolchain_driven_adapter_for_executing_jobs_development_shell::DevelopmentShell;
use toolchain_driven_adapter_for_inspecting_changes_git::Git;
use toolchain_driven_adapter_for_reading_workspaces_cargo::Cargo;
use toolchain_driven_adapter_for_reporting_progress_terminal::Terminal;

fn main() -> ExitCode {
    let toolchain = declarations().and_then(|declarations| {
        Toolchain::open(
            DevelopmentShell,
            Git,
            Terminal::default(),
            Cargo,
            declarations,
        )
        .map_err(|error| error.to_string())
    });
    let toolchain = match toolchain {
        Ok(toolchain) => toolchain,
        // No job ran, so not 1, which means that one failed: 2, as for a wrong argument.
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
    // The verb comes first, in place of the name of the binary.
    toolchain_driving_adapter_for_operating_repository_command_line::run(
        &toolchain,
        std::env::args().skip(1),
    )
}

/// The targets and the hosts that nix/development.nix declares, and the current directory as the
/// root of the workspace.
fn declarations() -> Result<Declarations, String> {
    let variable = |name: &str| {
        std::env::var(name)
            .map_err(|error| format!("{name}: {error}; run it from the development shell"))
    };
    let words = |value: String| {
        value
            .split_whitespace()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let root = std::env::current_dir()
        .map_err(|error| format!("the current directory: {error}"))?
        .display()
        .to_string();
    Ok(Declarations {
        root,
        targets: words(variable("TOOLCHAIN_TARGETS")?),
        host_target: variable("TOOLCHAIN_HOST_TARGET")?,
        hosts: words(variable("TOOLCHAIN_HOSTS")?),
        toolchain_package: env!("CARGO_PKG_NAME").to_owned(),
    })
}
