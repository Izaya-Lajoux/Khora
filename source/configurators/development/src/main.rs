//! The toolchain of the repository, with the tools of the development shell, Git and the terminal,
//! behind its command line.
//! The scripts of the development shell run it: nix/development.nix.

use serde_json::Value;
use std::collections::HashSet;
use std::process::{Command, ExitCode};
use toolchain_application::Toolchain;
use toolchain_domain::{CargoTarget, Repository};
use toolchain_driven_adapter_for_executing_jobs_development_shell::DevelopmentShell;
use toolchain_driven_adapter_for_inspecting_changes_git::Git;
use toolchain_driven_adapter_for_reading_workspaces_cargo::Cargo;
use toolchain_driven_adapter_for_reporting_progress_terminal::Terminal;

fn main() -> ExitCode {
    let (repository, toolchain_packages) = match repository() {
        Ok(found) => found,
        // No job ran, so not 1, which means that one failed: 2, as for a wrong argument.
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
    let toolchain = Toolchain::new(
        DevelopmentShell::new(toolchain_packages),
        Git,
        Terminal::default(),
        Cargo,
        repository,
    );
    // The verb comes first, in place of the name of the binary.
    toolchain_driving_adapter_for_operating_repository_command_line::run(
        &toolchain,
        std::env::args().skip(1),
    )
}

/// The targets and the hosts that nix/development.nix declares, and the workspace as Cargo reads
/// it; with the packages of the toolchain.
fn repository() -> Result<(Repository, Vec<String>), String> {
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
    let metadata = workspace_metadata()?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or("cargo metadata lists no packages")?;
    let mut repository = Repository {
        root: metadata["workspace_root"]
            .as_str()
            .ok_or("cargo metadata gives no workspace root")?
            .to_owned(),
        targets: words(variable("TOOLCHAIN_TARGETS")?),
        host_target: variable("TOOLCHAIN_HOST_TARGET")?,
        packages: Vec::new(),
        binaries: Vec::new(),
        benchmarks: Vec::new(),
        hosts: words(variable("TOOLCHAIN_HOSTS")?),
    };
    let of_toolchain = toolchain_packages(packages);
    let mut toolchain_packages = Vec::new();
    for package in packages {
        let name = package["name"].as_str().unwrap_or_default().to_owned();
        let of_project = !of_toolchain.contains(&name);
        if !of_project {
            toolchain_packages.push(name.clone());
        }
        for target in package["targets"].as_array().into_iter().flatten() {
            let kinds = target["kind"].as_array().into_iter().flatten();
            let cargo_target = CargoTarget {
                name: target["name"].as_str().unwrap_or_default().to_owned(),
                package: name.clone(),
            };
            for kind in kinds {
                match kind.as_str() {
                    Some("bin") if of_project => {
                        repository.binaries.push(cargo_target.clone());
                    }
                    Some("bench") => repository.benchmarks.push(cargo_target.clone()),
                    _ => {}
                }
            }
        }
        repository.packages.push(name);
    }
    Ok((repository, toolchain_packages))
}

/// The packages that only the toolchain needs: those that this configurator reaches through the
/// dependencies of the workspace, of every kind, and that no other binary of the workspace reaches.
/// No configurator of the product depends on them, so its deliverables leave them out: ADR 0017.
fn toolchain_packages(packages: &[Value]) -> HashSet<String> {
    let name = |package: &Value| package["name"].as_str().unwrap_or_default().to_owned();
    let binaries = packages.iter().filter(|package| {
        package["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|target| {
                target["kind"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|kind| kind == "bin")
            })
    });
    let (toolchain, product): (Vec<_>, Vec<_>) = binaries
        .map(name)
        .partition(|binary| binary == env!("CARGO_PKG_NAME"));
    let reached_by_product = reached(packages, product);
    reached(packages, toolchain)
        .into_iter()
        .filter(|package| !reached_by_product.contains(package))
        .collect()
}

/// The packages of the workspace that the roots reach through their dependencies, the roots
/// included; a dependency of the workspace has a path, one from a registry has none:
/// <https://doc.rust-lang.org/cargo/commands/cargo-metadata.html#json-format>
fn reached(packages: &[Value], roots: Vec<String>) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut pending = roots;
    while let Some(name) = pending.pop() {
        if !found.insert(name.clone()) {
            continue;
        }
        let package = packages
            .iter()
            .find(|package| package["name"] == name.as_str());
        let dependencies = package
            .and_then(|package| package["dependencies"].as_array())
            .into_iter()
            .flatten();
        pending.extend(
            dependencies
                .filter(|dependency| !dependency["path"].is_null())
                .filter_map(|dependency| dependency["name"].as_str().map(str::to_owned)),
        );
    }
    found
}

/// The packages of the workspace and their targets: <https://doc.rust-lang.org/cargo/commands/cargo-metadata.html>
fn workspace_metadata() -> Result<Value, String> {
    let output = Command::new("cargo")
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--locked",
            "--offline",
        ])
        .output()
        .map_err(|error| format!("cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout).map_err(|error| format!("cargo metadata: {error}"))
}
