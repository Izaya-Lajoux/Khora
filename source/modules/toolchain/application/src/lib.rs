//! The toolchain: turns an operation into jobs, one for each combination of its axes,
//! runs all of them, and reports each one.

use toolchain_domain::architecture;
use toolchain_domain::{
    ARTIFACTS, Artifact, CHECKS, CargoTarget, Check, Declarations, Member, Repository, Subject,
    names_of,
};
use toolchain_driven_port_for_executing_jobs::{
    self as executing, ForExecutingJobs, Job, Outcome, Task,
};
use toolchain_driven_port_for_inspecting_changes::ForInspectingChanges;
use toolchain_driven_port_for_reading_workspaces::{self as reading, ForReadingWorkspaces};
use toolchain_driven_port_for_reporting_progress::{
    Finished, ForReportingProgress, Operation, Results,
};
use toolchain_driving_port_for_operating_repository::{
    Baseline, ForOperatingRepository, JobReport, Profile, Report, Request, UsageError, Verb,
};

/// Applies verbs to the repository, through an executor of jobs, and reports each job.
pub struct Toolchain<Executor, Changes, Reporter, Workspaces> {
    executor: Executor,
    changes: Changes,
    reporter: Reporter,
    workspaces: Workspaces,
    repository: Repository,
}

impl<Executor, Changes, Reporter, Workspaces> Toolchain<Executor, Changes, Reporter, Workspaces> {
    pub fn new(
        executor: Executor,
        changes: Changes,
        reporter: Reporter,
        workspaces: Workspaces,
        repository: Repository,
    ) -> Self {
        Self {
            executor,
            changes,
            reporter,
            workspaces,
            repository,
        }
    }
}

impl<Executor, Changes, Reporter, Workspaces> Toolchain<Executor, Changes, Reporter, Workspaces>
where
    Workspaces: ForReadingWorkspaces,
{
    /// The toolchain of the repository that the declarations and the workspace at their root
    /// make.
    ///
    /// # Errors
    ///
    /// A [`reading::ReadingError`] when the workspace cannot be read.
    pub fn open(
        executor: Executor,
        changes: Changes,
        reporter: Reporter,
        workspaces: Workspaces,
        declarations: Declarations,
    ) -> Result<Self, reading::ReadingError> {
        let workspace = workspaces.read(&declarations.root)?;
        let members: Vec<Member> = workspace.packages.into_iter().map(member).collect();
        let repository = Repository::new(declarations, &members);
        Ok(Self::new(
            executor, changes, reporter, workspaces, repository,
        ))
    }
}

/// A package of the workspace, as a member of the repository.
fn member(package: reading::Package) -> Member {
    Member {
        name: package.name,
        binaries: package.binaries,
        benchmarks: package.benchmarks,
        dependencies: package
            .dependencies
            .into_iter()
            .filter(|dependency| dependency.in_workspace)
            .map(|dependency| dependency.name)
            .collect(),
    }
}

/// A job of an operation: the verb and the subject that describe it, and what runs it.
struct Step {
    verb: Verb,
    subject: String,
    work: Work,
}

/// What runs a step: a job of the executor, or the rules of the template, which the toolchain
/// evaluates itself through the port for-reading-workspaces (ADR 0018).
enum Work {
    Job(Box<Job>),
    Architecture,
}

/// What a subject of the catalog becomes: a task of the executor, or the check of the
/// architecture.
#[derive(Clone)]
enum Action {
    Execute(Task),
    Architecture,
}

