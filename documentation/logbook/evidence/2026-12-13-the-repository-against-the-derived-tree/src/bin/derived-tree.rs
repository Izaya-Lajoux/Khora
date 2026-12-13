//! How far is a repository from the tree that the architecture derives, and does that tree hold
//! the rules of dependency?
//!
//! Usage: derived-tree [REPOSITORY]
//!
//! 1. Mounts the derived tree as empty manifests under the temporary directory, then checks the
//!    output of `cargo metadata` against the rules of the template.
//! 2. The same with nine seeded faults, one per rule aimed at.
//! 3. Builds the derived tree with `cargo check`, its external packages left out so that Cargo
//!    runs offline.
//! 4. Checks the repository, by default the one that holds this program.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;
use the_repository_against_the_derived_tree::{check::check, mount};

fn cargo() -> Command {
    Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string()))
}

fn metadata(root: &Path) -> Value {
    let output = cargo()
        .args([
            "metadata",
            "--no-deps",
            "--format-version",
            "1",
            "--offline",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .output()
        .expect("cargo runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn main() {
    let repository = std::env::args().nth(1).map_or_else(
        || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.."),
        PathBuf::from,
    );
    let folder = std::env::temp_dir().join(format!("derived-tree-{}", std::process::id()));

    for (title, seeded_faults) in [
        ("# Derived tree", false),
        ("# Derived tree with seeded faults", true),
    ] {
        let root = folder.join(if seeded_faults {
            "with-faults"
        } else {
            "derived"
        });
        let tree = mount::derive(seeded_faults);
        mount::write_tree(&tree, &root, true);
        println!("{title}: {} packages mounted", tree.packages.len());
        print!("{}", check(&metadata(&root), &root));
        println!();
    }

    let root = folder.join("built");
    mount::write_tree(&mount::derive(false), &root, false);
    let start = Instant::now();
    let built = cargo()
        .args([
            "check",
            "--workspace",
            "--all-targets",
            "--offline",
            "--quiet",
            "--manifest-path",
        ])
        .arg(root.join("Cargo.toml"))
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("cargo runs");
    println!(
        "# cargo check of the derived tree: {} in {:.2} s",
        if built.status.success() {
            "no error"
        } else {
            "FAILED"
        },
        start.elapsed().as_secs_f64()
    );
    println!();

    let repository = repository.canonicalize().unwrap();
    println!("# Repository");
    print!("{}", check(&metadata(&repository), &repository));
    std::fs::remove_dir_all(&folder).unwrap();
}
