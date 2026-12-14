//! The declarations of the repository that the toolchain reads.

use std::collections::HashSet;

/// A Cargo target, binary or benchmark, and the package that declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CargoTarget {
    pub name: String,
    pub package: String,
}

/// What the environment of the toolchain declares, beside the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations {
    /// The root directory of the workspace.
    pub root: String,
    /// Target tuples that the binaries ship to.
    pub targets: Vec<String>,
    /// The target tuple of the machine that runs the toolchain.
    pub host_target: String,
    /// Hosts that the repository declares.
    pub hosts: Vec<String>,
    /// The package whose binary is the toolchain.
    pub toolchain_package: String,
}

/// A member of the workspace, as the toolchain reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub name: String,
    /// The names of its binary targets.
    pub binaries: Vec<String>,
    /// The names of its benchmark targets.
    pub benchmarks: Vec<String>,
    /// The members that it depends on, with a dependency of any kind.
    pub dependencies: Vec<String>,
}

/// What the repository declares, as the toolchain needs it to accept names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Repository {
    /// The root directory of the workspace.
    pub root: String,
    /// Target tuples that the binaries ship to.
    pub targets: Vec<String>,
    /// The target tuple of the machine that runs the toolchain.
    pub host_target: String,
    /// Packages of the workspace.
    pub packages: Vec<String>,
    /// Binaries of the product: what `run` runs.
    pub binaries: Vec<CargoTarget>,
    pub benchmarks: Vec<CargoTarget>,
    /// Hosts that the repository declares.
    pub hosts: Vec<String>,
    /// The packages of the toolchain: tools of the repository, which no artifact of the whole
    /// workspace holds.
    pub toolchain_packages: Vec<String>,
}

impl Repository {
    /// The repository of the declarations, whose workspace holds the members.
    pub fn new(declarations: Declarations, members: &[Member]) -> Self {
        let of_toolchain = toolchain_packages(members, &declarations.toolchain_package);
        let targets = |member: &Member, names: &[String]| -> Vec<CargoTarget> {
            names
                .iter()
                .map(|name| CargoTarget {
                    name: name.clone(),
                    package: member.name.clone(),
                })
                .collect()
        };
        Self {
            root: declarations.root,
            targets: declarations.targets,
            host_target: declarations.host_target,
            packages: members.iter().map(|member| member.name.clone()).collect(),
            binaries: members
                .iter()
                .filter(|member| !of_toolchain.contains(&member.name))
                .flat_map(|member| targets(member, &member.binaries))
                .collect(),
            benchmarks: members
                .iter()
                .flat_map(|member| targets(member, &member.benchmarks))
                .collect(),
            hosts: declarations.hosts,
            toolchain_packages: members
                .iter()
                .filter(|member| of_toolchain.contains(&member.name))
                .map(|member| member.name.clone())
                .collect(),
        }
    }
}

/// The packages that only the toolchain needs: those that the package of the toolchain reaches
/// through its dependencies, and that no package of another binary reaches. No configurator of
/// the product depends on them, so its deliverables leave them out: ADR 0017.
fn toolchain_packages(members: &[Member], toolchain: &str) -> HashSet<String> {
    let product: Vec<String> = members
        .iter()
        .filter(|member| !member.binaries.is_empty() && member.name != toolchain)
        .map(|member| member.name.clone())
        .collect();
    let reached_by_product = reached(members, product);
    reached(members, vec![toolchain.to_owned()])
        .into_iter()
        .filter(|package| !reached_by_product.contains(package))
        .collect()
}

/// The members that the roots reach through their dependencies, the roots included.
fn reached(members: &[Member], roots: Vec<String>) -> HashSet<String> {
    let mut found = HashSet::new();
    let mut pending = roots;
    while let Some(name) = pending.pop() {
        if !found.insert(name.clone()) {
            continue;
        }
        if let Some(member) = members.iter().find(|member| member.name == name) {
            pending.extend(member.dependencies.iter().cloned());
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn member(name: &str, binaries: &[&str], dependencies: &[&str]) -> Member {
        let names = |names: &[&str]| names.iter().map(|&name| name.to_owned()).collect();
        Member {
            name: name.to_owned(),
            binaries: names(binaries),
            benchmarks: Vec::new(),
            dependencies: names(dependencies),
        }
    }

    #[test]
    fn the_toolchain_keeps_the_packages_that_only_it_reaches() {
        let members = [
            member("shared-kernel", &[], &[]),
            member("toolchain-domain", &[], &["shared-kernel"]),
            member(
                "configurator-development",
                &["configurator-development"],
                &["toolchain-domain"],
            ),
            member("configurator-batch", &["batch"], &["shared-kernel"]),
            Member {
                benchmarks: vec!["orbits".to_owned()],
                ..member("simulation-domain", &[], &[])
            },
        ];
        let repository = Repository::new(
            Declarations {
                root: "/khora".to_owned(),
                targets: Vec::new(),
                host_target: "x86_64-unknown-linux-gnu".to_owned(),
                hosts: Vec::new(),
                toolchain_package: "configurator-development".to_owned(),
            },
            &members,
        );
        assert_eq!(
            repository.toolchain_packages,
            ["toolchain-domain", "configurator-development"]
        );
        assert_eq!(
            repository.binaries,
            [CargoTarget {
                name: "batch".to_owned(),
                package: "configurator-batch".to_owned(),
            }]
        );
        assert_eq!(
            repository.benchmarks,
            [CargoTarget {
                name: "orbits".to_owned(),
                package: "simulation-domain".to_owned(),
            }]
        );
        assert_eq!(repository.packages.len(), 5);
    }
}
