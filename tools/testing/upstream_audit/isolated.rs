// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Replay raw receiver LLRs through the public US codec, retaining decisions for comparison.
use fec_codec::upstream_ldpc::{DocsisLdpcCode::*, LdpcCodec, LdpcSettings};
use std::{env, fs, path::PathBuf};

fn main() {
    let mut codecs: [Option<LdpcCodec>; 3] = [None, None, None];
    let mut args = env::args().skip(1);
    let root = PathBuf::from(args.next().unwrap());
    let out = PathBuf::from(args.next().unwrap());
    fs::create_dir(&out).unwrap();
    for row in fs::read_to_string(args.next().unwrap()).unwrap().lines() {
        let mut fields = row.split_whitespace();
        let id = fields.next().unwrap();
        let data = root.join(id);
        let input = fs::read(data.join("wire.fp")).unwrap();
        let reference = fs::read(data.join("decision")).unwrap();
        let source = fs::read(data.join("source")).unwrap();
        let mut wire = 0;
        let mut start = 0;
        let mut consumed = 0;
        for (i, word) in fields.enumerate() {
            let spec: Vec<usize> = word.split('/').map(|s| s.parse().unwrap()).collect();
            let [family, info, bits]: [usize; 3] = spec.try_into().unwrap();
            let code = [UpstreamLong, UpstreamMedium, UpstreamShort][family];
            let n = code.parameters().codeword_bits;
            let length = n - code.parameters().information_bits + info;
            let llrs: Vec<_> = input[wire..wire + length * 8]
                .chunks_exact(8)
                .map(|v| f64::from_le_bytes(v.try_into().unwrap()))
                .collect();
            wire += length * 8;
            for limit in [50, 1, 5, 10, 20, 30, 40, 45, 46, 47, 48, 49] {
                if limit > 30 && limit < 50 && id != "920" && id != "10" {
                    continue;
                }
                let settings = LdpcSettings::new(code, info, limit).unwrap();
                let reused =
                    codecs[family].get_or_insert_with(|| LdpcCodec::new(settings).unwrap());
                reused.reconfigure(settings).unwrap();
                let result = reused.decode(&llrs).unwrap();
                if limit == 50 {
                    let fresh = LdpcCodec::new(settings).unwrap().decode(&llrs).unwrap();
                    assert_eq!(result, fresh);
                    assert_eq!(result, reused.decode(&llrs).unwrap());
                }
                let errors = result.information_bits[..bits]
                    .iter()
                    .zip(&source[consumed..consumed + bits])
                    .filter(|(x, y)| x != y)
                    .count();
                let changed = reference[start..start + n]
                    .iter()
                    .zip(&result.mother_codeword)
                    .filter(|(x, y)| x != y)
                    .count();
                let name = format!("{id}-{i}-{limit}");
                fs::write(out.join(name), &result.mother_codeword).unwrap();
                println!(
                    "{id},{i},{limit},{family},{info},{bits},{},{},{},{},{},{errors},{changed}",
                    result.iterations,
                    result.converged,
                    result.parity_valid,
                    result.shortened_zeros_valid,
                    result.hard_decision_changes
                );
            }
            start += n;
            consumed += bits;
        }
        assert_eq!(
            (start, wire, consumed),
            (reference.len(), input.len(), source.len())
        );
    }
}
