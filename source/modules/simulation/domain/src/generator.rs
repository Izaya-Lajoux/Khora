//! The generator of a disc population of the first galaxy: ADR 0032, ADR 0037 and POPULATION-5.
//!
//! A grid of tori covers the population in the analytic potential that stands in for the
//! potential of the model until BACKLOG-56 makes it self-consistent. Its nodes are launches in
//! the plane of the disc with no radial speed, p = (R, `L_z`, `v_z`), as ADR 0037 states, in
//! slices of fixed `L_z`. In a slice of guiding radius `R_g`, epicyclic frequency κ and vertical
//! frequency ν, a node of coordinates (s, t) launches at `R = R_g − √(2/κ) s`, the pericentre of
//! an epicycle of radial action s², with `v_z = √(2ν) t`, the speed of a harmonic oscillation of
//! vertical action t²; s and t are uniform over their cells, so that R and `v_z` are uniform in
//! each slice. Every node holds the torus of its launch at the first tolerance of
//! `BUILD_TOLERANCES` that it reaches, with its residual (ADR 0037, "Error").
//!
//! The mass of the cell of a node is (2π)³ f(J(p)) |det ∂J/∂p| ΔR `ΔL_z` `Δv_z`, the
//! distribution function of its actions times the Jacobian of the actions against the launch,
//! times the volume of the cell in p. `J_φ = L_z`, so the determinant reduces to that of
//! `∂(J_r, J_z)/∂(R, v_z)` in the slice, which finite differences across the nodes of the slice
//! give: the steps are those of the grid, which need no other torus.
//!
//! Each member draws, from its key alone (POPULATION-5), a node with the probability of its mass,
//! and its three angles from a uniform law, as binary angles. The discs of a component enter as
//! one distribution function, their sum, so a member does not yet carry the disc it belongs to. A member whose node holds a torus
//! outside the tolerance of the generator, `DRAW_TOLERANCE` unless the recipe sets a smaller one,
//! is set aside: counted, not drawn. The position and the velocity of a drawn member at a date
//! come together from its torus at its angles advanced to the date: the generator stores neither
//! and draws neither (POPULATION-6). The distribution function depends on the actions alone and
//! the potential is fixed, so the population is in equilibrium by the theorem of Jeans
//! (GALAXY-2).

use crate::distribution_function::DistributionFunction;
use crate::potential::Potential;
use crate::random::{MemberKey, Purpose, member_draw};
use crate::torus::BinaryAngle;
use crate::torus::meridional::{Angles, BuildError, Launch, PhaseSpacePoint, Torus};
use shared_kernel::Date;
use std::f64::consts::TAU;

/// The largest residual within which a torus is drawn from: the tolerance at which every torus of
/// the logbook of 2026-12-14 held TOLERANCE-PHASE and TOLERANCE-ENERGY over 100 radial periods,
/// where those reached at 10⁻⁵ missed TOLERANCE-ENERGY
/// (documentation/logbook/2026-12-14-the-tori-in-three-dimensions.md).
pub const DRAW_TOLERANCE: f64 = 1e-7;
/// The tolerances tried in turn on the residual of a torus of the grid, those of the ladder of
/// that logbook. A torus reached beyond `DRAW_TOLERANCE` still carries the actions that weigh its
/// cell.
pub const BUILD_TOLERANCES: [f64; 3] = [DRAW_TOLERANCE, 1e-5, 1e-3];
/// 2⁶⁴, the number of values of a draw of 64 bits, exact in a double.
const SPAN: f64 = 4_294_967_296.0 * 4_294_967_296.0;

/// An axis of the grid: `count` cells of equal width from `low` to `high`, with a node at the
/// middle of each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    pub low: f64,
    pub high: f64,
    pub count: usize,
}

impl Axis {
    pub fn width(self) -> f64 {
        (self.high - self.low) / self.count as f64
    }

    pub fn node(self, index: usize) -> f64 {
        self.low + (index as f64 + 0.5) * self.width()
    }
}

/// The axes of the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// `L_z`, in kpc km/s.
    pub angular_momentum: Axis,
    /// s, the square root of the radial action of the epicycle, in √(kpc km/s).
    pub radial: Axis,
    /// t, the square root of the vertical action of the harmonic oscillation, in √(kpc km/s).
    pub vertical: Axis,
}

/// A node of the grid.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub launch: Launch,
    pub torus: Torus,
    /// The mass of its cell, in solar masses.
    pub mass: f64,
}

impl Node {
    /// Whether its torus holds its orbit within `tolerance`, in position and in velocity.
    pub fn within(&self, tolerance: f64) -> bool {
        let residual = self.torus.residual();
        residual.position <= tolerance && residual.velocity <= tolerance
    }
}

/// Why a grid cannot be built.
#[derive(Debug)]
pub enum GridError {
    /// The axis of `L_z` holds no slice.
    NoSlice,
    /// The radial or the vertical axis holds fewer than three nodes, which the differences of
    /// second order at its ends need.
    TooFewNodes,
    /// The launch of a node has no place: its radius is not a positive finite number, at or
    /// below the axis or not a number, or its vertical speed is not a finite number.
    NoLaunch {
        slice: usize,
        radial: usize,
        launch: Launch,
    },
    /// The mass of the cell of a node is negative, infinite or not a number.
    NodeMass { node: usize, mass: f64 },
    /// The masses of the cells do not sum to a positive finite mass, so no node can take its
    /// share of the draws.
    NoMass { total: f64 },
    /// The orbit of a launch has no torus at any tolerance of `BUILD_TOLERANCES`, so its cell has
    /// no actions to weigh it.
    NoTorus { launch: Launch, error: BuildError },
}

/// The grid of tori of a population.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    layout: Layout,
    nodes: Vec<Node>,
    /// The steps ΔR and `Δv_z` of each slice.
    steps: Vec<[f64; 2]>,
    /// The upper bounds of the draws of the nodes: `bounds`.
    bounds: Vec<u64>,
    /// The mass of the component in its distribution function, inside and outside the grid.
    model_mass: f64,
}

