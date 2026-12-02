/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Whole-schedule outcomes and bounded detail coverage for long finite jobs.
use super::GrantReport;
use crate::{instruments::FecSummary, PhyResult};
use serde::Serialize;

/// Whole-run grant and decoder counters when only a prefix of grant details is retained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct StreamedGrantSummary {
    /// Maximum records in each of the started-grant and not-started ID prefixes.
    pub retained_grant_limit: usize,
    /// Started grants including a final partial or failed grant.
    pub started_grants: usize,
    /// Grants that reached normal processing completion, regardless of decoder success.
    pub completed_grants: usize,
    /// Number of consecutive grants never started, beginning at `first_not_started_grant`.
    pub not_started_grants: usize,
    /// First scheduled grant ID after the started prefix, absent after all grants start.
    pub first_not_started_grant: Option<u64>,
    /// Actual transmitted waveform samples across all started grants.
    pub emitted_samples: usize,
    /// Actual received samples including the causal channel drain.
    pub received_samples: usize,
    /// Actual incomplete symbol windows across all started grants.
    pub missing_symbols: usize,
    /// Emitted final transport-fill bits across all started grants.
    pub transport_padding_bits: usize,
    /// Emitted FEC parity bits across all started grants.
    pub parity_bits: usize,
    /// Emitted outer-grant pad bits across all started grants.
    pub grant_padding_bits: usize,
    /// Actual whole-schedule receiver decisions, including failed outcomes and pending words.
    pub fec: FecSummary,
}

impl StreamedGrantSummary {
    /// Initializes whole-run counters before the first grant starts.
    ///
    /// # Arguments
    /// * `retained_grant_limit` - Admitted maximum number of detailed grant records.
    /// * `planned_words` - Total planned decoder outcomes in the finite schedule.
    ///
    /// # Returns
    /// Empty counters with every planned word pending.
    pub(super) fn new(retained_grant_limit: usize, planned_words: usize) -> Self {
        Self {
            retained_grant_limit,
            started_grants: 0,
            completed_grants: 0,
            not_started_grants: 0,
            first_not_started_grant: None,
            emitted_samples: 0,
            received_samples: 0,
            missing_symbols: 0,
            transport_padding_bits: 0,
            parity_bits: 0,
            grant_padding_bits: 0,
            fec: FecSummary::new(planned_words),
        }
    }

    /// Credits one started grant before releasing any unretained decoder vectors.
    ///
    /// # Arguments
    /// * `grant` - Original completed or partial grant at the next schedule position.
    ///
    /// # Returns
    /// Unit after advancing coverage and accounting for every completed decoder outcome.
    ///
    /// # Errors
    /// Rejects unrepresentable decoder totals or more decisions than scheduled.
    pub(super) fn record(&mut self, grant: &GrantReport) -> PhyResult<()> {
        self.started_grants += 1;
        self.completed_grants += usize::from(grant.completed);
        self.emitted_samples += grant.emitted_samples;
        self.received_samples += grant.received_samples;
        self.missing_symbols += grant.missing_symbols;
        self.transport_padding_bits += grant.transport_padding_bits;
        self.parity_bits += grant.parity_bits;
        self.grant_padding_bits += grant.grant_padding_bits;
        for word in &grant.words {
            self.fec.record(word)?;
        }
        Ok(())
    }
}
