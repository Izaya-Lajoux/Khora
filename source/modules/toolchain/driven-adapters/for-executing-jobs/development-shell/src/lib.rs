//! Executes jobs with the tools that the development shell provides: Cargo and the tools of
//! each check, on the files of the repository; Nix only for the hosts, which it declares.
//! nix/development.nix provides each tool, and the linker and the runner for Windows.
//! What the tools print becomes the log of the job; a program that run or bench starts, and
//! sudo, which may ask for a password, print to the terminal themselves.

use serde_json::Value;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use toolchain_driven_port_for_executing_jobs::{
    Artifact, Baseline, Check, Fix, ForExecutingJobs, Job, Outcome, Profile, Task,
};

/// Runs every command from the root of the repository, where the scripts of the shell start it.
#[derive(Clone, Copy, Debug, Default)]
pub struct DevelopmentShell;

impl ForExecutingJobs for DevelopmentShell {
    fn execute(&self, job: &Job) -> Outcome {
        match &job.task {
            Task::Build(artifact) => build(*artifact, job),
            Task::Check(check) => self::check(*check, job),
            Task::Fix(fix) => logged(self::fix(*fix, job)),
            // What the binary or the benchmark prints is the result of run and bench.
            Task::Run(binary) => {
                let mut command = cargo("run", job, ["--bin", binary, "--"]);
                command.args(&job.arguments);
                printing(&mut command)
            }
            Task::Bench(benchmark) => {
                let mut command = cargo("bench", job, ["--bench", benchmark, "--"]);
                command.args(&job.filter);
                match &job.baseline {
                    Some(Baseline::Save(name)) => command.args(["--save-baseline", name]),
                    Some(Baseline::Compare(name)) => command.args(["--baseline", name]),
                    None => &mut command,
                };
                printing(&mut command)
            }
            Task::Switch(host) => switch(host),
        }
    }
}

fn build(artifact: Artifact, job: &Job) -> Outcome {
    match artifact {
        Artifact::Binaries => build_binaries(cargo(
            "build",
            job,
            ["--message-format=json-render-diagnostics"],
        )),
        Artifact::Documentation => with_artifact(
            captured(vec![cargo("doc", job, ["--no-deps"])]),
            &target_directory().join("doc"),
        ),
        Artifact::Licenses => {
            let page = target_directory().join("licenses.html");
            // --frozen keeps cargo-about off the network; --fail stops on a license that it
            // cannot read. about.toml and about.hbs set the rest.
            let mut command = tool(
                "cargo",
                ["about", "generate", "about.hbs", "--frozen", "--fail"],
            );
            command.arg("--output-file").arg(&page);
            with_artifact(captured(vec![fetch(), command]), &page)
        }
        Artifact::Hosts => {
            let (outcome, system) = build_host_of(job);
            match system {
                Some(system) => with_artifact(outcome, Path::new(&system)),
                None => outcome,
            }
        }
    }
}

/// Runs the commands and captures what they print; or the reason why there are none, as the log.
fn logged(commands: Result<Vec<Command>, String>) -> Outcome {
    match commands {
        Ok(commands) => captured(commands),
        Err(log) => Outcome {
            log,
            ..Outcome::default()
        },
    }
}

/// Runs a program that prints to the terminal itself.
fn printing(command: &mut Command) -> Outcome {
    Outcome {
        succeeded: succeeds(command),
        ..Outcome::default()
    }
}

/// Runs the commands in order until one fails, with what they print as the log.
fn captured(commands: Vec<Command>) -> Outcome {
    let mut log = String::new();
    for command in commands {
        let succeeded = capture(command, &mut log);
        if !succeeded {
            return Outcome {
                succeeded,
                artifacts: Vec::new(),
                log,
            };
        }
    }
    Outcome {
        succeeded: true,
        artifacts: Vec::new(),
        log,
    }
}

