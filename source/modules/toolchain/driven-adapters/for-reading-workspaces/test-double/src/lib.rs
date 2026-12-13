//! A workspace that the test chooses, such as one seeded with faults.

use toolchain_driven_port_for_reading_workspaces::{ForReadingWorkspaces, ReadingError, Workspace};

/// Serves the same workspace for every root, or the same error.
#[derive(Clone, Debug)]
pub struct FixedWorkspace(pub Result<Workspace, ReadingError>);

impl ForReadingWorkspaces for FixedWorkspace {
    fn read(&self, _root: &str) -> Result<Workspace, ReadingError> {
        self.0.clone()
    }
}
