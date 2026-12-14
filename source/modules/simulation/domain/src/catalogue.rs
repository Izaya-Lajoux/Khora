//! The catalogue of the phenomena of the simulation: the reference model of each phenomenon
//! (REFERENCE-MODEL-1, REFERENCE-MODEL-2) and the contract of each of its levels of resolution
//! (RESOLUTION-17), which CRITERION-UNIVERSE-18 inspects.
//!
//! Every list here is an exhaustive `match`, with no wildcard arm, so a phenomenon or a level
//! added without its reference model or its contract does not compile: the Rust reference,
//! match expressions, <https://doc.rust-lang.org/reference/expressions/match-expr.html>. The
//! integrator takes the level that it computes (`crate::integrator::Integrator::new`), so the
//! catalogue lies on the path that the code runs.

/// A phenomenon that the simulation computes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phenomenon {
    Gravity,
}

/// A level of resolution of gravity that the code computes (documentation/reference/
/// specification/gravity.md, levels of resolution of gravity).
///
/// The kernel in binary32 of `crate::gravity` is kept for the frames of a galaxy, the kernel of
/// a future level, and serves no level yet. It enters this enumeration with the level that runs
/// it, not before: a level here counts in CRITERION-UNIVERSE-18 and RESOLUTION-1 as one that the
/// simulation can compute, and a contract whose every element says "not yet" would count a level
/// that no run reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GravityLevel {
    /// Level 0, the reference model stepped in full: every body pulls every other by direct
    /// summation, each pull of a pair in binary64, and kick-drift-kick advances the bodies with
    /// one shared step (ADR 0022, ADR 0031).
    Exact,
}

/// A level of resolution of one phenomenon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    Gravity(GravityLevel),
}

/// One element of the contract of a level: stated, or not applicable for a reason. Either text
/// must not be empty; an empty one counts as missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Element {
    Stated(&'static str),
    NotApplicable(&'static str),
}

impl Element {
    const fn text(self) -> &'static str {
        match self {
            Self::Stated(text) | Self::NotApplicable(text) => text,
        }
    }

    /// Whether the element says nothing.
    pub fn is_missing(self) -> bool {
        self.text().trim().is_empty()
    }
}

/// The contract of a level of resolution: every element that RESOLUTION-17 lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contract {
    pub preconditions: Element,
    pub variables: Element,
    pub effects_in: Element,
    pub effects_out: Element,
    pub domain_of_error: Element,
    pub next_deadline: Element,
    pub reduce_to: Element,
    pub restore_from: Element,
}

impl Contract {
    /// Every element, named as RESOLUTION-17 names it. The destructuring names every field, so a
    /// field added to the contract and left out here does not compile.
    pub const fn elements(&self) -> [(&'static str, Element); 8] {
        let Self {
            preconditions,
            variables,
            effects_in,
            effects_out,
            domain_of_error,
            next_deadline,
            reduce_to,
            restore_from,
        } = *self;
        [
            ("preconditions", preconditions),
            ("variables", variables),
            ("effects in", effects_in),
            ("effects out", effects_out),
            ("domain of error", domain_of_error),
            ("next deadline", next_deadline),
            ("reduce to", reduce_to),
            ("restore from", restore_from),
        ]
    }

    /// The count of elements that say nothing.
    pub fn missing(&self) -> usize {
        self.elements()
            .iter()
            .filter(|(_, element)| element.is_missing())
            .count()
    }
}

/// A departure of a reference model from reality: its name, as the specification of the
/// phenomenon names it, and what it leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Departure {
    pub name: &'static str,
    pub leaves_out: &'static str,
}

/// The reference model of a phenomenon: the law that it reproduces, and where it knowingly
/// departs from reality (REFERENCE-MODEL-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReferenceModel {
    pub law: &'static str,
    pub departures: &'static [Departure],
}

impl ReferenceModel {
    /// The count of missing elements: a law that states nothing, no departure, and each
    /// departure whose name or content says nothing.
    pub fn missing(&self) -> usize {
        let blank = |text: &str| usize::from(text.trim().is_empty());
        blank(self.law)
            + usize::from(self.departures.is_empty())
            + self
                .departures
                .iter()
                .map(|departure| blank(departure.name) + blank(departure.leaves_out))
                .sum::<usize>()
    }
}

impl Phenomenon {
    /// Every phenomenon. `levels` and `reference_model` match each one exhaustively.
    pub const ALL: [Self; 1] = [Self::Gravity];

