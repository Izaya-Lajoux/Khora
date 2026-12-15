//! The subjects that the verbs act on, and the options that each one accepts.
//! A name has the form `group.member`, and naming a group chooses all of its members.
//! Which checks `fix` corrects, the application tells from the fixes that the executor offers.

/// A check of the catalog: what `check` runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Check {
    FormatEditorconfig,
    FormatLineEndings,
    FormatMarkdown,
    FormatNix,
    FormatRust,
    FormatToml,
    LintsArchitecture,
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

/// An artifact of the catalog: what `build` produces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Artifact {
    Binaries,
    Documentation,
    Hosts,
    Licenses,
}

/// A subject, which `kind` identifies, and the axes along which it splits into jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is one independent axis of the API"
)]
pub struct Subject<Kind> {
    /// The name that the command line takes.
    pub name: &'static str,
    pub kind: Kind,
    /// One job for each target: it depends on the target.
    pub per_target: bool,
    /// It concerns Rust code, so `--package` narrows it.
    pub per_package: bool,
    /// It compiles Rust code, so `--profile` applies.
    pub profiled: bool,
    /// It runs cases, so `--filter` applies.
    pub runs_cases: bool,
    /// One job for each host.
    pub per_host: bool,
}

const fn subject<Kind>(name: &'static str, kind: Kind) -> Subject<Kind> {
    Subject {
        name,
        kind,
        per_target: false,
        per_package: false,
        profiled: false,
        runs_cases: false,
        per_host: false,
    }
}

impl<Kind: Copy> Subject<Kind> {
    const fn per_target(self) -> Self {
        Self {
            per_target: true,
            ..self
        }
    }

    /// Rust code: `--package` narrows it.
    const fn per_package(self) -> Self {
        Self {
            per_package: true,
            ..self
        }
    }

    /// Rust code that compiles: `--package` and `--profile` apply.
    const fn compiled(self) -> Self {
        Self {
            profiled: true,
            ..self.per_package()
        }
    }

    const fn runs_cases(self) -> Self {
        Self {
            runs_cases: true,
            ..self
        }
    }

    const fn per_host(self) -> Self {
        Self {
            per_host: true,
            ..self
        }
    }
}

impl<Kind> Subject<Kind> {
    /// The same subject, with its axes, identified by another kind.
    pub fn with_kind<Other>(self, kind: Other) -> Subject<Other> {
        Subject {
            name: self.name,
            kind,
            per_target: self.per_target,
            per_package: self.per_package,
            profiled: self.profiled,
            runs_cases: self.runs_cases,
            per_host: self.per_host,
        }
    }

    /// Whether the name chooses this subject: its own name, or the name of its group.
    pub fn is_named(&self, name: &str) -> bool {
        self.name == name
            || self
                .name
                .strip_prefix(name)
                .is_some_and(|rest| rest.starts_with('.'))
    }
}

/// The names that choose subjects of the catalog: each group, then its members.
pub fn names_of<Kind>(catalog: &[Subject<Kind>]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for subject in catalog {
        if let Some((group, _)) = subject.name.split_once('.')
            && !names.iter().any(|name| name == group)
        {
            names.push(group.to_owned());
        }
        names.push(subject.name.to_owned());
    }
    names
}

/// What `check` and `fix` act on.
pub const CHECKS: &[Subject<Check>] = &[
    // It fails on a file that breaks a rule of .editorconfig.
    subject("format.editorconfig", Check::FormatEditorconfig),
    subject("format.line-endings", Check::FormatLineEndings),
    subject("format.markdown", Check::FormatMarkdown),
    subject("format.nix", Check::FormatNix),
    subject("format.rust", Check::FormatRust),
    subject("format.toml", Check::FormatToml),
    // The application evaluates it, through the port for-reading-workspaces: ADR 0018.
    subject("lints.architecture", Check::LintsArchitecture),
    subject("lints.rust", Check::LintsRust)
        .per_target()
        .compiled(),
    subject("lints.documentation", Check::LintsDocumentation)
        .per_target()
        .per_package(),
    subject("lints.nix", Check::LintsNix),
    // It compiles the shaders afresh for each target, as the build scripts would for it.
    subject("lints.shaders", Check::LintsShaders).per_target(),
    subject("lints.shell", Check::LintsShell),
    subject("lints.spelling", Check::LintsSpelling),
    subject("lints.workflows", Check::LintsWorkflows),
    subject("dependencies.advisories", Check::DependenciesAdvisories),
    subject("dependencies.bans", Check::DependenciesBans),
    subject("dependencies.licenses", Check::DependenciesLicenses),
    subject("dependencies.sources", Check::DependenciesSources),
    subject("dependencies.unused", Check::DependenciesUnused),
    subject("documents.links", Check::DocumentsLinks),
    subject("tests.unit", Check::TestsUnit)
        .per_target()
        .compiled()
        .runs_cases(),
    subject("tests.integration", Check::TestsIntegration)
        .per_target()
        .compiled()
        .runs_cases(),
    subject("tests.documentation", Check::TestsDocumentation)
        .per_target()
        .compiled()
        .runs_cases(),
    // The system of each host builds.
    subject("tests.hosts", Check::TestsHosts).per_host(),
];

/// What `build` produces.
pub const ARTIFACTS: &[Subject<Artifact>] = &[
    subject("binaries", Artifact::Binaries)
        .per_target()
        .compiled(),
    subject("documentation", Artifact::Documentation).per_package(),
    subject("hosts", Artifact::Hosts).per_host(),
    subject("licenses", Artifact::Licenses),
];
