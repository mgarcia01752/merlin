// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Bounded scratch for one serial grant stream, independent of source state.
use crate::PhyResult;
use fec_codec::upstream_ldpc::{DocsisLdpcCode, LdpcCodec, LdpcSettings};

/// Holds one full and one shortened codec per family for the lifetime of one job.
#[derive(Default)]
pub(crate) struct GrantCodecs {
    slots: [Option<(LdpcSettings, LdpcCodec)>; 6],
}

impl GrantCodecs {
    /// Borrows exclusive scratch only when the complete validated settings match.
    ///
    /// A different shortening or iteration cap replaces the family slot after
    /// successful construction. Neither source data nor decisions are cached.
    pub(crate) fn get(&mut self, settings: LdpcSettings) -> PhyResult<&mut LdpcCodec> {
        let family = match settings.code() {
            DocsisLdpcCode::UpstreamLong => 0,
            DocsisLdpcCode::UpstreamMedium => 1,
            DocsisLdpcCode::UpstreamShort => 2,
        };
        let shortened = settings.information_bits() < settings.code().parameters().information_bits;
        let index = family * 2 + usize::from(shortened);
        let slot = &mut self.slots[index];
        if slot.as_ref().is_none_or(|(key, _)| *key != settings) {
            *slot = Some((settings, LdpcCodec::new(settings)?));
        }
        Ok(&mut slot.as_mut().expect("Initialized codec slot").1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reused_decoder_matches_fresh_after_failure_and_settings_changes() {
        let mut scratch = GrantCodecs::default();
        for code in [
            DocsisLdpcCode::UpstreamLong,
            DocsisLdpcCode::UpstreamMedium,
            DocsisLdpcCode::UpstreamShort,
        ] {
            let full = code.parameters().information_bits;
            for (length, limit) in [(full, 5), (full / 2, 10), (full, 50)] {
                let settings = LdpcSettings::new(code, length, limit).unwrap();
                let bits: Vec<_> = (0..length).map(|index| u8::from(index % 3 == 0)).collect();
                let encoded = scratch.get(settings).unwrap().encode(&bits).unwrap();
                let good: Vec<_> = encoded
                    .iter()
                    .map(|&bit| if bit == 0 { 20.0 } else { -20.0 })
                    .collect();
                let mut noisy = good.clone();
                noisy[0] *= -0.1;
                for llrs in [vec![0.0; encoded.len()], noisy, good] {
                    let expected = LdpcCodec::new(settings).unwrap().decode(&llrs).unwrap();
                    assert_eq!(
                        scratch.get(settings).unwrap().decode(&llrs).unwrap(),
                        expected
                    );
                }
            }
        }
    }
}
