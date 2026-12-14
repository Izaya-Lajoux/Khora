//! What the toolchain requires to know the workspace: its packages, their binaries and
//! benchmarks, and their dependencies, which the architecture test reads.

use std::fmt;

/// What a dependency serves, as Cargo names its kinds:
/// <https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html>
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DependencyKind {
    Normal,
    /// Tests, examples and benchmarks only.
    Development,
    /// Build scripts only.
    Build,
}

/// One dependency that a manifest declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    /// The name of the package depended on.
    pub name: String,
    pub kind: DependencyKind,
    /// Whether the package depended on belongs to the workspace, rather than to a registry.
    pub in_workspace: bool,
}

/// One package of the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    /// The directory of its manifest, relative to the root of the workspace, with `/` between
    /// its segments.
    pub path: String,
    /// The names of its binary targets.
    pub binaries: Vec<String>,
    /// The names of its benchmark targets.
    pub benchmarks: Vec<String>,
    pub dependencies: Vec<Dependency>,
    /// The closed list of the external packages that it may depend on; `None` when the manifest
    /// declares none, or declares something other than a list of names.
    pub allowed_external_packages: Option<Vec<String>>,
}

/// The packages of a workspace.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Workspace {
    pub packages: Vec<Package>,
}

/// Why a workspace could not be read: a manifest that Cargo cannot read, for one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingError(pub String);

impl fmt::Display for ReadingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ReadingError {}

/// Reads workspaces.
pub trait ForReadingWorkspaces {
    /// Reads the workspace whose root directory is given.
    fn read(&self, root: &str) -> Result<Workspace, ReadingError>;
}
