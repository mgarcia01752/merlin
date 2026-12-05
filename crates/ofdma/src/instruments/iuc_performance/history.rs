/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Project-scoped comparison of independent terminal CMTS observations.
mod compatibility;
use super::{IucCarrierPerformance, IucPerformanceSnapshot};
use crate::{
    error::{invalid, limit},
    simulation::BatchReport,
    PhyResult,
};
use compatibility::Scope;
pub use compatibility::{IucComparison, IucCompatibility};
use merlin_api::{
    retention_support::{capacity_bytes, sum, RetainedPayload},
    ExecutionProgress,
};
use serde::Serialize;
use std::mem::size_of;

/// Desktop/API policy for independently retained reports, including repeated IUCs.
pub const MAX_IUC_HISTORY_RUNS: usize = 16;
/// Aggregate retained payload budget, including reserved entry slots and vector capacities.
pub const MAX_IUC_HISTORY_BYTES: usize = 16 * 1024 * 1024;

/// Immutable values copied from a terminal report. No session, waveform or decoder words are held.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct IucHistoryEntry(IucHistoryRecord);

impl std::ops::Deref for IucHistoryEntry {
    /// The immutable performance record borrowed from this history entry.
    type Target = IucHistoryRecord;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Borrowed data of a prepared snapshot. Only the scientific owner can create an entry.
#[derive(Debug, Serialize)]
#[non_exhaustive]
pub struct IucHistoryRecord {
    /// Host's project/session identity.
    pub session_id: u64,
    /// Host's independent execution identity within that session.
    pub run_token: u64,
    /// Complete original physical grid and whole-run verification/decoder scope.
    pub performance: IucPerformanceSnapshot,
    /// Original physical coverage and requested meaningful source count.
    pub execution: ExecutionProgress,
    /// SHA-256 of the resolved scientific inputs, including effective RF identity.
    pub configuration_digest: [u8; 32],
    /// SHA-256 of the original configuration bytes, when present.
    pub source_digest: Option<[u8; 32]>,
    /// SHA-256 of the original measured provenance envelope, when present.
    pub measurement_digest: Option<[u8; 32]>,
    #[serde(skip)]
    scope: Scope,
}

impl IucHistoryEntry {
    fn dynamic_bytes(&self) -> PhyResult<usize> {
        let view = &self.performance;
        let reference = view.rxmer_reference.as_ref();
        sum([
            capacity_bytes::<IucCarrierPerformance>(view.carriers.capacity()),
            view.fec.iterations_histogram.retained_children(),
            reference
                .map(|value| &value.source_ids)
                .map_or(Some(Default::default()), RetainedPayload::retained_children),
            reference
                .map(|value| &value.contributors)
                .map_or(Some(Default::default()), RetainedPayload::retained_children),
        ])
        .map(|space| space.payload_bytes)
        .ok_or_else(|| limit("iuc_history.bytes"))
    }
}

/// Append-only until explicit removal or clear. Returned references cannot mutate stored results.
#[derive(Debug)]
pub struct IucPerformanceHistory {
    entries: Vec<IucHistoryEntry>,
    max_runs: usize,
    max_bytes: usize,
    retained_bytes: usize,
}

impl Default for IucPerformanceHistory {
    fn default() -> Self {
        Self::new(MAX_IUC_HISTORY_RUNS, MAX_IUC_HISTORY_BYTES)
            .expect("default budget accommodates fixed history slots")
    }
}

impl IucPerformanceHistory {
    /// Creates an independent history with caller-selected ceilings within public limits.
    /// # Arguments
    /// * `max_runs` - Positive maximum report count.
    /// * `max_bytes` - Aggregate retained bytes, including the collection and reserved entry slots.
    /// # Returns
    /// Empty collection. Scientific construction scratch and caller-owned reports are separate.
    /// # Errors
    /// Rejects invalid limits or a byte ceiling too small for the collection itself.
    pub fn new(max_runs: usize, max_bytes: usize) -> PhyResult<Self> {
        if !(1..=MAX_IUC_HISTORY_RUNS).contains(&max_runs) || max_bytes > MAX_IUC_HISTORY_BYTES {
            return Err(limit("iuc_history.limits"));
        }
        let entries = Vec::with_capacity(max_runs);
        let retained_bytes = size_of::<Self>() + entries.capacity() * size_of::<IucHistoryEntry>();
        if retained_bytes > max_bytes {
            return Err(limit("iuc_history.bytes"));
        }
        Ok(Self {
            entries,
            max_runs,
            max_bytes,
            retained_bytes,
        })
    }

