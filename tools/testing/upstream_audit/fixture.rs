// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Regression for the fourth word in archived upstream row 920.
use fec_codec::upstream_ldpc::{DocsisLdpcCode, LdpcCodec, LdpcSettings};

fn main() {
    let mut args = std::env::args().skip(1);
    let data = std::fs::read_to_string(args.next().unwrap()).unwrap();
    let values: Vec<_> = data
        .lines()
        .skip(1)
        .enumerate()
        .map(|(index, line)| {
            let (position, bits) = line.split_once(",0x").unwrap();
            assert_eq!(position.parse::<usize>().unwrap(), index);
            f64::from_bits(u64::from_str_radix(bits, 16).unwrap())
        })
        .collect();
    assert_eq!(values.len(), 700);
    let settings = LdpcSettings::new(DocsisLdpcCode::UpstreamShort, 420, 50).unwrap();
    let mut codec = LdpcCodec::new(settings).unwrap();
    let result = codec.decode(&values).unwrap();
    let observed = (
        result.iterations,
        result.converged,
        result.parity_valid,
        result.hard_decision_changes,
    );
    assert!(result.shortened_zeros_valid);
    assert_eq!(result, codec.decode(&values).unwrap());
    assert_eq!(
        result,
        LdpcCodec::new(settings).unwrap().decode(&values).unwrap()
    );
    let expected = match args.next().as_deref() {
        Some("22") => (47, true, true, 73),
        Some("24") => (50, false, false, 57),
        _ => panic!("Supply diagnostic runtime 22 or 24 explicitly"),
    };
    assert_eq!(observed, expected);
    println!("Reproduced word four: {observed:?}");
}
