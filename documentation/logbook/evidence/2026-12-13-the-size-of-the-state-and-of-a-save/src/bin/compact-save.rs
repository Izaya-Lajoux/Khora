//! The size of a save of the sky seen with the naked eye, by its encoding.
//!
//! 9 110 records of 48 bytes (ADR 0031): a cell key (64-bit integer, sorted, gaps drawn at
//! random), three binary32 offsets in [0, 1), three binary64 Gaussian velocities of 30 km/s,
//! a binary32 mass. Encodings: raw rows; rows and Zstandard (RFC 8878); columns, with the keys as
//! LEB128 gaps, and Zstandard. Synthetic data, with random mantissas: a lower bound of the gain
//! on real data. Seed 137.

use the_size_of_the_state_and_of_a_save::PythonRandom;

const RECORDS: usize = 9110;

struct Row {
    key: u64,
    offset: [f64; 3],
    velocity: [f64; 3],
    mass: f64,
}

/// Python's `struct.pack("<f", x)`: the binary32 nearest to the double.
fn binary32(value: f64) -> [u8; 4] {
    (value as f32).to_le_bytes()
}

/// Unsigned LEB128, as DWARF and WebAssembly define it.
fn leb128(mut value: u64, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7F) as u8;
        value >>= 7;
        out.push(byte | if value == 0 { 0 } else { 0x80 });
        if value == 0 {
            return;
        }
    }
}

fn main() {
    let mut random = PythonRandom::new(137);
    let mut key = random.below(1 << 40);
    let rows: Vec<Row> = (0..RECORDS)
        .map(|_| {
            key += 1 + random.below(1 << 20);
            let offset = std::array::from_fn(|_| random.random());
            let velocity = std::array::from_fn(|_| random.gauss(0.0, 30_000.0));
            let mass = 10.0_f64.powf(random.uniform(-1.0, 1.0));
            Row {
                key,
                offset,
                velocity,
                mass,
            }
        })
        .collect();

    let mut packed = Vec::new();
    for row in &rows {
        packed.extend(row.key.to_le_bytes());
        row.offset
            .iter()
            .for_each(|value| packed.extend(binary32(*value)));
        row.velocity
            .iter()
            .for_each(|value| packed.extend(value.to_le_bytes()));
        packed.extend(binary32(row.mass));
    }
    assert_eq!(packed.len(), RECORDS * 48);

    let mut columns = Vec::new();
    let mut previous = 0;
    for row in &rows {
        leb128(row.key - previous, &mut columns);
        previous = row.key;
    }
    rows.iter()
        .for_each(|row| row.offset.iter().for_each(|v| columns.extend(binary32(*v))));
    rows.iter().for_each(|row| {
        row.velocity
            .iter()
            .for_each(|v| columns.extend(v.to_le_bytes()))
    });
    rows.iter()
        .for_each(|row| columns.extend(binary32(row.mass)));

    for level in [3, 19] {
        let mut compressor = zstd::bulk::Compressor::new(level).unwrap();
        compressor.include_checksum(true).unwrap();
        println!("zstd level {level}");
        println!("  raw rows: {} bytes", packed.len());
        println!(
            "  rows + zstd: {} bytes",
            compressor.compress(&packed).unwrap().len()
        );
        println!("  columns, keys as gaps: {} bytes", columns.len());
        println!(
            "  columns, keys as gaps + zstd: {} bytes",
            compressor.compress(&columns).unwrap().len()
        );
    }
}
