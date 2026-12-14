//! The domain of the toolchain: the subjects that the verbs act on, what the repository
//! declares, and the rules of the architecture on its packages. It depends on no package:
//! DEPENDENCY-9 of the template, documentation/reference/architecture/template.md.

pub mod architecture;
mod catalog;
mod repository;

pub use catalog::{ARTIFACTS, Artifact, CHECKS, Check, Subject, names_of};
pub use repository::{CargoTarget, Declarations, Member, Repository};
