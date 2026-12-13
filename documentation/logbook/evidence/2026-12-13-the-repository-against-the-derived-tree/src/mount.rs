//! Mounts, as empty manifests, the tree of Khôra that the architecture derives, with the
//! dependencies that the rules of the template allow and, in each manifest, the table
//! `package.metadata.architecture` that declares the closed list of external packages.
//!
//! Layout: each module under `source/modules/<module>/`, with its `domain/` beside its
//! `application/`; the shared kernel, the technical libraries and the configurators under
//! `source/`. The names of packages leave out `source/modules/` and `source/`.
//!
//! The external packages named here serve to test the rules: `ash` comes from ADR 0025;
//! `winit` is the package of windowing retained; `clap` and `serde_json` are those of the
//! repository.

use std::fs;
use std::path::Path;

const SHARED_KERNEL: &str = "shared-kernel";
const SIMULATION: &str = "simulation";
const ROLE: &str = "role";
const PRESENTATION: &str = "presentation";
const TOOLCHAIN: &str = "toolchain";

/// A package of the tree: its logical path (without `source/modules/` or `source/`), its
/// dependencies in the repository, the external packages it declares, its closed list,
/// and its test dependencies.
#[derive(Clone)]
pub struct Package {
    pub path: String,
    pub dependencies: Vec<String>,
    pub external: Vec<String>,
    pub closed_list: Vec<String>,
    pub test_dependencies: Vec<String>,
}

/// The tree, in the order of its construction, and the driving port with no test harness.
pub struct Tree {
    pub packages: Vec<Package>,
    pub missing_harness: Option<(String, String)>,
}

impl Tree {
    fn get(&mut self, path: &str) -> &mut Package {
        self.packages
            .iter_mut()
            .find(|package| package.path == path)
            .unwrap()
    }

    fn add(&mut self, path: &str, dependencies: &[String], external: &[&str]) {
        self.packages.push(Package {
            path: path.to_string(),
            dependencies: dependencies.to_vec(),
            external: external.iter().map(ToString::to_string).collect(),
            closed_list: external.iter().map(ToString::to_string).collect(),
            test_dependencies: vec![],
        });
    }
}

/// The path on disk of a logical path.
pub fn physical(path: &str) -> String {
    let head = path.split('/').next().unwrap();
    if [SHARED_KERNEL, "technical-libraries", "configurators"].contains(&head) {
        format!("source/{path}")
    } else {
        format!("source/modules/{path}")
    }
}

fn port(module: &str, side: &str, purpose: &str) -> String {
    format!("{module}/{side}-ports/{purpose}")
}

fn adapter(module: &str, side: &str, purpose: &str, technology: &str) -> String {
    format!("{module}/{side}-adapters/{purpose}/{technology}")
}

/// The ports of each module: driving, then driven.
const PORTS: [(&str, &[&str], &[&str]); 4] = [
    (
        SIMULATION,
        &["for-evolving-universes", "for-inspecting-universes"],
        &["for-evaluating-accelerations"],
    ),
    (
        ROLE,
        &[
            "for-running-sessions",
            "for-managing-sessions",
            "for-issuing-orders",
            "for-observing-universes",
        ],
        &[
            "for-advancing-universes",
            "for-reading-universes",
            "for-storing-saves",
        ],
    ),
    (
        PRESENTATION,
        &["for-playing-sessions"],
        &[
            "for-observing-universes",
            "for-issuing-orders",
            "for-managing-sessions",
        ],
    ),
    (
        TOOLCHAIN,
        &["for-operating-repository"],
        &[
            "for-executing-jobs",
            "for-inspecting-changes",
            "for-reporting-progress",
            "for-reading-workspaces",
        ],
    ),
];

/// An adapter: module, side, purpose, technology, allowed external packages,
/// and the driving port of another module that a connector reaches.
type Adapter = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static [&'static str],
    Option<(&'static str, &'static str)>,
);

