//! Gravity between the bodies of a frame: the reference model of GRAVITY-1 in binary64; the
//! kernel of the stored state, each pair in binary64 from the separations of the keys; and the
//! kernel in binary32, each pair in binary32 and sums in binary64, kept for the frames of a galaxy
//! and measured beside the other by CRITERION-ARCHITECTURE-21.
//!
//! All three sum aᵢ = Σ_{j≠i} μⱼ (rⱼ − rᵢ)/|rⱼ − rᵢ|³ over every other body, with no smoothing
//! (GRAVITY-1), from the mass parameters alone: G enters no formula (ADR 0038). The reference model
//! takes positions in metres in binary64; it is the reference in binary64 of ROUNDING-4, and shares
//! with the kernel of the stored state its precision but not its loop over the pairs nor its
//! separations, which come from the keys (COMPARISON-7).
//!
//! The kernel of the stored state takes each separation from the keys in integers, in edges
//! (CELL-2), then in metres through one product by the edge, and each mass parameter in m³ s⁻²,
//! both exact. Each pair gives its pull in binary64, which each body sums in binary64. On an orbit
//! of eccentricity 0.6, pulls in binary32 made the error of phase grow as t^1.6, so that over a
//! century of the Moon it may reach TOLERANCE-PHASE, and pulls in binary64 kept it seventy times
//! smaller after 100 orbits (CRITERION-ARCHITECTURE-21).
//!
//! The kernel in binary32 works in the units of the frame, where binary32 neither overflows nor
//! loses the bits of a difference. Each separation comes from the keys in integers, in edges
//! (CELL-2), and only then becomes binary32. Each mass parameter takes edges³ s⁻² through the
//! power of two edge⁻³, exactly, or the kernel refuses the group. The separations of a frame stay below 2²¹ √3 edges, so r³ stays below
//! 2⁶⁶, far inside binary32, whose largest number is about 2¹²⁸. Each pair gives its pull in
//! binary32, which each body sums in binary64 (ROUNDING-3), and the sum returns to m s⁻² through
//! one product by the edge. A product by a power of two is exact while its result stays normal.
//! Rust contracts no product and sum into a fused multiply-add on its own, so every operation
//! rounds as written: <https://doc.rust-lang.org/std/primitive.f32.html#method.mul_add>.
//!
//! The pulls of one pair differ from equal and opposite by their rounding, about 2⁻²⁴ of each
//! pull in binary32 and 2⁻⁵³ in binary64, and the momentum of the group drifts by as much at each
//! step. Each kernel restores it in binary64 and in O(N): it subtracts from every acceleration the
//! mean of the accelerations weighted by the mass parameters, Σⱼ μⱼ aⱼ / Σⱼ μⱼ. A group whose mass
//! parameters sum to zero has no barycentre (SAMPLING-4), and keeps its accelerations.
//!
//! The kernels and the choice of the step use only operations that IEEE 754 rounds correctly, +, −,
//! ×, ÷ and the square root, so the same inputs give the same bits wherever the program runs
//! (ADR 0028). Rust guarantees the rounding of `sqrt`, and leaves that of `powi`, `powf` and
//! `cbrt` unspecified: <https://doc.rust-lang.org/std/primitive.f64.html>.

use crate::bodies::Bodies;
use crate::reference_frame::{Position, ReferenceFrame, power_of_two};
use shared_kernel::MassParameter;

/// The accelerations of the reference model, GRAVITY-1 in binary64: `positions` in metres,
/// `mass_parameters` in m³ s⁻², each body pulled by every other one, in m s⁻². Two bodies at one
/// position have no defined pull; collision merges them first (COLLISION-1).
pub fn reference_accelerations(positions: &[[f64; 3]], mass_parameters: &[f64]) -> Vec<[f64; 3]> {
    positions
        .iter()
        .enumerate()
        .map(|(index, here)| {
            let mut sum = [0.0; 3];
            for (other, (there, mass_parameter)) in
                positions.iter().zip(mass_parameters).enumerate()
            {
                if other == index {
                    continue;
                }
                let vector = [0, 1, 2].map(|axis| there[axis] - here[axis]);
                let square = vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2];
                let cube = square * square.sqrt();
                for (total, component) in sum.iter_mut().zip(vector) {
                    *total += mass_parameter * component / cube;
                }
            }
            sum
        })
        .collect()
}