impl<Executor, Changes, Reporter, Workspaces> Toolchain<Executor, Changes, Reporter, Workspaces>
where
    Executor: ForExecutingJobs,
    Reporter: ForReportingProgress,
    Workspaces: ForReadingWorkspaces,
{
    /// Runs every job, even after a failure, and reports each one as it runs.
    fn run(&self, request: &Request, jobs: &[Step]) -> Report {
        let verb = request.verb;
        let results = match verb {
            Verb::Build => Results::Artifacts,
            Verb::Check | Verb::Fix => Results::Report,
            Verb::Run | Verb::Bench | Verb::Switch => Results::Program,
        };
        self.reporter.operation_started(Operation {
            verb: verb.name(),
            jobs: jobs.len(),
            results,
        });
        let report = Report {
            jobs: jobs
                .iter()
                .map(|step| {
                    let description = describe(step, request.profile);
                    self.reporter.job_started(&description);
                    let outcome = match &step.work {
                        Work::Job(job) => self.executor.execute(job),
                        Work::Architecture => self.check_architecture(),
                    };
                    self.reporter.job_finished(Finished {
                        description: &description,
                        succeeded: outcome.succeeded,
                        artifacts: &outcome.artifacts,
                        log: &outcome.log,
                    });
                    JobReport {
                        description,
                        succeeded: outcome.succeeded,
                    }
                })
                .collect(),
        };
        self.reporter.operation_finished();
        report
    }

    /// The rules of the template on the workspace: one line for each violation, with its rule.
    fn check_architecture(&self) -> Outcome {
        let workspace = match self.workspaces.read(&self.repository.root) {
            Ok(workspace) => workspace,
            Err(reading::ReadingError(message)) => {
                return Outcome {
                    succeeded: false,
                    artifacts: Vec::new(),
                    log: format!("the workspace cannot be read: {message}\n"),
                };
            }
        };
        let packages: Vec<architecture::Package> =
            workspace.packages.into_iter().map(package).collect();
        let violations = architecture::violations(&packages);
        Outcome {
            succeeded: violations.is_empty(),
            artifacts: Vec::new(),
            log: violations
                .iter()
                .map(|violation| {
                    format!(
                        "{} {}: {}\n",
                        violation.rule, violation.package, violation.message
                    )
                })
                .collect(),
        }
    }
}

/// A package of the workspace, in the terms of the domain.
fn package(package: reading::Package) -> architecture::Package {
    architecture::Package {
        name: package.name,
        path: package.path,
        dependencies: package
            .dependencies
            .into_iter()
            .map(|dependency| architecture::Dependency {
                name: dependency.name,
                kind: match dependency.kind {
                    reading::DependencyKind::Normal => architecture::DependencyKind::Normal,
                    reading::DependencyKind::Development => {
                        architecture::DependencyKind::Development
                    }
                    reading::DependencyKind::Build => architecture::DependencyKind::Build,
                },
                in_workspace: dependency.in_workspace,
            })
            .collect(),
        allowed_external_packages: package.allowed_external_packages,
    }
}

impl<Executor, Changes, Reporter, Workspaces> ForOperatingRepository
    for Toolchain<Executor, Changes, Reporter, Workspaces>
where
    Executor: ForExecutingJobs,
    Changes: ForInspectingChanges,
    Reporter: ForReportingProgress,
    Workspaces: ForReadingWorkspaces,
{
    fn operate(&self, request: &Request) -> Result<Report, UsageError> {
        accept_options_of_verb(request)?;
        let repository = &self.repository;
        require_known("target", &request.targets, &repository.targets)?;
        require_known("package", &request.packages, &repository.packages)?;
        require_known("host", &request.hosts, &repository.hosts)?;
        let jobs = match request.verb {
            Verb::Build => {
                // The binaries by default: what `build` with no subject is for.
                let default = ["binaries".to_owned()];
                let names = if request.subjects.is_empty() {
                    &default[..]
                } else {
                    &request.subjects
                };
                let artifacts = select(ARTIFACTS, names)?;
                require_relevant_options(request, &artifacts)?;
                let built: Vec<Subject<Action>> = artifacts
                    .into_iter()
                    .map(|subject| {
                        subject.with_kind(Action::Execute(Task::Build(build(subject.kind))))
                    })
                    .collect();
                self.expand(Verb::Build, &built, request, Profile::Release)
            }
            Verb::Check => {
                let checks = select(CHECKS, &request.subjects)?;
                require_relevant_options(request, &checks)?;
                self.expand(Verb::Check, &checked(&checks), request, Profile::Dev)
            }
            Verb::Fix => {
                let fixes = select_fixes(&request.subjects)?;
                require_relevant_options(request, &fixes)?;
                if !request.allow_dirty && self.changes.has_uncommitted_changes() {
                    return Err(UsageError(
                        "the repository holds uncommitted changes: commit them, or pass --allow-dirty"
                            .to_owned(),
                    ));
                }
                let fixed: Vec<Subject<Action>> = fixes
                    .iter()
                    .filter_map(|subject| {
                        let fix = fix(subject.kind)?;
                        Some(subject.with_kind(Action::Execute(Task::Fix(fix))))
                    })
                    .collect();
                let mut jobs = self.expand(Verb::Fix, &fixed, request, Profile::Dev);
                jobs.extend(self.expand(Verb::Check, &checked(&fixes), request, Profile::Dev));
                jobs
            }
            Verb::Run => vec![self.run_job(request)?],
            Verb::Bench => self.bench_jobs(request)?,
            Verb::Switch => vec![self.switch_job(request)?],
        };
        Ok(self.run(request, &jobs))
    }
}

