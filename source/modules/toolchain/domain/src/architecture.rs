//! The rules of the template on the packages of a workspace and on their dependencies:
//! documentation/reference/architecture/template.md. Each rule decides on the paths, the names
//! and the edges of the graph alone, so that no source code is read (ADR 0016, ADR 0018).

use std::collections::{BTreeMap, BTreeSet};

/// What a dependency serves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DependencyKind {
    Normal,
    /// Tests, examples and benchmarks only.
    Development,
    /// Build scripts only.
    Build,
}

/// One dependency that a manifest declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dependency {
    pub name: String,
    pub kind: DependencyKind,
    /// Whether the package depended on belongs to the workspace.
    pub in_workspace: bool,
}

/// One package of the workspace, as the rules read it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub name: String,
    /// The directory of its manifest, relative to the root, with `/` between its segments.
    pub path: String,
    pub dependencies: Vec<Dependency>,
    /// `None` when the manifest declares no closed list.
    pub allowed_external_packages: Option<Vec<String>>,
}

/// A rule that a package breaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Violation {
    /// The identifier of the rule, as the template names it.
    pub rule: &'static str,
    pub package: String,
    pub message: String,
}

/// The template node that a package occupies: the parameters that its path gives.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Node {
    SharedKernel,
    TechnicalLibrary {
        library: String,
    },
    Domain {
        module: String,
    },
    Application {
        module: String,
    },
    DrivingPort {
        module: String,
        purpose: String,
    },
    DrivenPort {
        module: String,
        purpose: String,
    },
    DrivingAdapter {
        module: String,
        purpose: String,
        technology: String,
    },
    DrivenAdapter {
        module: String,
        purpose: String,
        technology: String,
    },
    Configurator {
        configuration: String,
    },
}

/// The fixed names of the tree, which no parameter may repeat (NAME-3).
const FIXED_NAMES: &[&str] = &[
    "source",
    "modules",
    "domain",
    "application",
    "tests",
    "driving-ports",
    "driven-ports",
    "driving-adapters",
    "driven-adapters",
    "shared-kernel",
    "technical-libraries",
    "configurators",
];

/// The technology of the test double of a driven port.
const TEST_DOUBLE: &str = "test-double";

impl Node {
    /// The template node of a path, if it is one.
    fn of(path: &str) -> Option<Self> {
        let segments: Vec<&str> = path.split('/').collect();
        let text = |index: usize| segments[index].to_owned();
        Some(match segments[..] {
            ["source", "shared-kernel"] => Self::SharedKernel,
            ["source", "technical-libraries", _] => Self::TechnicalLibrary { library: text(2) },
            ["source", "configurators", _] => Self::Configurator {
                configuration: text(2),
            },
            ["source", "modules", _, "domain"] => Self::Domain { module: text(2) },
            ["source", "modules", _, "application"] => Self::Application { module: text(2) },
            ["source", "modules", _, "driving-ports", _] => Self::DrivingPort {
                module: text(2),
                purpose: text(4),
            },
            ["source", "modules", _, "driven-ports", _] => Self::DrivenPort {
                module: text(2),
                purpose: text(4),
            },
            ["source", "modules", _, "driving-adapters", _, _] => Self::DrivingAdapter {
                module: text(2),
                purpose: text(4),
                technology: text(5),
            },
            ["source", "modules", _, "driven-adapters", _, _] => Self::DrivenAdapter {
                module: text(2),
                purpose: text(4),
                technology: text(5),
            },
            _ => return None,
        })
    }

    /// The name that the path gives: its segments joined with hyphens, without
    /// `source/modules/` for a module and `source/` for the rest, each family in the singular.
    fn name(&self) -> String {
        match self {
            Self::SharedKernel => "shared-kernel".to_owned(),
            Self::TechnicalLibrary { library } => format!("technical-library-{library}"),
            Self::Configurator { configuration } => format!("configurator-{configuration}"),
            Self::Domain { module } => format!("{module}-domain"),
            Self::Application { module } => format!("{module}-application"),
            Self::DrivingPort { module, purpose } => format!("{module}-driving-port-{purpose}"),
            Self::DrivenPort { module, purpose } => format!("{module}-driven-port-{purpose}"),
            Self::DrivingAdapter {
                module,
                purpose,
                technology,
            } => format!("{module}-driving-adapter-{purpose}-{technology}"),
            Self::DrivenAdapter {
                module,
                purpose,
                technology,
            } => format!("{module}-driven-adapter-{purpose}-{technology}"),
        }
    }

