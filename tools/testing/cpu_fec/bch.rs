// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Benchmark production BCH stages independently of residual LDPC errors.
use super::*;
use rand::{seq::index::sample, Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    hint::black_box,
    time::Instant,
};

fn timed<T>(stage: &str, operation: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = black_box(operation());
    let elapsed = start.elapsed().as_nanos();
    print!(" {stage}={elapsed}");
    result
}

fn analyze(received: &[u8], original: &[u8], count: usize) {
    let kernel = kernel().unwrap();
    let result = timed("decode", || decode_bch(received).unwrap());
    let syndromes = timed("syndromes", || kernel.syndromes(received));
    let mut hash = DefaultHasher::new();
    syndromes.hash(&mut hash);
    if count > 0 {
        let locator = timed("locator", || kernel.locator(&syndromes));
        locator.hash(&mut hash);
        if let Some(polynomial) = locator {
            let locations = timed("chien", || kernel.locations(&polynomial));
            locations.hash(&mut hash);
            if let Some(positions) = locations {
                let mut corrected = received.to_vec();
                timed("flip", || {
                    for position in positions {
                        corrected[LDPC_INPUT_BITS - 1 - position] ^= 1;
                    }
                    black_box(&corrected);
                });
                let check = timed("verify", || kernel.syndromes(&corrected));
                assert_eq!(check == [0; BCH_SYNDROMES], result.success);
                if result.success {
                    assert_eq!(result.codeword, corrected);
                }
            }
        }
    }
    let errors = result
        .codeword
        .iter()
        .zip(original)
        .filter(|(a, b)| a != b)
        .count();
    let residual = result.codeword[..BCH_INPUT_BITS]
        .iter()
        .zip(original)
        .filter(|(a, b)| a != b)
        .count();
    if count <= BCH_CORRECTION_BITS {
        assert!(result.success && errors == 0 && result.corrected_bits as usize == count);
    }
    if !result.success {
        assert_eq!(received, result.codeword);
    }
    result.codeword.hash(&mut hash);
    println!(
        " success={} corrected={} residual={residual} errors={errors} hash={}",
        result.success,
        result.corrected_bits,
        hash.finish()
    );
}

#[test]
#[ignore = "explicit release measurements only"]
fn corrections() {
    for seed in [41, 97, 203] {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let payload: Vec<_> = (0..BCH_INPUT_BITS)
            .map(|_| rng.random_range(0..=1))
            .collect();
        let original = encode_bch(&payload).unwrap();
        for count in [0, 1, 3, 6, 9, 12, 13, 16, 24] {
            for region in ["information", "parity", "mixed"] {
                let info = match region {
                    "parity" => 0,
                    "mixed" => count / 2,
                    _ => count,
                };
                let mut received = original.clone();
                for index in sample(&mut rng, BCH_INPUT_BITS, info) {
                    received[index] ^= 1;
                }
                for index in sample(&mut rng, BCH_PARITY_BITS, count - info) {
                    received[BCH_INPUT_BITS + index] ^= 1;
                }
                print!("bch {seed} {count} {region}");
                analyze(&received, &original, count);
            }
        }
    }
}

// Preserve the original serial recurrence for differential tests only.
fn check_serial(message: &[u8]) {
    let kernel = kernel().unwrap();
    let mut remainder = [0; BCH_PARITY_BITS];
    for bit in message {
        let feedback = bit ^ remainder[BCH_PARITY_BITS - 1];
        for degree in (1..BCH_PARITY_BITS).rev() {
            remainder[degree] = remainder[degree - 1] ^ (kernel.generator[degree] & feedback);
        }
        remainder[0] = kernel.generator[0] & feedback;
    }
    let actual = encode_bch(message).unwrap();
    assert_eq!(&actual[..BCH_INPUT_BITS], message);
    assert!(actual[BCH_INPUT_BITS..].iter().eq(remainder.iter().rev()));
}

#[test]
fn serial_remainder_matches_at_limb_and_shortening_boundaries() {
    for fill in [0, 1] {
        let mut message = vec![fill; BCH_INPUT_BITS];
        check_serial(&message);
        for position in [0, 1, 63, 64, 127, 128, 167, 168, BCH_INPUT_BITS - 1] {
            message[position] ^= 1;
            check_serial(&message);
            message[position] ^= 1;
        }
    }
    let mut rng = ChaCha8Rng::seed_from_u64(41);
    check_serial(
        &(0..BCH_INPUT_BITS)
            .map(|index| (index % 2) as u8)
            .collect::<Vec<_>>(),
    );
    for length in [1, 64, 7016, BCH_INPUT_BITS] {
        let bits: Vec<_> = (0..length).map(|_| rng.random_range(0..=1)).collect();
        check_serial(
            &crate::shortening::Shortening::new(length)
                .unwrap()
                .prepend_bch_zeros(&bits)
                .unwrap(),
        );
    }
}

#[test]
fn all_syndromes_match_direct_evaluation() {
    let kernel = kernel().unwrap();
    let mut rng = ChaCha8Rng::seed_from_u64(197);
    for pattern in 0..8 {
        let mut word: Vec<_> = (0..LDPC_INPUT_BITS)
            .map(|_| rng.random_range(0..=1))
            .collect();
        match pattern {
            0 => word.fill(0),
            1 => word.fill(1),
            2 => {
                word.fill(0);
                word[0] = 1;
                word[LDPC_INPUT_BITS - 1] = 1;
            }
            _ => {}
        }
        let mut expected = [0; BCH_SYNDROMES];
        for (root, syndrome) in expected.iter_mut().enumerate() {
            for (position, bit) in word.iter().rev().enumerate() {
                if *bit != 0 {
                    *syndrome ^= kernel.powers[((root + 1) * position) % BCH_FIELD_ORDER];
                }
            }
        }
        assert_eq!(kernel.syndromes(&word), expected);
    }
}
