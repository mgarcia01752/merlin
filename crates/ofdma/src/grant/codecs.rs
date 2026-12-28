// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Bounded scratch for one serial grant stream, independent of source state.
use crate::PhyResult;
use fec_codec::upstream_ldpc::{DocsisLdpcCode, LdpcCodec, LdpcSettings};

/// Holds one codec per family for the lifetime of one job.
#[derive(Default)]
pub(crate) struct GrantCodecs {
    slots: [Option<LdpcCodec>; 3],
}

impl GrantCodecs {
    /// Selects exclusive mother-code scratch and reapplies the validated wire
    /// length and iteration cap. Neither source data nor decisions are cached.
    pub(crate) fn get(&mut self, settings: LdpcSettings) -> PhyResult<&mut LdpcCodec> {
        let family = match settings.code() {
            DocsisLdpcCode::UpstreamLong => 0,
            DocsisLdpcCode::UpstreamMedium => 1,
            DocsisLdpcCode::UpstreamShort => 2,
        };
        let slot = &mut self.slots[family];
        match slot {
            Some(codec) => {
                codec.reconfigure(settings)?;
                Ok(codec)
            }
            None => Ok(slot.insert(LdpcCodec::new(settings)?)),
        }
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
                assert_eq!(
                    encoded,
                    LdpcCodec::new(settings).unwrap().encode(&bits).unwrap()
                );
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
