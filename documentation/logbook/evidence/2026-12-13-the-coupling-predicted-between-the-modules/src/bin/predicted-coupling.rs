//! The change coupling predicted between the candidate modules of Khôra.
//!
//! With no history yet, the method predicts the coupling: it lists the expected changes, marks
//! what each one would touch, then applies the Jaccard index
//! c(X, Y) = |V(X) ∩ V(Y)| / |V(X) ∪ V(Y)| to that list, with the threshold s = 0.3.
//!
//! Two contracts between `role` and `presentation` are compared:
//! A, the presentation holds a view for each role;
//! B, the role publishes its decisions, targets and constraints as data,
//! and the presentation draws them with no rule of its own.

use std::collections::BTreeSet;

const THRESHOLD: f64 = 0.3;
const SIMULATION: &str = "simulation";
const ROLE: &str = "role";
const PRESENTATION: &str = "presentation";
const MODULES: [&str; 3] = [SIMULATION, ROLE, PRESENTATION];

/// An expected change: its number, what it does, the modules that it touches under A, under B.
struct Change {
    number: u32,
    _description: &'static str,
    under_a: &'static [&'static str],
    under_b: &'static [&'static str],
}

const S: &str = SIMULATION;
const R: &str = ROLE;
const P: &str = PRESENTATION;

#[rustfmt::skip]
const CHANGES: [Change; 15] = [
    Change { number: 1, _description: "Replace the direct sum by a tree for the galaxy", under_a: &[S], under_b: &[S] },
    Change { number: 2, _description: "Add the contacts and the mergers of bodies", under_a: &[S, P], under_b: &[S, P] },
    Change { number: 3, _description: "Add the galactic populations and the diffuse light", under_a: &[S, P], under_b: &[S, P] },
    Change { number: 4, _description: "Add a relativistic correction for close binaries", under_a: &[S], under_b: &[S] },
    Change { number: 5, _description: "Hand the evaluation of the accelerations to the graphics card", under_a: &[S], under_b: &[S] },
    Change { number: 6, _description: "Add the behaviour of organisms (needs, decisions of their own)", under_a: &[S], under_b: &[S] },
    Change { number: 7, _description: "Add the role of colony over existing phenomena", under_a: &[R, P], under_b: &[R] },
    Change { number: 8, _description: "Add the role of traveller over existing phenomena", under_a: &[R, P], under_b: &[R] },
    Change { number: 9, _description: "Add the delegation of decisions to living subjects", under_a: &[R, P], under_b: &[R] },
    Change { number: 10, _description: "Add the instrumental view (travel time of light)", under_a: &[S, R, P], under_b: &[S, R, P] },
    Change { number: 11, _description: "Add a text interface on the standard streams", under_a: &[P], under_b: &[P] },
    Change { number: 12, _description: "Name branches of saves", under_a: &[R, P], under_b: &[R] },
    Change { number: 13, _description: "Change the unit of dates for the molecular scale", under_a: &[S], under_b: &[S] },
    Change { number: 14, _description: "Rank what pulls a body, by strength", under_a: &[S, P], under_b: &[S] },
    Change { number: 15, _description: "Bind an order to the revision that its preview read", under_a: &[R, P], under_b: &[R, P] },
];

fn main() {
    for contract in ["A", "B"] {
        let touched = |change: &Change| {
            if contract == "A" {
                change.under_a
            } else {
                change.under_b
            }
        };
        let changes_of = |module: &str| -> BTreeSet<u32> {
            CHANGES
                .iter()
                .filter(|change| touched(change).contains(&module))
                .map(|change| change.number)
                .collect()
        };
        println!("Contract {contract}");
        for module in MODULES {
            let changes = changes_of(module);
            println!(
                "  V({module}) = {:?} ({})",
                changes.iter().collect::<Vec<_>>(),
                changes.len()
            );
        }
        for (i, x) in MODULES.iter().enumerate() {
            for y in &MODULES[i + 1..] {
                let (changes_x, changes_y) = (changes_of(x), changes_of(y));
                let common = changes_x.intersection(&changes_y).count();
                let union = changes_x.union(&changes_y).count();
                // Two empty sets share nothing: their index is 0.
                let coupling = if union == 0 {
                    0.0
                } else {
                    common as f64 / union as f64
                };
                let verdict = if coupling <= THRESHOLD {
                    "orthogonal"
                } else {
                    "NOT orthogonal"
                };
                println!("  c({x}, {y}) = {common}/{union} = {coupling:.3} -> {verdict}");
            }
        }
    }
}
