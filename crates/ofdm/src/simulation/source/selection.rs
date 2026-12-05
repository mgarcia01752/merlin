/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Thin selection of continuous PRBS or finite file stages; algorithms keep one owner.
use super::file::FilePayload;
#[cfg(feature = "simulation")]
use super::{
    file::{FileSource, FileSourceSummary, FileVerifier, RecoveredFile},
    Prbs15, PrbsComparison, PrbsSeed, PrbsVerifier,
};
#[cfg(feature = "simulation")]
use crate::SimulationError;
#[cfg(feature = "simulation")]
use fec_codec::parameters::BCH_INPUT_BITS;

use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
/// Immutable shared source configuration; raw file bytes never enter JSON output.
#[derive(Clone, Default, serde::Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PayloadSourceConfig {
    #[default]
    Prbs15,
    File {
        payload: FilePayload,
    },
}
/// Generates meaningful source bits from the selected PRBS or file input.
#[cfg(feature = "simulation")]
pub(crate) enum PayloadSource {
    Prbs {
        generator: Prbs15,
        target: Option<u64>,
    },
    File(FileSource),
}
/// Independently compares recovered bits with the corresponding PRBS or file source.
#[cfg(feature = "simulation")]
pub(crate) enum PayloadVerifier {
    Prbs {
        verifier: PrbsVerifier,
        target: Option<u64>,
    },
    File(FileVerifier),
}
#[cfg(feature = "simulation")]
impl PayloadSourceConfig {
    /// Builds independently owned generation and truth state for a new run.
    /// # Arguments
    /// * `seed` - Continuous PRBS seed; file fill has its own explicit seed.
    /// * `target` - Optional admitted meaningful payload limit for this run.
    /// # Returns
    /// Private source/verifier stages sharing only immutable original file bytes.
    /// # Errors
    /// Rejects invalid PRBS setup before any stream advances.
    pub(crate) fn stages(
        &self,
        seed: PrbsSeed,
        target: Option<u64>,
    ) -> Result<(PayloadSource, PayloadVerifier), SimulationError> {
        Ok(match self {
            Self::Prbs15 => (
                PayloadSource::Prbs {
                    generator: Prbs15::new(seed)?,
                    target,
                },
                PayloadVerifier::Prbs {
                    verifier: PrbsVerifier::new(seed)?,
                    target,
                },
            ),
            Self::File { payload } => (
                PayloadSource::File(FileSource::new(payload.clone())?),
                PayloadVerifier::File(FileVerifier::new(payload.clone())?),
            ),
        })
    }
}
#[cfg(feature = "simulation")]
impl PayloadSource {
    /// Emits the next BCH payload or finite EOF.
    /// # Returns
    /// Complete information bits; continuous PRBS never returns EOF.
    /// # Errors
    /// Propagates bounded source failures.
    pub(crate) fn next_payload(&mut self) -> Result<Option<Vec<u8>>, SimulationError> {
        match self {
            Self::Prbs {
                generator,
                target: None,
            } => generator.next_payload().map(Some),
            Self::Prbs {
                generator,
                target: Some(target),
            } => {
                let count = (*target - generator.position()).min(BCH_INPUT_BITS as u64) as usize;
                if count == 0 {
                    return Ok(None);
                }
                let mut bits = generator.generate(count)?;
                bits.resize(BCH_INPUT_BITS, 0);
                Ok(Some(bits))
            }
            Self::File(source) => source.next_payload(),
        }
    }
    /// Reports meaningful emitted source bits.
    /// # Returns
    /// Cursor independent of coding padding.
    pub(crate) fn position(&self) -> u64 {
        match self {
            Self::Prbs { generator, .. } => generator.position(),
            Self::File(source) => source.position(),
        }
    }
}
#[cfg(feature = "simulation")]
impl PayloadVerifier {
    /// Compares actual decoded payload with independent selected-source truth.
    /// # Arguments
    /// * `bits` - Decoded BCH information payload.
    /// # Returns
    /// Meaningful comparison only, excluding final file padding.
    /// # Errors
    /// Propagates malformed decision/sequence or work-bound failures.
    pub(crate) fn compare(&mut self, bits: &[u8]) -> Result<PrbsComparison, SimulationError> {
        match self {
            Self::Prbs { verifier, target } => {
                let remaining =
                    target.map_or(u64::MAX, |total| total - verifier.totals().bits_tested);
                let meaningful = remaining.min(bits.len() as u64) as usize;
                verifier.compare(&bits[..meaningful])
            }
            Self::File(verifier) => verifier.compare_payload(bits),
        }
    }
    /// Borrows cumulative meaningful comparison totals.
    /// # Returns
    /// Source-ordered file/fill or continuous PRBS totals.
    pub(crate) fn totals(&self) -> &PrbsComparison {
        match self {
            Self::Prbs { verifier, .. } => verifier.totals(),
            Self::File(verifier) => verifier.totals(),
        }
    }
    /// Reports finite-file progress separately from continuous PRBS metadata.
    /// # Arguments
    /// * `source` - Matching generation stage from the same immutable configuration.
    /// # Returns
    /// File counters or None for continuous PRBS.
    pub(crate) fn file_summary(&self, source: &PayloadSource) -> Option<FileSourceSummary> {
        match (self, source) {
            (Self::File(verifier), PayloadSource::File(source)) => {
                Some(verifier.summary(source.position(), source.padding_bits()))
            }
            _ => None,
        }
    }
    /// Copies bounded original-file recovery for API/CLI output.
    /// # Returns
    /// File output or None for continuous PRBS.
    pub(crate) fn recovered_file(&self) -> Option<RecoveredFile> {
        match self {
            Self::File(verifier) => Some(verifier.recovered_file()),
            Self::Prbs { .. } => None,
        }
    }
}

impl RetainedPayload for PayloadSourceConfig {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::Prbs15 => Some(RetainedFootprint::default()),
            Self::File { payload } => {
                merlin_api::retention_support::sum([payload.retained_children()])
            }
        }
    }
}
