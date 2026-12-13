//! The declarations of the repository that the toolchain reads.

/// A Cargo target, binary or benchmark, and the package that declares it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CargoTarget {
    pub name: String,
    pub package: String,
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
}
