//! The keyed draws: those that round the state, ROUNDING-2, ADR 0028 and ADR 0031, and those of
//! the members of a population, POPULATION-5 and ADR 0032.
//!
//! A draw comes from the counter-based generator Philox4x32-10 (Salmon, Moraes, Dror and Shaw,
//! 2011, <https://doi.org/10.1145/2063384.2063405>), so it follows from its inputs alone, with no
//! shared state, in any schedule and on any worker. Its key holds what is the same for every
//! subject of one update: the seed of the universe, the purpose of the draw and the index of the
//! update. Its counter holds what tells the subjects and the dates apart: the persistent
//! identifier of the subject and the date, 64 bits each. A member of a population draws once, for
//! its initial attributes: the key of its population takes the place of the index of the update,
//! and its counter holds its ordinal and the index of the block of four words.
//!
//! The layout of the key and of the counter is part of the generator: a change of it, such as a
//! wider date, changes every draw, so it is versioned with the generator (ADR 0032).

use shared_kernel::{Date, PersistentIdentifier};

/// The multipliers of Philox4x32: Salmon and others, 2011, section 5.
const MULTIPLIERS: [u32; 2] = [0xD251_1F53, 0xCD9E_8D57];
/// The Weyl constants that bump the key after each round: the golden ratio and √3 − 1, in
/// fractions of 2³²; Salmon and others, 2011, section 5.
const WEYL: [u32; 2] = [0x9E37_79B9, 0xBB67_AE85];
const ROUNDS: usize = 10;
/// The increment of the state of `SplitMix64`, the golden ratio in fractions of 2⁶⁴:
/// <https://prng.di.unimi.it/splitmix64.c>.
const GOLDEN_GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

/// What a draw rounds. Its code enters the key of the draw, so a code never changes and never
/// serves twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Purpose {
    /// The offset of a position after a drift: one word per axis.
    OffsetAfterDrift,
    /// The torus of a member of a population and its angles on it: two blocks of four words.
    MemberOrbit,
}

impl Purpose {
    const fn code(self) -> u64 {
        match self {
            Self::OffsetAfterDrift => 1,
            Self::MemberOrbit => 2,
        }
    }
}

/// The stable key of a member: the key of its population and its ordinal (POPULATION-5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MemberKey {
    pub population: u64,
    pub ordinal: u64,
}

/// The block `block` of four words that the member `member` draws for `purpose` in the universe
/// of `seed`: they follow from these inputs alone (POPULATION-5).
pub fn member_draw(seed: u64, purpose: Purpose, member: MemberKey, block: u32) -> [u32; 4] {
    philox_4x32_10(
        [
            member.ordinal as u32,
            (member.ordinal >> 32) as u32,
            block,
            0,
        ],
        key(seed, purpose.code(), member.population),
    )
}

/// One update of the state at one date: what every subject of the update shares in its draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Update {
    /// The seed of the universe.
    pub seed: u64,
    pub purpose: Purpose,
    /// Tells apart several updates of one subject at one date, such as the steps of a frame
    /// that sub-cycles inside the step of its parent (STEP-4).
    pub draw_index: u64,
    pub date: Date,
}

impl Update {
    /// The four words that the update draws for its subject: words 0, 1 and 2 serve the axes x,
    /// y and z, and word 3 is spare.
    pub fn draw(self, subject: PersistentIdentifier) -> [u32; 4] {
        philox_4x32_10(
            counter(subject, self.date),
            key(self.seed, self.purpose.code(), self.draw_index),
        )
    }
}

/// The counter of a draw: the identifier of its subject, then its date, low words first.
fn counter(subject: PersistentIdentifier, date: Date) -> [u32; 4] {
    let date = date.units.cast_unsigned();
    [
        subject.number as u32,
        (subject.number >> 32) as u32,
        date as u32,
        (date >> 32) as u32,
    ]
}

/// The key of a draw: the seed, the code of the purpose and the index of the update, chained
/// through `SplitMix64`, low word first. Each step is a bijection of 64 bits, so two updates that
/// differ only in their index, or only in their seed, never share a key.
fn key(seed: u64, purpose: u64, draw_index: u64) -> [u32; 2] {
    let mixed = split_mix_64(split_mix_64(split_mix_64(seed) ^ purpose) ^ draw_index);
    [mixed as u32, (mixed >> 32) as u32]
}

