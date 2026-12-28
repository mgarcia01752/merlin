// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Independent release measurements built as an ignored test of the production crate.
use crate::{
    bch::{decode_bch, encode_bch},
    shortening::{ShortenedCodec, Shortening},
    sparse_encoder::SparseEncoder,
    upstream_ldpc::{DocsisLdpcCode::*, LdpcCodec, LdpcSettings},
    BCH_INPUT_BITS,
};
use ldpc_toolbox::codes::dvbs2::Code;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::{hint::black_box, time::Instant};

fn measure<T>(family: &str, stage: &str, length: usize, wire: usize, run: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = black_box(run());
    let ns = start.elapsed().as_nanos();
    println!("sample {family} {stage} {length} {wire} {ns}");
    result
}

fn reliable(word: &[u8]) -> Vec<f64> {
    word.iter()
        .map(|&bit| if bit == 0 { 20.0 } else { -20.0 })
        .collect()
}

#[test]
#[ignore = "explicit release measurements only"]
fn operations() {
    let mut rng = ChaCha8Rng::seed_from_u64(41);
    let matrix = measure("ds", "matrix", 0, 0, || Code::R8_9short.h());
    assert_eq!(matrix.num_cols(), 16200);
    let mut codec = measure("ds", "init", 0, 0, || crate::LdpcCodec::new().unwrap());
    for retained in [BCH_INPUT_BITS, 7016] {
        let geometry = Shortening::new(retained).unwrap();
        let data: Vec<_> = (0..retained).map(|_| rng.random_range(0..=1)).collect();
        let message = geometry.prepend_bch_zeros(&data).unwrap();
        let bch = measure("ds", "bch_encode", BCH_INPUT_BITS, 14400, || {
            encode_bch(&message).unwrap()
        });
        let decoded = measure("ds", "bch_decode", BCH_INPUT_BITS, 14400, || {
            decode_bch(&bch).unwrap()
        });
        assert!(decoded.success && decoded.codeword == bch);
        let input = geometry
            .append_ldpc_zeros(&geometry.remove_bch_zeros(&bch).unwrap())
            .unwrap();
        let word = measure("ds", "encode", 14400, 16200, || {
            codec.encode(&input).unwrap()
        });
        assert!(codec.valid_syndrome(&word));
        let soft = measure("ds", "buffer", 14400, 16200, || reliable(&word));
        let decoded = measure("ds", "decode", 14400, 16200, || {
            codec.decode(&soft, 50).unwrap()
        });
        assert!(decoded.success && decoded.iterations == 0 && decoded.codeword == word);
        let mut pipeline = ShortenedCodec::new(geometry).unwrap();
        let output = measure(
            "ds",
            "pipeline",
            retained,
            geometry.transmitted_bits(),
            || {
                let encoded = pipeline.encode(&data).unwrap();
                pipeline.decode_noiseless(&encoded.transmitted, 50).unwrap()
            },
        );
        assert!(output.success() && output.payload == data);
    }
    for (family, code) in [
        ("long", UpstreamLong),
        ("medium", UpstreamMedium),
        ("short", UpstreamShort),
    ] {
        let matrix = measure(family, "matrix", 0, 0, || code.matrix().unwrap());
        let plan = measure(family, "plan", 0, 0, || {
            SparseEncoder::from_h(&matrix).unwrap()
        });
        let full = code.parameters().information_bits;
        for length in [full, full / 2] {
            let settings = LdpcSettings::new(code, length, 50).unwrap();
            let wire = settings.transmitted_bits();
            let mut codec = measure(family, "init", length, wire, || {
                LdpcCodec::new(settings).unwrap()
            });
            let data: Vec<_> = (0..length).map(|_| rng.random_range(0..=1)).collect();
            let word = measure(family, "encode", length, wire, || {
                codec.encode(&data).unwrap()
            });
            assert!(codec.valid_syndrome(&word));
            if full == length {
                assert_eq!(plan.encode_bits(&data), word);
            }
            let llrs = measure(family, "buffer", length, wire, || reliable(&word));
            let result = measure(family, "decode", length, wire, || {
                codec.decode(&llrs).unwrap()
            });
            assert!(result.converged && result.iterations == 0 && result.information_bits == data);
            let output = measure(family, "pipeline", length, wire, || {
                let encoded = codec.encode(&data).unwrap();
                codec.decode(&reliable(&encoded)).unwrap()
            });
            assert_eq!(output, result);
        }
    }
}
