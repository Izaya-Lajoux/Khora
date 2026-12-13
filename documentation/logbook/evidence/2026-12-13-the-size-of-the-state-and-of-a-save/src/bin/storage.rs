//! The storage trace run again, then extended to records of 36 bytes.
//!
//! Part 1, run again, as the first measurement described it:
//! - 131 072 records of 56 bytes, `<Q6d`: an identifier from 0 to 131 071, then six gauss(0, 1)
//!   drawn by `random.Random(137)`;
//! - chunks of 1 024 records; equal chunks deduplicated by SHA-256; zlib at level 1;
//! - traces: base, identical revision, 1 024 edits grouped (the first rows), 1 024 dispersed edits
//!   (the first eight rows of each chunk), the same as sorted pairs `<Qd`, one component of
//!   velocity changed everywhere; an edit adds 0.01 to the fourth double.
//!
//! Part 2, a new measurement (the save): records of 36 bytes (cell key 8, offset 3 × binary32,
//! velocity 3 × binary32, mass binary32), the same traces, several sizes of chunk and several
//! codecs, as rows or as columns. The speeds are those of the machine.
//!
//! The sizes depend on the implementation of each codec: zlib here is the C zlib, as the zlib 1.3
//! of the system that the first runs took for part 1, where they took the zlib-ng of Python for
//! part 2.

use flate2::Compression;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::time::Instant;
use the_size_of_the_state_and_of_a_save::PythonRandom;

const RECORDS: usize = 131_072;

type Codec = fn(&[u8]) -> Vec<u8>;

fn zlib(data: &[u8], level: u32) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), Compression::new(level));
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn zlib_1(data: &[u8]) -> Vec<u8> {
    zlib(data, 1)
}

fn zlib_6(data: &[u8]) -> Vec<u8> {
    zlib(data, 6)
}

fn unzlib(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data)
        .read_to_end(&mut out)
        .unwrap();
    out
}