    /// Admits one usable terminal projection, leaving all earlier entries intact on rejection.
    /// # Arguments
    /// * `session_id`, `run_token` - Stable application identities, unique together.
    /// * `report` - Independently executed complete or partial upstream receiver result.
    /// # Returns
    /// Unit after publication. The caller can immediately discard the original batch.
    /// # Errors
    /// Rejects repeated identity, unavailable science, count/byte overflow or invalid projection.
    pub fn add(&mut self, session_id: u64, run_token: u64, report: &BatchReport) -> PhyResult<()> {
        self.insert(IucHistoryEntry::from_report(session_id, run_token, report)?)
    }

    /// Moves a prepared projection into this history after the caller validates its session token.
    /// # Arguments
    /// * `entry` - Independent projection prepared from the original terminal report.
    /// # Returns
    /// Unit after admission. Failure leaves existing history unchanged.
    /// # Errors
    /// Rejects duplicate identity or exhaustion of either retention limit.
    pub fn insert(&mut self, entry: IucHistoryEntry) -> PhyResult<()> {
        if self.entries.iter().any(|stored| {
            (stored.session_id, stored.run_token) == (entry.session_id, entry.run_token)
        }) {
            return Err(invalid("iuc_history.duplicate_run"));
        }
        if self.entries.len() >= self.max_runs {
            return Err(limit("iuc_history.count"));
        }
        let next = self
            .retained_bytes
            .checked_add(entry.dynamic_bytes()?)
            .filter(|bytes| *bytes <= self.max_bytes)
            .ok_or_else(|| limit("iuc_history.bytes"))?;
        self.entries.push(entry);
        self.retained_bytes = next;
        Ok(())
    }

    /// Lists original reports in admission order.
    /// # Returns
    /// A read-only slice borrowing this collection without allocation.
    pub fn entries(&self) -> &[IucHistoryEntry] {
        &self.entries
    }

    /// Measures actual retained payload including reserved collection capacity.
    /// # Returns
    /// Data bytes excluding allocator bookkeeping and temporary construction scratch.
    pub fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }

    /// Removes an identified run and releases its scientific storage.
    /// # Arguments
    /// * `session_id`, `run_token` - Original application identities.
    /// # Returns
    /// True only when the entry existed.
    pub fn remove(&mut self, session_id: u64, run_token: u64) -> bool {
        let Some(index) = self
            .entries
            .iter()
            .position(|entry| (entry.session_id, entry.run_token) == (session_id, run_token))
        else {
            return false;
        };
        let removed = self.entries.remove(index);
        self.retained_bytes -= removed
            .dynamic_bytes()
            .expect("admitted immutable footprint");
        true
    }

    /// Releases all scientific results while retaining the fixed entry slots.
    /// # Returns
    /// Unit. Independent active reports and session configuration are untouched.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.retained_bytes =
            size_of::<Self>() + self.entries.capacity() * size_of::<IucHistoryEntry>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::{RunControl, RunStatus, Simulation};

    #[test]
    fn actual_stop_after_first_grant_preserves_partial_denominators() {
        const PLANNED_GRANTS: usize = 3;
        let project = include_bytes!(
            "../../../../../examples/workbench/upstream/ideal-50khz/configuration.json"
        );
        let mut sim = Simulation::new(Default::default()).unwrap();
        sim.configure_json(project).unwrap();
        let mut options = sim.options().clone();
        options.grants = PLANNED_GRANTS;
        sim.set_options(options).unwrap();
        let stop = RunControl::new();
        stop.cancel_after_completed_grants_for_test(1);
        let terminal = sim.run_with_control(&stop).unwrap();
        let mut history = IucPerformanceHistory::default();
        history.add(1, 1, &terminal).unwrap();
        let selection = history.compare(&[(1, 1)]).unwrap();
        assert_eq!(selection.classification, IucCompatibility::Qualified);
        let partial = &selection.runs[0].performance;
        assert_eq!(partial.status, RunStatus::Cancelled);
        assert_eq!(partial.completed_grants, 1);
        assert_eq!(partial.verification.planned_grants, PLANNED_GRANTS);
        assert_eq!(
            partial.verification.compared_source_bits,
            terminal.compared_source_bits
        );
        assert!(
            partial.verification.compared_source_bits < partial.verification.planned_source_bits
        );
        assert_eq!(
            partial.verification.unverified_source_bits,
            terminal.unverified_source_bits
        );
        assert_eq!(partial.verification.ber, terminal.ber);
    }
}
