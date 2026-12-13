//! The memory of the state at 300 million bodies, with the velocities in binary32
//! (36 bytes, ADR 0030) and in binary64 (48 bytes).

fn main() {
    let gibibyte = f64::from(1 << 30);
    println!("# Memory of the state, 300 million bodies");
    for (label, size) in [
        (
            "velocities in binary32 (key 8, offset 12, velocity 12, mass 4)",
            36.0,
        ),
        (
            "velocities in binary64 (key 8, offset 12, velocity 24, mass 4)",
            48.0,
        ),
    ] {
        println!("{label}: {size} B, {:.2} GiB", 300e6 * size / gibibyte);
    }
}
