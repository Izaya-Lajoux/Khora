//! Khôra. Spatial and temporal broad phase for isolated flashes. Rust standard library.
//!
//! Which flashes does an observer receive during an exposure? Six layouts answer: the sweep,
//! the sort by date with a global spatial bound, the spatial octree that carries an interval of
//! dates per node, and three forests of octrees by slices of 16, 64 or 256 years. All share the
//! final predicate, with the position fixed at the moment of emission; an independent solution
//! of the quadratic interception checks the full list of identifiers of every exposure.
//! A warm-up precedes seven repetitions in an alternating and shifted order; `ms` covers all the
//! queries of a scene. The program writes its measurements as CSV to the standard output.
use std::{
    hint::black_box,
    io::{BufWriter, Write},
    mem::size_of,
    time::Instant,
};

type V = [f64; 3];
fn delta(a: V, b: V) -> V {
    std::array::from_fn(|i| a[i] - b[i])
}
fn step(a: V, velocity: V, h: f64) -> V {
    std::array::from_fn(|i| a[i] + velocity[i] * h)
}
fn dot(a: V, b: V) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}
fn length(v: V) -> f64 {
    dot(v, v).sqrt()
}

#[derive(Clone, Copy)]
struct Flash {
    id: u32,
    at: V,
    emitted: f64,
}

#[derive(Clone, Copy)]
struct Bounds {
    low: V,
    high: V,
    first: f64,
    last: f64,
}
impl Bounds {
    fn empty() -> Self {
        Self {
            low: [f64::INFINITY; 3],
            high: [f64::NEG_INFINITY; 3],
            first: f64::INFINITY,
            last: f64::NEG_INFINITY,
        }
    }
    fn include(&mut self, other: Self) {
        for k in 0..3 {
            self.low[k] = self.low[k].min(other.low[k]);
            self.high[k] = self.high[k].max(other.high[k]);
        }
        self.first = self.first.min(other.first);
        self.last = self.last.max(other.last);
    }
    fn from_records(records: &[Flash]) -> Self {
        let mut b = Self::empty();
        for f in records {
            b.include(Self {
                low: f.at,
                high: f.at,
                first: f.emitted,
                last: f.emitted,
            });
        }
        b
    }
}

#[derive(Clone, Copy)]
struct Exposure {
    start: f64,
    end: f64,
    observer: V,
    velocity: V,
    speed: f64,
}
impl Exposure {
    fn position(self, t: f64) -> V {
        step(self.observer, self.velocity, t - self.start)
    }
    fn swept(self) -> (V, V) {
        let end = self.position(self.end);
        (
            std::array::from_fn(|k| self.observer[k].min(end[k])),
            std::array::from_fn(|k| self.observer[k].max(end[k])),
        )
    }
    // Necessary emission interval for all source and observer positions in the boxes.
    fn time_window(self, bounds: Bounds, swept: (V, V)) -> (f64, f64) {
        let mut near = 0.0;
        let mut far = 0.0;
        for k in 0..3 {
            let gap = (bounds.low[k] - swept.1[k])
                .max(swept.0[k] - bounds.high[k])
                .max(0.0);
            let opposite = (bounds.high[k] - swept.0[k])
                .abs()
                .max((swept.1[k] - bounds.low[k]).abs());
            near += gap * gap;
            far += opposite * opposite;
        }
        let hi_delay = far.sqrt() / self.speed;
        let lo_delay = near.sqrt() / self.speed;
        // Outward slack for the finite, normalized coordinates used by this test.
        let pad = 64.0 * f64::EPSILON * (1.0 + self.start.abs() + self.end.abs() + hi_delay);
        (self.start - hi_delay - pad, self.end - lo_delay + pad)
    }
    fn strictly_past(self, f: Flash, at: V, t: f64) -> bool {
        let h = t - f.emitted;
        let v = delta(at, f.at);
        h > 0.0 && (self.speed * h).powi(2) > dot(v, v)
    }
    fn receives(self, f: Flash, end_position: V) -> bool {
        !self.strictly_past(f, self.observer, self.start)
            && self.strictly_past(f, end_position, self.end)
    }
    // Independent positive root for an observer in uniform sub-signal-speed motion.
    fn arrival(self, f: Flash) -> f64 {
        let r = delta(self.position(f.emitted), f.at);
        let b = dot(r, self.velocity);
        let k = self.speed.powi(2) - dot(self.velocity, self.velocity);
        assert!(k > 0.0);
        let d2 = dot(r, r);
        let discriminant = (b * b + k * d2).sqrt();
        let travel = if d2 == 0.0 {
            0.0
        } else if b >= 0.0 {
            (b + discriminant) / k
        } else {
            d2 / (discriminant - b)
        };
        f.emitted + travel
    }
}

