//! Which structures of packages does Cargo accept, among those that the rules of dependency
//! and of naming rely on?
//!
//! Each case makes its own packages in a new folder under the temporary directory, runs Cargo
//! offline on them, and reports what Cargo says:
//! 1. `a` depends on `b` and `b` on `a`, both as ordinary dependencies;
//! 2. the same cycle, with `b` depending on `a` for its tests only;
//! 3. a package whose name has 70 characters, built then packaged;
//! 4. a manifest with the table `[package.metadata.architecture]` and its key
//!    `allowed-external-packages`, which Cargo leaves to other tools:
//!    https://doc.rust-lang.org/cargo/reference/manifest.html#the-metadata-table
//! 5. a package named `core`, the name of a library of the Rust distribution.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What Cargo did: whether it succeeded, and its warnings and errors.
struct Outcome {
    success: bool,
    messages: Vec<String>,
}

/// Runs Cargo in `directory`; its messages name the folders from the root of the cases.
fn cargo(directory: &Path, arguments: &[&str]) -> Outcome {
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .args(arguments)
        .current_dir(directory)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("cargo runs");
    let messages = String::from_utf8_lossy(&output.stderr)
        .lines()
        .filter(|line| line.starts_with("warning") || line.starts_with("error"))
        .map(|line| line.replace(&root().display().to_string(), "<root>"))
        .collect();
    Outcome {
        success: output.status.success(),
        messages,
    }
}

/// The folder of the cases, under the temporary directory.
fn root() -> PathBuf {
    std::env::temp_dir().join(format!("what-cargo-accepts-{}", std::process::id()))
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A library package with an empty source, under `root/name`.
fn package(root: &Path, name: &str, extra: &str) -> PathBuf {
    let directory = root.join(name);
    write(
        &directory.join("Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n{extra}"),
    );
    write(&directory.join("src/lib.rs"), "");
    directory
}

fn cycle(root: &Path, test_only: bool) -> Outcome {
    let root = root.join(if test_only { "cycle-in-tests" } else { "cycle" });
    write(
        &root.join("Cargo.toml"),
        "[workspace]\nresolver = \"3\"\nmembers = [\"a\", \"b\"]\n",
    );
    package(&root, "a", "\n[dependencies]\nb = { path = \"../b\" }\n");
    let table = if test_only {
        "dev-dependencies"
    } else {
        "dependencies"
    };
    package(
        &root,
        "b",
        &format!("\n[{table}]\na = {{ path = \"../a\" }}\n"),
    );
    cargo(&root, &["test", "--offline", "--quiet"])
}

fn report(case: &str, outcome: &Outcome) {
    let verdict = if outcome.success {
        "accepted"
    } else {
        "refused"
    };
    println!("{case}: {verdict}");
    for message in &outcome.messages {
        println!("  {message}");
    }
}

fn main() {
    let root = root();
    fs::create_dir_all(&root).unwrap();
    let version = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
        .arg("--version")
        .output()
        .unwrap();
    print!("{}", String::from_utf8_lossy(&version.stdout));

    report(
        "1. a and b depend on each other, as ordinary dependencies; cargo test",
        &cycle(&root, false),
    );
    report(
        "2. b depends on a for its tests only; cargo test",
        &cycle(&root, true),
    );

    let long_name = "abcdefghij".repeat(7);
    assert_eq!(long_name.len(), 70);
    let directory = package(&root, &long_name, "");
    report(
        "3. a name of 70 characters; cargo build",
        &cargo(&directory, &["build", "--offline", "--quiet"]),
    );
    report(
        "3. a name of 70 characters; cargo package",
        &cargo(
            &directory,
            &[
                "package",
                "--offline",
                "--quiet",
                "--allow-dirty",
                "--no-verify",
            ],
        ),
    );

    let directory = package(
        &root,
        "with-metadata",
        "\n[package.metadata.architecture]\nallowed-external-packages = []\n",
    );
    report(
        "4. a manifest with [package.metadata.architecture]; cargo build",
        &cargo(&directory, &["build", "--offline"]),
    );

    let new = cargo(&root, &["new", "--lib", "--vcs", "none", "core"]);
    report("5. a package named core; cargo new", &new);

    fs::remove_dir_all(&root).unwrap();
}
