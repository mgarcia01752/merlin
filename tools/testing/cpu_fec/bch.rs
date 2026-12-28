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