/// Runs the command with its standard output and error on one pipe, so that the log keeps
/// their order, and appends what it prints to the log.
fn capture(mut command: Command, log: &mut String) -> bool {
    let program = command.get_program().to_string_lossy().into_owned();
    unattended(&mut command);
    let run = || -> std::io::Result<bool> {
        let (mut reader, writer) = std::io::pipe()?;
        command.stdout(writer.try_clone()?).stderr(writer);
        let mut child = command.spawn()?;
        // The pipe ends only once no process holds its writer, the command included.
        drop(command);
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes)?;
        log.push_str(&String::from_utf8_lossy(&bytes));
        Ok(child.wait()?.success())
    };
    run().unwrap_or_else(|error| {
        log.push_str(&format!("{program}: {error}\n"));
        false
    })
}

/// A job whose output the toolchain captures runs unattended: it reads no input, so a tool that
/// would wait for some fails at once instead of hanging behind the progress line.
/// Cargo colors its log, although it writes to a pipe: the reporter keeps the colors for a
/// terminal and removes them elsewhere. Other tools choose for themselves.
fn unattended(command: &mut Command) {
    command
        .stdin(Stdio::null())
        .env("CARGO_TERM_COLOR", "always");
}

/// The outcome, with the path of what it built when it succeeded.
fn with_artifact(outcome: Outcome, path: &Path) -> Outcome {
    let artifacts = if outcome.succeeded {
        vec![path.display().to_string()]
    } else {
        Vec::new()
    };
    Outcome {
        artifacts,
        ..outcome
    }
}

/// Builds the binaries, with the path of each one, as Cargo reports them:
/// <https://doc.rust-lang.org/cargo/reference/external-tools.html#artifact-messages>
fn build_binaries(mut command: Command) -> Outcome {
    unattended(&mut command);
    match command.output() {
        Ok(output) => Outcome {
            succeeded: output.status.success(),
            artifacts: String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter_map(|message| message["executable"].as_str().map(str::to_owned))
                .collect(),
            log: String::from_utf8_lossy(&output.stderr).into_owned(),
        },
        Err(error) => Outcome {
            log: format!("cargo: {error}\n"),
            ..Outcome::default()
        },
    }
}

/// Builds the system of the host of a job for each host, and returns its store path with the
/// outcome; with no host, the repository declares none.
fn build_host_of(job: &Job) -> (Outcome, Option<String>) {
    match &job.host {
        Some(host) => build_host(host),
        None => (
            Outcome {
                log: "the repository declares no host\n".to_owned(),
                ..Outcome::default()
            },
            None,
        ),
    }
}

/// Builds the system of a host, and returns its store path with the outcome.
fn build_host(host: &str) -> (Outcome, Option<String>) {
    let output = format!("outputs.hosts.{host}");
    let mut command = Command::new("devenv");
    command.args(["build", &output]);
    unattended(&mut command);
    let result = match command.output() {
        Ok(result) => result,
        Err(error) => {
            return (
                Outcome {
                    log: format!("devenv: {error}\n"),
                    ..Outcome::default()
                },
                None,
            );
        }
    };
    let mut log = String::from_utf8_lossy(&result.stderr).into_owned();
    // devenv prints a JSON object: the store path of each attribute, by name.
    let system = serde_json::from_slice::<Value>(&result.stdout)
        .ok()
        .and_then(|paths| paths[&output].as_str().map(str::to_owned));
    if system.is_none() {
        log.push_str(&format!("devenv: no store path for {output}\n"));
    }
    let succeeded = result.status.success() && system.is_some();
    (
        Outcome {
            succeeded,
            artifacts: Vec::new(),
            log,
        },
        system.filter(|_| succeeded),
    )
}

/// The two steps of nixos-rebuild switch:
/// <https://github.com/NixOS/nixpkgs/blob/master/pkgs/by-name/ni/nixos-rebuild-ng/nixos-rebuild.8.scd>
fn switch(host: &str) -> Outcome {
    let (outcome, system) = build_host(host);
    let Some(system) = system else {
        return outcome;
    };
    let profile = [
        "nix-env",
        "--profile",
        "/nix/var/nix/profiles/system",
        "--set",
        &system,
    ];
    let activation = [
        format!("{system}/bin/switch-to-configuration"),
        "switch".to_owned(),
    ];
    Outcome {
        succeeded: succeeds(Command::new("sudo").args(profile))
            && succeeds(Command::new("sudo").args(activation)),
        ..outcome
    }
}