/// `mass_parameter` in edges³ s⁻² for a leaf edge of 2^`leaf_edge_exponent` m, in binary32: μ times
/// 2^(−3 × `leaf_edge_exponent`), exact, or `None` where the product would leave the normal
/// binary32 numbers. Zero stays zero.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the frames of a galaxy, which come later, evaluate in binary32"
    )
)]
pub(crate) fn mass_parameter_in_edges(
    mass_parameter: MassParameter,
    leaf_edge_exponent: i32,
) -> Option<f32> {
    let value = mass_parameter.cubic_metres_per_square_second();
    if value.to_bits() == 0 {
        return Some(0.0);
    }
    // A frame accepts no edge below 2⁻¹⁰²², so the product stays within i32.
    let exponent = -3 * leaf_edge_exponent;
    if !(f64::MIN_EXP - 1..f64::MAX_EXP).contains(&exponent) {
        return None;
    }
    let scaled = f64::from(value) * power_of_two(exponent);
    let narrowed = scaled as f32;
    (narrowed.is_normal() && f64::from(narrowed) == scaled).then_some(narrowed)
}

/// The accelerations of the kernel of the state in m s⁻², before the correction of momentum:
/// `positions` in `frame`, `mass_parameters` in m³ s⁻², each separation read through
/// `separation`, whose shipped form is `ReferenceFrame::separation`, in edges, then in metres
/// through the edge, exact. Each pair in binary64. The pairs follow one fixed sequence, so the
/// sums do not depend on the schedule (ADR 0028).
pub(crate) fn kernel_accelerations(
    frame: &ReferenceFrame,
    positions: &[Position],
    mass_parameters: &[f64],
    separation: impl Fn(&ReferenceFrame, Position, Position) -> [f64; 3],
) -> Vec<[f64; 3]> {
    let edge = frame.leaf_edge();
    let mut sums = vec![[0.0_f64; 3]; positions.len()];
    for one in 0..positions.len() {
        for other in one + 1..positions.len() {
            let vector =
                separation(frame, positions[other], positions[one]).map(|edges| edges * edge);
            let square = vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2];
            let cube = square * square.sqrt();
            let towards_other = mass_parameters[other] / cube;
            let towards_one = mass_parameters[one] / cube;
            for (axis, component) in vector.into_iter().enumerate() {
                sums[one][axis] += component * towards_other;
                sums[other][axis] -= component * towards_one;
            }
        }
    }
    sums
}

/// A mass parameter that the units of a frame, edges³ s⁻², would take out of the normal binary32
/// numbers: the index of its body among those that the kernel in binary32 received.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the frames of a galaxy, which come later, evaluate in binary32"
    )
)]
pub(crate) struct MassParameterBeyondTheFrame(pub(crate) usize);

/// The accelerations of the kernel in binary32 in m s⁻², before the correction of momentum, for
/// the frames of a galaxy and for the measurements of CRITERION-ARCHITECTURE-21: `positions` in
/// `frame`, `mass_parameters` in m³ s⁻², each separation read through `separation`. Each pull of
/// a pair in binary32, each sum in binary64. The pairs follow one fixed sequence, so the sums do
/// not depend on the schedule (ADR 0028).
///
/// The precondition of the kernel: each mass parameter takes in the units of the frame, edges³
/// s⁻², a normal binary32 or zero, exactly (`mass_parameter_in_edges`). The kernel checks it, and
/// refuses the group with the first body that breaks it. A check in debug builds alone would not
/// do: the condition depends on the bodies and on the edge of their frame, not on the program,
/// and the columns hold any mass parameter. The smallest body that matters weighs a few grams:
/// one gram, about 6.7 × 10⁻¹⁴ m³ s⁻², stays a thousand times above the least that a frame of
/// 2²⁴ m, the largest of CELL-3, keeps normal, 2⁻⁵⁴ m³ s⁻², about 0.83 mg. A large mass parameter
/// in a frame of a small edge leaves it from above: the Sun beyond 2¹²⁸ edges³ s⁻² in a frame of
/// 2⁻²¹ m. A release build must then refuse the group as a debug build does, not compute with a
/// mass parameter rounded, subnormal or infinite.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "the frames of a galaxy, which come later, evaluate in binary32"
    )
)]
pub(crate) fn binary32_kernel_accelerations(
    frame: &ReferenceFrame,
    positions: &[Position],
    mass_parameters: &[MassParameter],
    separation: impl Fn(&ReferenceFrame, Position, Position) -> [f64; 3],
) -> Result<Vec<[f64; 3]>, MassParameterBeyondTheFrame> {
    let exponent = frame.leaf_edge_exponent();
    let mass_parameters = mass_parameters
        .iter()
        .enumerate()
        .map(|(index, each)| {
            mass_parameter_in_edges(*each, exponent).ok_or(MassParameterBeyondTheFrame(index))
        })
        .collect::<Result<Vec<f32>, _>>()?;
    let mut sums = vec![[0.0_f64; 3]; positions.len()];
    for one in 0..positions.len() {
        for other in one + 1..positions.len() {
            // Converted to binary32 only once the keys have subtracted (CELL-2).
            let vector =
                separation(frame, positions[other], positions[one]).map(|edges| edges as f32);
            let square = vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2];
            let cube = square * square.sqrt();
            let towards_other = mass_parameters[other] / cube;
            let towards_one = mass_parameters[one] / cube;
            for (axis, component) in vector.into_iter().enumerate() {
                sums[one][axis] += f64::from(component * towards_other);
                sums[other][axis] -= f64::from(component * towards_one);
            }
        }
    }
    let edge = frame.leaf_edge();
    Ok(sums
        .into_iter()
        .map(|sum| sum.map(|edges_per_square_second| edges_per_square_second * edge))
        .collect())
}