    /// The levels of resolution that the code computes for the phenomenon.
    pub const fn levels(self) -> &'static [Level] {
        match self {
            Self::Gravity => &[Level::Gravity(GravityLevel::Exact)],
        }
    }

    /// The one reference model of the phenomenon, its exact level (REFERENCE-MODEL-1).
    pub const fn reference_model(self) -> ReferenceModel {
        match self {
            // documentation/reference/specification/gravity.md, reference model and departures
            // from reality.
            Self::Gravity => ReferenceModel {
                law: "Newton's law of universal gravitation between point masses: the \
                      acceleration of body i is the sum over every other body j of \
                      μ_j (r_j − r_i) / |r_j − r_i|³, with no smoothing (GRAVITY-1), each source \
                      at the date of the force (GRAVITY-2), and the mass parameters alone \
                      (GRAVITY-3).",
                departures: &[
                    Departure {
                        name: "Bodies are points",
                        leaves_out: "The tidal deformation of a body, the pull of an uneven \
                                     body, spin",
                    },
                    Departure {
                        name: "No relativity",
                        leaves_out: "The advance of the perihelion of Mercury beyond Newton's \
                                     law, 43 arcseconds per century; the bending of light; the \
                                     dilation of time",
                    },
                    Departure {
                        name: "Forces at the date of the force",
                        leaves_out: "The propagation of the field and gravitational radiation",
                    },
                ],
            },
        }
    }
}

impl Level {
    /// The phenomenon that the level computes.
    pub const fn phenomenon(self) -> Phenomenon {
        match self {
            Self::Gravity(_) => Phenomenon::Gravity,
        }
    }

