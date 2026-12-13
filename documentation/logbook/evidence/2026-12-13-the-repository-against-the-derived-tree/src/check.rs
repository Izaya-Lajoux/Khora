//! Applies the rules of dependency of the hexagonal template to a Cargo workspace.
//!
//! The rules are those of `documentation/reference/architecture/template.md`; the report gives
//! the identifier of each rule, then, in parentheses, the label of the first study (R0 to R12):
//! EXTERNAL-PACKAGE-1 and 2, DEPENDENCY-1 to 9, PORT-1, TEMPLATE-NODE-1, NAME-1 and NAME-3.
//! Each package declares its closed list of external packages in
//! `package.metadata.architecture.allowed-external-packages` (ADR 0019), and the check compares
//! its dependencies with that list.
//!
//! Layout: the modules under `source/modules/`, each with its `domain/` beside its
//! `application/`; the shared kernel, the technical libraries and the configurators under
//! `source/`. Input: the output of `cargo metadata --no-deps --format-version 1` and the root of
//! the workspace. Output: a report, one line per finding.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write;
use std::path::Path;

const MODULES: &str = "source/modules";
const COMMON: &str = "source";
const MODULE_FAMILIES: [(&str, &str); 6] = [
    ("domain", "domain"),
    ("application", "application"),
    ("driving-ports", "driving-port"),
    ("driven-ports", "driven-port"),
    ("driving-adapters", "driving-adapter"),
    ("driven-adapters", "driven-adapter"),
];
const FIXED_NAMES: [&str; 11] = [
    "domain",
    "application",
    "driving-ports",
    "driven-ports",
    "driving-adapters",
    "driven-adapters",
    "shared-kernel",
    "technical-libraries",
    "configurators",
    "test-double",
    "tests",
];

/// The place of a package in the template.
#[derive(Clone, Default)]
struct Place {
    system: String,
    family: String,
    module: Option<String>,
    purpose: Option<String>,
    technology: Option<String>,
    name: String,
    package: Value,
}

fn family_of(segment: &str) -> &'static str {
    MODULE_FAMILIES
        .iter()
        .find(|(plural, _)| *plural == segment)
        .unwrap()
        .1
}

/// A purpose has the form for-<gerund>-<object>.
fn is_purpose(purpose: &str) -> bool {
    let words: Vec<&str> = purpose.split('-').collect();
    words.len() >= 3
        && words[0] == "for"
        && words[1].len() > 3
        && words[1].ends_with("ing")
        && words[1..]
            .iter()
            .all(|word| !word.is_empty() && word.chars().all(|c| c.is_ascii_lowercase()))
}

/// The system and the place of a relative path, or none if it has no place.
fn classify(relative: &str) -> Option<Place> {
    for prefix in [MODULES, COMMON] {
        if !format!("{relative}/").starts_with(&format!("{prefix}/")) {
            continue;
        }
        let rest = relative[prefix.len()..].trim_matches('/');
        let s: Vec<&str> = rest.split('/').collect();
        if prefix == COMMON
            && !["shared-kernel", "technical-libraries", "configurators"].contains(&s[0])
        {
            continue;
        }
        if prefix == MODULES && FIXED_NAMES.contains(&s[0]) {
            continue;
        }
        let place = |family: &str, name: String| Place {
            system: prefix.to_string(),
            family: family.to_string(),
            name,
            ..Place::default()
        };
        if s == ["shared-kernel"] {
            return Some(place("shared-kernel", "shared-kernel".into()));
        }
        if s.len() == 2 && s[0] == "technical-libraries" {
            return Some(place(
                "technical-library",
                format!("technical-library-{}", s[1]),
            ));
        }
        if s.len() == 2 && s[0] == "configurators" {
            return Some(place("configurator", format!("configurator-{}", s[1])));
        }
        let fixed = FIXED_NAMES.contains(&s[0]);
        if s.len() == 2 && (s[1] == "domain" || s[1] == "application") && !fixed {
            return Some(Place {
                module: Some(s[0].into()),
                ..place(s[1], format!("{}-{}", s[0], s[1]))
            });
        }
        if s.len() == 3 && (s[1] == "driving-ports" || s[1] == "driven-ports") && !fixed {
            let family = family_of(s[1]);
            return Some(Place {
                module: Some(s[0].into()),
                purpose: Some(s[2].into()),
                ..place(family, format!("{}-{family}-{}", s[0], s[2]))
            });
        }
        if s.len() == 4 && (s[1] == "driving-adapters" || s[1] == "driven-adapters") && !fixed {
            let family = family_of(s[1]);
            return Some(Place {
                module: Some(s[0].into()),
                purpose: Some(s[2].into()),
                technology: Some(s[3].into()),
                ..place(family, format!("{}-{family}-{}-{}", s[0], s[2], s[3]))
            });
        }
    }
    None
}

