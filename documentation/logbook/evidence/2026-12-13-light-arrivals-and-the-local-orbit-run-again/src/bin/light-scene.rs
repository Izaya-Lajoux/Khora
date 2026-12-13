//! Small references, independent of the engine, for the scene `light-scene`.
//!
//! 1. A moving source: with c = 1 and an observer fixed at the origin, a source at
//!    x(t) = 6 + t/4 that is received at 16 was emitted at 8.
//! 2. An analytic timeline with two paths of light and a relay: direct light, its echo on dust
//!    or a relay, then a message, received at 105, 106, 107, 108 and 109.
//!    Five restores of a save as JSON, each followed by a duplicated delivery of every pending
//!    signal, give the same receptions as the run with no save.

use serde::{Deserialize, Serialize};

fn moving_source() {
    let reception = 16.0_f64;
    let (mut low, mut high) = (0.0, reception);
    for _ in 0..60 {
        let middle = f64::midpoint(low, high);
        if middle + (6.0 + middle / 4.0).abs() < reception {
            low = middle;
        } else {
            high = middle;
        }
    }
    assert!((f64::midpoint(low, high) - 8.0).abs() < 1e-12);
    assert!((reception - (6.0 + reception / 4.0).abs() - 6.0).abs() < f64::EPSILON);
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
struct Delivery {
    time: f64,
    key: String,
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
struct Timeline {
    time: f64,
    pending: Vec<Delivery>,
    receipts: Vec<String>,
    deliveries: Vec<Delivery>,
}

/// Delivers, in order of date, every pending signal due by `end` and not yet received.
fn advance(mut state: Timeline, end: f64) -> Timeline {
    let mut due = state.pending.clone();
    due.sort_by(|a, b| a.time.total_cmp(&b.time).then_with(|| a.key.cmp(&b.key)));
    for delivery in due {
        if delivery.time <= end && !state.receipts.contains(&delivery.key) {
            state.receipts.push(delivery.key.clone());
            state.deliveries.push(delivery);
        }
    }
    state.pending.retain(|delivery| delivery.time > end);
    state.time = end;
    state
}

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn timeline() -> Vec<Delivery> {
    let speed_of_light = 1.0;
    let (star, colony, dust_or_relay) = ((0.0, 0.0), (3.0, 4.0), (3.0, 0.0));
    let direct = distance(star, colony) / speed_of_light;
    let echo = (distance(star, dust_or_relay) + distance(dust_or_relay, colony)) / speed_of_light;
    let due: Vec<Delivery> = [
        (100.0 + direct, "direct-start"),
        (101.0 + direct, "direct-end"),
        (100.0 + echo, "echo-start"),
        (101.0 + echo, "echo-end"),
        (100.0 + echo + 2.0, "message"),
    ]
    .into_iter()
    .map(|(time, key)| Delivery {
        time,
        key: key.to_string(),
    })
    .collect();
    let times: Vec<f64> = due.iter().map(|delivery| delivery.time).collect();
    assert_eq!(times, [105.0, 106.0, 107.0, 108.0, 109.0]);

    let initial = Timeline {
        time: 103.0,
        pending: due.clone(),
        receipts: vec![],
        deliveries: vec![],
    };
    let save = serde_json::to_string(&initial).unwrap();
    let control = advance(serde_json::from_str(&save).unwrap(), 109.0);
    for cut in [104.0, 105.0, 106.0, 107.0, 108.0] {
        let before = advance(serde_json::from_str(&save).unwrap(), cut);
        let mut restored: Timeline =
            serde_json::from_str(&serde_json::to_string(&before).unwrap()).unwrap();
        // A delivery already made can be offered again after a restore.
        restored.pending.extend(due.iter().cloned());
        assert_eq!(advance(restored, 109.0), control);
    }
    assert_eq!(control.deliveries.len(), 5);
    control.deliveries
}

fn main() {
    moving_source();
    let receptions: Vec<String> = timeline()
        .iter()
        .map(|delivery| format!("{} at {}", delivery.key, delivery.time))
        .collect();
    println!(
        "Moving source and saves checked. Receptions: {}",
        receptions.join(", ")
    );
}