#[derive(Default)]
struct Found {
    ids: Vec<u32>,
    tested: u64,
    visited: u64,
}
impl Found {
    fn test(&mut self, data: &[Flash], q: Exposure, end: V) {
        self.tested += data.len() as u64;
        for &f in data {
            if q.receives(f, end) {
                self.ids.push(f.id)
            }
        }
    }
}
struct Node {
    bounds: Bounds,
    first: usize,
    end: usize,
    skip: usize,
    leaf: bool,
}
struct Index {
    name: String,
    data: Vec<Flash>,
    nodes: Vec<Node>,
    bounds: Bounds,
    time_sorted: bool,
    build_ms: f64,
}
fn morton(at: V) -> u32 {
    let v = at.map(|x| {
        assert!((-512.0..512.0).contains(&x));
        (x + 512.0).floor() as u32
    });
    let mut result = 0;
    for bit in 0..10 {
        for (k, coordinate) in v.iter().enumerate() {
            result |= ((coordinate >> bit) & 1) << (3 * bit + k)
        }
    }
    result
}
fn add_node(
    nodes: &mut Vec<Node>,
    records: &[Flash],
    keys: &[u32],
    first: usize,
    end: usize,
    depth: u32,
) -> Bounds {
    let index = nodes.len();
    let mut b = Bounds::empty();
    let leaf = end - first <= 32 || depth == 10;
    nodes.push(Node {
        bounds: b,
        first,
        end,
        skip: 0,
        leaf,
    });
    if leaf {
        b = Bounds::from_records(&records[first..end]);
    } else {
        let shift = 3 * (9 - depth);
        let mut cursor = first;
        while cursor < end {
            let prefix = keys[cursor] >> shift;
            let next = cursor + keys[cursor..end].partition_point(|key| key >> shift == prefix);
            b.include(add_node(nodes, records, keys, cursor, next, depth + 1));
            cursor = next;
        }
    }
    nodes[index].bounds = b;
    nodes[index].skip = nodes.len();
    b
}
impl Index {
    fn build(input: &[Flash], name: &str, bucket: Option<f64>) -> Self {
        let start = Instant::now();
        let time_sorted = name == "time";
        let bounds = Bounds::from_records(input);
        let mut nodes = Vec::new();
        let data = if name == "sweep" {
            input.to_vec()
        } else if time_sorted {
            let mut data = input.to_vec();
            data.sort_unstable_by(|a, b| a.emitted.total_cmp(&b.emitted));
            data
        } else {
            let mut encoded: Vec<_> = input
                .iter()
                .map(|&f| {
                    let bin = bucket
                        .map(|width| (f.emitted / width).floor() as u32)
                        .unwrap_or(0);
                    (bin, morton(f.at), f)
                })
                .collect();
            encoded.sort_unstable_by_key(|r| (r.0, r.1));
            let keys: Vec<_> = encoded.iter().map(|r| r.1).collect();
            let data: Vec<_> = encoded.iter().map(|r| r.2).collect();
            let mut cursor = 0;
            while cursor < encoded.len() {
                let bin = encoded[cursor].0;
                let end = cursor + encoded[cursor..].partition_point(|r| r.0 == bin);
                add_node(&mut nodes, &data, &keys, cursor, end, 0);
                cursor = end;
            }
            data
        };
        Self {
            name: name.to_string(),
            data,
            nodes,
            bounds,
            time_sorted,
            build_ms: start.elapsed().as_secs_f64() * 1000.0,
        }
    }
    fn query(&self, q: Exposure) -> Found {
        let swept = q.swept();
        let end = q.position(q.end);
        let mut out = Found::default();
        if self.time_sorted {
            let (lo, hi) = q.time_window(self.bounds, swept);
            let first = self.data.partition_point(|f| f.emitted < lo);
            let last = self.data.partition_point(|f| f.emitted <= hi);
            out.test(&self.data[first..last], q, end);
        } else if self.nodes.is_empty() {
            out.test(&self.data, q, end);
        } else {
            let mut i = 0;
            while i < self.nodes.len() {
                let n = &self.nodes[i];
                out.visited += 1;
                let (lo, hi) = q.time_window(n.bounds, swept);
                if n.bounds.last < lo || n.bounds.first > hi {
                    i = n.skip;
                    continue;
                }
                if n.leaf {
                    out.test(&self.data[n.first..n.end], q, end);
                }
                i += 1;
            }
        }
        out
    }
    fn bytes(&self) -> usize {
        self.data.capacity() * size_of::<Flash>() + self.nodes.capacity() * size_of::<Node>()
    }
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}
fn catalog(n: usize, wave: bool) -> Vec<Flash> {
    let mut rng = Rng(137);
    (0..n)
        .map(|i| {
            let at = if i % 5 == 0 {
                std::array::from_fn(|_| (rng.unit() - 0.5) * 960.0)
            } else {
                let angle = rng.unit() * std::f64::consts::TAU;
                let radius = 500.0 * rng.unit().sqrt();
                [
                    radius * angle.cos(),
                    radius * angle.sin(),
                    (rng.unit() - 0.5) * 30.0,
                ]
            };
            let emitted = if wave {
                2048.0 - length(at) + 0.25 + rng.unit() * 0.5
            } else {
                4096.0 * rng.unit()
            };
            Flash {
                id: i as u32,
                at,
                emitted,
            }
        })
        .collect()
}
fn queries(wave: bool) -> Vec<Exposure> {
    if wave {
        return vec![
            Exposure {
                start: 2048.0,
                end: 2049.0,
                observer: [0.0; 3],
                velocity: [0.0; 3],
                speed: 1.0
            };
            8
        ];
    }
    let mut rng = Rng(541);
    (0..32)
        .map(|i| {
            let start = 1450.0 + 2000.0 * rng.unit();
            let speed = if i % 5 == 0 { 0.6 } else { 1.0 };
            Exposure {
                start,
                end: start + [1.0, 4.0, 16.0, 32.0][i % 4],
                observer: std::array::from_fn(|_| (rng.unit() - 0.5) * 430.0),
                velocity: if i % 3 == 0 {
                    [0.0; 3]
                } else {
                    std::array::from_fn(|_| (rng.unit() - 0.5) * 0.24)
                },
                speed,
            }
        })
        .collect()
}
fn corner_cases() {
    let q = Exposure {
        start: 8.,
        end: 9.,
        observer: [0.; 3],
        velocity: [0.; 3],
        speed: 1.,
    };
    let flashes: Vec<_> = [2., 8., 9., 12.]
        .into_iter()
        .enumerate()
        .map(|(i, x)| Flash {
            id: i as u32,
            at: [x, 0., 0.],
            emitted: 0.,
        })
        .collect();
    for (name, bin) in [
        ("sweep", None),
        ("time", None),
        ("octree", None),
        ("forest", Some(64.)),
    ] {
        let index = Index::build(&flashes, name, bin);
        assert_eq!(index.query(q).ids, vec![1]);
        assert_eq!(
            index
                .query(Exposure {
                    start: 9.,
                    end: 10.,
                    ..q
                })
                .ids,
            vec![2]
        );
    }
    let flash = Flash {
        id: 1,
        at: [10., 0., 0.],
        emitted: 0.,
    };
    let moving = Exposure {
        start: 0.,
        end: 20.,
        observer: [0.; 3],
        velocity: [0.25, 0., 0.],
        speed: 1.,
    };
    assert_eq!(moving.arrival(flash), 8.0);
    // A false rule: to date the node from its centre.
    let near = flashes[1];
    let far = flashes[3];
    let centre = Flash {
        at: [(near.at[0] + far.at[0]) / 2.0, 0., 0.],
        ..near
    };
    assert!(q.receives(near, q.position(q.end)) && !q.receives(centre, q.position(q.end)));
    // At the instant t = 10, the direct light emitted at the origin of time at 2 ly has passed.
    assert!(
        !Exposure {
            start: 10.,
            end: 11.,
            ..q
        }
        .receives(flashes[0], [0.; 3])
    );
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    corner_cases();
    let mut file = BufWriter::new(std::io::stdout().lock());
    writeln!(
        file,
        "scene,n,queries,method,rep,ms,build_ms,resident_bytes,nodes,node_visits,leaf_tests,hits"
    )?;
    for (n, wave) in [(8192, false), (262144, false), (262144, true)] {
        let input = catalog(n, wave);
        let queries = queries(wave);
        let layouts = [
            ("sweep", None),
            ("time", None),
            ("octree", None),
            ("t16_octree", Some(16.)),
            ("t64_octree", Some(64.)),
            ("t256_octree", Some(256.)),
        ];
        let indices: Vec<_> = layouts
            .iter()
            .map(|(n, b)| Index::build(&input, n, *b))
            .collect();
        for &q in &queries {
            assert!(length(q.velocity) < q.speed);
            let expected: Vec<_> = input
                .iter()
                .filter(|&&f| {
                    let t = q.arrival(f);
                    t >= q.start && t < q.end
                })
                .map(|f| f.id)
                .collect();
            for index in &indices {
                let mut hits = index.query(q).ids;
                hits.sort_unstable();
                assert_eq!(hits, expected, "{}", index.name);
            }
        }
        for rep in 0..8 {
            for j in 0..indices.len() {
                let k = (if rep % 2 == 0 {
                    j
                } else {
                    indices.len() - 1 - j
                } + rep / 2)
                    % indices.len();
                let index = &indices[k];
                let start = Instant::now();
                let (mut visits, mut tests, mut hits) = (0u64, 0u64, 0usize);
                for q in &queries {
                    let out = index.query(black_box(*q));
                    visits += out.visited;
                    tests += out.tested;
                    hits += black_box(out.ids).len();
                }
                let ms = start.elapsed().as_secs_f64() * 1000.0;
                if rep > 0 {
                    writeln!(
                        file,
                        "{},{n},{},{},{rep},{ms:.6},{:.6},{},{},{visits},{tests},{hits}",
                        if wave { "dense_front" } else { "disc" },
                        queries.len(),
                        index.name,
                        index.build_ms,
                        index.bytes(),
                        index.nodes.len()
                    )?;
                }
            }
        }
    }
    file.flush()?;
    eprintln!("Every set of identifiers matches the independent quadratic solution.");

    Ok(())
}