impl<Executor, Changes, Reporter, Workspaces> Toolchain<Executor, Changes, Reporter, Workspaces> {
    /// One job for each combination of target, package and host that a subject splits along.
    fn expand(
        &self,
        verb: Verb,
        subjects: &[Subject<Action>],
        request: &Request,
        default: Profile,
    ) -> Vec<Step> {
        let repository = &self.repository;
        let mut jobs = Vec::new();
        for subject in subjects {
            let task = match &subject.kind {
                Action::Execute(task) => task,
                // It depends on no axis: one job.
                Action::Architecture => {
                    jobs.push(Step {
                        verb,
                        subject: subject.name.to_owned(),
                        work: Work::Architecture,
                    });
                    continue;
                }
            };
            let packages = axis(subject.per_package, &request.packages, &[]);
            let hosts = axis(subject.per_host, &request.hosts, &repository.hosts);
            let profile = subject.profiled.then(|| request.profile.unwrap_or(default));
            let filter = request.filter.clone().filter(|_| subject.runs_cases);
            let targets = axis(subject.per_target, &request.targets, &repository.targets);
            // No artifact of the whole workspace holds the toolchain: ADR 0017.
            let excluded = if verb == Verb::Build {
                repository.toolchain_packages.clone()
            } else {
                Vec::new()
            };
            for target in &targets {
                for package in &packages {
                    for host in &hosts {
                        jobs.push(Step {
                            verb,
                            subject: subject.name.to_owned(),
                            work: Work::Job(Box::new(Job {
                                task: task.clone(),
                                target: target.clone(),
                                package: package.clone(),
                                host: host.clone(),
                                profile: profile.map(job_profile),
                                filter: filter.clone(),
                                baseline: None,
                                arguments: Vec::new(),
                                excluded_packages: if package.is_none() {
                                    excluded.clone()
                                } else {
                                    Vec::new()
                                },
                            })),
                        });
                    }
                }
            }
        }
        jobs
    }

    fn run_job(&self, request: &Request) -> Result<Step, UsageError> {
        let repository = &self.repository;
        let name = single("binary", &request.subjects)?;
        let names: Vec<String> = repository
            .binaries
            .iter()
            .map(|binary| binary.name.clone())
            .collect();
        let Some(binary) = repository
            .binaries
            .iter()
            .find(|binary| binary.name == name)
        else {
            return Err(unknown("binary", name, &names));
        };
        let target = request.targets.first().unwrap_or(&repository.host_target);
        Ok(Step {
            verb: Verb::Run,
            subject: binary.name.clone(),
            work: Work::Job(Box::new(Job {
                task: Task::Run(binary.name.clone()),
                target: Some(target.clone()),
                package: Some(binary.package.clone()),
                host: None,
                profile: Some(job_profile(request.profile.unwrap_or(Profile::Dev))),
                filter: None,
                baseline: None,
                arguments: request.arguments.clone(),
                excluded_packages: Vec::new(),
            })),
        })
    }

    fn bench_jobs(&self, request: &Request) -> Result<Vec<Step>, UsageError> {
        let repository = &self.repository;
        let available: Vec<&CargoTarget> = repository
            .benchmarks
            .iter()
            .filter(|benchmark| {
                request.packages.is_empty() || request.packages.contains(&benchmark.package)
            })
            .collect();
        if available.is_empty() {
            let place = if request.packages.is_empty() {
                "the workspace"
            } else {
                "the packages chosen"
            };
            return Err(UsageError(format!("no benchmark in {place}")));
        }
        let names: Vec<String> = available
            .iter()
            .map(|benchmark| benchmark.name.clone())
            .collect();
        let chosen: Vec<&CargoTarget> = if request.subjects.is_empty() {
            available
        } else {
            distinct(&request.subjects)
                .iter()
                .map(|name| {
                    available
                        .iter()
                        .copied()
                        .find(|benchmark| benchmark.name == *name)
                        .ok_or_else(|| unknown("benchmark", name, &names))
                })
                .collect::<Result<_, _>>()?
        };
        let target = request.targets.first().unwrap_or(&repository.host_target);
        Ok(chosen
            .into_iter()
            .map(|benchmark| Step {
                verb: Verb::Bench,
                subject: benchmark.name.clone(),
                work: Work::Job(Box::new(Job {
                    task: Task::Bench(benchmark.name.clone()),
                    target: Some(target.clone()),
                    package: Some(benchmark.package.clone()),
                    host: None,
                    profile: None,
                    filter: request.filter.clone(),
                    baseline: request.baseline.clone().map(job_baseline),
                    arguments: Vec::new(),
                    excluded_packages: Vec::new(),
                })),
            })
            .collect())
    }