#[rustfmt::skip]
const ADAPTERS: [Adapter; 15] = [
    (SIMULATION, "driven", "for-evaluating-accelerations", "vulkan", &["ash"], None),
    (ROLE, "driving", "for-running-sessions", "monotonic-clock", &[], None),
    (ROLE, "driven", "for-advancing-universes", SIMULATION, &[], Some((SIMULATION, "for-evolving-universes"))),
    (ROLE, "driven", "for-reading-universes", SIMULATION, &[], Some((SIMULATION, "for-inspecting-universes"))),
    (ROLE, "driven", "for-storing-saves", "file-system", &[], None),
    (PRESENTATION, "driving", "for-playing-sessions", "vulkan", &["ash", "winit"], None),
    (PRESENTATION, "driving", "for-playing-sessions", "standard-streams", &[], None),
    (PRESENTATION, "driven", "for-observing-universes", ROLE, &[], Some((ROLE, "for-observing-universes"))),
    (PRESENTATION, "driven", "for-issuing-orders", ROLE, &[], Some((ROLE, "for-issuing-orders"))),
    (PRESENTATION, "driven", "for-managing-sessions", ROLE, &[], Some((ROLE, "for-managing-sessions"))),
    (TOOLCHAIN, "driving", "for-operating-repository", "command-line", &["clap"], None),
    (TOOLCHAIN, "driven", "for-executing-jobs", "development-shell", &["serde_json"], None),
    (TOOLCHAIN, "driven", "for-inspecting-changes", "git", &[], None),
    (TOOLCHAIN, "driven", "for-reporting-progress", "terminal", &[], None),
    (TOOLCHAIN, "driven", "for-reading-workspaces", "cargo", &["serde_json"], None),
];

/// The derived tree; with `seeded_faults`, nine known faults, one per rule aimed at.
pub fn derive(seeded_faults: bool) -> Tree {
    let mut tree = Tree {
        packages: vec![],
        missing_harness: None,
    };
    tree.add(SHARED_KERNEL, &[], &[]);
    for (module, driving, driven) in PORTS {
        let base: Vec<String> = if module == TOOLCHAIN {
            vec![]
        } else {
            vec![SHARED_KERNEL.to_string()]
        };
        for purpose in driving {
            tree.add(&port(module, "driving", purpose), &base, &[]);
        }
        for purpose in driven {
            tree.add(&port(module, "driven", purpose), &base, &[]);
            let dependencies: Vec<String> = std::iter::once(port(module, "driven", purpose))
                .chain(base.iter().cloned())
                .collect();
            tree.add(
                &adapter(module, "driven", purpose, "test-double"),
                &dependencies,
                &[],
            );
        }
        tree.add(&format!("{module}/domain"), &base, &[]);
        let dependencies: Vec<String> = std::iter::once(format!("{module}/domain"))
            .chain(
                driving
                    .iter()
                    .map(|purpose| port(module, "driving", purpose)),
            )
            .chain(driven.iter().map(|purpose| port(module, "driven", purpose)))
            .chain(base.iter().cloned())
            .collect();
        tree.add(&format!("{module}/application"), &dependencies, &[]);
        tree.get(&format!("{module}/application")).test_dependencies = driven
            .iter()
            .map(|purpose| adapter(module, "driven", purpose, "test-double"))
            .collect();
    }
    for (module, side, purpose, technology, external, other) in ADAPTERS {
        let mut dependencies = vec![port(module, side, purpose)];
        if module != TOOLCHAIN {
            dependencies.push(SHARED_KERNEL.to_string());
        }
        if let Some((other_module, other_purpose)) = other {
            dependencies.push(port(other_module, "driving", other_purpose));
        }
        tree.add(
            &adapter(module, side, purpose, technology),
            &dependencies,
            external,
        );
    }
    let product: Vec<String> = tree
        .packages
        .iter()
        .map(|package| package.path.clone())
        .filter(|path| !path.starts_with("toolchain/") && !path.contains("test-double"))
        .collect();
    let interactive: Vec<String> = product
        .iter()
        .filter(|path| !path.contains("standard-streams"))
        .cloned()
        .collect();
    let unattended: Vec<String> = product
        .iter()
        .filter(|path| !path.contains("vulkan"))
        .cloned()
        .collect();
    let development: Vec<String> = tree
        .packages
        .iter()
        .map(|package| package.path.clone())
        .filter(|path| path.starts_with("toolchain/") && !path.contains("test-double"))
        .collect();
    tree.add("configurators/interactive", &interactive, &["ash"]);
    tree.add("configurators/unattended", &unattended, &[]);
    tree.add("configurators/development", &development, &["serde_json"]);

    if seeded_faults {
        // EXTERNAL-PACKAGE-1: a port that declares an external package.
        tree.get(&port(SIMULATION, "driven", "for-evaluating-accelerations"))
            .external
            .push("ash".into());
        // EXTERNAL-PACKAGE-1: an adapter that uses an external package missing from its list.
        tree.get(&adapter(ROLE, "driven", "for-storing-saves", "file-system"))
            .external
            .push("flate2".into());
        // DEPENDENCY-4: a connector that allows an external package.
        let connector = tree.get(&adapter(PRESENTATION, "driven", "for-issuing-orders", ROLE));
        connector.external.push("serde".into());
        connector.closed_list.push("serde".into());
        // DEPENDENCY-2: an application that depends on the port of another module.
        tree.get("role/application").dependencies.push(port(
            SIMULATION,
            "driving",
            "for-inspecting-universes",
        ));
        // DEPENDENCY-8: a test double that depends on its application in tests.
        tree.get(&adapter(ROLE, "driven", "for-storing-saves", "test-double"))
            .test_dependencies
            .push("role/application".into());
        // DEPENDENCY-5 and DEPENDENCY-8: the shared kernel that depends on a configurator in tests.
        tree.get(SHARED_KERNEL)
            .test_dependencies
            .push("configurators/unattended".into());
        // TEMPLATE-NODE-1: a package outside every place.
        tree.add("presentation/widgets", &[SHARED_KERNEL.to_string()], &[]);
        // DEPENDENCY-9: a domain that depends on a port of its module.
        tree.get("role/domain")
            .dependencies
            .push(port(ROLE, "driven", "for-storing-saves"));
        // PORT-1: a driving port with no test harness.
        tree.missing_harness = Some((PRESENTATION.to_string(), "for-playing-sessions".to_string()));
    }
    tree
}

