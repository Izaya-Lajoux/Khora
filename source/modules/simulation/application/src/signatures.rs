//! CRITERION-UNIVERSE-8 (POSITION-3): an inspection of the signatures of every driving port of the
//! simulation. A position that `role` or `presentation` rounds could reach a computation of the
//! simulation only through what a driving port takes, since the rules of dependency forbid the
//! simulation to depend on either module; so no type that a driving port takes may carry a
//! position or a floating-point number, at any depth of the types that it names.
//!
//! The inspection reads the source of each port, every file of its `src`, and that of the shared
//! kernel, as written: the ports carry their own types and those of the shared kernel (PORT-3),
//! and no macro builds a signature. It follows every parameter of every method of a trait, generic
//! or not, through the structures, enumerations, type aliases and renames of a `use` that the port
//! and the kernel define, and refuses two types of one name, which would hide one of them.
//!
//! One type is exempt, by name, and only one: `MassParameter`, a binary32 whose value the shared
//! kernel states exactly, the value that the simulation computes with (ADR 0038), so that a recipe
//! carries the mass parameters of its bodies. It is no position, and no rounding for display
//! stands between the value that a module sends and the one that the simulation uses. Any other
//! type of the kernel is followed like a type of the port: a new one that wrapped a float would
//! count.
//!
//! The reading is lexical, not a compiler's: it drops comments and the contents of strings, skips
//! the modules of tests, and knows the items that a port writes today. A macro that built a
//! signature, or a path through a crate other than the port and the kernel, would escape it; the
//! rules of dependency leave a port no such crate (PORT-3).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The types that the inspection does not follow, each with the reason above.
const EXEMPT: [&str; 1] = ["MassParameter"];

/// A token of Rust source: an identifier or one character of punctuation. Comments and the
/// contents of string literals are dropped, so that neither a word of a document nor a `//` in a
/// string counts.
fn tokens(source: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut characters = source.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '/' if characters.peek() == Some(&'/') => {
                while characters.next_if(|next| *next != '\n').is_some() {}
            }
            '/' if characters.peek() == Some(&'*') => {
                characters.next();
                let mut previous = ' ';
                for next in characters.by_ref() {
                    if previous == '*' && next == '/' {
                        break;
                    }
                    previous = next;
                }
            }
            '"' => {
                let mut escaped = false;
                for next in characters.by_ref() {
                    if next == '"' && !escaped {
                        break;
                    }
                    escaped = next == '\\' && !escaped;
                }
            }
            _ if character.is_alphanumeric() || character == '_' => {
                let mut word = character.to_string();
                while let Some(next) =
                    characters.next_if(|next| next.is_alphanumeric() || *next == '_')
                {
                    word.push(next);
                }
                tokens.push(word);
            }
            _ if !character.is_whitespace() => tokens.push(character.to_string()),
            _ => {}
        }
    }
    tokens
}

/// The index of the token that closes the bracket opened at `open`. The `>` of an arrow, `->`,
/// closes no angle bracket.
fn closing(tokens: &[String], open: usize) -> usize {
    let (opening, closing) = match tokens[open].as_str() {
        "{" => ("{", "}"),
        "(" => ("(", ")"),
        "[" => ("[", "]"),
        _ => ("<", ">"),
    };
    let mut depth = 0_usize;
    for index in open..tokens.len() {
        let token = &tokens[index];
        let arrow = token == ">" && index > 0 && tokens[index - 1] == "-";
        if token == opening {
            depth += 1;
        } else if token == closing && !arrow {
            depth -= 1;
            if depth == 0 {
                return index;
            }
        }
    }
    tokens.len()
}