/// One output of `SplitMix64` from the state `z`: the state advanced by the golden gamma, then
/// the finaliser `mix64` of Steele, Lea and Flood, 2014, Fast splittable pseudorandom number
/// generators, <https://doi.org/10.1145/2714064.2660195>, with the constants of Vigna,
/// <https://prng.di.unimi.it/splitmix64.c>.
const fn split_mix_64(z: u64) -> u64 {
    let z = z.wrapping_add(GOLDEN_GAMMA);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Philox4x32-10: ten rounds of the bijection of Salmon and others, 2011, section 5, as the
/// header `philox.h` of Random123 writes it,
/// <https://github.com/DEShawResearch/random123/blob/main/include/Random123/philox.h>: each round
/// multiplies words 0 and 2 into high and low halves, mixes in the key, and the key takes a Weyl
/// step after every round but the last.
pub const fn philox_4x32_10(mut counter: [u32; 4], mut key: [u32; 2]) -> [u32; 4] {
    let mut round = 0;
    while round < ROUNDS {
        if round > 0 {
            key = [key[0].wrapping_add(WEYL[0]), key[1].wrapping_add(WEYL[1])];
        }
        let first = MULTIPLIERS[0] as u64 * counter[0] as u64;
        let second = MULTIPLIERS[1] as u64 * counter[2] as u64;
        counter = [
            (second >> 32) as u32 ^ counter[1] ^ key[0],
            second as u32,
            (first >> 32) as u32 ^ counter[3] ^ key[1],
            first as u32,
        ];
        round += 1;
    }
    counter
}

#[cfg(test)]
mod tests {
    use super::*;

    const UPDATE: Update = Update {
        seed: 0x5EED,
        purpose: Purpose::OffsetAfterDrift,
        draw_index: 0,
        date: Date { units: 1_000 },
    };
    const SUBJECT: PersistentIdentifier = PersistentIdentifier { number: 42 };

    /// The known answers of Random123 for philox4x32 with 10 rounds: counter, key, result, from
    /// <https://github.com/DEShawResearch/random123/blob/main/tests/kat_vectors>.
    #[test]
    fn philox_gives_the_known_answers_of_random123() {
        let vectors = [
            (
                [0, 0, 0, 0],
                [0, 0],
                [0x6627_E8D5, 0xE169_C58D, 0xBC57_AC4C, 0x9B00_DBD8],
            ),
            (
                [u32::MAX; 4],
                [u32::MAX; 2],
                [0x408F_276D, 0x41C8_3B0E, 0xA20B_C7C6, 0x6D54_51FD],
            ),
            (
                [0x243F_6A88, 0x85A3_08D3, 0x1319_8A2E, 0x0370_7344],
                [0xA409_3822, 0x299F_31D0],
                [0xD16C_FE09, 0x94FD_CCEB, 0x5001_E420, 0x2412_6EA1],
            ),
        ];
        for (counter, key, result) in vectors {
            assert_eq!(philox_4x32_10(counter, key), result);
        }
    }

    #[test]
    fn the_draw_changes_with_each_of_its_inputs() {
        let draw = UPDATE.draw(SUBJECT);
        let others = [
            Update {
                seed: 0x5EEE,
                ..UPDATE
            }
            .draw(SUBJECT),
            Update {
                draw_index: 1,
                ..UPDATE
            }
            .draw(SUBJECT),
            Update {
                date: Date { units: 1_001 },
                ..UPDATE
            }
            .draw(SUBJECT),
            UPDATE.draw(PersistentIdentifier { number: 43 }),
            Update {
                purpose: Purpose::MemberOrbit,
                ..UPDATE
            }
            .draw(SUBJECT),
        ];
        for other in others {
            assert!(
                draw.iter().zip(other).all(|(one, other)| *one != other),
                "{draw:x?} against {other:x?}"
            );
        }
        assert_eq!(UPDATE.draw(SUBJECT), draw);
    }

    /// The draw of a member changes with the seed, the purpose, the key of its population, both
    /// words of its ordinal and the block, and with nothing else.
    #[test]
    fn the_draw_of_a_member_changes_with_each_of_its_inputs() {
        const MEMBER: MemberKey = MemberKey {
            population: 7,
            ordinal: 42,
        };
        let draw = member_draw;
        let first = draw(0x5EED, Purpose::MemberOrbit, MEMBER, 0);
        let others = [
            draw(0x5EEE, Purpose::MemberOrbit, MEMBER, 0),
            draw(0x5EED, Purpose::OffsetAfterDrift, MEMBER, 0),
            draw(
                0x5EED,
                Purpose::MemberOrbit,
                MemberKey {
                    population: 8,
                    ..MEMBER
                },
                0,
            ),
            draw(
                0x5EED,
                Purpose::MemberOrbit,
                MemberKey {
                    ordinal: 43,
                    ..MEMBER
                },
                0,
            ),
            draw(
                0x5EED,
                Purpose::MemberOrbit,
                MemberKey {
                    ordinal: 42 | 1 << 32,
                    ..MEMBER
                },
                0,
            ),
            draw(0x5EED, Purpose::MemberOrbit, MEMBER, 1),
        ];
        for other in others {
            assert_ne!(first, other);
        }
        assert_eq!(draw(0x5EED, Purpose::MemberOrbit, MEMBER, 0), first);
    }

    /// The identifier and the date fill all 64 bits of the counter: their high words count too.
    #[test]
    fn the_high_words_of_the_identifier_and_of_the_date_count() {
        let draw = UPDATE.draw(SUBJECT);
        let high_subject = PersistentIdentifier {
            number: SUBJECT.number | 1 << 32,
        };
        let high_date = Update {
            date: Date {
                units: UPDATE.date.units | 1 << 32,
            },
            ..UPDATE
        };
        assert_ne!(UPDATE.draw(high_subject), draw);
        assert_ne!(high_date.draw(SUBJECT), draw);
        assert_ne!(
            Update {
                date: Date { units: -1 },
                ..UPDATE
            }
            .draw(SUBJECT),
            draw
        );
    }
}