fn lzma_0(data: &[u8]) -> Vec<u8> {
    let mut encoder = liblzma::write::XzEncoder::new(Vec::new(), 0);
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn unlzma(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    liblzma::read::XzDecoder::new(data)
        .read_to_end(&mut out)
        .unwrap();
    out
}

fn bz2_9(data: &[u8]) -> Vec<u8> {
    let mut encoder = bzip2::write::BzEncoder::new(Vec::new(), bzip2::Compression::new(9));
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

fn unbz2(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    bzip2::read::BzDecoder::new(data)
        .read_to_end(&mut out)
        .unwrap();
    out
}

fn identity(data: &[u8]) -> Vec<u8> {
    data.to_vec()
}

const CODECS: [(&str, Codec, Codec); 5] = [
    ("zlib-1", zlib_1, unzlib),
    ("zlib-6", zlib_6, unzlib),
    ("lzma-0", lzma_0, unlzma),
    ("bz2-9", bz2_9, unbz2),
    ("none", identity, identity),
];

/// Compressed bytes added: the chunks already known cost nothing.
fn payload(chunks: &[Vec<u8>], known: &mut HashSet<Vec<u8>>, codec: Codec) -> usize {
    let mut added = 0;
    for chunk in chunks {
        if known.insert(Sha256::digest(chunk).to_vec()) {
            added += codec(chunk).len();
        }
    }
    added
}

fn chunked(records: &[Vec<u8>], size: usize) -> Vec<Vec<u8>> {
    records.chunks(size).map(<[Vec<u8>]>::concat).collect()
}

/// An identifier, then six doubles.
type LegacyRow = (u64, [f64; 6]);

fn legacy_records() -> Vec<LegacyRow> {
    let mut random = PythonRandom::new(137);
    (0..RECORDS as u64)
        .map(|identifier| (identifier, std::array::from_fn(|_| random.gauss(0.0, 1.0))))
        .collect()
}

fn pack_legacy(rows: &[LegacyRow]) -> Vec<Vec<u8>> {
    rows.iter()
        .map(|(identifier, values)| {
            let mut bytes = identifier.to_le_bytes().to_vec();
            values
                .iter()
                .for_each(|value| bytes.extend(value.to_le_bytes()));
            bytes
        })
        .collect()
}

fn part_one() {
    let rows = legacy_records();
    let base = pack_legacy(&rows);
    let codec: Codec = zlib_1;
    let mut known = HashSet::new();
    let mut results = vec![(
        "Initial base",
        payload(&chunked(&base, 1024), &mut known, codec),
    )];
    results.push((
        "Identical revision",
        payload(&chunked(&base, 1024), &mut known.clone(), codec),
    ));
    // The fourth double of the row, after the identifier: index 3 of the six.
    let edited = |indices: &[usize]| {
        let mut copy = rows.clone();
        for &i in indices {
            copy[i].1[3] += 0.01;
        }
        copy
    };
    let clustered: Vec<usize> = (0..1024).collect();
    results.push((
        "1,024 edits in one chunk",
        payload(
            &chunked(&pack_legacy(&edited(&clustered)), 1024),
            &mut known.clone(),
            codec,
        ),
    ));
    let dispersed_identifiers: Vec<usize> = (0..128)
        .flat_map(|chunk| (0..8).map(move |k| chunk * 1024 + k))
        .collect();
    let dispersed = edited(&dispersed_identifiers);
    results.push((
        "1,024 dispersed edits, chunks rewritten",
        payload(
            &chunked(&pack_legacy(&dispersed), 1024),
            &mut known.clone(),
            codec,
        ),
    ));
    let stream: Vec<u8> = dispersed_identifiers
        .iter()
        .flat_map(|&i| [(i as u64).to_le_bytes(), dispersed[i].1[3].to_le_bytes()].concat())
        .collect();
    results.push((
        "Dispersed edits as identifier and value pairs",
        codec(&stream).len(),
    ));
    let everywhere: Vec<usize> = (0..RECORDS).collect();
    results.push((
        "One velocity component in every row",
        payload(
            &chunked(&pack_legacy(&edited(&everywhere)), 1024),
            &mut known.clone(),
            codec,
        ),
    ));
    // The values of the measurement that the first run repeated, in bytes.
    let first_measurement = [6_425_788, 0, 50_198, 6_425_765, 10_160, 6_425_803];
    println!("# Part 1: run again, 56 bytes per record, zlib 1, chunks of 1 024");
    println!("zlib: the C zlib");
    let mut same = 0;
    for ((name, value), expected) in results.iter().zip(first_measurement) {
        let verdict = if *value == expected {
            "identical"
        } else {
            "DIFFERENT"
        };
        same += usize::from(*value == expected);
        println!("{name}: {value} bytes (first measurement {expected}) {verdict}");
    }
    println!("identical values: {same} of {}", first_measurement.len());
}

/// A cell key, an offset, a velocity and a mass, before they are packed as binary32.
#[derive(Clone)]
struct CompactRow {
    key: u64,
    offset: [f64; 3],
    velocity: [f64; 3],
    mass: f64,
}

/// A synthetic population: increasing cell keys with gaps, uniform offsets,
/// Gaussian velocities, a common mass.
fn compact_records() -> Vec<CompactRow> {
    let mut random = PythonRandom::new(137);
    let mut key = 0;
    (0..RECORDS)
        .map(|_| {
            key += 1 + random.below(4);
            let offset = std::array::from_fn(|_| random.random());
            let velocity = std::array::from_fn(|_| random.gauss(0.0, 1.0));
            CompactRow {
                key,
                offset,
                velocity,
                mass: 1.0,
            }
        })
        .collect()
}

/// Python's `struct.pack("<f", x)`: the binary32 nearest to the double.
fn binary32(value: f64) -> [u8; 4] {
    (value as f32).to_le_bytes()
}

fn rows_layout(rows: &[CompactRow], size: usize) -> Vec<Vec<u8>> {
    let packed: Vec<Vec<u8>> = rows
        .iter()
        .map(|row| {
            let mut bytes = row.key.to_le_bytes().to_vec();
            row.offset
                .iter()
                .chain(&row.velocity)
                .for_each(|value| bytes.extend(binary32(*value)));
            bytes.extend(binary32(row.mass));
            bytes
        })
        .collect();
    chunked(&packed, size)
}

/// A layout of the records in chunks of a given size.
type Layout = fn(&[CompactRow], usize) -> Vec<Vec<u8>>;

/// One chunk per column and per range: key, offset, velocity, mass.
fn columns_layout(rows: &[CompactRow], size: usize) -> Vec<Vec<u8>> {
    let mut chunks = Vec::new();
    for part in rows.chunks(size) {
        chunks.push(part.iter().flat_map(|row| row.key.to_le_bytes()).collect());
        chunks.push(
            part.iter()
                .flat_map(|row| row.offset.map(binary32).concat())
                .collect(),
        );
        chunks.push(
            part.iter()
                .flat_map(|row| row.velocity.map(binary32).concat())
                .collect(),
        );
        chunks.push(part.iter().flat_map(|row| binary32(row.mass)).collect());
    }
    chunks
}

fn part_two() {
    println!();
    println!("# Part 2: 36 bytes per record (the save)");
    let rows = compact_records();
    let raw = RECORDS * 36;
    println!("raw size: {raw} bytes");
    let edit = |indices: &mut dyn Iterator<Item = usize>| {
        let mut copy = rows.clone();
        for i in indices {
            let edited = (copy[i].velocity[0] + 0.01) as f32;
            copy[i].velocity[0] = f64::from(edited);
        }
        copy
    };
    let dispersed = edit(&mut (0..128).flat_map(|chunk| (0..8).map(move |k| chunk * 1024 + k)));
    let dense = edit(&mut (0..RECORDS));
    println!(
        "layout | codec | chunk | base | dispersed | dense | compression MB/s | decompression MB/s"
    );
    let layouts: [(&str, Layout); 2] = [("rows", rows_layout), ("columns", columns_layout)];
    for (layout_name, layout) in layouts {
        for size in [256, 1024, 4096, 16384] {
            for (name, compress, decompress) in CODECS {
                if size != 1024 && name != "zlib-1" && name != "none" {
                    continue;
                }
                let base_chunks = layout(&rows, size);
                let start = Instant::now();
                let compressed: Vec<Vec<u8>> = base_chunks.iter().map(|c| compress(c)).collect();
                let compression = start.elapsed().as_secs_f64();
                let start = Instant::now();
                for (chunk, original) in compressed.iter().zip(&base_chunks) {
                    assert_eq!(&decompress(chunk), original);
                }
                let decompression = start.elapsed().as_secs_f64();
                let mut known = HashSet::new();
                let base = payload(&base_chunks, &mut known, compress);
                let dispersed_size =
                    payload(&layout(&dispersed, size), &mut known.clone(), compress);
                let dense_size = payload(&layout(&dense, size), &mut known.clone(), compress);
                println!(
                    "{layout_name} | {name} | {size} | {base} | {dispersed_size} | {dense_size} | {:.0} | {:.0}",
                    raw as f64 / compression / 1e6,
                    raw as f64 / decompression / 1e6
                );
            }
        }
    }
}

fn main() {
    part_one();
    part_two();
}