/// A finding: the label of the first study, the package, the text.
type Finding = (String, String, String);

pub fn check(metadata: &Value, root: &Path) -> String {
    let root = root.canonicalize().unwrap();
    let packages = metadata["packages"].as_array().unwrap();
    let mut places: BTreeMap<String, Place> = BTreeMap::new();
    let mut without_place = vec![];
    for package in packages {
        let manifest = Path::new(package["manifest_path"].as_str().unwrap())
            .canonicalize()
            .unwrap();
        let directory = manifest.parent().unwrap();
        let relative = directory.strip_prefix(&root).map_or_else(
            |_| directory.display().to_string(),
            |path| path.display().to_string(),
        );
        let name = package["name"].as_str().unwrap().to_string();
        match classify(&relative) {
            Some(place) => {
                places.insert(
                    name,
                    Place {
                        package: package.clone(),
                        ..place
                    },
                );
            }
            None => without_place.push((name, relative)),
        }
    }
    let mut findings: Vec<Finding> = vec![];
    let mut finding = |rule: &str, subject: &str, text: String| {
        findings.push((rule.to_string(), subject.to_string(), text));
    };
    for (name, relative) in &without_place {
        finding(
            "R10",
            name,
            format!("no place of the template for `{relative}/`"),
        );
    }
    let modules: BTreeSet<String> = places
        .values()
        .filter_map(|place| place.module.clone())
        .collect();
    for (name, place) in &places {
        if *name != place.name {
            finding(
                "R10",
                name,
                format!("name expected from the path: `{}`", place.name),
            );
        }
        if let Some(purpose) = place
            .purpose
            .as_ref()
            .filter(|purpose| !is_purpose(purpose))
        {
            finding(
                "R10",
                name,
                format!("purpose `{purpose}` outside the form for-<gerund>-<object>"),
            );
        }
        if place.technology.is_some() && place.technology == place.module {
            finding(
                "R10",
                name,
                "the technology repeats the name of the module".into(),
            );
        }
    }
    let family = |dependency: &str| places.get(dependency).map(|place| place.family.clone());
    let dependencies_of = |place: &Place| place.package["dependencies"].as_array().unwrap().clone();

    for (name, place) in &places {
        let own_family = place.family.as_str();
        let (mut internal, mut external, mut test_internal) = (vec![], vec![], vec![]);
        for dependency in dependencies_of(place) {
            let dependency_name = dependency["name"].as_str().unwrap().to_string();
            let is_internal = dependency.get("path").is_some_and(|path| !path.is_null());
            match dependency["kind"].as_str() {
                Some("dev") => {
                    if is_internal {
                        test_internal.push(dependency_name);
                    } else {
                        finding(
                            "R0",
                            name,
                            format!(
                                "external test package `{dependency_name}` (outside the scope of R0)"
                            ),
                        );
                    }
                }
                Some("build") => {
                    finding("R0", name, format!("build dependency `{dependency_name}`"))
                }
                _ => {
                    if is_internal {
                        internal.push(dependency_name)
                    } else {
                        external.push(dependency_name)
                    }
                }
            }
        }
        let list = &place.package["metadata"]["architecture"]["allowed-external-packages"];
        let list: Vec<String> = if list.is_null() {
            finding(
                "R0",
                name,
                "no list `package.metadata.architecture.allowed-external-packages`".into(),
            );
            vec![]
        } else {
            list.as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_str().unwrap().to_string())
                .collect()
        };
        for package in &external {
            if !list.contains(package) {
                finding(
                    "R0",
                    name,
                    format!("external package `{package}` missing from its list"),
                );
            }
        }
        if !list.is_empty() && (own_family == "driving-port" || own_family == "driven-port") {
            finding(
                "R0",
                name,
                format!("the list of a port must be empty: {list:?}"),
            );
        }
        if !list.is_empty() && own_family == "shared-kernel" {
            finding(
                "R6",
                name,
                format!("the shared kernel allows no external package: {list:?}"),
            );
        }
        let targets: Vec<(String, Option<String>)> = internal
            .iter()
            .map(|dependency| (dependency.clone(), family(dependency)))
            .collect();
        let is = |value: &Option<String>, expected: &[&str]| {
            value.as_deref().is_some_and(|v| expected.contains(&v))
        };
        match own_family {
            "driving-port" | "driven-port" => {
                for (dependency, target) in &targets {
                    if !is(target, &["shared-kernel"]) {
                        finding("R1", name, format!("depends on `{dependency}`"));
                    }
                }
            }
            "domain" => {
                for (dependency, target) in &targets {
                    if !is(target, &["shared-kernel", "technical-library"]) {
                        finding("R12", name, format!("depends on `{dependency}`"));
                    }
                }
            }
            "application" => {
                for (dependency, target) in &targets {
                    let other = places.get(dependency);
                    let own_module = is(target, &["driving-port", "driven-port", "domain"])
                        && other.is_some_and(|other| {
                            other.module == place.module && other.system == place.system
                        });
                    if !own_module && !is(target, &["shared-kernel", "technical-library"]) {
                        finding("R2", name, format!("depends on `{dependency}`"));
                    }
                }
                for dependency in &test_internal {
                    let other = places.get(dependency);
                    let own_double = other.is_some_and(|other| {
                        other.technology.as_deref() == Some("test-double")
                            && other.module == place.module
                    });
                    if !own_double {
                        finding(
                            "R2 (test)",
                            name,
                            format!("test dependency on `{dependency}`"),
                        );
                    }
                }
            }
            "driving-adapter" | "driven-adapter" => {
                let expected = format!(
                    "{}-{}-{}",
                    place.module.as_deref().unwrap(),
                    own_family.replace("adapter", "port"),
                    place.purpose.as_deref().unwrap()
                );
                if !internal.contains(&expected) {
                    finding(
                        "R3",
                        name,
                        format!("does not depend on its port `{expected}`"),
                    );
                }
                let others: Vec<&String> = targets
                    .iter()
                    .filter(|(dependency, target)| {
                        *dependency != expected && !is(target, &["shared-kernel"])
                    })
                    .map(|(dependency, _)| dependency)
                    .collect();
                let connector = own_family == "driven-adapter"
                    && place
                        .technology
                        .as_ref()
                        .is_some_and(|technology| modules.contains(technology));
                if connector {
                    if others.len() > 1
                        || others
                            .iter()
                            .any(|dependency| !is(&family(dependency), &["driving-port"]))
                    {
                        finding(
                            "R4",
                            name,
                            format!("connector with dependencies {others:?}"),
                        );
                    }
                    if !external.is_empty() || !list.is_empty() {
                        finding(
                            "R4",
                            name,
                            "connector with external packages or a list that is not empty".into(),
                        );
                    }
                } else {
                    for dependency in others {
                        finding("R3", name, format!("depends on `{dependency}`"));
                    }
                }
            }
            "shared-kernel" => {
                for (dependency, _) in &targets {
                    finding("R6", name, format!("depends on `{dependency}`"));
                }
            }
            "technical-library" => {
                for (dependency, target) in &targets {
                    if !is(target, &["technical-library"]) {
                        finding("R7", name, format!("depends on `{dependency}`"));
                    }
                }
            }
            _ => {}
        }
        for dependency in internal.iter().chain(&test_internal) {
            if is(&family(dependency), &["configurator"]) {
                finding(
                    "R5",
                    name,
                    format!("depends on the configurator `{dependency}`"),
                );
            }
        }
    }

    // R11: a test dependency goes towards a strictly lower rank; between technical libraries,
    // with no cycle.
    let rank: HashMap<&str, u8> = [
        ("shared-kernel", 0),
        ("technical-library", 0),
        ("domain", 1),
        ("driving-port", 1),
        ("driven-port", 1),
        ("driving-adapter", 2),
        ("driven-adapter", 2),
        ("application", 3),
        ("configurator", 4),
    ]
    .into_iter()
    .collect();
    let mut library_edges: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, place) in &places {
        for dependency in dependencies_of(place) {
            let dependency_name = dependency["name"].as_str().unwrap();
            let is_internal = dependency.get("path").is_some_and(|path| !path.is_null());
            let Some(target) = places.get(dependency_name).filter(|_| is_internal) else {
                continue;
            };
            if place.family == "technical-library" && target.family == "technical-library" {
                library_edges
                    .entry(name.clone())
                    .or_default()
                    .insert(dependency_name.to_string());
            } else if dependency["kind"].as_str() == Some("dev")
                && rank[target.family.as_str()] >= rank[place.family.as_str()]
            {
                finding(
                    "R11",
                    name,
                    format!(
                        "test dependency on `{dependency_name}`, of rank {}",
                        rank[target.family.as_str()]
                    ),
                );
            }
        }
    }
    let mut state: HashMap<String, bool> = HashMap::new();
    fn visit(
        node: &str,
        path: &[String],
        edges: &BTreeMap<String, BTreeSet<String>>,
        state: &mut HashMap<String, bool>,
        findings: &mut Vec<(String, String, String)>,
    ) {
        state.insert(node.to_string(), false);
        for next in edges.get(node).into_iter().flatten() {
            match state.get(next) {
                Some(false) => {
                    let mut cycle = path.to_vec();
                    cycle.push(next.clone());
                    findings.push((
                        "R11".into(),
                        node.into(),
                        format!("cycle between technical libraries: {}", cycle.join(" -> ")),
                    ));
                }
                None => {
                    let mut longer = path.to_vec();
                    longer.push(next.clone());
                    visit(next, &longer, edges, state, findings);
                }
                Some(true) => {}
            }
        }
        state.insert(node.to_string(), true);
    }
    let mut cycle_findings = vec![];
    for node in library_edges.keys() {
        if !state.contains_key(node) {
            visit(
                node,
                std::slice::from_ref(node),
                &library_edges,
                &mut state,
                &mut cycle_findings,
            );
        }
    }
    findings.extend(cycle_findings);

    // R9: each port, a test and a real use.
    for (name, place) in &places {
        if place.family != "driving-port" && place.family != "driven-port" {
            continue;
        }
        let base = root
            .join(&place.system)
            .join(place.module.as_deref().unwrap());
        let side = if place.family == "driving-port" {
            "driving"
        } else {
            "driven"
        };
        let adapters: Vec<&Place> = places
            .values()
            .filter(|other| {
                other.family == format!("{side}-adapter")
                    && other.module == place.module
                    && other.purpose == place.purpose
                    && other.system == place.system
            })
            .collect();
        if side == "driving" {
            let purpose = place.purpose.as_deref().unwrap();
            if !base.join("application/tests").join(purpose).is_dir() {
                findings.push((
                    "R9".into(),
                    name.clone(),
                    format!("no test harness `application/tests/{purpose}/`"),
                ));
            }
            let connectors = places.values().any(|other| {
                other.family == "driven-adapter"
                    && dependencies_of(other)
                        .iter()
                        .any(|dependency| dependency["name"].as_str() == Some(name))
            });
            if adapters.is_empty() && !connectors {
                findings.push((
                    "R9".into(),
                    name.clone(),
                    "no driving adapter and no connector".into(),
                ));
            }
        } else {
            let doubles = adapters
                .iter()
                .any(|other| other.technology.as_deref() == Some("test-double"));
            let real = adapters
                .iter()
                .any(|other| other.technology.as_deref() != Some("test-double"));
            if !doubles {
                findings.push(("R9".into(), name.clone(), "no test double".into()));
            }
            if !real {
                findings.push(("R9".into(), name.clone(), "no other driven adapter".into()));
            }
        }
    }

    let mut report = String::new();
    writeln!(
        report,
        "{} packages; {} with a place; {} without a place",
        packages.len(),
        places.len(),
        without_place.len()
    )
    .unwrap();
    for family in [
        "domain",
        "application",
        "driving-port",
        "driven-port",
        "driving-adapter",
        "driven-adapter",
        "shared-kernel",
        "technical-library",
        "configurator",
    ] {
        let count = places
            .values()
            .filter(|place| place.family == family)
            .count();
        writeln!(report, "  {family:18} {count}").unwrap();
    }
    writeln!(report).unwrap();
    let identifiers: HashMap<&str, &str> = [
        ("R0", "EXTERNAL-PACKAGE-1"),
        ("R1", "DEPENDENCY-1"),
        ("R2", "DEPENDENCY-2"),
        ("R3", "DEPENDENCY-3"),
        ("R4", "DEPENDENCY-4"),
        ("R5", "DEPENDENCY-5"),
        ("R6", "DEPENDENCY-6"),
        ("R7", "DEPENDENCY-7"),
        ("R8", "REALISATION-1"),
        ("R9", "PORT-1"),
        ("R10", "TEMPLATE-NODE-1"),
        ("R11", "DEPENDENCY-8"),
        ("R12", "DEPENDENCY-9"),
    ]
    .into_iter()
    .collect();
    let number = |rule: &str| rule.split(' ').next().unwrap()[1..].parse::<u32>().unwrap();
    findings.sort_by(|a, b| (number(&a.0), &a.1).cmp(&(number(&b.0), &b.1)));
    for (rule, subject, text) in &findings {
        let base = rule.split(' ').next().unwrap();
        let identifier = if base == "R0" && text.starts_with("no list") {
            "EXTERNAL-PACKAGE-2"
        } else if base == "R10" && text.starts_with("purpose") {
            "NAME-1"
        } else if base == "R10" && text.starts_with("the technology") {
            "NAME-3"
        } else {
            identifiers[base]
        };
        let label = if base == "R12" {
            identifier.to_string()
        } else {
            format!("{identifier} ({rule})")
        };
        writeln!(report, "{label:28} | {subject} | {text}").unwrap();
    }
    let blocking = findings
        .iter()
        .filter(|(rule, _, _)| !rule.contains(' '))
        .count();
    writeln!(
        report,
        "\n{blocking} violations of the rules; {} findings to judge",
        findings.len() - blocking
    )
    .unwrap();
    report
}