    /// The rank that orders the dependencies: 0 for the shared kernel and the technical
    /// libraries, 1 for domains and ports, 2 for adapters, 3 for applications, 4 for
    /// configurators.
    const fn rank(&self) -> u8 {
        match self {
            Self::SharedKernel | Self::TechnicalLibrary { .. } => 0,
            Self::Domain { .. } | Self::DrivingPort { .. } | Self::DrivenPort { .. } => 1,
            Self::DrivingAdapter { .. } | Self::DrivenAdapter { .. } => 2,
            Self::Application { .. } => 3,
            Self::Configurator { .. } => 4,
        }
    }

    /// The parameters of the path, each with the kind that the template gives it.
    fn parameters(&self) -> Vec<&str> {
        match self {
            Self::SharedKernel => Vec::new(),
            Self::TechnicalLibrary { library } => vec![library],
            Self::Configurator { configuration } => vec![configuration],
            Self::Domain { module } | Self::Application { module } => vec![module],
            Self::DrivingPort { module, purpose } | Self::DrivenPort { module, purpose } => {
                vec![module, purpose]
            }
            Self::DrivingAdapter {
                module,
                purpose,
                technology,
            }
            | Self::DrivenAdapter {
                module,
                purpose,
                technology,
            } => vec![module, purpose, technology],
        }
    }

    fn module(&self) -> Option<&str> {
        match self {
            Self::Domain { module }
            | Self::Application { module }
            | Self::DrivingPort { module, .. }
            | Self::DrivenPort { module, .. }
            | Self::DrivingAdapter { module, .. }
            | Self::DrivenAdapter { module, .. } => Some(module),
            _ => None,
        }
    }

    fn purpose(&self) -> Option<&str> {
        match self {
            Self::DrivingPort { purpose, .. }
            | Self::DrivenPort { purpose, .. }
            | Self::DrivingAdapter { purpose, .. }
            | Self::DrivenAdapter { purpose, .. } => Some(purpose),
            _ => None,
        }
    }

    const fn is_port(&self) -> bool {
        matches!(self, Self::DrivingPort { .. } | Self::DrivenPort { .. })
    }
}

/// Every rule of the template that the graph decides, broken by the packages of a workspace:
/// EXTERNAL-PACKAGE-1 and 2, DEPENDENCY-1 to 9, TEMPLATE-NODE-1, NAME-1, NAME-3 and CONNECTOR-1.
/// The violations come in the order of the packages, then of the rules.
pub fn violations(packages: &[Package]) -> Vec<Violation> {
    let nodes: BTreeMap<&str, Node> = packages
        .iter()
        .filter_map(|package| Some((package.name.as_str(), Node::of(&package.path)?)))
        .collect();
    let modules: BTreeSet<&str> = nodes.values().filter_map(Node::module).collect();
    let mut found = Vec::new();
    for package in packages {
        let mut report = |rule: &'static str, message: String| {
            found.push(Violation {
                rule,
                package: package.name.clone(),
                message,
            });
        };
        let node = nodes.get(package.name.as_str());
        names(package, node, &modules, &mut report);
        external_packages(package, node, &mut report);
        if let Some(node) = node {
            dependencies(package, node, &nodes, &mut report);
        } else {
            // A package outside the tree still may not depend on a configurator.
            for dependency in internal(package) {
                if let Some(Node::Configurator { .. }) = nodes.get(dependency.name.as_str()) {
                    report(
                        "DEPENDENCY-5",
                        format!("depends on the configurator `{}`", dependency.name),
                    );
                }
            }
        }
    }
    found.extend(technical_library_cycles(packages, &nodes));
    found.extend(connector_cycles(&nodes));
    found
}