/// The parts of `tokens` between the commas that stand outside any bracket.
fn split_outside_brackets(tokens: &[String]) -> Vec<&[String]> {
    let mut parts = Vec::new();
    let mut depth = 0_usize;
    let mut start = 0;
    for (index, token) in tokens.iter().enumerate() {
        let arrow = token == ">" && index > 0 && tokens[index - 1] == "-";
        match token.as_str() {
            "(" | "[" | "{" | "<" => depth += 1,
            ")" | "]" | "}" => depth = depth.saturating_sub(1),
            ">" if !arrow => depth = depth.saturating_sub(1),
            "," if depth == 0 => {
                parts.push(&tokens[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&tokens[start..]);
    parts
}

/// The tokens of the body of a type, opening bracket first, that may name a type: neither the
/// name of a field, which a colon follows, nor, in an enum, the name of a variant, which stands
/// directly in the braces of the enum.
fn references(body: &[String], variants: bool) -> Vec<String> {
    let mut depth = 0_usize;
    let mut kept = Vec::new();
    for (index, token) in body.iter().enumerate() {
        match token.as_str() {
            "{" | "(" | "[" | "<" => depth += 1,
            "}" | ")" | "]" | ">" => depth = depth.saturating_sub(1),
            _ => {
                let field = body.get(index + 1).is_some_and(|next| next == ":");
                let variant = variants && depth == 1;
                if !field && !variant {
                    kept.push(token.clone());
                }
            }
        }
    }
    kept
}

/// What the inspection reads: each parameter of each method of the traits of the ports, as
/// `Trait::method(name)` with the tokens of its type, and the tokens that each type, alias or
/// rename names.
#[derive(Debug, Default)]
struct Sources {
    parameters: Vec<(String, Vec<String>)>,
    types: BTreeMap<String, Vec<String>>,
}

impl Sources {
    fn define(&mut self, name: &str, names: Vec<String>) -> Result<(), String> {
        match self.types.insert(name.to_owned(), names) {
            Some(_) => Err(format!("two types named `{name}`")),
            None => Ok(()),
        }
    }

    /// Reads one file; `traits` says whether its traits are those of a port, whose parameters
    /// the inspection follows, or those of the kernel, which no one calls through a port.
    fn read(&mut self, source: &str, traits: bool) -> Result<(), String> {
        let tokens = tokens(source);
        let mut attribute_test = false;
        let mut index = 0;
        while index < tokens.len() {
            match tokens[index].as_str() {
                "#" if tokens.get(index + 1).is_some_and(|next| next == "[") => {
                    let close = closing(&tokens, index + 1);
                    attribute_test = tokens[index..close].iter().any(|token| token == "test");
                    index = close;
                }
                // A module of tests defines no type that a port takes.
                "mod"
                    if attribute_test && tokens.get(index + 2).is_some_and(|next| next == "{") =>
                {
                    index = closing(&tokens, index + 2);
                    attribute_test = false;
                }
                "struct" | "enum" | "union" => {
                    let name = tokens[index + 1].clone();
                    let open = (index + 2..tokens.len())
                        .find(|each| matches!(tokens[*each].as_str(), "{" | "(" | ";"))
                        .ok_or_else(|| format!("`{name}` has no body"))?;
                    let close = if tokens[open] == ";" {
                        open
                    } else {
                        closing(&tokens, open)
                    };
                    let variants = tokens[index] == "enum";
                    self.define(&name, references(&tokens[open..close], variants))?;
                    index = close;
                    attribute_test = false;
                }
                "type"
                    if tokens
                        .get(index + 2)
                        .is_some_and(|next| next == "=" || next == "<") =>
                {
                    let name = tokens[index + 1].clone();
                    let end = (index..tokens.len())
                        .find(|each| tokens[*each] == ";")
                        .ok_or_else(|| format!("the alias `{name}` has no end"))?;
                    let equals = (index..end)
                        .find(|each| tokens[*each] == "=")
                        .ok_or_else(|| format!("the alias `{name}` names nothing"))?;
                    self.define(&name, tokens[equals + 1..end].to_vec())?;
                    index = end;
                }
                "use" => {
                    let end = (index..tokens.len())
                        .find(|each| tokens[*each] == ";")
                        .ok_or("a `use` has no end")?;
                    for each in index + 1..end {
                        if tokens[each] == "as" && tokens[each + 1] != "_" {
                            self.define(&tokens[each + 1], vec![tokens[each - 1].clone()])?;
                        }
                    }
                    index = end;
                }
                "trait" if traits => {
                    index = self.read_trait(&tokens, index)?;
                    attribute_test = false;
                }
                _ => {}
            }
            index += 1;
        }
        Ok(())
    }

    /// Reads the trait whose keyword stands at `index`, and gives the index of its last token.
    fn read_trait(&mut self, tokens: &[String], index: usize) -> Result<usize, String> {
        let name = tokens[index + 1].clone();
        let open = (index..tokens.len())
            .find(|each| tokens[*each] == "{")
            .ok_or_else(|| format!("the trait `{name}` has no body"))?;
        let close = closing(tokens, open);
        let mut inner = open + 1;
        while inner < close {
            match tokens[inner].as_str() {
                "fn" => {
                    let method = &tokens[inner + 1];
                    let mut parameters_open = inner + 2;
                    // Generic parameters first, `<…>`, then the parameters.
                    if tokens[parameters_open] == "<" {
                        parameters_open = closing(tokens, parameters_open) + 1;
                    }
                    if tokens[parameters_open] != "(" {
                        return Err(format!("`{name}::{method}` has no list of parameters"));
                    }
                    let parameters_close = closing(tokens, parameters_open);
                    let parameters = &tokens[parameters_open + 1..parameters_close];
                    for parameter in split_outside_brackets(parameters) {
                        if parameter.is_empty() || parameter.iter().any(|token| token == "self") {
                            continue;
                        }
                        let colon =
                            parameter
                                .iter()
                                .position(|token| token == ":")
                                .ok_or_else(|| {
                                    format!("`{name}::{method}` has a parameter of no type")
                                })?;
                        let parameter_name =
                            colon.checked_sub(1).map_or("", |each| &parameter[each]);
                        self.parameters.push((
                            format!("{name}::{method}({parameter_name})"),
                            parameter[colon + 1..].to_vec(),
                        ));
                    }
                    inner = parameters_close;
                }
                // A default body may hold anything: it takes nothing from a caller.
                "{" => inner = closing(tokens, inner),
                _ => {}
            }
            inner += 1;
        }
        Ok(close)
    }

    /// The paths from the tokens `kind` to a forbidden token, each written from `path`;
    /// `visiting` holds the types on the way, so that a recursive type ends.
    fn paths(&self, kind: &[String], path: &str, visiting: &mut BTreeSet<String>) -> Vec<String> {
        let mut found = Vec::new();
        for token in kind {
            if forbidden(token) {
                found.push(format!("{path} → {token}"));
            } else if !EXEMPT.contains(&token.as_str())
                && let Some(names) = self.types.get(token)
                && visiting.insert(token.clone())
            {
                found.extend(self.paths(names, &format!("{path} → {token}"), visiting));
                visiting.remove(token);
            }
        }
        found
    }
}

/// Whether a token names a position or a floating-point number.
fn forbidden(token: &str) -> bool {
    matches!(token, "f32" | "f64") || token.contains("Position")
}

/// Every path from a parameter of the port of the files `port` to a position or a floating-point
/// number, through its types and those of the kernel of the files `kernel`; or why the files
/// cannot be read, such as two types of one name.
fn inspected(port: &[&str], kernel: &[&str]) -> Result<Vec<String>, String> {
    let mut sources = Sources::default();
    for file in port {
        sources.read(file, true)?;
    }
    for file in kernel {
        sources.read(file, false)?;
    }
    if sources.parameters.is_empty() {
        return Err("the port takes nothing".to_owned());
    }
    Ok(sources
        .parameters
        .iter()
        .flat_map(|(path, kind)| sources.paths(kind, path, &mut BTreeSet::new()))
        .collect())
}

/// Every `.rs` file under `directory`, in the sequence of their paths.
fn rust_files(directory: &Path) -> Vec<String> {
    let mut paths = Vec::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in
            std::fs::read_dir(&next).unwrap_or_else(|error| panic!("{}: {error}", next.display()))
        {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                paths.push(path);
            }
        }
    }
    paths.sort();
    paths
        .iter()
        .map(|path| std::fs::read_to_string(path).unwrap())
        .collect()
}

/// A planted port: the blind spot that it shows, its files, the files of its kernel, and the
/// paths that the inspection must find, exactly.
type Witness = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
);

/// The count of paths by which a value that a driving port takes carries a position or a
/// floating-point number, through every file of each port and of the shared kernel: zero.
///
/// A witness for each way that a path could hide, planted and counted exactly, so that a count
/// of zero cannot come from an inspection that misses it: a field of binary64; a generic method;
/// an alias and a rename of a `use`; a type of the kernel that wraps a float; and a type defined
/// in a second file of the port. Two types of one name are refused.
#[test]
fn criterion_universe_8_no_driving_port_of_the_simulation_takes_a_position_or_a_floating_point_number()
 {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let kernel = rust_files(&root.join("../../../shared-kernel/src"));
    let kernel: Vec<&str> = kernel.iter().map(String::as_str).collect();
    let ports = root.join("../driving-ports");
    let mut names: Vec<String> = std::fs::read_dir(&ports)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["for-evolving-universes", "for-inspecting-universes"]
    );
    let mut count = 0;
    for name in &names {
        let files = rust_files(&ports.join(name).join("src"));
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        for path in inspected(&files, &kernel).unwrap() {
            println!("{name}: {path}");
            count += 1;
        }
    }
    assert_eq!(count, 0);

    const DATE: &str = "pub struct Date { pub units: i64 }";
    let witnesses: [Witness; 5] = [
        (
            "a field of binary64",
            &["pub struct Nudge { pub along: Axis, pub metres: f64 }
               pub enum Axis { X, Y }
               pub trait ForPlantingFaults {
                   fn nudge(&mut self, nudge: Nudge, at: Date) -> Result<(), MassParameter>;
                   fn look(&self) -> f64;
               }"],
            &[DATE],
            &["ForPlantingFaults::nudge(nudge) → Nudge → f64"],
        ),
        (
            "a generic method",
            &["pub trait ForPlantingFaults {
                   fn advance(&mut self, towards: Date);
                   fn nudge<Axis>(&mut self, _metres: f64) {}
               }"],
            &[DATE],
            &["ForPlantingFaults::nudge(_metres) → f64"],
        ),
        (
            "an alias and a rename",
            &["use shared_kernel::ExactPosition as Place;
               pub type Metres = Option<f32>;
               pub trait ForPlantingFaults {
                   fn push(&mut self, by: Metres, to: Place);
               }"],
            &["pub struct ExactPosition { code: u64 }"],
            &[
                "ForPlantingFaults::push(by) → Metres → f32",
                "ForPlantingFaults::push(to) → Place → ExactPosition",
            ],
        ),
        (
            "a type of the kernel that wraps a float",
            &["use shared_kernel::Ratio;
               pub trait ForPlantingFaults { fn scale(&mut self, by: Ratio); }"],
            &["pub struct Ratio { value: f64 }", DATE],
            &["ForPlantingFaults::scale(by) → Ratio → f64"],
        ),
        (
            "a type in a second file of the port",
            &[
                "mod shift; pub use shift::Shift;
                 pub trait ForPlantingFaults { fn shift(&mut self, shift: Shift); }",
                "pub struct Shift(pub f32);",
            ],
            &[DATE],
            &["ForPlantingFaults::shift(shift) → Shift → f32"],
        ),
    ];
    for (blind_spot, port, kernel, expected) in witnesses {
        assert_eq!(inspected(port, kernel).unwrap(), expected, "{blind_spot}");
    }
    assert_eq!(
        inspected(
            &["pub struct Date(pub i64); pub trait ForPlantingFaults { fn at(&self, d: Date); }"],
            &[DATE],
        ),
        Err("two types named `Date`".to_owned())
    );
}