/// Runs a formatter of treefmt.toml on a copy of the files of the repository, so that the
/// check changes nothing, and fails if the formatter changes one of them or reports an error.
fn check_format(formatter: &str) -> Outcome {
    let copy = std::env::temp_dir().join(format!(
        "toolchain-format.{formatter}-{}",
        std::process::id()
    ));
    // A copy that an interrupted run left behind, under the same process number, would add
    // files that the repository no longer holds.
    let _ = std::fs::remove_dir_all(&copy);
    let copied = repository_files(&[]).and_then(|files| {
        files
            .into_iter()
            .try_for_each(|file| {
                let destination = copy.join(&file);
                std::fs::create_dir_all(destination.parent().unwrap_or(&copy))?;
                std::fs::copy(&file, destination).map(|_| ())
            })
            .map_err(|error| format!("{}: {error}\n", copy.display()))
    });
    let outcome = match copied {
        Ok(()) => {
            let mut command = tool(
                "treefmt",
                ["--no-cache", "--fail-on-change", "--formatters", formatter],
            );
            command.current_dir(&copy);
            captured(vec![command])
        }
        Err(log) => Outcome {
            log,
            ..Outcome::default()
        },
    };
    let _ = std::fs::remove_dir_all(&copy);
    outcome
}

/// Runs a check: each arm names the tools of one check, and the compiler requires one for each.
fn check(check: Check, job: &Job) -> Outcome {
    let filter = |mut command: Command| {
        command.arg("--");
        command.args(&job.filter);
        command
    };
    // treefmt.toml names each formatter as the member of the format group.
    let commands = match check {
        Check::FormatEditorconfig => return check_format("editorconfig"),
        Check::FormatLineEndings => return check_format("line-endings"),
        Check::FormatMarkdown => return check_format("markdown"),
        Check::FormatNix => return check_format("nix"),
        Check::FormatRust => return check_format("rust"),
        Check::FormatToml => return check_format("toml"),
        Check::LintsRust => Ok(vec![cargo(
            "clippy",
            job,
            ["--all-targets", "--", "--deny", "warnings"],
        )]),
        Check::LintsDocumentation => {
            let mut command = cargo("doc", job, ["--no-deps"]);
            command.env("RUSTDOCFLAGS", "--deny warnings");
            Ok(vec![command])
        }
        // statix takes one path at a time. Both take the files of the repository, not .devenv
        // or target.
        Check::LintsNix => nix_lints("check", "--fail"),
        Check::LintsShaders => return check_shaders(job),
        // Every file that Bash runs: those that end in .sh, and .envrc, which direnv runs.
        Check::LintsShell => repository_files(&["*.sh", ".envrc"]).map(|files| {
            on(tool("shellcheck", ["--shell=bash"]), &files)
                .into_iter()
                .collect()
        }),
        Check::LintsSpelling => repository_files(&[])
            .map(|files| on(Command::new("typos"), &files).into_iter().collect()),
        // actionlint checks the syntax of the workflows, and the scripts of their steps with
        // ShellCheck; zizmor, their security, without the network: https://docs.zizmor.sh/
        Check::LintsWorkflows => Ok(vec![
            Command::new("actionlint"),
            tool("zizmor", ["--offline", ".github"]),
        ]),
        // Known vulnerabilities in Cargo.lock, against the database that devenv.lock pins.
        // Whether a crate is yanked, only the network can tell.
        Check::DependenciesAdvisories => {
            let mut command = tool("cargo", ["audit", "--no-fetch", "--no-yanked", "--db"]);
            command.arg(std::env::var_os("ADVISORY_DATABASE").unwrap_or_default());
            Ok(vec![command])
        }
        Check::DependenciesBans => Ok(cargo_deny("bans")),
        Check::DependenciesLicenses => Ok(cargo_deny("licenses")),
        Check::DependenciesSources => Ok(cargo_deny("sources")),
        Check::DependenciesUnused => Ok(vec![Command::new("cargo-machete")]),
        // Links to the web need the network: `lychee .` checks them by hand.
        Check::DocumentsLinks => Ok(vec![tool("lychee", ["--offline", "--no-progress", "."])]),
        // nextest runs each test in a process of its own, and reports each one: https://nexte.st/
        // Like `cargo test`, it passes when no test matches the filter: --no-tests=pass.
        Check::TestsUnit => Ok(vec![nextest(job, ["--lib", "--bins"])]),
        Check::TestsIntegration => Ok(vec![nextest(job, ["--test", "*"])]),
        // nextest does not run the examples of the documentation: https://nexte.st/docs/integrations/doctests/
        Check::TestsDocumentation => Ok(vec![filter(cargo("test", job, ["--doc"]))]),
        Check::TestsHosts => return build_host_of(job).0,
    };
    logged(commands)
}

