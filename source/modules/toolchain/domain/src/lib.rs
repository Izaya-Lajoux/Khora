//! The domain of the toolchain: the subjects that the verbs act on, and what the repository
//! declares. It depends on no package: DEPENDENCY-9 of the template,
//! documentation/reference/architecture/template.md.

mod catalog;
mod repository;

pub use catalog::{ARTIFACTS, CHECKS, Subject, names_of};
pub use repository::{CargoTarget, Repository};
