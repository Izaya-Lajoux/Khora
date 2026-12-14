//! The workspace as `cargo metadata` reports it.

use serde_json::Value;
use std::process::Command;
use toolchain_driven_port_for_reading_workspaces::{
    Dependency, DependencyKind, ForReadingWorkspaces, Package, ReadingError, Workspace,
};

/// Reads workspaces through the Cargo of the development shell.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cargo;

impl ForReadingWorkspaces for Cargo {
    fn read(&self, root: &str) -> Result<Workspace, ReadingError> {
        // The format version keeps the output stable across releases of Cargo; --no-deps lists
        // the members only, each dependency with the path of a member when it is one:
        // https://doc.rust-lang.org/cargo/commands/cargo-metadata.html#json-format
        let output = Command::new("cargo")
            .args([
                "metadata",
                "--format-version",
                "1",
                "--no-deps",
                "--offline",
            ])
            .arg("--manifest-path")
            .arg(format!("{root}/Cargo.toml"))
            .output()
            .map_err(|error| ReadingError(format!("cargo metadata: {error}")))?;
        if !output.status.success() {
            return Err(ReadingError(
                String::from_utf8_lossy(&output.stderr).into_owned(),
            ));
        }
        let metadata: Value = serde_json::from_slice(&output.stdout)
            .map_err(|error| ReadingError(format!("cargo metadata: {error}")))?;
        workspace(&metadata)
    }
}

fn workspace(metadata: &Value) -> Result<Workspace, ReadingError> {
    let missing = |field: &str| ReadingError(format!("cargo metadata gives no {field}"));
    let root = metadata["workspace_root"]
        .as_str()
        .ok_or_else(|| missing("workspace_root"))?;
    let packages = metadata["packages"]
        .as_array()
        .ok_or_else(|| missing("packages"))?;
    Ok(Workspace {
        packages: packages
            .iter()
            .map(|package| self::package(package, root))
            .collect::<Result<_, _>>()?,
    })
}

fn package(package: &Value, root: &str) -> Result<Package, ReadingError> {
    let text = |value: &Value, field: &str| {
        value[field]
            .as_str()
            .map(str::to_owned)
            .ok_or_else(|| ReadingError(format!("cargo metadata gives a package with no {field}")))
    };
    let manifest = text(package, "manifest_path")?;
    let path = manifest
        .strip_prefix(root)
        .and_then(|path| path.strip_suffix("Cargo.toml"))
        .unwrap_or(&manifest)
        .replace('\\', "/")
        .trim_matches('/')
        .to_owned();
    let dependencies = package["dependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|dependency| {
            Ok(Dependency {
                name: text(dependency, "name")?,
                kind: match dependency["kind"].as_str() {
                    Some("dev") => DependencyKind::Development,
                    Some("build") => DependencyKind::Build,
                    _ => DependencyKind::Normal,
                },
                // A dependency of the workspace has a path; one from a registry has none.
                in_workspace: !dependency["path"].is_null(),
            })
        })
        .collect::<Result<_, ReadingError>>()?;
    // Each target names its kinds, such as bin, lib or bench:
    // https://doc.rust-lang.org/cargo/commands/cargo-metadata.html#json-format
    let targets = |kind: &str| {
        package["targets"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|target| {
                target["kind"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|named| named == kind)
            })
            .map(|target| text(target, "name"))
            .collect::<Result<Vec<_>, _>>()
    };
    // Cargo copies the table package.metadata of each manifest into the field metadata:
    // https://doc.rust-lang.org/cargo/reference/manifest.html#the-metadata-table
    let allowed_external_packages =
        package["metadata"]["architecture"]["allowed-external-packages"]
            .as_array()
            .and_then(|names| {
                names
                    .iter()
                    .map(|name| name.as_str().map(str::to_owned))
                    .collect()
            });
    Ok(Package {
        name: text(package, "name")?,
        path,
        binaries: targets("bin")?,
        benchmarks: targets("bench")?,
        dependencies,
        allowed_external_packages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_the_paths_the_targets_the_kinds_and_the_closed_lists() {
        let metadata = json!({
            "workspace_root": "/khora",
            "packages": [{
                "name": "toolchain-application",
                "manifest_path": "/khora/source/modules/toolchain/application/Cargo.toml",
                "targets": [
                    { "name": "toolchain_application", "kind": ["lib"] },
                    { "name": "frames", "kind": ["bench"] },
                ],
                "dependencies": [
                    { "name": "toolchain-domain", "kind": null, "path": "/khora/source/modules/toolchain/domain" },
                    { "name": "clap", "kind": "dev" },
                ],
                "metadata": { "architecture": { "allowed-external-packages": ["clap"] } },
            }, {
                "name": "configurator-batch",
                "manifest_path": "/khora/source/configurators/batch/Cargo.toml",
                "targets": [{ "name": "configurator-batch", "kind": ["bin"] }],
                "dependencies": [],
                "metadata": null,
            }],
        });
        let workspace = workspace(&metadata).unwrap();
        assert_eq!(
            workspace.packages,
            [
                Package {
                    name: "toolchain-application".to_owned(),
                    path: "source/modules/toolchain/application".to_owned(),
                    binaries: Vec::new(),
                    benchmarks: vec!["frames".to_owned()],
                    dependencies: vec![
                        Dependency {
                            name: "toolchain-domain".to_owned(),
                            kind: DependencyKind::Normal,
                            in_workspace: true,
                        },
                        Dependency {
                            name: "clap".to_owned(),
                            kind: DependencyKind::Development,
                            in_workspace: false,
                        },
                    ],
                    allowed_external_packages: Some(vec!["clap".to_owned()]),
                },
                Package {
                    name: "configurator-batch".to_owned(),
                    path: "source/configurators/batch".to_owned(),
                    binaries: vec!["configurator-batch".to_owned()],
                    benchmarks: Vec::new(),
                    dependencies: Vec::new(),
                    allowed_external_packages: None,
                },
            ]
        );
    }
}