    fn switch_job(&self, request: &Request) -> Result<Step, UsageError> {
        let host = single("host", &request.subjects)?;
        require_known("host", &request.subjects, &self.repository.hosts)?;
        Ok(Step {
            verb: Verb::Switch,
            subject: host.to_owned(),
            work: Work::Job(Box::new(Job {
                task: Task::Switch(host.to_owned()),
                target: None,
                package: None,
                host: None,
                profile: None,
                filter: None,
                baseline: None,
                arguments: Vec::new(),
                excluded_packages: Vec::new(),
            })),
        })
    }
}

/// The values of an axis: those given, or else the defaults; a single `None` when it does not apply.
/// A value given twice makes one job, not two.
fn axis(applies: bool, given: &[String], defaults: &[String]) -> Vec<Option<String>> {
    let values = if given.is_empty() { defaults } else { given };
    if applies && !values.is_empty() {
        distinct(values).into_iter().map(Some).collect()
    } else {
        vec![None]
    }
}

/// The values, each one once, in the order of their first occurrence.
fn distinct(values: &[String]) -> Vec<String> {
    let mut distinct: Vec<String> = Vec::new();
    for value in values {
        if !distinct.contains(value) {
            distinct.push(value.clone());
        }
    }
    distinct
}

/// The subjects that the names choose, in the order of the catalog; all of them for no name.
fn select<Kind: Copy + PartialEq>(
    catalog: &[Subject<Kind>],
    names: &[String],
) -> Result<Vec<Subject<Kind>>, UsageError> {
    if names.is_empty() {
        return Ok(catalog.to_vec());
    }
    let mut chosen: Vec<Subject<Kind>> = Vec::new();
    for name in names {
        let named: Vec<Subject<Kind>> = catalog
            .iter()
            .copied()
            .filter(|subject| subject.is_named(name))
            .collect();
        if named.is_empty() {
            return Err(unknown("subject", name, &names_of(catalog)));
        }
        for subject in named {
            if !chosen.contains(&subject) {
                chosen.push(subject);
            }
        }
    }
    Ok(chosen)
}

/// The checks that `fix` can correct: a group keeps its members with a fix,
/// and a member named directly must have one.
fn select_fixes(names: &[String]) -> Result<Vec<Subject<Check>>, UsageError> {
    let fixable: Vec<Subject<Check>> = CHECKS
        .iter()
        .copied()
        .filter(|subject| fix(subject.kind).is_some())
        .collect();
    for name in names {
        if let Some(subject) = CHECKS.iter().find(|subject| subject.name == *name)
            && fix(subject.kind).is_none()
        {
            return Err(UsageError(format!(
                "`{name}` has no fix; expected one of: {}",
                names_of(&fixable).join(", ")
            )));
        }
    }
    let fixes: Vec<Subject<Check>> = select(CHECKS, names)?
        .into_iter()
        .filter(|subject| fix(subject.kind).is_some())
        .collect();
    if fixes.is_empty() {
        return Err(UsageError(format!(
            "no subject chosen has a fix; expected one of: {}",
            names_of(&fixable).join(", ")
        )));
    }
    Ok(fixes)
}