/// TEMPLATE-NODE-1, NAME-1 and NAME-3.
fn names(
    package: &Package,
    node: Option<&Node>,
    modules: &BTreeSet<&str>,
    report: &mut impl FnMut(&'static str, String),
) {
    let Some(node) = node else {
        report(
            "TEMPLATE-NODE-1",
            format!("`{}` is no template node", package.path),
        );
        return;
    };
    if package.name != node.name() {
        report(
            "TEMPLATE-NODE-1",
            format!("its path gives the name `{}`", node.name()),
        );
    }
    if let Some(purpose) = node.purpose()
        && !is_purpose(purpose)
    {
        report(
            "NAME-1",
            format!("the purpose `{purpose}` is not of the form for-<gerund>-<object>"),
        );
    }
    for parameter in node.parameters() {
        if FIXED_NAMES.contains(&parameter) {
            report(
                "NAME-3",
                format!("the parameter `{parameter}` repeats a fixed name of the tree"),
            );
        }
    }
    // A driven adapter named after a module is a connector: its parameter is <other-module>.
    if let Node::DrivingAdapter { technology, .. } = node
        && modules.contains(technology.as_str())
    {
        report(
            "NAME-3",
            format!("the technology `{technology}` repeats the name of a module"),
        );
    }
}

/// `for-<gerund>-<object>`: a gerund is one English verb in -ing, and the object holds at least
/// one word.
fn is_purpose(purpose: &str) -> bool {
    let words: Vec<&str> = purpose.split('-').collect();
    matches!(words[..], ["for", gerund, ref object @ ..]
        if gerund.len() > "ing".len()
            && gerund.ends_with("ing")
            && !object.is_empty()
            && object.iter().all(|word| !word.is_empty()))
}

/// EXTERNAL-PACKAGE-1, EXTERNAL-PACKAGE-2, and the external part of DEPENDENCY-6.
fn external_packages(
    package: &Package,
    node: Option<&Node>,
    report: &mut impl FnMut(&'static str, String),
) {
    let Some(allowed) = &package.allowed_external_packages else {
        report(
            "EXTERNAL-PACKAGE-2",
            "its manifest declares no list of names under \
             `package.metadata.architecture.allowed-external-packages`"
                .to_owned(),
        );
        return;
    };
    if node.is_some_and(Node::is_port) && !allowed.is_empty() {
        report(
            "EXTERNAL-PACKAGE-1",
            "the closed list of a port is not empty".to_owned(),
        );
    }
    for dependency in package.dependencies.iter().filter(|dependency| {
        !dependency.in_workspace && dependency.kind != DependencyKind::Development
    }) {
        if node == Some(&Node::SharedKernel) {
            report(
                "DEPENDENCY-6",
                format!("the shared kernel depends on `{}`", dependency.name),
            );
        } else if !allowed.contains(&dependency.name) {
            report(
                "EXTERNAL-PACKAGE-1",
                format!(
                    "depends on `{}`, which its closed list omits",
                    dependency.name
                ),
            );
        }
    }
}

/// The dependencies of the package on members of the workspace.
fn internal(package: &Package) -> impl Iterator<Item = &Dependency> {
    package
        .dependencies
        .iter()
        .filter(|dependency| dependency.in_workspace)
}

/// DEPENDENCY-1 to DEPENDENCY-5, DEPENDENCY-8 and DEPENDENCY-9.
fn dependencies(
    package: &Package,
    node: &Node,
    nodes: &BTreeMap<&str, Node>,
    report: &mut impl FnMut(&'static str, String),
) {
    // The module of each driving port of another module that the package depends on.
    let mut connected_modules = Vec::new();
    let mut has_own_port = false;
    for dependency in internal(package) {
        let Some(target) = nodes.get(dependency.name.as_str()) else {
            // TEMPLATE-NODE-1 already reports the package depended on.
            continue;
        };
        let name = &dependency.name;
        if let Node::Configurator { .. } = target {
            report(
                "DEPENDENCY-5",
                format!("depends on the configurator `{name}`"),
            );
            continue;
        }
        if dependency.kind == DependencyKind::Development {
            test_dependency(node, target, name, report);
            continue;
        }
        match node {
            Node::SharedKernel => report(
                "DEPENDENCY-6",
                format!("the shared kernel depends on `{name}`"),
            ),
            Node::TechnicalLibrary { .. } => {
                if !matches!(target, Node::TechnicalLibrary { .. }) {
                    report(
                        "DEPENDENCY-7",
                        format!("a technical library depends on `{name}`"),
                    );
                }
            }
            Node::Domain { .. } => {
                if !is_shared(target) {
                    report("DEPENDENCY-9", format!("a domain depends on `{name}`"));
                }
            }
            Node::DrivingPort { .. } | Node::DrivenPort { .. } => {
                if *target != Node::SharedKernel {
                    report("DEPENDENCY-1", format!("a port depends on `{name}`"));
                }
            }
            Node::Application { .. } => {
                if !application_may_depend(node, target) {
                    report(
                        "DEPENDENCY-2",
                        format!("an application depends on `{name}`"),
                    );
                }
            }
            Node::DrivingAdapter {
                module, purpose, ..
            }
            | Node::DrivenAdapter {
                module, purpose, ..
            } => {
                let own_port = match node {
                    Node::DrivingAdapter { .. } => Node::DrivingPort {
                        module: module.clone(),
                        purpose: purpose.clone(),
                    },
                    _ => Node::DrivenPort {
                        module: module.clone(),
                        purpose: purpose.clone(),
                    },
                };
                if *target == own_port {
                    has_own_port = true;
                } else if *target == Node::SharedKernel {
                } else if let (
                    Node::DrivenAdapter { .. },
                    Node::DrivingPort {
                        module: other_module,
                        ..
                    },
                ) = (node, target)
                    && other_module != module
                {
                    connected_modules.push(other_module.clone());
                } else {
                    report("DEPENDENCY-3", format!("an adapter depends on `{name}`"));
                }
            }
            Node::Configurator { .. } => {}
        }
    }
    if let Node::DrivingAdapter { .. } | Node::DrivenAdapter { .. } = node {
        if !has_own_port {
            report("DEPENDENCY-3", "does not depend on its port".to_owned());
        }
        connector(package, node, &connected_modules, report);
    }
}

/// DEPENDENCY-4: a connector calls one driving port of one other module, carries the name of
/// that module and keeps its closed list empty.
fn connector(
    package: &Package,
    node: &Node,
    connected_modules: &[String],
    report: &mut impl FnMut(&'static str, String),
) {
    let Node::DrivenAdapter { technology, .. } = node else {
        return;
    };
    let distinct: BTreeSet<&String> = connected_modules.iter().collect();
    match distinct.into_iter().collect::<Vec<_>>()[..] {
        [] => {}
        [other_module] => {
            if technology != other_module {
                report(
                    "DEPENDENCY-4",
                    format!("a connector to `{other_module}` carries another name"),
                );
            }
            if package
                .allowed_external_packages
                .as_ref()
                .is_some_and(|allowed| !allowed.is_empty())
            {
                report(
                    "DEPENDENCY-4",
                    "the closed list of a connector is not empty".to_owned(),
                );
            }
            if connected_modules.len() > 1 {
                report(
                    "DEPENDENCY-4",
                    "a connector depends on more than one driving port".to_owned(),
                );
            }
        }
        _ => report(
            "DEPENDENCY-4",
            "a connector reaches more than one other module".to_owned(),
        ),
    }
}

const fn is_shared(node: &Node) -> bool {
    matches!(node, Node::SharedKernel | Node::TechnicalLibrary { .. })
}

/// DEPENDENCY-2: its domain and its ports, the shared kernel and the technical libraries.
fn application_may_depend(application: &Node, target: &Node) -> bool {
    is_shared(target)
        || (matches!(
            target,
            Node::Domain { .. } | Node::DrivingPort { .. } | Node::DrivenPort { .. }
        ) && target.module() == application.module())
}

/// DEPENDENCY-8: a test dependency goes to a strictly lower rank, DEPENDENCY-2 still applies,
/// and between technical libraries a cycle is what is forbidden.
fn test_dependency(
    node: &Node,
    target: &Node,
    name: &str,
    report: &mut impl FnMut(&'static str, String),
) {
    if let Node::Application { module } = node {
        let own_test_double = matches!(target, Node::DrivenAdapter { module: other, technology, .. }
            if other == module && technology == TEST_DOUBLE);
        if !own_test_double && !application_may_depend(node, target) {
            report(
                "DEPENDENCY-2",
                format!("an application depends on `{name}` in tests"),
            );
        }
    }
    let between_libraries = matches!(
        (node, target),
        (Node::TechnicalLibrary { .. }, Node::TechnicalLibrary { .. })
    );
    if !between_libraries && target.rank() >= node.rank() {
        report(
            "DEPENDENCY-8",
            format!(
                "a test dependency on `{name}` goes to rank {} from rank {}",
                target.rank(),
                node.rank()
            ),
        );
    }
}

/// DEPENDENCY-7 and DEPENDENCY-8: the technical libraries, test dependencies included, form no
/// cycle.
fn technical_library_cycles(packages: &[Package], nodes: &BTreeMap<&str, Node>) -> Vec<Violation> {
    let libraries: BTreeMap<&str, Vec<&str>> = packages
        .iter()
        .filter(|package| {
            matches!(
                nodes.get(package.name.as_str()),
                Some(Node::TechnicalLibrary { .. })
            )
        })
        .map(|package| {
            let targets = internal(package)
                .map(|dependency| dependency.name.as_str())
                .filter(|name| matches!(nodes.get(name), Some(Node::TechnicalLibrary { .. })))
                .collect();
            (package.name.as_str(), targets)
        })
        .collect();
    cycles(&libraries)
        .into_iter()
        .map(|cycle| Violation {
            rule: "DEPENDENCY-7",
            package: cycle[0].to_owned(),
            message: format!(
                "the technical libraries form a cycle: {}",
                cycle.join(" → ")
            ),
        })
        .collect()
}

/// CONNECTOR-1: the graph in which a module points at every module that one of its connectors
/// calls has no cycle.
fn connector_cycles(nodes: &BTreeMap<&str, Node>) -> Vec<Violation> {
    let modules: BTreeSet<&str> = nodes.values().filter_map(Node::module).collect();
    let mut calls: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for node in nodes.values() {
        if let Node::DrivenAdapter {
            module, technology, ..
        } = node
            && modules.contains(technology.as_str())
            && technology != module
        {
            calls.entry(module).or_default().push(technology);
        }
    }
    cycles(&calls)
        .into_iter()
        .map(|cycle| Violation {
            rule: "CONNECTOR-1",
            package: cycle[0].to_owned(),
            message: format!("the connectors form a cycle: {}", cycle.join(" → ")),
        })
        .collect()
}

/// One cycle for each strongly connected group of the graph that has one, each written from
/// its smallest name back to it; a depth-first search finds them in time linear in the edges.
fn cycles<'name>(graph: &BTreeMap<&'name str, Vec<&'name str>>) -> Vec<Vec<&'name str>> {
    fn search<'name>(
        node: &'name str,
        graph: &BTreeMap<&'name str, Vec<&'name str>>,
        path: &mut Vec<&'name str>,
        done: &mut BTreeSet<&'name str>,
        found: &mut Vec<Vec<&'name str>>,
    ) {
        if let Some(start) = path.iter().position(|&visited| visited == node) {
            let mut cycle = path[start..].to_vec();
            cycle.push(node);
            found.push(cycle);
            return;
        }
        if !done.insert(node) {
            return;
        }
        path.push(node);
        for &next in graph.get(node).into_iter().flatten() {
            search(next, graph, path, done, found);
        }
        path.pop();
    }
    let mut found = Vec::new();
    let mut done = BTreeSet::new();
    for &node in graph.keys() {
        search(node, graph, &mut Vec::new(), &mut done, &mut found);
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `external:<name>` stands for a package from a registry.
    fn dependency(name: &str, kind: DependencyKind) -> Dependency {
        let external = name.strip_prefix("external:");
        Dependency {
            name: external.unwrap_or(name).to_owned(),
            kind,
            in_workspace: external.is_none(),
        }
    }

    fn package(path: &str, dependencies: &[(&str, DependencyKind)], allowed: &[&str]) -> Package {
        Package {
            name: Node::of(path).map_or_else(|| path.replace('/', "-"), |node| node.name()),
            path: path.to_owned(),
            dependencies: dependencies
                .iter()
                .map(|&(name, kind)| dependency(name, kind))
                .collect(),
            allowed_external_packages: Some(allowed.iter().map(|&name| name.to_owned()).collect()),
        }
    }

    use DependencyKind::{Development, Normal};

    /// Two modules, one connector between them, a technical library and a configurator: every
    /// kind of template node, with only the dependencies that the rules allow.
    fn workspace() -> Vec<Package> {
        vec![
            package("source/shared-kernel", &[], &[]),
            package("source/technical-libraries/vector-algebra", &[], &["glam"]),
            package(
                "source/modules/role/domain",
                &[("shared-kernel", Normal)],
                &[],
            ),
            package(
                "source/modules/role/application",
                &[
                    ("role-domain", Normal),
                    ("role-driving-port-for-running-sessions", Normal),
                    ("role-driven-port-for-advancing-universes", Normal),
                    ("shared-kernel", Normal),
                    ("technical-library-vector-algebra", Normal),
                    (
                        "role-driven-adapter-for-advancing-universes-test-double",
                        Development,
                    ),
                ],
                &[],
            ),
            package(
                "source/modules/role/driving-ports/for-running-sessions",
                &[("shared-kernel", Normal)],
                &[],
            ),
            package(
                "source/modules/role/driven-ports/for-advancing-universes",
                &[("shared-kernel", Normal)],
                &[],
            ),
            package(
                "source/modules/role/driving-adapters/for-running-sessions/monotonic-clock",
                &[("role-driving-port-for-running-sessions", Normal)],
                &[],
            ),
            package(
                "source/modules/role/driven-adapters/for-advancing-universes/test-double",
                &[("role-driven-port-for-advancing-universes", Normal)],
                &[],
            ),
            package(
                "source/modules/role/driven-adapters/for-advancing-universes/simulation",
                &[
                    ("role-driven-port-for-advancing-universes", Normal),
                    ("shared-kernel", Normal),
                    ("simulation-driving-port-for-evolving-universes", Normal),
                ],
                &[],
            ),
            package(
                "source/modules/simulation/domain",
                &[("shared-kernel", Normal)],
                &[],
            ),
            package(
                "source/modules/simulation/application",
                &[
                    ("simulation-domain", Normal),
                    ("simulation-driving-port-for-evolving-universes", Normal),
                ],
                &[],
            ),
            package(
                "source/modules/simulation/driving-ports/for-evolving-universes",
                &[("shared-kernel", Normal)],
                &[],
            ),
            package(
                "source/configurators/batch",
                &[
                    ("role-application", Normal),
                    ("simulation-application", Normal),
                    (
                        "role-driven-adapter-for-advancing-universes-simulation",
                        Normal,
                    ),
                    (
                        "role-driving-adapter-for-running-sessions-monotonic-clock",
                        Normal,
                    ),
                    ("external:serde_json", Normal),
                ],
                &["serde_json"],
            ),
        ]
    }

    /// The rules that the workspace breaks once the change seeds one fault in it.
    fn rules_broken(change: impl FnOnce(&mut Vec<Package>)) -> Vec<&'static str> {
        let mut packages = workspace();
        change(&mut packages);
        violations(&packages)
            .into_iter()
            .map(|violation| violation.rule)
            .collect()
    }

    fn named<'packages>(packages: &'packages mut [Package], name: &str) -> &'packages mut Package {
        packages
            .iter_mut()
            .find(|package| package.name == name)
            .unwrap()
    }

    fn add(packages: &mut [Package], name: &str, target: &str, kind: DependencyKind) {
        named(packages, name)
            .dependencies
            .push(dependency(target, kind));
    }

    #[test]
    fn the_workspace_that_follows_the_template_breaks_no_rule() {
        assert_eq!(violations(&workspace()), []);
    }

    #[test]
    fn a_port_that_imports_an_adapter_breaks_dependency_1() {
        // The example of FAULT-1: documentation/reference/test-strategy/method.md.
        let broken = rules_broken(|packages| {
            add(
                packages,
                "role-driving-port-for-running-sessions",
                "role-driving-adapter-for-running-sessions-monotonic-clock",
                Normal,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-1"]);
    }

    #[test]
    fn an_application_that_depends_on_an_adapter_breaks_dependency_2() {
        let broken = rules_broken(|packages| {
            add(
                packages,
                "role-application",
                "role-driven-adapter-for-advancing-universes-simulation",
                Normal,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-2"]);
    }

    #[test]
    fn an_application_that_tests_with_another_module_breaks_dependency_2() {
        let broken = rules_broken(|packages| {
            add(
                packages,
                "role-application",
                "simulation-domain",
                Development,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-2"]);
    }

    #[test]
    fn an_adapter_without_its_port_or_with_a_domain_breaks_dependency_3() {
        let broken = rules_broken(|packages| {
            let clock = named(
                packages,
                "role-driving-adapter-for-running-sessions-monotonic-clock",
            );
            clock.dependencies = vec![dependency("role-domain", Normal)];
        });
        assert_eq!(broken, ["DEPENDENCY-3", "DEPENDENCY-3"]);
    }

    #[test]
    fn a_connector_with_a_closed_list_or_another_name_breaks_dependency_4() {
        let broken = rules_broken(|packages| {
            named(
                packages,
                "role-driven-adapter-for-advancing-universes-simulation",
            )
            .allowed_external_packages = Some(vec!["serde_json".to_owned()]);
        });
        assert_eq!(broken, ["DEPENDENCY-4"]);
        let broken = rules_broken(|packages| {
            let test_double = named(
                packages,
                "role-driven-adapter-for-advancing-universes-test-double",
            );
            test_double.dependencies.push(dependency(
                "simulation-driving-port-for-evolving-universes",
                Normal,
            ));
        });
        assert_eq!(broken, ["DEPENDENCY-4"]);
    }

    #[test]
    fn a_dependency_on_a_configurator_breaks_dependency_5_in_tests_too() {
        let broken = rules_broken(|packages| {
            add(
                packages,
                "simulation-domain",
                "configurator-batch",
                Development,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-5"]);
    }

    #[test]
    fn a_shared_kernel_with_a_dependency_breaks_dependency_6() {
        let broken = rules_broken(|packages| {
            add(packages, "shared-kernel", "external:serde", Normal);
            add(
                packages,
                "shared-kernel",
                "technical-library-vector-algebra",
                Normal,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-6", "DEPENDENCY-6"]);
    }

    #[test]
    fn a_technical_library_that_depends_on_a_domain_breaks_dependency_7() {
        let broken = rules_broken(|packages| {
            add(
                packages,
                "technical-library-vector-algebra",
                "simulation-domain",
                Normal,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-7"]);
    }

    #[test]
    fn technical_libraries_in_a_cycle_of_test_dependencies_break_dependency_7() {
        let broken = rules_broken(|packages| {
            packages.push(package(
                "source/technical-libraries/spatial-index",
                &[("technical-library-vector-algebra", Normal)],
                &[],
            ));
            add(
                packages,
                "technical-library-vector-algebra",
                "technical-library-spatial-index",
                Development,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-7"]);
    }

    #[test]
    fn a_test_dependency_to_the_same_rank_breaks_dependency_8() {
        let broken = rules_broken(|packages| {
            add(
                packages,
                "role-driven-adapter-for-advancing-universes-test-double",
                "role-driving-adapter-for-running-sessions-monotonic-clock",
                Development,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-8"]);
    }

    #[test]
    fn a_domain_that_depends_on_a_port_breaks_dependency_9() {
        let broken = rules_broken(|packages| {
            add(
                packages,
                "role-domain",
                "role-driven-port-for-advancing-universes",
                Normal,
            );
        });
        assert_eq!(broken, ["DEPENDENCY-9"]);
    }

    /// CRITERION-GRAVITY-8 (a), the seeded fault: the domain of the simulation that depends on
    /// the domain of the presentation, the package that holds G, would let a mass in kilograms
    /// into the dynamics (GRAVITY-3, ADR 0038).
    #[test]
    fn criterion_gravity_8_a_simulation_that_depends_on_the_presentation_breaks_dependency_9() {
        let broken = rules_broken(|packages| {
            packages.push(package(
                "source/modules/presentation/domain",
                &[("shared-kernel", Normal)],
                &[],
            ));
            add(packages, "simulation-domain", "presentation-domain", Normal);
        });
        assert_eq!(broken, ["DEPENDENCY-9"]);
    }

    #[test]
    fn an_external_package_outside_the_closed_list_breaks_external_package_1() {
        let broken = rules_broken(|packages| {
            add(packages, "simulation-domain", "external:rand", Normal);
            named(packages, "role-driven-port-for-advancing-universes").allowed_external_packages =
                Some(vec!["rand".to_owned()]);
        });
        assert_eq!(broken, ["EXTERNAL-PACKAGE-1", "EXTERNAL-PACKAGE-1"]);
    }

    #[test]
    fn an_external_package_in_tests_needs_no_closed_list() {
        let broken = rules_broken(|packages| {
            add(
                packages,
                "simulation-domain",
                "external:proptest",
                Development,
            );
        });
        assert_eq!(broken, [] as [&str; 0]);
    }

    #[test]
    fn a_manifest_without_its_closed_list_breaks_external_package_2() {
        let broken = rules_broken(|packages| {
            named(packages, "simulation-domain").allowed_external_packages = None;
        });
        assert_eq!(broken, ["EXTERNAL-PACKAGE-2"]);
    }

    #[test]
    fn a_package_outside_the_tree_or_with_another_name_breaks_template_node_1() {
        let broken = rules_broken(|packages| {
            packages.push(package("toolchain/configurator", &[], &[]));
            named(packages, "simulation-domain").name = "simulation-core".to_owned();
        });
        assert_eq!(broken, ["TEMPLATE-NODE-1", "TEMPLATE-NODE-1"]);
    }

    #[test]
    fn a_port_named_after_no_gerund_breaks_name_1() {
        let broken = rules_broken(|packages| {
            packages.push(package(
                "source/modules/role/driven-ports/for-saves",
                &[("shared-kernel", Normal)],
                &[],
            ));
        });
        assert_eq!(broken, ["NAME-1"]);
    }

    #[test]
    fn a_parameter_that_repeats_a_fixed_name_or_a_module_breaks_name_3() {
        let broken = rules_broken(|packages| {
            packages.push(package("source/configurators/application", &[], &[]));
            packages.push(package(
                "source/modules/role/driving-adapters/for-running-sessions/simulation",
                &[("role-driving-port-for-running-sessions", Normal)],
                &[],
            ));
        });
        assert_eq!(broken, ["NAME-3", "NAME-3"]);
    }

    #[test]
    fn connectors_in_a_cycle_break_connector_1() {
        let broken = rules_broken(|packages| {
            packages.push(package(
                "source/modules/simulation/driven-ports/for-asking-roles",
                &[],
                &[],
            ));
            packages.push(package(
                "source/modules/simulation/driven-adapters/for-asking-roles/role",
                &[
                    ("simulation-driven-port-for-asking-roles", Normal),
                    ("role-driving-port-for-running-sessions", Normal),
                ],
                &[],
            ));
        });
        assert_eq!(broken, ["CONNECTOR-1"]);
    }
}