impl Grid {
    /// The grid of `layout` in `potential`, its cells weighed by `distribution`, its tori built
    /// by `workers` threads. Each torus follows from its launch alone, and the launches and the
    /// masses from the layout in a fixed sequence, so the grid has the same bits with any number
    /// of workers (ADR 0028); the nodes are dealt to the workers in turn, which spreads the costly
    /// orbits, far from the plane, over all of them.
    pub fn build<P: Potential + Sync, D: DistributionFunction + ?Sized>(
        potential: &P,
        distribution: &D,
        layout: Layout,
        workers: usize,
    ) -> Result<Self, GridError> {
        if layout.angular_momentum.count == 0 {
            return Err(GridError::NoSlice);
        }
        if layout.radial.count < 3 || layout.vertical.count < 3 {
            return Err(GridError::TooFewNodes);
        }
        let mut launches = Vec::new();
        let mut steps = Vec::new();
        for slice in 0..layout.angular_momentum.count {
            let angular_momentum = layout.angular_momentum.node(slice);
            let guiding = potential.guiding_radius(angular_momentum);
            let radial_scale = (2.0 / potential.epicyclic_frequency(guiding)).sqrt();
            let vertical_scale = (2.0 * potential.vertical_frequency(guiding)).sqrt();
            steps.push([
                radial_scale * layout.radial.width(),
                vertical_scale * layout.vertical.width(),
            ]);
            for radial in 0..layout.radial.count {
                let radius = guiding - radial_scale * layout.radial.node(radial);
                for vertical in 0..layout.vertical.count {
                    let launch = Launch {
                        radius,
                        angular_momentum,
                        vertical_speed: vertical_scale * layout.vertical.node(vertical),
                    };
                    let placed =
                        radius.is_finite() && radius > 0.0 && launch.vertical_speed.is_finite();
                    if !placed {
                        return Err(GridError::NoLaunch {
                            slice,
                            radial,
                            launch,
                        });
                    }
                    launches.push(launch);
                }
            }
        }
        let tori = build_tori(potential, &launches, workers.max(1))?;
        let mut grid = Self {
            layout,
            nodes: launches
                .into_iter()
                .zip(tori)
                .map(|(launch, torus)| Node {
                    launch,
                    torus,
                    mass: 0.0,
                })
                .collect(),
            steps,
            bounds: Vec::new(),
            model_mass: distribution.mass(),
        };
        let cell = layout.angular_momentum.width();
        for index in 0..grid.nodes.len() {
            let (slice, _, _) = grid.position(index);
            let [radial_step, vertical_step] = grid.steps[slice];
            let actions = grid.nodes[index].torus.actions();
            grid.nodes[index].mass = TAU.powi(3)
                * distribution.value(actions)
                * grid.jacobian(index)
                * radial_step
                * cell
                * vertical_step;
        }
        let masses: Vec<f64> = grid.nodes.iter().map(|node| node.mass).collect();
        grid.bounds = bounds(&masses)?;
        Ok(grid)
    }

    pub const fn layout(&self) -> Layout {
        self.layout
    }

    pub fn nodes(&self) -> &[Node] {
        &self.nodes
    }

    /// The steps ΔR and `Δv_z` of the nodes of `slice`.
    pub fn steps(&self, slice: usize) -> [f64; 2] {
        self.steps[slice]
    }

    /// The index of the node of `slice`, `radial` and `vertical`.
    pub const fn index(&self, slice: usize, radial: usize, vertical: usize) -> usize {
        (slice * self.layout.radial.count + radial) * self.layout.vertical.count + vertical
    }

    /// The slice, radial and vertical indices of the node of `index`.
    pub const fn position(&self, index: usize) -> (usize, usize, usize) {
        let vertical = index % self.layout.vertical.count;
        let rest = index / self.layout.vertical.count;
        (
            rest / self.layout.radial.count,
            rest % self.layout.radial.count,
            vertical,
        )
    }

    /// The mass that the grid represents: the sum of the masses of its cells.
    pub fn mass(&self) -> f64 {
        self.nodes.iter().map(|node| node.mass).sum()
    }

    /// The mass of the component in its distribution function, inside and outside the grid.
    pub const fn model_mass(&self) -> f64 {
        self.model_mass
    }

    /// |det ∂J/∂p| at the node of `index`: `|∂J_r/∂R ∂J_z/∂v_z − ∂J_r/∂v_z ∂J_z/∂R|` at fixed
    /// `L_z`, since the row of `J_φ = L_z` holds a one against `L_z` and zeros elsewhere. R falls
    /// as the radial index grows, so its step is negative.
    fn jacobian(&self, index: usize) -> f64 {
        let (slice, radial, vertical) = self.position(index);
        let [radial_step, vertical_step] = self.steps[slice];
        let along = |values: &dyn Fn(usize, usize) -> f64| {
            let radial_values: Vec<f64> = (0..self.layout.radial.count)
                .map(|j| values(j, vertical))
                .collect();
            let vertical_values: Vec<f64> = (0..self.layout.vertical.count)
                .map(|l| values(radial, l))
                .collect();
            (
                derivative(&radial_values, radial, -radial_step),
                derivative(&vertical_values, vertical, vertical_step),
            )
        };
        let action = |pick: fn(&Torus) -> f64| {
            move |j: usize, l: usize| pick(&self.nodes[self.index(slice, j, l)].torus)
        };
        let (radial_along_radius, radial_along_speed) =
            along(&action(|torus| torus.actions().radial));
        let (vertical_along_radius, vertical_along_speed) =
            along(&action(|torus| torus.actions().vertical));
        (radial_along_radius * vertical_along_speed - radial_along_speed * vertical_along_radius)
            .abs()
    }
}