/// Refuses an option that the verb does not take.
fn accept_options_of_verb(request: &Request) -> Result<(), UsageError> {
    use Verb::{Bench, Build, Check, Fix, Run};
    let options: [(&str, bool, &[Verb]); 8] = [
        (
            "--target",
            !request.targets.is_empty(),
            &[Build, Run, Check, Fix, Bench],
        ),
        (
            "--package",
            !request.packages.is_empty(),
            &[Build, Check, Fix, Bench],
        ),
        ("--host", !request.hosts.is_empty(), &[Build, Check]),
        ("--profile", request.profile.is_some(), &[Build, Run, Check]),
        ("--filter", request.filter.is_some(), &[Check, Bench]),
        (
            "--save-baseline or --baseline",
            request.baseline.is_some(),
            &[Bench],
        ),
        ("--allow-dirty", request.allow_dirty, &[Fix]),
        ("arguments after --", !request.arguments.is_empty(), &[Run]),
    ];
    for (option, given, verbs) in options {
        if given && !verbs.contains(&request.verb) {
            return Err(UsageError(format!(
                "{option} does not apply to {}",
                request.verb.name()
            )));
        }
    }
    if matches!(request.verb, Run | Bench) && request.targets.len() > 1 {
        return Err(UsageError(format!(
            "{} takes one --target",
            request.verb.name()
        )));
    }
    Ok(())
}

/// Refuses an option that no chosen subject accepts.
fn require_relevant_options<Kind>(
    request: &Request,
    subjects: &[Subject<Kind>],
) -> Result<(), UsageError> {
    type Accepts<Accepted> = fn(&Subject<Accepted>) -> bool;
    let options: [(&str, bool, Accepts<Kind>); 5] = [
        ("--target", !request.targets.is_empty(), |subject| {
            subject.per_target
        }),
        ("--package", !request.packages.is_empty(), |subject| {
            subject.per_package
        }),
        ("--profile", request.profile.is_some(), |subject| {
            subject.profiled
        }),
        ("--filter", request.filter.is_some(), |subject| {
            subject.runs_cases
        }),
        ("--host", !request.hosts.is_empty(), |subject| {
            subject.per_host
        }),
    ];
    for (option, given, accepts) in options {
        if given && !subjects.iter().any(accepts) {
            return Err(UsageError(format!(
                "{option} applies to none of the subjects chosen"
            )));
        }
    }
    Ok(())
}

fn require_known(kind: &str, values: &[String], known: &[String]) -> Result<(), UsageError> {
    match values.iter().find(|value| !known.contains(value)) {
        Some(value) => Err(unknown(kind, value, known)),
        None => Ok(()),
    }
}

fn single<'request>(kind: &str, values: &'request [String]) -> Result<&'request str, UsageError> {
    match values {
        [value] => Ok(value),
        _ => Err(UsageError(format!("expected one {kind}"))),
    }
}

fn unknown(kind: &str, value: &str, known: &[String]) -> UsageError {
    UsageError(format!(
        "unknown {kind} `{value}`; expected one of: {}",
        known.join(", ")
    ))
}

