//! The check `lints.architecture`, with a test double that serves the workspace: ADR 0018.

use super::{repository, request};
use toolchain_application::Toolchain;
use toolchain_driven_adapter_for_executing_jobs_test_double::RecordingExecutor;
use toolchain_driven_adapter_for_inspecting_changes_test_double::FixedChanges;
use toolchain_driven_adapter_for_reading_workspaces_test_double::FixedWorkspace;
use toolchain_driven_adapter_for_reporting_progress_test_double::RecordingReporter;
use toolchain_driven_port_for_reading_workspaces::{
    Dependency, DependencyKind, Package, ReadingError, Workspace,
};
use toolchain_driving_port_for_operating_repository::{ForOperatingRepository, Verb};

fn package(name: &str, path: &str, dependencies: &[&str]) -> Package {
    Package {
        name: name.to_owned(),
        path: path.to_owned(),
        binaries: Vec::new(),
        benchmarks: Vec::new(),
        dependencies: dependencies
            .iter()
            .map(|&name| Dependency {
                name: name.to_owned(),
                kind: DependencyKind::Normal,
                in_workspace: true,
            })
            .collect(),
        allowed_external_packages: Some(Vec::new()),
    }
}

/// A port and its adapter.
fn workspace() -> Workspace {
    Workspace {
        packages: vec![
            package(
                "role-driving-port-for-running-sessions",
                "source/modules/role/driving-ports/for-running-sessions",
                &[],
            ),
            package(
                "role-driving-adapter-for-running-sessions-monotonic-clock",
                "source/modules/role/driving-adapters/for-running-sessions/monotonic-clock",
                &["role-driving-port-for-running-sessions"],
            ),
        ],
    }
}

/// Whether `check lints.architecture` passes on the workspace that the test double serves; the
/// executor runs none of its jobs.
fn passes(workspace: Result<Workspace, ReadingError>) -> bool {
    let executor = RecordingExecutor::default();
    let reporter = RecordingReporter::default();
    let toolchain = Toolchain::new(
        &executor,
        FixedChanges { uncommitted: false },
        &reporter,
        FixedWorkspace(workspace),
        repository(Vec::new()),
    );
    let report = toolchain
        .operate(&request(Verb::Check, &["lints.architecture"]))
        .unwrap();
    assert!(executor.executed().is_empty());
    report.jobs.iter().all(|job| job.succeeded)
}

#[test]
fn passes_on_a_workspace_that_follows_the_template() {
    assert!(passes(Ok(workspace())));
}

#[test]
fn fails_on_a_port_that_imports_an_adapter() {
    // The seeded fault that FAULT-1 gives as its example:
    // documentation/reference/test-strategy/method.md.
    let mut seeded = workspace();
    seeded.packages[0].dependencies.push(Dependency {
        name: "role-driving-adapter-for-running-sessions-monotonic-clock".to_owned(),
        kind: DependencyKind::Development,
        in_workspace: true,
    });
    assert!(!passes(Ok(seeded)));
}

#[test]
fn fails_on_a_workspace_that_cannot_be_read() {
    assert!(!passes(Err(ReadingError("no manifest".to_owned()))));
}