/// The tori of `launches`, the launch of index i built by the worker i mod `workers`.
fn build_tori<P: Potential + Sync>(
    potential: &P,
    launches: &[Launch],
    workers: usize,
) -> Result<Vec<Torus>, GridError> {
    let mut built: Vec<Option<Result<Torus, BuildError>>> = launches.iter().map(|_| None).collect();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|worker| {
                scope.spawn(move || {
                    launches
                        .iter()
                        .enumerate()
                        .skip(worker)
                        .step_by(workers)
                        .map(|(index, &launch)| {
                            let torus =
                                Torus::build_at_first_reached(potential, launch, &BUILD_TOLERANCES);
                            (index, torus)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for handle in handles {
            let results = handle
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            for (index, torus) in results {
                built[index] = Some(torus);
            }
        }
    });
    launches
        .iter()
        .zip(built)
        .map(|(&launch, torus)| match torus {
            Some(Ok(torus)) => Ok(torus),
            Some(Err(error)) => Err(GridError::NoTorus { launch, error }),
            None => unreachable!("every launch is dealt to a worker"),
        })
        .collect()
}

/// The derivative at `index` of `values` at nodes `step` apart: the central difference inside,
/// the one-sided difference of second order at the ends, `(−3 f₀ + 4 f₁ − f₂)/(2h)`, both exact
/// for a quadratic, as the radial action is in R − `R_g` and the vertical action in `v_z` at the
/// lowest order. The weights follow from the expansions of Taylor of f₁ and f₂ about the node,
/// `f_k = f₀ + k h f′ + (k h)²/2 f″ + O(h³)`, whose terms in f″ cancel in `4 f₁ − f₂`; they are
/// those that the algorithm of Fornberg, 1988, Generation of finite difference formulas on
/// arbitrarily spaced grids, Mathematics of Computation 51, 699,
/// <https://doi.org/10.1090/S0025-5718-1988-0935077-0>, gives at three nodes.
fn derivative(values: &[f64], index: usize, step: f64) -> f64 {
    let last = values.len() - 1;
    let sum = if index == 0 {
        4.0 * values[1] - 3.0 * values[0] - values[2]
    } else if index == last {
        3.0 * values[last] - 4.0 * values[last - 1] + values[last - 2]
    } else {
        values[index + 1] - values[index - 1]
    };
    sum / (2.0 * step)
}

/// What a member draws from its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Draw {
    /// Its node and its angles at the epoch.
    Drawn { node: usize, angles: Angles },
    /// Its node, whose torus lies outside the tolerance of the generator: the member is counted,
    /// not drawn.
    SetAside { node: usize },
}

/// The counts of a population and its masses: the part of POPULATION-4 that the generator gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Report {
    /// The represented members, the ordinals from zero.
    pub represented: u64,
    /// The members drawn on a torus within tolerance.
    pub drawn: u64,
    /// The members whose node holds a torus outside tolerance.
    pub set_aside: u64,
    /// The represented stellar mass, in solar masses: the mass of the cells of the grid, which
    /// the represented members share equally.
    pub represented_mass: f64,
    /// The stellar mass of the component in its distribution function, in solar masses.
    pub model_mass: f64,
    /// The mass of the component outside the grid, the model mass less the represented mass,
    /// in solar masses: set aside in the sense of GALAXY-14, since no member represents it.
    /// Negative where the cells, weighed at their nodes, hold more than the model.
    pub unrepresented_mass: f64,
}

/// The generator of a population on a grid of tori.
#[derive(Clone, Debug)]
pub struct Generator<'a> {
    grid: &'a Grid,
    seed: u64,
    population: u64,
    /// The largest residual of a torus drawn from.
    tolerance: f64,
    /// The rates of the angles of each torus per unit of the date.
    rates: Vec<Angles>,
}

impl<'a> Generator<'a> {
    /// The generator of the population `population` of the universe of `seed` on `grid`, with
    /// `tick`, the unit of the date, in the unit of time of the potential, which draws from the
    /// tori whose residual lies within `tolerance`, at most `DRAW_TOLERANCE`.
    pub fn new(grid: &'a Grid, seed: u64, population: u64, tick: f64, tolerance: f64) -> Self {
        Self {
            grid,
            seed,
            population,
            tolerance: tolerance.min(DRAW_TOLERANCE),
            rates: grid
                .nodes
                .iter()
                .map(|node| node.torus.rates(tick))
                .collect(),
        }
    }

    /// The node and the angles of the member of `ordinal`, from its key alone: the first block
    /// of its draw gives its node from words 0 and 1 and its radial angle from words 2 and 3, the
    /// second its vertical and azimuthal angles.
    pub fn draw(&self, ordinal: u64) -> Draw {
        let member = MemberKey {
            population: self.population,
            ordinal,
        };
        let [first, second, third, fourth] =
            member_draw(self.seed, Purpose::MemberOrbit, member, 0);
        let choice = join(first, second);
        let bounds = &self.grid.bounds;
        let node = bounds
            .partition_point(|&bound| bound <= choice)
            .min(bounds.len() - 1);
        if !self.grid.nodes[node].within(self.tolerance) {
            return Draw::SetAside { node };
        }
        let [fifth, sixth, seventh, eighth] =
            member_draw(self.seed, Purpose::MemberOrbit, member, 1);
        Draw::Drawn {
            node,
            angles: Angles {
                radial: BinaryAngle {
                    units: join(third, fourth),
                },
                vertical: BinaryAngle {
                    units: join(fifth, sixth),
                },
                azimuthal: BinaryAngle {
                    units: join(seventh, eighth),
                },
            },
        }
    }

    /// The position and the velocity of the member of `ordinal` at `date`, or `None` for a
    /// member set aside.
    pub fn motion(&self, ordinal: u64, date: Date) -> Option<PhaseSpacePoint> {
        match self.draw(ordinal) {
            Draw::Drawn { node, angles } => Some(generated_motion(
                &self.grid.nodes[node].torus,
                angles,
                self.rates[node],
                date,
            )),
            Draw::SetAside { .. } => None,
        }
    }