/// The job as a command that runs it alone: the verb, the subject, and the options of the job
/// that the command line takes. The profile appears only when the request chose it.
fn describe(step: &Step, profile: Option<Profile>) -> String {
    let mut words = vec![step.verb.name().to_owned(), step.subject.clone()];
    if let Work::Job(job) = &step.work {
        options(&mut words, job, profile);
    }
    words
        .iter()
        .map(|word| quoted(word))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The options of the job that the command line takes.
fn options(words: &mut Vec<String>, job: &Job, profile: Option<Profile>) {
    let mut option = |name: &str, value: Option<&str>| {
        if let Some(value) = value {
            words.extend([name.to_owned(), value.to_owned()]);
        }
    };
    option("--target", job.target.as_deref());
    // The binary of run names its package.
    option(
        "--package",
        job.package
            .as_deref()
            .filter(|_| !matches!(job.task, Task::Run(_))),
    );
    option("--host", job.host.as_deref());
    option(
        "--profile",
        profile.filter(|_| job.profile.is_some()).map(profile_name),
    );
    option("--filter", job.filter.as_deref());
    match &job.baseline {
        Some(executing::Baseline::Save(name)) => option("--save-baseline", Some(name)),
        Some(executing::Baseline::Compare(name)) => option("--baseline", Some(name)),
        None => {}
    }
    if !job.arguments.is_empty() {
        words.push("--".to_owned());
        words.extend(job.arguments.iter().cloned());
    }
}

/// The checks as the executor runs them, but the architecture, which the toolchain evaluates.
fn checked(checks: &[Subject<Check>]) -> Vec<Subject<Action>> {
    checks
        .iter()
        .map(|subject| subject.with_kind(check(subject.kind)))
        .collect()
}

/// What a check of the catalog becomes.
const fn check(check: Check) -> Action {
    use executing::Check as Executed;
    Action::Execute(Task::Check(match check {
        Check::LintsArchitecture => return Action::Architecture,
        Check::FormatEditorconfig => Executed::FormatEditorconfig,
        Check::FormatLineEndings => Executed::FormatLineEndings,
        Check::FormatMarkdown => Executed::FormatMarkdown,
        Check::FormatNix => Executed::FormatNix,
        Check::FormatRust => Executed::FormatRust,
        Check::FormatToml => Executed::FormatToml,
        Check::LintsRust => Executed::LintsRust,
        Check::LintsDocumentation => Executed::LintsDocumentation,
        Check::LintsNix => Executed::LintsNix,
        Check::LintsShaders => Executed::LintsShaders,
        Check::LintsShell => Executed::LintsShell,
        Check::LintsSpelling => Executed::LintsSpelling,
        Check::LintsWorkflows => Executed::LintsWorkflows,
        Check::DependenciesAdvisories => Executed::DependenciesAdvisories,
        Check::DependenciesBans => Executed::DependenciesBans,
        Check::DependenciesLicenses => Executed::DependenciesLicenses,
        Check::DependenciesSources => Executed::DependenciesSources,
        Check::DependenciesUnused => Executed::DependenciesUnused,
        Check::DocumentsLinks => Executed::DocumentsLinks,
        Check::TestsUnit => Executed::TestsUnit,
        Check::TestsIntegration => Executed::TestsIntegration,
        Check::TestsDocumentation => Executed::TestsDocumentation,
        Check::TestsHosts => Executed::TestsHosts,
    }))
}

/// The fix that corrects what a check reports, when the executor offers one.
const fn fix(check: Check) -> Option<executing::Fix> {
    use executing::Fix;
    Some(match check {
        Check::FormatLineEndings => Fix::FormatLineEndings,
        Check::FormatMarkdown => Fix::FormatMarkdown,
        Check::FormatNix => Fix::FormatNix,
        Check::FormatRust => Fix::FormatRust,
        Check::FormatToml => Fix::FormatToml,
        Check::LintsRust => Fix::LintsRust,
        Check::LintsNix => Fix::LintsNix,
        Check::LintsSpelling => Fix::LintsSpelling,
        Check::LintsWorkflows => Fix::LintsWorkflows,
        Check::DependenciesUnused => Fix::DependenciesUnused,
        // Their tools report what is wrong and correct nothing.
        Check::FormatEditorconfig
        | Check::LintsArchitecture
        | Check::LintsDocumentation
        | Check::LintsShaders
        | Check::LintsShell
        | Check::DependenciesAdvisories
        | Check::DependenciesBans
        | Check::DependenciesLicenses
        | Check::DependenciesSources
        | Check::DocumentsLinks
        | Check::TestsUnit
        | Check::TestsIntegration
        | Check::TestsDocumentation
        | Check::TestsHosts => return None,
    })
}

/// What an artifact of the catalog becomes.
const fn build(artifact: Artifact) -> executing::Artifact {
    match artifact {
        Artifact::Binaries => executing::Artifact::Binaries,
        Artifact::Documentation => executing::Artifact::Documentation,
        Artifact::Hosts => executing::Artifact::Hosts,
        Artifact::Licenses => executing::Artifact::Licenses,
    }
}

/// A word as a POSIX shell reads it back: quoted when it holds a character that the shell treats
/// apart: <https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html#tag_19_02>
fn quoted(word: &str) -> String {
    let plain =
        |character: char| character.is_ascii_alphanumeric() || "-_./:=+,@".contains(character);
    if !word.is_empty() && word.chars().all(plain) {
        word.to_owned()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

const fn profile_name(profile: Profile) -> &'static str {
    match profile {
        Profile::Dev => "dev",
        Profile::Release => "release",
    }
}

fn job_profile(profile: Profile) -> executing::Profile {
    match profile {
        Profile::Dev => executing::Profile::Dev,
        Profile::Release => executing::Profile::Release,
    }
}

fn job_baseline(baseline: Baseline) -> executing::Baseline {
    match baseline {
        Baseline::Save(name) => executing::Baseline::Save(name),
        Baseline::Compare(name) => executing::Baseline::Compare(name),
    }
}
