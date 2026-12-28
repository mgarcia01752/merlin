// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Isolated batch scaling with LLRs from a measured full-length payload word.
use crate::{
    concatenated::ConcatenatedCodec,
    upstream_ldpc::{DocsisLdpcCode, LdpcCodec, LdpcSettings},
    BCH_INPUT_BITS, LDPC_CODEWORD_BITS, LDPC_INPUT_BITS,
};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::Instant,
};

/// One exclusive codec per worker, with no channel or source state.
enum Worker {
    Downstream(ConcatenatedCodec),
    Upstream(LdpcCodec),
}

impl Worker {
    fn new(downstream: bool) -> Self {
        if downstream {
            Self::Downstream(ConcatenatedCodec::new().unwrap())
        } else {
            Self::Upstream(
                LdpcCodec::new(
                    LdpcSettings::new(DocsisLdpcCode::UpstreamLong, LDPC_INPUT_BITS, 50).unwrap(),
                )
                .unwrap(),
            )
        }
    }

    fn process(&mut self, word: &[u8], llrs: &[f64]) -> (u64, usize, bool) {
        let mut hash = DefaultHasher::new();
        match self {
            Self::Downstream(codec) => {
                let encoded = codec.encode(&word[..BCH_INPUT_BITS]).unwrap();
                assert_eq!(encoded.ldpc_codeword, word);
                let result = codec.decode(llrs, 50).unwrap();
                result.bch.codeword.hash(&mut hash);
                result.ldpc.codeword.hash(&mut hash);
                result.bch.corrected_bits.hash(&mut hash);
                (hash.finish(), result.ldpc.iterations, result.ldpc.success)
            }
            Self::Upstream(codec) => {
                assert_eq!(codec.encode(&word[..LDPC_INPUT_BITS]).unwrap(), word);
                let result = codec.decode(llrs).unwrap();
                result.mother_codeword.hash(&mut hash);
                (hash.finish(), result.iterations, result.converged)
            }
        }
    }
}

#[test]
#[ignore = "requires explicit first-word fixture and worker budget"]
fn scaling() {
    let path = std::env::var("MERLIN_WORD").unwrap();
    let count: usize = std::env::var("MERLIN_WORKERS").unwrap().parse().unwrap();
    assert!((1..=std::thread::available_parallelism().unwrap().get().min(256)).contains(&count));
    let file = std::path::Path::new(&path)
        .file_name()
        .unwrap()
        .to_str()
        .unwrap();
    let downstream = match file.split('-').next() {
        Some("downstream") => true,
        Some("upstream") => false,
        _ => panic!("Use a downstream- or upstream- fixture filename"),
    };
    let data = std::fs::read(&path).unwrap();
    assert_eq!(data.len(), LDPC_CODEWORD_BITS * 9);
    let (word, soft) = data.split_at(LDPC_CODEWORD_BITS);
    let llrs: Vec<_> = soft
        .as_chunks::<8>()
        .0
        .iter()
        .map(|bytes| f64::from_le_bytes(*bytes))
        .collect();
    let mut workers: Vec<_> = (0..count).map(|_| Worker::new(downstream)).collect();
    let expected = workers[0].process(word, &llrs);
    for size in [1, 4, 8, 16, 32, 64, 128, 256] {
        let mut results = vec![(0, 0, false); size];
        let chunk = size.div_ceil(count);
        let sync = Instant::now();
        std::thread::scope(|scope| {
            for output in results.chunks_mut(chunk) {
                scope.spawn(move || output.fill(std::hint::black_box(expected)));
            }
        });
        println!("dispatch {count} {size} {}", sync.elapsed().as_nanos());
        results.fill((0, 0, false));
        let start = Instant::now();
        std::thread::scope(|scope| {
            for (worker, output) in workers.iter_mut().zip(results.chunks_mut(chunk)) {
                let input = &llrs;
                scope.spawn(move || {
                    for item in output {
                        *item = worker.process(word, input);
                    }
                });
            }
        });
        let ns = start.elapsed().as_nanos();
        assert!(results.iter().all(|&item| item == expected));
        println!(
            "scale {count} {size} {ns} {} {} {}",
            expected.0, expected.1, expected.2
        );
    }
}