    /// The report of a population of `represented` members, the ordinals from zero.
    pub fn report(&self, represented: u64) -> Report {
        let drawn = (0..represented)
            .filter(|&ordinal| matches!(self.draw(ordinal), Draw::Drawn { .. }))
            .count() as u64;
        let represented_mass = self.grid.mass();
        Report {
            represented,
            drawn,
            set_aside: represented - drawn,
            represented_mass,
            model_mass: self.grid.model_mass,
            unrepresented_mass: self.grid.model_mass - represented_mass,
        }
    }
}

/// The position and the velocity on `torus` at `date` of a member at `initial` angles at the
/// epoch: its angles advance by `rates` per unit of the date in wrapping integers, so a date
/// before the epoch, a negative count, wraps exactly too (ADR 0037, "Angles").
pub fn generated_motion(
    torus: &Torus,
    initial: Angles,
    rates: Angles,
    date: Date,
) -> PhaseSpacePoint {
    torus.evaluate(initial.advanced(rates, date.units.cast_unsigned()))
}

/// The upper bounds of the draws of nodes of `masses`, in 64 bits: the node i is drawn when the
/// draw lies from the bound of the node i − 1 to below its own, so with the share of its mass to
/// about 2⁻⁵³ of the whole, the precision of the quotient of two doubles. The bound of the last
/// node is the largest value, so that every draw falls on a node; the casts saturate, so a share
/// that rounds up to the whole span takes that value too. Refused when the masses cannot share
/// the draws: one negative, infinite or not a number, or a sum that is not a positive finite
/// number, as the sum of no mass.
fn bounds(masses: &[f64]) -> Result<Vec<u64>, GridError> {
    if let Some((node, &mass)) = masses
        .iter()
        .enumerate()
        .find(|(_, mass)| !mass.is_finite() || **mass < 0.0)
    {
        return Err(GridError::NodeMass { node, mass });
    }
    let total: f64 = masses.iter().sum();
    if !total.is_finite() || total <= 0.0 {
        return Err(GridError::NoMass { total });
    }
    let last = masses.len() - 1;
    let mut cumulative = 0.0;
    Ok(masses
        .iter()
        .enumerate()
        .map(|(index, mass)| {
            cumulative += mass;
            if index == last {
                u64::MAX
            } else {
                (cumulative / total * SPAN) as u64
            }
        })
        .collect())
}

