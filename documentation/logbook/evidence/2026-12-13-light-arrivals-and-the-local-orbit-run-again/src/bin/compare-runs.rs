//! Compares two runs of the light arrivals and of the local orbit.
//!
//! Usage: compare-runs LIGHT_ARRIVALS_BEFORE LIGHT_ARRIVALS_AFTER LOCAL_ORBIT_BEFORE LOCAL_ORBIT_AFTER
//!
//! For the light arrivals, the columns that do not depend on time (resident bytes, nodes, visits
//! of nodes, tests of leaves, receptions) must be equal, row by row; the medians of the times
//! depend on the machine. For the local orbit, every number must be equal.
//! The first run, in the files `*-first-run.csv`, named its scenes and layouts in French:
//! the table `FIRST_RUN_NAMES` gives their names in this program.

use std::collections::BTreeMap;
use std::fs;

const KEYS: [&str; 5] = ["scene", "n", "queries", "method", "rep"];
const DETERMINISTIC: [&str; 5] = [
    "resident_bytes",
    "nodes",
    "node_visits",
    "leaf_tests",
    "hits",
];
const FIRST_RUN_NAMES: [(&str, &str); 4] = [
    ("disque", "disc"),
    ("front_dense", "dense_front"),
    ("balayage", "sweep"),
    ("temps", "time"),
];

type Row = BTreeMap<String, String>;

fn english(name: &str) -> String {
    FIRST_RUN_NAMES
        .iter()
        .find(|(first_run, _)| *first_run == name)
        .map_or(name, |(_, english)| english)
        .to_string()
}

fn read_rows(path: &str) -> Vec<Row> {
    let text = fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    lines
        .map(|line| {
            header
                .iter()
                .zip(line.split(','))
                .map(|(column, value)| (column.to_string(), english(value)))
                .collect()
        })
        .collect()
}

fn key(row: &Row) -> Vec<String> {
    KEYS.iter().map(|column| row[*column].clone()).collect()
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len() % 2 == 1 {
        values[middle]
    } else {
        f64::midpoint(values[middle - 1], values[middle])
    }
}

fn times(rows: &[Row]) -> BTreeMap<(String, String, String), Vec<f64>> {
    let mut times = BTreeMap::<_, Vec<f64>>::new();
    for row in rows {
        let group = (
            row["scene"].clone(),
            row["n"].clone(),
            row["method"].clone(),
        );
        times
            .entry(group)
            .or_default()
            .push(row["ms"].parse().unwrap());
    }
    times
}

/// The numbers of a CSV of the local orbit, with no header and no name of model.
fn numbers(path: &str) -> Vec<Vec<String>> {
    let text = fs::read_to_string(path).unwrap_or_else(|error| panic!("{path}: {error}"));
    text.lines()
        .skip(1)
        .map(|line| line.split(',').skip(1).map(str::to_string).collect())
        .collect()
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [arrivals_before, arrivals_after, orbit_before, orbit_after] = arguments.as_slice() else {
        panic!(
            "usage: compare-runs LIGHT_ARRIVALS_BEFORE LIGHT_ARRIVALS_AFTER LOCAL_ORBIT_BEFORE LOCAL_ORBIT_AFTER"
        );
    };
    let before = read_rows(arrivals_before);
    let after = read_rows(arrivals_after);
    let by_key: BTreeMap<Vec<String>, &Row> = before.iter().map(|row| (key(row), row)).collect();
    let differing: usize = after
        .iter()
        .map(|row| {
            let earlier = by_key[&key(row)];
            DETERMINISTIC
                .iter()
                .filter(|column| earlier[**column] != row[**column])
                .count()
        })
        .sum();
    let same_orbit = numbers(orbit_before) == numbers(orbit_after);
    println!("rows: {} before, {} after", before.len(), after.len());
    println!("values that do not depend on time and differ: {differing}");
    println!("numbers of the local orbit identical: {same_orbit}");
    println!("scene | n | layout | median before (ms) | median after (ms)");
    let times_after = times(&after);
    for (group, values) in times(&before) {
        println!(
            "{} | {} | {} | {:.3} | {:.3}",
            group.0,
            group.1,
            group.2,
            median(values),
            median(times_after[&group].clone())
        );
    }
    if differing > 0 || !same_orbit {
        std::process::exit(1);
    }
}