/// The version of Vulkan that the shaders target, as the build scripts compile them
/// (source/modules/presentation/driving-adapters/for-playing-sessions/vulkan/build.rs): spirv-val
/// applies the rules of that environment.
const SHADER_ENVIRONMENT: &str = "vulkan1.0";

/// The shaders of the repository, by the extensions from which glslang tells their stage:
/// <https://github.com/KhronosGroup/glslang#execution-of-standalone-wrapper>
const SHADER_PATTERNS: [&str; 6] = ["*.vert", "*.tesc", "*.tese", "*.geom", "*.frag", "*.comp"];

/// Compiles each shader of the repository with glslang, as the build scripts do, into a
/// directory of the target directory that the job empties first, then validates each module
/// with spirv-val. The job reads no module that it did not write in this run, so a module that
/// an earlier build left proves nothing. The compilation does not depend on the target today:
/// the job runs for each target so that one that would compile otherwise gets its own check.
/// With no shader, the job fails, rather than pass on no file.
fn check_shaders(job: &Job) -> Outcome {
    let shaders = match repository_files(&SHADER_PATTERNS) {
        Ok(shaders) => shaders,
        Err(log) => {
            return Outcome {
                log,
                ..Outcome::default()
            };
        }
    };
    let directory = target_directory()
        .join("lints-shaders")
        .join(job.target.as_deref().unwrap_or("host"));
    shaders_checked(&shaders, &directory)
}

/// Compiles the shaders `shaders` into the directory `directory`, which it empties first, and
/// validates each module that it writes.
fn shaders_checked(shaders: &[PathBuf], directory: &Path) -> Outcome {
    let failure = |log: String| Outcome {
        log,
        ..Outcome::default()
    };
    if shaders.is_empty() {
        return failure("no shader in the repository\n".to_owned());
    }
    if let Err(error) = std::fs::remove_dir_all(directory)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        return failure(format!("{}: {error}\n", directory.display()));
    }
    if let Err(error) = std::fs::create_dir_all(directory) {
        return failure(format!("{}: {error}\n", directory.display()));
    }
    let mut commands = Vec::new();
    for (number, shader) in shaders.iter().enumerate() {
        let name = shader
            .file_name()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        let module = directory.join(format!("{number}-{name}.spv"));
        // -V: SPIR-V for Vulkan; --target-env: the version of Vulkan, and so of SPIR-V.
        let mut compile = tool("glslang", ["-V", "--target-env", SHADER_ENVIRONMENT, "-o"]);
        compile.arg(&module);
        commands.extend(on(compile, std::slice::from_ref(shader)));
        // spirv-val reads one module at a time:
        // https://github.com/KhronosGroup/SPIRV-Tools#validator
        let mut validate = tool("spirv-val", ["--target-env", SHADER_ENVIRONMENT]);
        validate.arg(&module);
        commands.push(validate);
    }
    captured(commands)
}

