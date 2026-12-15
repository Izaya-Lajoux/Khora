//! What the toolchain requires to act: something that executes one job.

/// What a job does, and to which subject: each verb with the subjects that it takes, so that a
/// subject that the executor does not know fails to compile rather than to run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Task {
    Build(Artifact),
    Check(Check),
    Fix(Fix),
    /// Builds the binary of this name and runs it.
    Run(String),
    /// Measures the benchmark of this name.
    Bench(String),
    /// Builds the host of this name and activates it.
    Switch(String),
}

/// What `build` produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Artifact {
    Binaries,
    Documentation,
    Hosts,
    Licenses,
}

/// What `check` runs. The check of the architecture is not one: the toolchain evaluates it
/// itself (ADR 0018).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    FormatEditorconfig,
    FormatLineEndings,
    FormatMarkdown,
    FormatNix,
    FormatRust,
    FormatToml,
    LintsRust,
    LintsDocumentation,
    LintsNix,
    LintsShaders,
    LintsShell,
    LintsSpelling,
    LintsWorkflows,
    DependenciesAdvisories,
    DependenciesBans,
    DependenciesLicenses,
    DependenciesSources,
    DependenciesUnused,
    DocumentsLinks,
    TestsUnit,
    TestsIntegration,
    TestsDocumentation,
    TestsHosts,
}

/// What `fix` corrects: the checks that have a fix.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fix {
    FormatLineEndings,
    FormatMarkdown,
    FormatNix,
    FormatRust,
    FormatToml,
    LintsRust,
    LintsNix,
    LintsSpelling,
    LintsWorkflows,
    DependenciesUnused,
}

/// A profile of Cargo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Dev,
    Release,
}

/// What a benchmark does with a baseline: saves its measures under a name, or compares with them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Baseline {
    Save(String),
    Compare(String),
}

/// One task, for at most one target, package and host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub task: Task,
    pub target: Option<String>,
    pub package: Option<String>,
    pub host: Option<String>,
    pub profile: Option<Profile>,
    pub filter: Option<String>,
    pub baseline: Option<Baseline>,
    pub arguments: Vec<String>,
    /// The packages that a job on the whole workspace leaves out.
    pub excluded_packages: Vec<String>,
}

/// What a job produced.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub succeeded: bool,
    /// The paths of the artifacts that a build produced.
    pub artifacts: Vec<String>,
    /// What the tools printed, in order, color sequences included; empty for a program that
    /// printed to the terminal itself.
    pub log: String,
}

/// Executes jobs.
pub trait ForExecutingJobs {
    /// Executes the job, and tells what it produced.
    fn execute(&self, job: &Job) -> Outcome;
}