    /// The contract of the level (RESOLUTION-17).
    pub const fn contract(self) -> Contract {
        match self {
            Self::Gravity(GravityLevel::Exact) => Contract {
                preconditions: Element::Stated(
                    "The bodies lie in one frame whose leaf edge is at most 2²⁴ m (CELL-3), each \
                     with its own persistent identifier and a position of its own (COLLISION-1 \
                     merges two bodies at one position first); at least one pair pulls, and the \
                     shortest dynamical time of the pairs at the start gives a step of at least \
                     one unit of the date (`crate::integrator::chosen_step`).",
                ),
                variables: Element::Stated(
                    "For each body, its persistent identifier, the key of its cell and its \
                     offsets in binary32, its velocity in binary64 and its mass parameter in \
                     binary32 (ADR 0030, ADR 0031, ADR 0038); the shared step, the seed of the \
                     universe and the date.",
                ),
                effects_in: Element::Stated(
                    "The pulls of the other bodies of the frame alone, each evaluated at the \
                     date of the force (GRAVITY-2). No external field reaches a frame yet: the \
                     difference of the external acceleration across a group (GRAVITY-5) comes \
                     with the containers.",
                ),
                effects_out: Element::Stated(
                    "The positions and the velocities of the bodies at the end of each step, and \
                     the pull of each body on every other. The count of bodies and their mass \
                     parameters stay equal, exactly, and the momentum of the group within \
                     TOLERANCE-MOMENTUM, through the correction of momentum of \
                     `crate::gravity::correct_momentum`.",
                ),
                domain_of_error: Element::Stated(
                    "TOLERANCE-PERIOD, TOLERANCE-ENERGY, TOLERANCE-MOMENTUM and \
                     TOLERANCE-ANGULAR-MOMENTUM over 100 orbits, which CRITERION-GRAVITY-1, \
                     CRITERION-GRAVITY-2 and CRITERION-GRAVITY-5 measure; the energy departs by \
                     about η² (1 + 2e)/(12 (1 − e)) on an orbit of eccentricity e, within \
                     TOLERANCE-ENERGY up to e ≈ 0.9 (`crate::integrator::STEP_ACCURACY`); each \
                     offset resolves 2⁻²⁴ of the edge, within TOLERANCE-POSITION (CELL-3); and \
                     the error of phase stays within TOLERANCE-PHASE over a century of the Moon \
                     (CRITERION-ARCHITECTURE-21).",
                ),
                next_deadline: Element::NotApplicable(
                    "The exact level is the reference model of gravity (REFERENCE-MODEL-1): it \
                     approximates no finer level, so it expires at no date. Its state exists at \
                     the end of each shared step, 2^k units of the date (STEP-1).",
                ),
                reduce_to: Element::NotApplicable(
                    "No coarser level of gravity exists yet to reduce to: the reduced level, a \
                     Kepler ellipse, comes later.",
                ),
                restore_from: Element::NotApplicable(
                    "No coarser level of gravity exists yet to restore from: the exact level \
                     starts only from a recipe.",
                ),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The missing elements of CRITERION-UNIVERSE-18 over `phenomena`: a phenomenon whose
    /// reference model states no law or no departure, and each level that lacks an element of
    /// its contract. Each phenomenon has exactly one reference model, which the type of
    /// `Phenomenon::reference_model` gives.
    fn missing_elements(
        phenomena: &[Phenomenon],
        model: impl Fn(Phenomenon) -> ReferenceModel,
        contract: impl Fn(Level) -> Contract,
    ) -> usize {
        phenomena
            .iter()
            .map(|phenomenon| {
                let levels = phenomenon.levels();
                assert!(levels.iter().all(|level| level.phenomenon() == *phenomenon));
                model(*phenomenon).missing()
                    + usize::from(levels.is_empty())
                    + levels
                        .iter()
                        .map(|level| contract(*level).missing())
                        .sum::<usize>()
            })
            .sum()
    }

    /// CRITERION-UNIVERSE-18: every phenomenon has one reference model that states its law and
    /// its departures, and every level of every phenomenon states each element of its contract.
    /// Declared before the run: zero missing elements; the witness, the contract of the exact
    /// level of gravity with its next deadline blanked, counts one.
    #[test]
    fn criterion_universe_18_every_phenomenon_and_level_lacks_no_element_of_its_model_or_contract()
    {
        let shipped = missing_elements(
            &Phenomenon::ALL,
            Phenomenon::reference_model,
            Level::contract,
        );
        let blanked = |level: Level| Contract {
            next_deadline: Element::NotApplicable(" "),
            ..level.contract()
        };
        let witness = missing_elements(&Phenomenon::ALL, Phenomenon::reference_model, blanked);
        for phenomenon in Phenomenon::ALL {
            println!(
                "{phenomenon:?}: {} departures, levels {:?}",
                phenomenon.reference_model().departures.len(),
                phenomenon.levels()
            );
        }
        println!("missing elements: {shipped}; with one element blanked: {witness}");
        assert_eq!(shipped, 0);
        assert_eq!(witness, 1);
    }

    /// The rows of the table of departures from reality in a page of the specification, whose
    /// header starts with `| Departure |`: the departure and what it leaves out, the first two
    /// cells of each row.
    fn departures_of_page(page: &str) -> Vec<(String, String)> {
        page.lines()
            .skip_while(|line| !line.starts_with("| Departure |"))
            .skip(2)
            .take_while(|line| line.starts_with('|'))
            .filter_map(|row| {
                let mut cells = row.split('|').skip(1).map(|cell| cell.trim().to_owned());
                Some((cells.next()?, cells.next()?))
            })
            .collect()
    }

    /// Where the page and `model` part, both ways, one line per departure: a departure of the
    /// page that the model leaves out, a departure of the model that the page lacks, and a
    /// departure of both whose text of what it leaves out differs.
    fn departures_parted(page: &[(String, String)], model: &ReferenceModel) -> Vec<String> {
        let mut parted = Vec::new();
        for (name, leaves_out) in page {
            match model.departures.iter().find(|each| each.name == name) {
                None => parted.push(format!("left out of the model: {name}")),
                Some(departure) if departure.leaves_out != leaves_out => {
                    parted.push(format!("worded otherwise: {name}"));
                }
                Some(_) => {}
            }
        }
        for departure in model.departures {
            if !page.iter().any(|(name, _)| name == departure.name) {
                parted.push(format!("missing from the page: {}", departure.name));
            }
        }
        parted
    }

    /// CRITERION-UNIVERSE-18, REFERENCE-MODEL-2 for gravity: the table of departures of
    /// documentation/reference/specification/gravity.md and the reference model of gravity hold
    /// the same departures, each with the same text of what it leaves out. The page is read from
    /// the repository, so the two cannot part. Declared before the run: zero differences; each
    /// witness, the model without its first departure, with one departure more, and with the text
    /// of one departure changed, counts one.
    #[test]
    fn criterion_universe_18_the_reference_model_of_gravity_states_every_departure_of_its_page() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../documentation/reference/specification/gravity.md");
        let page = std::fs::read_to_string(&path).unwrap();
        let listed = departures_of_page(&page);
        let model = Phenomenon::Gravity.reference_model();
        let shipped = departures_parted(&listed, &model);
        let extra = [
            model.departures,
            &[Departure {
                name: "No collision",
                leaves_out: "Bodies that meet",
            }],
        ]
        .concat();
        let mut reworded = model.departures.to_vec();
        reworded[0].leaves_out = "Spin";
        let changed: [&[Departure]; 3] = [&model.departures[1..], &extra, &reworded];
        let witnesses = changed.map(|departures| {
            departures_parted(
                &listed,
                &ReferenceModel {
                    departures: departures.to_vec().leak(),
                    ..model
                },
            )
        });
        println!(
            "departures of gravity.md: {listed:?}; parted: {shipped:?}; witnesses: {witnesses:?}"
        );
        assert!(!listed.is_empty(), "no table of departures in gravity.md");
        assert!(shipped.is_empty(), "{shipped:?}");
        assert_eq!(witnesses.map(|parted| parted.len()), [1, 1, 1]);
    }
}