/// The commands of a fix, run in order until one fails; or why there are none, as the log.
fn fix(fix: Fix, job: &Job) -> Result<Vec<Command>, String> {
    // treefmt.toml names each formatter as the member of the format group.
    let treefmt = |formatter: &str| Ok(vec![tool("treefmt", ["--formatters", formatter])]);
    match fix {
        Fix::FormatLineEndings => treefmt("line-endings"),
        Fix::FormatMarkdown => treefmt("markdown"),
        Fix::FormatNix => treefmt("nix"),
        Fix::FormatRust => treefmt("rust"),
        Fix::FormatToml => treefmt("toml"),
        Fix::LintsRust => Ok(vec![cargo(
            "clippy",
            job,
            ["--fix", "--allow-dirty", "--allow-staged", "--all-targets"],
        )]),
        Fix::LintsNix => nix_lints("fix", "--edit"),
        Fix::LintsSpelling => repository_files(&[]).map(|files| {
            on(tool("typos", ["--write-changes"]), &files)
                .into_iter()
                .collect()
        }),
        // The fixes that zizmor deems safe; actionlint fixes nothing.
        Fix::LintsWorkflows => Ok(vec![tool("zizmor", ["--offline", "--fix", ".github"])]),
        Fix::DependenciesUnused => Ok(vec![tool("cargo-machete", ["--fix"])]),
    }
}

/// One check of cargo-deny, on the crates that Cargo.lock pins.
fn cargo_deny(check: &str) -> Vec<Command> {
    vec![
        fetch(),
        tool("cargo", ["deny", "--offline", "check", check]),
    ]
}

/// A Cargo command for the target, profile and package of the job, or for the whole workspace.
fn cargo<'argument>(
    subcommand: &str,
    job: &Job,
    arguments: impl IntoIterator<Item = &'argument str>,
) -> Command {
    cargo_with(&[subcommand], "--profile", job, arguments)
}

/// The tests of the job with nextest, the filter as its own filter rather than after `--`.
/// nextest keeps --profile for its own profiles, and takes the profile of Cargo as
/// --cargo-profile: <https://nexte.st/docs/configuration/#profiles>
fn nextest<'argument>(job: &Job, arguments: impl IntoIterator<Item = &'argument str>) -> Command {
    let mut command = cargo_with(&["nextest", "run"], "--cargo-profile", job, arguments);
    command.arg("--no-tests=pass");
    command.args(&job.filter);
    command
}

fn cargo_with<'argument>(
    subcommand: &[&str],
    profile_option: &str,
    job: &Job,
    arguments: impl IntoIterator<Item = &'argument str>,
) -> Command {
    let mut command = Command::new("cargo");
    command.args(subcommand).arg("--locked");
    if let Some(target) = &job.target {
        command.args(["--target", target]);
    }
    if let Some(profile) = job.profile {
        command.args([profile_option, profile_name(profile)]);
    }
    match &job.package {
        Some(package) => command.args(["--package", package]),
        None => command.arg("--workspace"),
    };
    for package in &job.excluded_packages {
        command.args(["--exclude", package]);
    }
    command.args(arguments);
    command
}

/// Downloads the crates that Cargo.lock pins, for a tool that reads them offline: on a machine
/// that never built the workspace, such as a runner of the workflows, they are not there yet.
/// --locked keeps Cargo.lock as it is: <https://doc.rust-lang.org/cargo/commands/cargo-fetch.html>
fn fetch() -> Command {
    tool("cargo", ["fetch", "--locked"])
}

fn tool<'argument>(program: &str, arguments: impl IntoIterator<Item = &'argument str>) -> Command {
    let mut command = Command::new(program);
    command.args(arguments);
    command
}

/// The files of the repository that exist: those that Git tracks, and the new ones that it does
/// not ignore, so that a file not yet added gets checked too; those that match one of the
/// patterns, or all of them for no pattern: <https://git-scm.com/docs/git-ls-files>
/// Without the list, the job fails, rather than pass on no file.
fn repository_files(patterns: &[&str]) -> Result<Vec<PathBuf>, String> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
        ])
        .args(patterns)
        .output()
        .map_err(|error| format!("git: {error}\n"))?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output
        .stdout
        .split(|&byte| byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| PathBuf::from(String::from_utf8_lossy(name).into_owned()))
        .filter(|path| path.is_file())
        .collect())
}

/// Where Cargo writes: <https://doc.rust-lang.org/cargo/reference/build-cache.html>
fn target_directory() -> PathBuf {
    let directory =
        std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| PathBuf::from("target"), PathBuf::from);
    std::env::current_dir().map_or(directory.clone(), |root| root.join(directory))
}

fn profile_name(profile: Profile) -> &'static str {
    match profile {
        Profile::Dev => "dev",
        Profile::Release => "release",
    }
}