/// The 64 bits of two words of a draw, the low word first.
fn join(low: u32, high: u32) -> u64 {
    u64::from(low) | u64::from(high) << 32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::distribution_function::{Equilibrium, ExponentialDisc, THIN_DISC};
    use crate::potential::DiscSpheroidHalo;
    use crate::torus::meridional::Actions;
    use std::collections::BTreeMap;
    use std::f64::consts::PI;
    use std::sync::OnceLock;
    use std::time::Instant;

    /// The grid of the tests, in the potential of Law and Majewski, sized for a build without
    /// optimizations: one slice of 3 × 3 tori, the fewest that differences of second order take
    /// on each axis, at about 2 s each. `L_z` of 1 200 kpc km/s at the node, a guiding radius of
    /// 5.6 kpc, where a torus costs about two thirds of one at 8 kpc; radial actions of the
    /// epicycle up to 16 kpc km/s, about the scale of the middle disc there; vertical actions up
    /// to 0.36 kpc km/s, heights below 0.1 kpc: about half the scale of the young disc, a tenth
    /// of the old. Every torus of this grid reaches `DRAW_TOLERANCE`. With the radial axis up to
    /// 36 kpc km/s, the torus of the last node of a slice at 8.2 kpc reaches it no more, and its
    /// build without optimizations ran for over ten minutes. The measurement
    /// `the_grid_of_the_thin_disc` covers the thin disc.
    const LAYOUT: Layout = Layout {
        angular_momentum: Axis {
            low: 900.0,
            high: 1500.0,
            count: 1,
        },
        radial: Axis {
            low: 0.0,
            high: 4.0,
            count: 3,
        },
        vertical: Axis {
            low: 0.0,
            high: 0.6,
            count: 3,
        },
    };
    /// The workers of the grid of the tests: three, so that its last node comes from a worker
    /// other than the first, and the tests that build it at once share the cores.
    const WORKERS: usize = 3;
    const SEED: u64 = 0x5EED;
    const POPULATION: u64 = 1;
    /// The unit of the date in the tests, 2⁻²⁰ of the unit of time of the potential, a kiloparsec
    /// per kilometre per second, about 0.978 Gyr: about 930 years.
    const TICK: f64 = 1.0 / 1_048_576.0;
    /// A date of the tests: one unit of time of the potential after the epoch.
    const DATE: Date = Date { units: 1 << 20 };

    /// The grid of the tests, built once in a process: nextest runs each test in a process of
    /// its own, so each test of the grid builds it once.
    fn grid() -> &'static (DiscSpheroidHalo, Grid) {
        static GRID: OnceLock<(DiscSpheroidHalo, Grid)> = OnceLock::new();
        GRID.get_or_init(|| {
            let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
            let start = Instant::now();
            let grid = Grid::build(&galaxy, &THIN_DISC, LAYOUT, WORKERS).unwrap();
            println!(
                "the grid of {} tori built in {:.2} s on {WORKERS} workers",
                grid.nodes().len(),
                start.elapsed().as_secs_f64()
            );
            (galaxy, grid)
        })
    }

    /// A tolerance that sets aside about half the tori of the grid, so that the tests take both
    /// paths of a draw: the median of their largest residuals, all within `DRAW_TOLERANCE`.
    fn split(grid: &Grid) -> f64 {
        let mut residuals: Vec<f64> = grid
            .nodes()
            .iter()
            .map(|node| {
                let residual = node.torus.residual();
                residual.position.max(residual.velocity)
            })
            .collect();
        residuals.sort_by(f64::total_cmp);
        residuals[residuals.len() / 2]
    }

    /// The text between `start` and the next `end`.
    fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
        let from = text.find(start).unwrap() + start.len();
        let length = text[from..].find(end).unwrap();
        &text[from..from + length]
    }

    /// CRITERION-GALAXY-6, an inspection of the source of the generator, its tests left out. It
    /// counts as a draw apart any point of the phase space that the generator builds itself, in
    /// any form of the expression of a structure, and any position or velocity set by name: it
    /// builds none, and takes both from one evaluation of a torus. The words of a draw reach only
    /// the choice of a node and the units of three binary angles, and a draw holds no other
    /// number. The mass of a node comes from a distribution function of its actions, a model that
    /// declares its equilibrium: the theorem of Jeans, in the fixed potential that the grid
    /// borrows.
    #[test]
    fn criterion_galaxy_6_the_generator_draws_states_only_together_and_from_a_model_in_equilibrium()
    {
        let source = include_str!("generator.rs");
        let production = source.split("#[cfg(test)]").next().unwrap();
        let constructions = production.matches("PhaseSpacePoint {").count()
            + production.matches("PhaseSpacePoint::").count()
            - production.matches("-> PhaseSpacePoint {").count();
        let fields =
            production.matches("position:").count() + production.matches("velocity:").count();
        println!(
            "points of the phase space that the generator builds: {constructions}; positions or \
             velocities that it sets: {fields}"
        );
        assert_eq!(
            constructions, 0,
            "the generator builds a point of the phase space"
        );
        assert_eq!(fields, 0, "the generator sets a position or a velocity");
        assert_eq!(production.matches(".evaluate(").count(), 1);
        assert_eq!(production.matches("member_draw(").count(), 2);
        assert_eq!(production.matches(" join(").count(), 5);
        assert_eq!(production.matches("choice = join(").count(), 1);
        assert_eq!(production.matches("units: join(").count(), 3);
        let draw = between(production, "pub enum Draw {", "\n}");
        assert!(!draw.contains("f64") && !draw.contains("f32"), "{draw}");
        assert!(production.contains("D: DistributionFunction"));
        assert_eq!(production.matches("distribution.value(").count(), 1);
        assert!(production.contains("distribution.value(actions)"));
        assert!(production.contains("potential: &P,"));
        assert_eq!(
            <[ExponentialDisc; 3] as DistributionFunction>::EQUILIBRIUM,
            Equilibrium::JeansTheorem
        );
    }

    /// The bits of a member: its draw, and its position and velocity at `DATE`.
    type Bits = (Draw, Option<[u64; 6]>);

    fn bits(generator: &Generator<'_>, ordinal: u64) -> Bits {
        let motion = generator.motion(ordinal, DATE).map(|point| {
            let [x, y, z] = point.position;
            let [v_x, v_y, v_z] = point.velocity;
            [x, y, z, v_x, v_y, v_z].map(f64::to_bits)
        });
        (generator.draw(ordinal), motion)
    }

    /// The members of `ordinals`, in their sequence, the member of index i generated by the worker
    /// i mod `workers`.
    fn generate(
        generator: &Generator<'_>,
        ordinals: &[u64],
        workers: usize,
    ) -> BTreeMap<u64, Bits> {
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..workers)
                .map(|worker| {
                    scope.spawn(move || {
                        ordinals
                            .iter()
                            .skip(worker)
                            .step_by(workers)
                            .map(|&ordinal| (ordinal, bits(generator, ordinal)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|handle| handle.join().unwrap())
                .collect()
        })
    }

    /// CRITERION-GALAXY-15, as far as it applies before regions and tiles exist: the members
    /// generated forward, backward and in a shuffled sequence, each on one, two and three
    /// threads, have the bits of the first generation, in their draw and in their state at a
    /// date. The tori under them have the same bits too: the last node of the grid, built by its
    /// third worker, is built again here, on the thread of the test (ADR 0028), and the masses
    /// follow from the tori in a fixed sequence. The members of a tile, and of regions loaded in
    /// a sequence, wait for the tiles of the view.
    #[test]
    fn criterion_galaxy_15_members_keep_their_bits_in_any_sequence_and_on_one_two_and_three_threads()
     {
        const MEMBERS: u64 = 2_000;
        let (galaxy, grid) = grid();
        let node = &grid.nodes()[grid.nodes().len() - 1];
        let alone = Torus::build_at_first_reached(galaxy, node.launch, &BUILD_TOLERANCES).unwrap();
        assert_eq!(alone, node.torus);
        let [one, other] = [alone.actions(), node.torus.actions()]
            .map(|actions| [actions.radial, actions.vertical].map(f64::to_bits));
        assert_eq!(one, other);
        let generator = Generator::new(grid, SEED, POPULATION, TICK, split(grid));
        let forward: Vec<u64> = (0..MEMBERS).collect();
        let backward: Vec<u64> = forward.iter().rev().copied().collect();
        // 7 919 is prime, so i ↦ 7 919 i mod 2 000 is a permutation.
        let shuffled: Vec<u64> = forward.iter().map(|i| i * 7_919 % MEMBERS).collect();
        let first = generate(&generator, &forward, 1);
        let mut differing = 0;
        for ordinals in [&forward, &backward, &shuffled] {
            for workers in [1, 2, 3] {
                let other = generate(&generator, ordinals, workers);
                assert_eq!(other.len(), first.len());
                differing += first
                    .iter()
                    .filter(|(ordinal, bits)| other[ordinal] != **bits)
                    .count();
            }
        }
        println!("members whose bits differ: {differing}");
        assert_eq!(differing, 0);
    }

    /// The derivative at the node `at` of the quadratic through `values` at 0, h and 2h: the
    /// Lagrange basis differentiated.
    fn slope(values: [f64; 3], at: usize, step: f64) -> f64 {
        let x = at as f64 * step;
        let basis = [
            (2.0 * x - 3.0 * step) / (2.0 * step * step),
            (2.0 * step - 2.0 * x) / (step * step),
            (2.0 * x - step) / (2.0 * step * step),
        ];
        basis.iter().zip(values).map(|(b, v)| b * v).sum()
    }

    /// The masses that f(J) |det ∂J/∂p| ΔR `ΔL_z` `Δv_z` gives the nodes, computed here from the
    /// launches and the actions of the tori alone: each derivative from the quadratic through
    /// the three nearest nodes of the slice along its axis.
    fn expected_masses(grid: &Grid) -> Vec<f64> {
        let layout = grid.layout();
        let node = |slice, radial, vertical| &grid.nodes()[grid.index(slice, radial, vertical)];
        let window = |index: usize, count: usize| {
            let first = index.saturating_sub(1).min(count - 3);
            (first, index - first)
        };
        (0..grid.nodes().len())
            .map(|index| {
                let (slice, radial, vertical) = grid.position(index);
                let radial_step = node(slice, 1, 0).launch.radius - node(slice, 0, 0).launch.radius;
                let vertical_step = node(slice, 0, 1).launch.vertical_speed
                    - node(slice, 0, 0).launch.vertical_speed;
                let (first_radial, at_radial) = window(radial, layout.radial.count);
                let (first_vertical, at_vertical) = window(vertical, layout.vertical.count);
                let along_radius = |pick: fn(Actions) -> f64| {
                    let values = [0, 1, 2]
                        .map(|k| pick(node(slice, first_radial + k, vertical).torus.actions()));
                    slope(values, at_radial, radial_step)
                };
                let along_speed = |pick: fn(Actions) -> f64| {
                    let values = [0, 1, 2]
                        .map(|k| pick(node(slice, radial, first_vertical + k).torus.actions()));
                    slope(values, at_vertical, vertical_step)
                };
                let radial_action = |actions: Actions| actions.radial;
                let vertical_action = |actions: Actions| actions.vertical;
                let determinant = along_radius(radial_action) * along_speed(vertical_action)
                    - along_speed(radial_action) * along_radius(vertical_action);
                let actions = grid.nodes()[index].torus.actions();
                (2.0 * PI).powi(3)
                    * THIN_DISC.value(actions)
                    * determinant.abs()
                    * radial_step.abs()
                    * layout.angular_momentum.width()
                    * vertical_step
            })
            .collect()
    }

    /// The nodes of 200 000 members drawn with a fixed seed follow the masses that the
    /// distribution function times the Jacobian gives the cells, computed apart from the grid.
    /// Each count n of a node of probability p lies within 5 standard deviations of the binomial,
    /// |n − N p| ≤ 5 √(N p (1 − p)) + 1, which a true law misses with a probability of about
    /// 6 × 10⁻⁷ a node in the normal approximation of the binomial. The χ² of the nodes expected
    /// to hold at least five members lies below the quantile of 1 − 10⁻⁶ of the law of χ² for
    /// k degrees of freedom, k (1 − 2/(9k) + z √(2/(9k)))³ with z = 4.753, the quantile of the
    /// normal law, in the approximation of Wilson and Hilferty, 1931, The distribution of
    /// chi-square, Proceedings of the National Academy of Sciences 17, 684. Over the nine nodes
    /// of the grid, a true law passes with a probability above 1 − 10⁻⁵. Members on a torus
    /// within tolerance are drawn, the others set aside.
    #[test]
    fn the_drawn_nodes_follow_the_distribution_function_times_the_jacobian() {
        const MEMBERS: u64 = 200_000;
        const NORMAL_QUANTILE: f64 = 4.753;
        let (_, grid) = grid();
        let tolerance = split(grid);
        let generator = Generator::new(grid, SEED, POPULATION, TICK, tolerance);
        let mut counts = vec![0_u64; grid.nodes().len()];
        for ordinal in 0..MEMBERS {
            let (node, drawn) = match generator.draw(ordinal) {
                Draw::Drawn { node, .. } => (node, true),
                Draw::SetAside { node } => (node, false),
            };
            assert_eq!(drawn, grid.nodes()[node].within(tolerance));
            counts[node] += 1;
        }
        let expected = expected_masses(grid);
        let total: f64 = expected.iter().sum();
        let (mut chi_squared, mut degrees, mut worst) = (0.0, 0_u32, 0.0_f64);
        for (index, (count, mass)) in counts.iter().zip(&expected).enumerate() {
            let probability = mass / total;
            let mean = MEMBERS as f64 * probability;
            let deviation = (mean * (1.0 - probability)).sqrt();
            let gap = (*count as f64 - mean).abs();
            println!(
                "node {:?}: {count} members, expected {mean:.1}",
                grid.position(index)
            );
            worst = worst.max((gap - 1.0) / deviation);
            assert!(
                gap <= 5.0 * deviation + 1.0,
                "node {index}: {count} against {mean}"
            );
            if mean >= 5.0 {
                chi_squared += gap * gap / mean;
                degrees += 1;
            }
        }
        let degrees = f64::from(degrees - 1);
        let ninth = 2.0 / (9.0 * degrees);
        let bound = degrees * (1.0 - ninth + NORMAL_QUANTILE * ninth.sqrt()).powi(3);
        println!(
            "χ² {chi_squared:.1} for {degrees} degrees of freedom, bound {bound:.1}, worst node at \
             {worst:.2} standard deviations"
        );
        assert!(chi_squared <= bound, "χ² {chi_squared} above {bound}");
    }

    /// The azimuth of the member at the epoch on `torus`, followed to `DATE` in `STEPS` steps,
    /// each short enough that it turns by less than half a turn, so that the azimuth unwraps.
    fn followed_azimuth(torus: &Torus, rates: Angles) -> f64 {
        const STEPS: i64 = 128;
        let azimuth_at = |units| {
            let point = generated_motion(torus, Angles::default(), rates, Date { units });
            point.position[1].atan2(point.position[0])
        };
        let mut previous = azimuth_at(0);
        let mut azimuth = previous;
        for step in 1..=STEPS {
            let next = azimuth_at(DATE.units * step / STEPS);
            azimuth += (next - previous + PI).rem_euclid(2.0 * PI) - PI;
            previous = next;
        }
        azimuth
    }

    /// Members on nearly circular tori, launched along one radius at their pericentres, advance
    /// in azimuth at the circular frequency `Ω_c = v_c/R` at their guiding radius, which the
    /// gradient of the potential gives, `v_c² = R ∂Φ/∂R`, not the frequencies of the tori: the
    /// spoke winds as the rotation curve shears it, by more than a turn from 4 to 12 kpc in one
    /// unit of time, about 1 Gyr, as the circular frequencies wind it, to within the epicyclic
    /// terms and the bounds at its ends. Each azimuth, followed on its torus and unwrapped, is
    /// the azimuth of the epicycle, `Ω_c t + γ e sin(κ t)` with γ = 2Ω/κ and the amplitude
    /// a = e `R_g` (Binney and Tremaine, Galactic Dynamics, second edition, section 3.2.3), to
    /// the second order in e. There the azimuthal frequency departs from `Ω_c` by about e² `Ω_c`,
    /// as the test of the frequencies near the circular orbit measures, a drift of e² `Ω_c` t;
    /// the radial frequency departs from κ by about e² κ, which moves the epicyclic term by
    /// γ e e² κ t; the terms of the second order that do not grow hold e². The bound is twice
    /// that drift plus the other two, at e = 0.005 from 1 × 10⁻³ to 3 × 10⁻³ rad, below the
    /// epicyclic amplitude γ e, near 7 × 10⁻³ rad: a sign turned in the epicyclic term moves the
    /// azimuth by 2 γ e sin(κ t), beyond the bound at most radii.
    #[test]
    fn a_spoke_of_nearly_circular_tori_turns_at_the_circular_frequency_of_the_potential() {
        const ECCENTRICITY: f64 = 0.005;
        const GUIDING_RADII: [f64; 5] = [4.0, 6.0, 8.0, 10.0, 12.0];
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        let time = DATE.units as f64 * TICK;
        let squared = ECCENTRICITY * ECCENTRICITY;
        let mut followed = Vec::new();
        let mut circular_turns = Vec::new();
        let mut reaches = Vec::new();
        for guiding in GUIDING_RADII {
            let speed = galaxy.circular_speed(guiding);
            let launch = Launch {
                radius: guiding * (1.0 - ECCENTRICITY),
                angular_momentum: guiding * speed,
                vertical_speed: 0.0,
            };
            let torus = Torus::build(&galaxy, launch, DRAW_TOLERANCE).unwrap();
            let rates = torus.rates(TICK);
            let start = generated_motion(&torus, Angles::default(), rates, Date::default());
            assert!(start.position[0] > 0.0 && start.position[1] == 0.0);
            let azimuth = followed_azimuth(&torus, rates);
            let circular = speed / guiding;
            let epicyclic = galaxy.epicyclic_frequency(guiding);
            let amplitude = 2.0 * circular / epicyclic * ECCENTRICITY;
            let epicycle = circular * time + amplitude * (epicyclic * time).sin();
            let gap = azimuth - epicycle;
            let bound = (2.0 * circular + amplitude * epicyclic) * squared * time + squared;
            println!(
                "R_g {guiding} kpc: azimuth {azimuth:.4} rad, Ω_c t {:.4} rad, epicyclic term \
                 {:.2e} rad, gap {gap:.2e} rad, bound {bound:.2e} rad",
                circular * time,
                amplitude * (epicyclic * time).sin()
            );
            assert!(gap.abs() <= bound, "gap {gap} at {guiding} kpc");
            followed.push(azimuth);
            circular_turns.push(circular * time);
            reaches.push(amplitude + bound);
        }
        let last = GUIDING_RADII.len() - 1;
        let wound = followed[0] - followed[last];
        let circular_wound = circular_turns[0] - circular_turns[last];
        println!(
            "the spoke wound by {wound:.4} rad from 4 to 12 kpc, against {circular_wound:.4} rad \
             at the circular frequencies, within {:.2e} rad",
            reaches[0] + reaches[last]
        );
        assert!(wound > 2.0 * PI);
        assert!((wound - circular_wound).abs() <= reaches[0] + reaches[last]);
    }

    /// CRITERION-GALAXY-14, as far as the generator reports now: the counts of the members
    /// represented, drawn and set aside, counted again here from the tolerance of the node of
    /// each member; the represented stellar mass, against the masses of the cells computed here
    /// apart from the grid; the mass of the model, and the mass outside the grid, set aside
    /// since no member represents it. Numerical sources, active targets and displayed points
    /// wait for the gravity of the galaxy and for its view.
    #[test]
    fn criterion_galaxy_14_the_report_gives_the_members_and_the_mass_represented_and_set_aside() {
        const MEMBERS: u64 = 100_000;
        const RELATIVE: f64 = 1e-12;
        let (_, grid) = grid();
        for (index, node) in grid.nodes().iter().enumerate() {
            let actions = node.torus.actions();
            let residual = node.torus.residual();
            println!(
                "node {:?}: R {:.3} kpc, L_z {:.0}, v_z {:.2} | J_r {:.3}, J_z {:.4} | residual \
                 {:.1e}, {:.1e} | mass {:.3e} M☉",
                grid.position(index),
                node.launch.radius,
                node.launch.angular_momentum,
                node.launch.vertical_speed,
                actions.radial,
                actions.vertical,
                residual.position,
                residual.velocity,
                node.mass,
            );
        }
        let tolerance = split(grid);
        let generator = Generator::new(grid, SEED, POPULATION, TICK, tolerance);
        let report = generator.report(MEMBERS);
        let drawn = (0..MEMBERS)
            .filter(|&ordinal| {
                let node = match generator.draw(ordinal) {
                    Draw::Drawn { node, .. } | Draw::SetAside { node } => node,
                };
                grid.nodes()[node].within(tolerance)
            })
            .count() as u64;
        let cells: f64 = expected_masses(grid).iter().sum();
        let model = THIN_DISC.mass();
        println!(
            "{report:?}; {drawn} members on tori within tolerance; the cells hold {cells:.6e} M☉ \
             of the {model:.6e} M☉ of the thin disc"
        );
        assert_eq!(report.represented, MEMBERS);
        assert_eq!(report.drawn, drawn);
        assert_eq!(report.set_aside, MEMBERS - drawn);
        assert!(drawn > 0 && drawn < MEMBERS, "both paths of a draw");
        assert!(
            (report.represented_mass / cells - 1.0).abs() <= RELATIVE,
            "represented {} against {cells}",
            report.represented_mass
        );
        assert_eq!(report.model_mass, model);
        assert!(
            (report.unrepresented_mass - (model - cells)).abs() <= RELATIVE * model,
            "outside {} against {}",
            report.unrepresented_mass,
            model - cells
        );
    }

    /// A grid is refused before any torus when its axis of `L_z` holds no slice, or when a
    /// launch has no place, its radius not a number; the bounds of the draws are refused when
    /// the masses of the cells cannot share them: no mass, masses all zero, one not a number or
    /// negative, or a sum beyond the doubles. Masses that can are shared exactly here.
    #[test]
    fn a_grid_without_slices_launches_or_mass_is_refused() {
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        let no_slice = Layout {
            angular_momentum: Axis {
                count: 0,
                ..LAYOUT.angular_momentum
            },
            ..LAYOUT
        };
        let refused = Grid::build(&galaxy, &THIN_DISC, no_slice, 1);
        assert!(matches!(refused, Err(GridError::NoSlice)), "{refused:?}");
        let nowhere = Layout {
            radial: Axis {
                high: f64::NAN,
                ..LAYOUT.radial
            },
            ..LAYOUT
        };
        let refused = Grid::build(&galaxy, &THIN_DISC, nowhere, 1);
        assert!(
            matches!(
                refused,
                Err(GridError::NoLaunch {
                    slice: 0,
                    radial: 0,
                    ..
                })
            ),
            "{refused:?}"
        );
        let empty: &[f64] = &[];
        for masses in [empty, &[0.0; 3][..], &[f64::MAX, f64::MAX][..]] {
            let refused = bounds(masses);
            assert!(
                matches!(refused, Err(GridError::NoMass { .. })),
                "{refused:?}"
            );
        }
        for masses in [
            [1.0, f64::NAN, 1.0],
            [1.0, -1.0, 1.0],
            [1.0, f64::INFINITY, 1.0],
        ] {
            let refused = bounds(&masses);
            assert!(
                matches!(refused, Err(GridError::NodeMass { node: 1, .. })),
                "{refused:?}"
            );
        }
        assert_eq!(
            bounds(&[1.0, 1.0, 2.0]).unwrap(),
            [1 << 62, 1 << 63, u64::MAX]
        );
    }

    /// The grid of the thin disc: run in release, alone, `cargo test --release -p
    /// simulation-domain the_grid_of_the_thin_disc -- --ignored --nocapture`. `L_z` from 300 to
    /// 2 700 kpc km/s, guiding radii from about 2.7 to 11 kpc, which hold most of the mass of the
    /// thin disc, f falling as `J_φ exp(−J_φ/J_φ0)`; radial actions of the epicycle up to 100
    /// kpc km/s, four to ten times the scales of table 3 times their gradients; vertical actions
    /// of the oscillation up to 2.25 kpc km/s, three and a half scales of the young disc but half
    /// a scale of the old. With vertical actions up to 25 kpc km/s, five scales of the old disc,
    /// the build stopped after 220 s on the launch R 1.70 kpc, `L_z` 600, `v_z` 79 km/s, whose
    /// orbit has no torus at any tolerance of the ladder: the tori of ADR 0037 do not reach the
    /// vertical actions of the old disc. It prints its build time, the error of a launch without
    /// a torus, or its tori and its report.
    #[test]
    #[ignore = "a measurement, to run in release"]
    fn the_grid_of_the_thin_disc() {
        const THIN_DISC_LAYOUT: Layout = Layout {
            angular_momentum: Axis {
                low: 300.0,
                high: 2700.0,
                count: 4,
            },
            radial: Axis {
                low: 0.0,
                high: 10.0,
                count: 3,
            },
            vertical: Axis {
                low: 0.0,
                high: 1.5,
                count: 3,
            },
        };
        const MEASUREMENT_WORKERS: usize = 6;
        let galaxy = DiscSpheroidHalo::law_and_majewski_2010();
        let start = Instant::now();
        let built = Grid::build(&galaxy, &THIN_DISC, THIN_DISC_LAYOUT, MEASUREMENT_WORKERS);
        println!(
            "the grid built or refused in {:.1} s on {MEASUREMENT_WORKERS} workers",
            start.elapsed().as_secs_f64()
        );
        let grid = match built {
            Ok(grid) => grid,
            Err(error) => {
                println!("{error:?}");
                return;
            }
        };
        for (index, node) in grid.nodes().iter().enumerate() {
            let actions = node.torus.actions();
            let residual = node.torus.residual();
            println!(
                "node {:?}: R {:.3} kpc, L_z {:.0}, v_z {:.2} | J_r {:.3}, J_z {:.4} | residual \
                 {:.1e}, {:.1e} | mass {:.3e} M☉",
                grid.position(index),
                node.launch.radius,
                node.launch.angular_momentum,
                node.launch.vertical_speed,
                actions.radial,
                actions.vertical,
                residual.position,
                residual.velocity,
                node.mass,
            );
        }
        let report = Generator::new(&grid, SEED, POPULATION, TICK, DRAW_TOLERANCE).report(100_000);
        println!(
            "{report:?}; the grid represents {:.4e} M☉ of the {:.4e} M☉ of the thin disc",
            report.represented_mass,
            THIN_DISC.mass()
        );
    }
}