/// The name of a package, from its logical path, each family in the singular.
pub fn name(path: &str) -> String {
    path.split('/')
        .map(|segment| match segment {
            "driving-ports" => "driving-port",
            "driven-ports" => "driven-port",
            "driving-adapters" => "driving-adapter",
            "driven-adapters" => "driven-adapter",
            "technical-libraries" => "technical-library",
            "configurators" => "configurator",
            other => other,
        })
        .collect::<Vec<_>>()
        .join("-")
}

fn quoted(values: &[String]) -> String {
    let items: Vec<String> = values.iter().map(|value| format!("\"{value}\"")).collect();
    format!("[{}]", items.join(", "))
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// Writes the tree under `folder`; with `external_packages` false, the external dependencies
/// stay out of the manifests (the lists stay), so that Cargo builds the internal graph offline.
pub fn write_tree(tree: &Tree, folder: &Path, external_packages: bool) {
    for package in &tree.packages {
        let directory = folder.join(physical(&package.path));
        let configurator = package.path.starts_with("configurators/");
        let (main, content) = if configurator {
            ("main.rs", "fn main() {}\n")
        } else {
            ("lib.rs", "")
        };
        write(&directory.join("src").join(main), content);
        let up = vec![".."; physical(&package.path).split('/').count()].join("/");
        let mut lines = vec![
            "[package]".to_string(),
            format!("name = \"{}\"", name(&package.path)),
            "version = \"0.1.0\"".to_string(),
            "edition = \"2024\"".to_string(),
            String::new(),
            "[package.metadata.architecture]".to_string(),
            format!(
                "allowed-external-packages = {}",
                quoted(&package.closed_list)
            ),
            String::new(),
            "[dependencies]".to_string(),
        ];
        for dependency in &package.dependencies {
            lines.push(format!(
                "{} = {{ path = \"{up}/{}\" }}",
                name(dependency),
                physical(dependency)
            ));
        }
        if external_packages {
            lines.extend(
                package
                    .external
                    .iter()
                    .map(|external| format!("{external} = \"1\"")),
            );
        }
        lines.push(String::new());
        lines.push("[dev-dependencies]".to_string());
        for dependency in &package.test_dependencies {
            lines.push(format!(
                "{} = {{ path = \"{up}/{}\" }}",
                name(dependency),
                physical(dependency)
            ));
        }
        write(&directory.join("Cargo.toml"), &(lines.join("\n") + "\n"));
    }
    for (module, driving, _) in PORTS {
        for purpose in driving {
            if tree.missing_harness == Some((module.to_string(), (*purpose).to_string())) {
                continue;
            }
            let harness = folder
                .join(physical(module))
                .join("application/tests")
                .join(purpose);
            write(&harness.join("main.rs"), "");
        }
    }
    let members: Vec<String> = tree
        .packages
        .iter()
        .map(|package| format!("  \"{}\"", physical(&package.path)))
        .collect();
    write(
        &folder.join("Cargo.toml"),
        &format!(
            "[workspace]\nresolver = \"3\"\nmembers = [\n{},\n]\n",
            members.join(",\n")
        ),
    );
}