/// Subtracts from each of `accelerations` their mean weighted by `mass_parameters`, in binary64,
/// so that Σ μᵢ aᵢ vanishes within its rounding and the kicks keep the momentum of the group. A
/// group whose mass parameters sum to zero has no barycentre (SAMPLING-4): its accelerations stay.
pub fn correct_momentum(accelerations: &mut [[f64; 3]], mass_parameters: &[MassParameter]) {
    let weights: Vec<f64> = mass_parameters
        .iter()
        .map(|mass_parameter| f64::from(mass_parameter.cubic_metres_per_square_second()))
        .collect();
    let total: f64 = weights.iter().sum();
    if total == 0.0 {
        return;
    }
    let mut weighted = [0.0; 3];
    for (acceleration, weight) in accelerations.iter().zip(&weights) {
        for (sum, component) in weighted.iter_mut().zip(acceleration) {
            *sum += weight * component;
        }
    }
    let mean = weighted.map(|sum| sum / total);
    for acceleration in accelerations {
        for (component, shift) in acceleration.iter_mut().zip(mean) {
            *component -= shift;
        }
    }
}

/// The shortest dynamical time of the pairs of `bodies`, the least √(r³ / (μᵢ + μⱼ)), in seconds,
/// from their separations in metres from the keys (CELL-2), or `None` without a pair that pulls.
pub fn shortest_dynamical_time(bodies: &Bodies) -> Option<f64> {
    let frame = bodies.frame();
    let positions = bodies.positions();
    let mass_parameters: Vec<f64> = bodies
        .mass_parameters()
        .iter()
        .map(|mass_parameter| f64::from(mass_parameter.cubic_metres_per_square_second()))
        .collect();
    let mut shortest: Option<f64> = None;
    for one in 0..positions.len() {
        for other in one + 1..positions.len() {
            let pull = mass_parameters[one] + mass_parameters[other];
            if pull == 0.0 {
                continue;
            }
            let vector = frame.difference_in_metres(positions[other], positions[one]);
            let square = vector[0] * vector[0] + vector[1] * vector[1] + vector[2] * vector[2];
            let time = (square * square.sqrt() / pull).sqrt();
            shortest = Some(shortest.map_or(time, |least| least.min(time)));
        }
    }
    shortest
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bodies::Body;
    use crate::random::philox_4x32_10;
    use crate::reference_frame::{CELLS_PER_AXIS, CellKey, ORIGIN_INDEX};
    use shared_kernel::PersistentIdentifier;

    /// The step of binary32 at 1: 2⁻²³.
    const EPSILON: f64 = f32::EPSILON as f64;

    fn body(number: u64, indices: [u32; 3], offset: [f32; 3], mass_parameter: f32) -> Body {
        Body {
            identifier: PersistentIdentifier { number },
            position: Position::new(CellKey::from_indices(indices).unwrap(), offset).unwrap(),
            velocity: [0.0; 3],
            mass_parameter: MassParameter::new(mass_parameter).unwrap(),
        }
    }

    /// Positions in metres from the origin of the frame. The edge is a power of two, so a
    /// position is exact when its index from the origin and its offset fit within the 53 bits of
    /// binary64 together: always for an offset of zero or of at least 2⁻⁹ edge, since the index
    /// from the origin reaches at most 2²⁰ and the offset keeps 24 bits below its leading one. A
    /// smaller offset in a cell far from the origin rounds, by at most half a step of binary64 at
    /// that distance, 2⁻³³ edge at 2²⁰ edges.
    fn metres(bodies: &Bodies) -> Vec<[f64; 3]> {
        let edge = bodies.frame().leaf_edge();
        bodies
            .positions()
            .iter()
            .map(|position| {
                let indices = position.key().indices();
                std::array::from_fn(|axis| {
                    (f64::from(indices[axis]) - f64::from(ORIGIN_INDEX)
                        + f64::from(position.offset()[axis]))
                        * edge
                })
            })
            .collect()
    }

    fn mass_parameters(bodies: &Bodies) -> Vec<f64> {
        bodies
            .mass_parameters()
            .iter()
            .map(|each| f64::from(each.cubic_metres_per_square_second()))
            .collect()
    }

    /// The sum of the magnitudes of the pulls on each body, Σⱼ μⱼ / rᵢⱼ², in binary64: the scale of
    /// the rounding of its acceleration, which no cancellation between pulls reduces.
    fn pull_scales(positions: &[[f64; 3]], mass_parameters: &[f64]) -> Vec<f64> {
        positions
            .iter()
            .enumerate()
            .map(|(index, here)| {
                positions
                    .iter()
                    .zip(mass_parameters)
                    .enumerate()
                    .filter(|(other, _)| *other != index)
                    .map(|(_, (there, mass_parameter))| {
                        let square: f64 =
                            (0..3).map(|axis| (there[axis] - here[axis]).powi(2)).sum();
                        mass_parameter / square
                    })
                    .sum()
            })
            .collect()
    }

    /// A cloud of bodies in a frame of edge 2²⁰ m, at `corner` cells plus up to 4 095 cells on each
    /// axis, with mass parameters from 10¹⁰ to 10²⁰ m³ s⁻², from the words of Philox.
    fn cloud(count: u64, corner: u32) -> Bodies {
        let frame = ReferenceFrame::new(20).unwrap();
        let bodies = (0..count).map(|number| {
            let words = philox_4x32_10([number as u32, 0, 0, 0], [13, 17]);
            let unit = |word: u32| f64::from(word) / f64::from(u32::MAX);
            body(
                number,
                [0, 1, 2].map(|axis| corner + (words[axis] & 0xFFF)),
                [0, 1, 2].map(|axis| (unit(words[(axis + 1) % 4]) * 0.999) as f32),
                (10.0_f64.powf(10.0 + 10.0 * unit(words[3]))) as f32,
            )
        });
        Bodies::new(frame, bodies).unwrap()
    }

    /// Two bodies 5 edges of 8 m apart, along (3, 4, 0): `μ_A` = 125 and `μ_B` = 250 edges³ s⁻²,
    /// so `a_A` = 250 (3, 4, 0)/125 = (6, 8, 0) and `a_B` = −(3, 4, 0) edges s⁻², times 8 m. Each
    /// operation is exact in binary32 and in binary64, so both kernels give the analytic value, and
    /// the pulls already balance their momentum.
    #[test]
    fn two_bodies_pull_each_other_by_the_analytic_acceleration() {
        let frame = ReferenceFrame::new(3).unwrap();
        let cubic_edge = 512.0;
        let origin = ORIGIN_INDEX;
        let bodies = [
            body(1, [origin; 3], [0.5; 3], 125.0 * cubic_edge),
            body(
                2,
                [origin + 3, origin + 4, origin],
                [0.5; 3],
                250.0 * cubic_edge,
            ),
        ];
        let bodies = Bodies::new(frame, bodies).unwrap();
        let accelerations = bodies.accelerations();
        let by_identifier = |number: u64| {
            let index = bodies
                .identifiers()
                .iter()
                .position(|identifier| identifier.number == number)
                .unwrap();
            accelerations[index]
        };
        assert_eq!(by_identifier(1), [48.0, 64.0, 0.0]);
        assert_eq!(by_identifier(2), [-24.0, -32.0, 0.0]);
        let reference = reference_accelerations(&metres(&bodies), &mass_parameters(&bodies));
        assert_eq!(accelerations, reference);
        assert_eq!(bodies.binary32_accelerations(), Ok(reference));
    }

    /// `value` as the sum of two binary64 of 26 bits each at most: Veltkamp's split, through
    /// 2²⁷ + 1 (Dekker, 1971, A floating-point technique for extending the available precision,
    /// <https://doi.org/10.1007/BF01397083>).
    fn split(value: f64) -> (f64, f64) {
        let scaled = 134_217_729.0 * value;
        let high = scaled - (scaled - value);
        (high, value - high)
    }

    /// The product of `one` and `other` as two binary64 whose sum is exact, without a fused
    /// multiply-add, whose rounding Rust leaves to the target: Dekker's product (Dekker, 1971).
    fn exact_product(one: f64, other: f64) -> [f64; 2] {
        let product = one * other;
        let ((one_high, one_low), (other_high, other_low)) = (split(one), split(other));
        let error =
            ((one_high * other_high - product) + one_high * other_low + one_low * other_high)
                + one_low * other_low;
        [product, error]
    }

    /// The sum of `terms` kept exact in partials that do not overlap, then rounded: Shewchuk,
    /// 1997, Adaptive precision floating-point arithmetic and fast robust geometric predicates,
    /// <https://doi.org/10.1007/PL00009321>.
    fn exact_sum(terms: impl IntoIterator<Item = f64>) -> f64 {
        let mut partials: Vec<f64> = Vec::new();
        for term in terms {
            let mut sum = term;
            let mut kept = 0;
            for index in 0..partials.len() {
                let mut other = partials[index];
                if sum.abs() < other.abs() {
                    std::mem::swap(&mut sum, &mut other);
                }
                let high = sum + other;
                let low = other - (high - sum);
                if low != 0.0 {
                    partials[kept] = low;
                    kept += 1;
                }
                sum = high;
            }
            partials.truncate(kept);
            partials.push(sum);
        }
        partials.iter().sum()
    }

    /// |Σ μᵢ aᵢ| / Σ μᵢ |aᵢ|, the sum taken exactly, so that it measures the accelerations and
    /// not the rounding of the measurement, which in binary64 would be as large.
    fn imbalance(accelerations: &[[f64; 3]], weights: &[f64]) -> f64 {
        let length = |vector: [f64; 3]| vector.iter().map(|each| each * each).sum::<f64>().sqrt();
        let scale: f64 = accelerations
            .iter()
            .zip(weights)
            .map(|(acceleration, weight)| weight * length(*acceleration))
            .sum();
        let sum: [f64; 3] = std::array::from_fn(|axis| {
            exact_sum(
                accelerations
                    .iter()
                    .zip(weights)
                    .flat_map(|(acceleration, weight)| exact_product(*weight, acceleration[axis])),
            )
        });
        length(sum) / scale
    }

    /// The pulls of the kernel in binary32 leave Σ μᵢ aᵢ at the size of their rounding, about
    /// 2⁻²⁴ of Σ μᵢ |aᵢ|; the correction brings it to the rounding of binary64, within 2⁻⁵² times
    /// a few.
    #[test]
    fn the_momentum_correction_leaves_the_weighted_sum_of_the_accelerations_at_zero() {
        let bodies = cloud(64, ORIGIN_INDEX);
        let raw = binary32_kernel_accelerations(
            &bodies.frame(),
            &bodies.positions(),
            bodies.mass_parameters(),
            ReferenceFrame::separation,
        )
        .unwrap();
        let mut corrected = raw.clone();
        correct_momentum(&mut corrected, bodies.mass_parameters());
        assert_eq!(bodies.binary32_accelerations(), Ok(corrected.clone()));
        let weights = mass_parameters(&bodies);
        let (before, after) = (imbalance(&raw, &weights), imbalance(&corrected, &weights));
        println!("|Σ μ a| / Σ μ |a|: {before:.3e} before the correction, {after:.3e} after it");
        assert!(
            before > 1e-12,
            "the binary32 pulls balanced on their own: {before:e}"
        );
        assert!(after <= 4.0 * f64::EPSILON, "{after:e}");
    }

    /// The kernel of the state applies the correction of momentum to its pulls in binary64: its
    /// accelerations are those of `kernel_accelerations` corrected, and differ from them, on a
    /// cloud whose mass parameters span ten orders of magnitude. The pulls in binary64 already
    /// leave Σ μᵢ aᵢ at the rounding of binary64, and the correction leaves it there too, so
    /// within 2⁻⁵¹ of Σ μᵢ |aᵢ| before and after: printed, not compared, since the rounding of
    /// binary64 does not order them on every cloud.
    #[test]
    fn the_kernel_of_the_state_corrects_the_momentum_of_its_pulls() {
        let bodies = cloud(64, ORIGIN_INDEX);
        let weights = mass_parameters(&bodies);
        let raw = kernel_accelerations(
            &bodies.frame(),
            &bodies.positions(),
            &weights,
            ReferenceFrame::separation,
        );
        let mut corrected = raw.clone();
        correct_momentum(&mut corrected, bodies.mass_parameters());
        let shipped = bodies.accelerations();
        let (before, after) = (imbalance(&raw, &weights), imbalance(&shipped, &weights));
        println!("|Σ μ a| / Σ μ |a|: {before:.3e} before the correction, {after:.3e} after it");
        assert_eq!(shipped, corrected);
        assert_ne!(shipped, raw, "the correction changed no acceleration");
        assert!(before <= 4.0 * f64::EPSILON, "{before:e}");
        assert!(after <= 4.0 * f64::EPSILON, "{after:e}");
    }

    /// A group whose mass parameters sum to zero has no barycentre: the correction leaves its
    /// accelerations as they are, with no division by zero, and its bodies pull nothing.
    #[test]
    fn a_group_without_mass_keeps_its_accelerations() {
        let mut accelerations = vec![[1.0, -2.0, 0.5], [0.25, 0.0, -3.0]];
        let before = accelerations.clone();
        correct_momentum(&mut accelerations, &[MassParameter::ZERO; 2]);
        assert_eq!(accelerations, before);
        let frame = ReferenceFrame::new(0).unwrap();
        let bodies = [
            body(1, [1, 1, 1], [0.5; 3], 0.0),
            body(2, [3, 1, 2], [0.5; 3], 0.0),
        ];
        let bodies = Bodies::new(frame, bodies).unwrap();
        assert_eq!(bodies.accelerations(), vec![[0.0; 3]; 2]);
        assert_eq!(shortest_dynamical_time(&bodies), None);
    }

    /// ROUNDING-4 on the kernels: at the far corner of a frame of edge 2²⁰ m, where an absolute
    /// coordinate in binary32 would keep a step of 2⁻³ edge, the kernel in binary32 agrees with the
    /// reference model within 8 × 2⁻²⁴ of the sum of the magnitudes of the pulls on each body,
    /// before and after the correction of momentum, and differs from it: it does compute in
    /// binary32. The kernel of the state agrees within 16 × 2⁻⁵², the rounding of binary64.
    #[test]
    fn the_kernels_agree_with_the_reference_in_binary64_at_the_corner_of_a_frame() {
        let bodies = cloud(32, CELLS_PER_AXIS - 4_096);
        let positions = metres(&bodies);
        let weights = mass_parameters(&bodies);
        let reference = reference_accelerations(&positions, &weights);
        let scales = pull_scales(&positions, &weights);
        let raw = binary32_kernel_accelerations(
            &bodies.frame(),
            &bodies.positions(),
            bodies.mass_parameters(),
            ReferenceFrame::separation,
        )
        .unwrap();
        let largest = |accelerations: &[[f64; 3]]| {
            accelerations
                .iter()
                .zip(&reference)
                .zip(&scales)
                .map(|((kernel, reference), scale)| {
                    (0..3)
                        .map(|axis| (kernel[axis] - reference[axis]).abs())
                        .fold(0.0, f64::max)
                        / scale
                })
                .fold(0.0, f64::max)
        };
        let after = largest(&bodies.binary32_accelerations().unwrap());
        let before = largest(&raw);
        let shipped = largest(&bodies.accelerations());
        println!(
            "largest deviation from the reference, relative to the sum of the pulls: kernel in \
             binary32 {before:.3e} before the correction, {after:.3e} after it, against {:.3e}; \
             kernel of the state {shipped:.3e}, against {:.3e}",
            4.0 * EPSILON,
            16.0 * f64::EPSILON
        );
        assert!(before <= 4.0 * EPSILON && after <= 4.0 * EPSILON);
        assert!(shipped <= 16.0 * f64::EPSILON);
        assert!(before > 0.0, "compared with itself");
    }

    /// The columns hold any mass parameter, and the kernel of the state pulls with it; the kernel
    /// in binary32 refuses a group with a mass parameter that the units of the frame would take
    /// out of the normal binary32 numbers, naming its body. The Sun in a frame of edge 2⁻²¹ m
    /// would need about 2¹³⁰ edges³ s⁻², beyond binary32. An object of one gram, G × 1 g, about
    /// 6.7 × 10⁻¹⁴ m³ s⁻², the least body that matters, passes in a frame of edge 2²⁴ m, the
    /// largest of CELL-3, where it takes about 2⁻¹¹⁶ edges³ s⁻², above the least normal 2⁻¹²⁶.
    #[test]
    fn the_kernel_in_binary32_refuses_a_mass_parameter_beyond_the_units_of_its_frame() {
        let sun = body(9, [1, 1, 1], [0.5; 3], 1.327_124_4e20);
        let gram = body(10, [3, 1, 1], [0.5; 3], 6.674_3e-14);
        let earth = body(11, [5, 1, 1], [0.5; 3], 3.986_004e14);
        for (exponent, bodies, beyond) in [
            (-21, [sun, earth], Some(sun)),
            (-20, [sun, earth], None),
            (24, [gram, earth], None),
        ] {
            let bodies = Bodies::new(ReferenceFrame::new(exponent).unwrap(), bodies).unwrap();
            // The bodies lie along the axis x, so each pulls the other along it alone.
            assert!(
                bodies.accelerations().iter().all(|acceleration| {
                    acceleration.iter().all(|component| component.is_finite())
                        && acceleration[0] != 0.0
                }),
                "{exponent}"
            );
            match beyond {
                Some(body) => assert_eq!(
                    bodies.binary32_accelerations(),
                    Err(body.identifier),
                    "{exponent}"
                ),
                None => assert!(bodies.binary32_accelerations().is_ok(), "{exponent}"),
            }
        }
    }

    /// The kernel reads every separation, one per pair, through the function that it receives,
    /// with the frame of the bodies, its placement included: the seam that a test of translation
    /// replaces with a path through absolute coordinates.
    #[test]
    fn the_kernel_reads_every_separation_through_the_frame() {
        let parent = Position::new(CellKey::from_indices([7, 8, 9]).unwrap(), [0.25; 3]).unwrap();
        let bodies = cloud(10, ORIGIN_INDEX);
        let placed = Bodies::new(
            bodies.frame().placed_at(parent),
            (0..bodies.len()).map(|index| bodies.body(index).unwrap()),
        )
        .unwrap();
        let calls = std::cell::Cell::new(0);
        let counted = placed.accelerations_with(|frame, from, to| {
            assert_eq!(frame.placement(), Some(parent));
            calls.set(calls.get() + 1);
            frame.separation(from, to)
        });
        assert_eq!(calls.get(), 10 * 9 / 2);
        assert_eq!(counted, placed.accelerations());
        assert_eq!(counted, bodies.accelerations());
    }

    #[test]
    fn a_mass_parameter_takes_the_units_of_the_frame_exactly_or_not_at_all() {
        let sun = MassParameter::new(1.327_124_4e20).unwrap();
        let scaled = mass_parameter_in_edges(sun, 20).unwrap();
        assert_eq!(
            f64::from(scaled),
            f64::from(sun.cubic_metres_per_square_second()) / 2.0_f64.powi(60)
        );
        assert_eq!(mass_parameter_in_edges(MassParameter::ZERO, 20), Some(0.0));
        // The Sun, about 2⁶⁷ m³ s⁻², in a frame of edge 2⁻²¹ m: about 2¹³⁰, beyond binary32.
        assert_eq!(mass_parameter_in_edges(sun, -21), None);
        assert!(mass_parameter_in_edges(sun, -20).is_some());
        // In a frame of edge 2²⁴ m, 2⁻⁵⁴ m³ s⁻² takes the least normal binary32, 2⁻¹²⁶ edges³ s⁻²,
        // and half of it falls below.
        let least = MassParameter::new(2.0_f32.powi(-54)).unwrap();
        let half = MassParameter::new(2.0_f32.powi(-55)).unwrap();
        assert_eq!(mass_parameter_in_edges(least, 24), Some(f32::MIN_POSITIVE));
        assert_eq!(mass_parameter_in_edges(half, 24), None);
    }
}