fn succeeds(command: &mut Command) -> bool {
    command
        .status()
        .inspect_err(|error| eprintln!("{}: {error}", command.get_program().to_string_lossy()))
        .is_ok_and(|status| status.success())
}

/// statix, then deadnix, on each Nix file of the repository: to check them, or to fix them.
fn nix_lints(statix: &str, deadnix: &str) -> Result<Vec<Command>, String> {
    let files = repository_files(&["*.nix"])?;
    let mut commands: Vec<Command> = files
        .iter()
        .filter_map(|file| on(tool("statix", [statix]), std::slice::from_ref(file)))
        .collect();
    commands.extend(on(tool("deadnix", [deadnix]), &files));
    Ok(commands)
}

/// The command, with the files as its last arguments; no command for no file, since a tool
/// given no file reads the whole directory instead. Each path starts with ./, so that a file
/// whose name starts with - never reads as an option.
fn on(mut command: Command, files: &[PathBuf]) -> Option<Command> {
    if files.is_empty() {
        return None;
    }
    command.args(files.iter().map(|file| Path::new(".").join(file)));
    Some(command)
}

#[cfg(test)]
mod tests {
    use super::on;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    #[test]
    fn no_file_makes_no_command() {
        assert!(on(Command::new("typos"), &[]).is_none());
    }

    /// No shader: the job fails rather than pass on nothing, and runs no tool.
    #[test]
    fn no_shader_fails_the_check_of_the_shaders() {
        let outcome = super::shaders_checked(&[], Path::new("unused"));
        assert!(!outcome.succeeded);
        assert_eq!(outcome.log, "no shader in the repository\n");
    }

    #[test]
    fn a_file_never_reads_as_an_option() {
        let command = on(Command::new("shellcheck"), &[PathBuf::from("-x.sh")]).unwrap();
        let arguments: Vec<_> = command.get_args().collect();
        assert_eq!(arguments, [Path::new(".").join("-x.sh").as_os_str()]);
    }
}

/// The check of the shaders on shaders written for the test, with glslang and spirv-val of the
/// development shell. Linux only: under Wine, which runs the tests of the target Windows, those
/// tools of Linux do not start, and these tests do not exist there rather than pass.
#[cfg(all(test, target_os = "linux"))]
mod on_linux_with_glslang_and_spirv_val {
    use super::shaders_checked;
    use std::path::PathBuf;

    /// A directory of its own for the test `name`, empty, which it removes once done.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let directory = std::env::temp_dir().join(format!(
                "toolchain-lints-shaders-{}-{name}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&directory);
            std::fs::create_dir_all(&directory).expect("a directory for the test");
            Self(directory)
        }

        fn shader(&self, name: &str, source: &str) -> PathBuf {
            let path = self.0.join(name);
            std::fs::write(&path, source).expect("a shader for the test");
            path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    const VALID: &str = "#version 450\nlayout(location = 0) out vec4 colour;\nvoid main() { colour = vec4(1.0); }\n";

    #[test]
    fn on_linux_a_valid_shader_passes_the_check_of_the_shaders() {
        let scratch = Scratch::new("valid");
        let shader = scratch.shader("valid.frag", VALID);
        let outcome = shaders_checked(&[shader], &scratch.0.join("modules"));
        assert!(outcome.succeeded, "{}", outcome.log);
    }

    /// A broken shader fails the job, whatever module an earlier run left: the directory of the
    /// modules starts empty.
    #[test]
    fn on_linux_a_broken_shader_fails_the_check_of_the_shaders() {
        let scratch = Scratch::new("broken");
        let valid = scratch.shader("valid.frag", VALID);
        let modules = scratch.0.join("modules");
        assert!(shaders_checked(&[valid], &modules).succeeded);
        let broken = scratch.shader(
            "valid.frag",
            "#version 450\nlayout(location = 0) out vec4 colour;\nvoid main() { colour = 1.0; }\n",
        );
        let outcome = shaders_checked(&[broken], &modules);
        assert!(!outcome.succeeded, "{}", outcome.log);
        assert!(outcome.log.contains("ERROR"), "{}", outcome.log);
    }
}
