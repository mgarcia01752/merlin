/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Pairwise scientific admission over the original physical coordinates and frozen inputs.
use super::{IucHistoryEntry, IucPerformanceHistory, MAX_IUC_HISTORY_BYTES};
use crate::{
    error::{invalid, limit},
    simulation::{BatchReport, RunStatus},
    PhyResult,
};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Fingerprints waveform, allocation, receiver, channel and playback to compare IUC runs.
#[derive(Debug)]
pub(super) struct Scope {
    waveform: [u8; 32],
    allocation: [u8; 32],
    receiver: [u8; 32],
    propagation: [u8; 32],
    playback: [u8; 32],
}

fn digest(value: impl Serialize) -> PhyResult<[u8; 32]> {
    // Stream admitted model fields into the digest without retaining a second serialized model.
    let mut hash = Sha256::new();
    serde_json::to_writer(&mut hash, &value).map_err(|_| invalid("iuc_history.configuration"))?;
    Ok(hash.finalize().into())
}

impl IucHistoryEntry {
    /// Prepares an independent comparison snapshot for subsequent guarded admission.
    /// # Arguments
    /// * `session_id`, `run_token` - Host identities associated with this exact terminal callback.
    /// * `report` - Immutable upstream evidence, retained by its original owner.
    /// # Returns
    /// Bounded owned projection suitable for moving across threads without the original report.
    /// # Errors
    /// Propagates unavailable receiver, projection and retained-size errors.
    pub fn from_report(session_id: u64, run_token: u64, report: &BatchReport) -> PhyResult<Self> {
        let performance = report.iuc_performance(0, 0)?;
        let cfg = &report.configuration;
        let channel = &cfg.us_configuration;
        let grant = channel.grant();
        let rf_origin = performance
            .carriers
            .first()
            .and_then(|row| row.frequency_hz);
        let scope = Scope {
            waveform: digest((channel.waveform(), channel.excluded()))?,
            allocation: digest((
                &grant.minislots,
                grant.frames,
                grant.first_frame,
                grant.epoch_sample,
                &cfg.guards,
            ))?,
            receiver: digest(&cfg.receiver)?,
            propagation: digest((&cfg.channel, &cfg.pre_eq, &cfg.pre_eq_updates))?,
            playback: digest(&cfg.rxmer)?,
        };
        let entry = Self(super::IucHistoryRecord {
            session_id,
            run_token,
            configuration_digest: digest((
                cfg,
                rf_origin,
                performance.upstream_channel_id,
                &report.options,
            ))?,
            source_digest: report
                .source_configuration_original
                .as_deref()
                .map(|bytes| Sha256::digest(bytes).into()),
            measurement_digest: report
                .measurement_provenance_json
                .as_deref()
                .map(|text| Sha256::digest(text.as_bytes()).into()),
            performance,
            execution: report.execution,
            scope,
        });
        if entry.dynamic_bytes()? + std::mem::size_of::<Self>() > MAX_IUC_HISTORY_BYTES {
            return Err(limit("iuc_history.bytes"));
        }
        Ok(entry)
    }
}

/// Scientific disposition of a selected set of runs.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IucCompatibility {
    /// Matching scientific conditions and observed populations.
    Compatible,
    /// Original curves may be overlaid with the stated scope qualifications.
    Qualified,
    /// The selected runs cannot share a physical receiver overlay.
    Incompatible,
}

/// Borrowed original observations, with no averaging, interpolation or recreated receiver data.
#[derive(Debug, Serialize)]
pub struct IucComparison<'a> {
    /// Worst pairwise disposition in the complete selection.
    pub classification: IucCompatibility,
    /// Distinct scientific explanations for all contributing checks.
    pub reasons: Vec<&'static str>,
    /// Original entries in request order. Incompatible selections have no overlay.
    pub runs: Vec<&'a IucHistoryEntry>,
}

impl IucComparison<'_> {
    fn note(&mut self, disposition: IucCompatibility, reason: &'static str) {
        self.classification = self.classification.max(disposition);
        if !self.reasons.contains(&reason) {
            self.reasons.push(reason);
        }
    }

    fn inspect(&mut self, entry: &IucHistoryEntry) {
        use IucCompatibility::{Incompatible, Qualified};
        let p = &entry.performance;
        if !p.carriers.iter().any(|c| c.frequency_hz.is_some()) {
            self.note(
                Incompatible,
                "Absolute RF carrier frequencies are unavailable.",
            );
        }
        if p.status != RunStatus::Completed {
            self.note(
                Qualified,
                "Partial terminal run; coverage includes only observed work.",
            );
        }
        if !p
            .carriers
            .iter()
            .any(|c| c.data_pairs != 0 || c.complementary_pairs != 0)
        {
            self.note(
                Qualified,
                "Receiver MER observations are unavailable for a selected run.",
            );
        }
        if p.rxmer_reference
            .as_ref()
            .is_some_and(|reference| reference.time_varying)
        {
            self.note(
                Qualified,
                "Configured RxMER is time-varying; reference shown at playback symbol zero.",
            );
        }
    }

    fn pair(&mut self, left: &IucHistoryEntry, right: &IucHistoryEntry) {
        use IucCompatibility::{Incompatible, Qualified};
        let (a, b) = (&left.performance, &right.performance);
        if a.spacing_hz != b.spacing_hz {
            self.note(
                Incompatible,
                "Different OFDMA numerologies; compare each spacing separately.",
            );
        }
        if left.scope.waveform != right.scope.waveform
            || a.upstream_channel_id != b.upstream_channel_id
            || a.carriers.len() != b.carriers.len()
            || a.carriers.iter().zip(&b.carriers).any(|(x, y)| {
                (x.carrier, x.frequency_hz, x.allocation)
                    != (y.carrier, y.frequency_hz, y.allocation)
            })
        {
            self.note(
                Incompatible,
                "Physical RF grid, waveform, channel or carrier allocation differs.",
            );
        }
        if left.scope.allocation != right.scope.allocation
            || a.carriers
                .iter()
                .zip(&b.carriers)
                .any(|(x, y)| x.pilot_pattern != y.pilot_pattern)
        {
            self.note(
                Incompatible,
                "Grant geometry, timing or pilot allocation differs.",
            );
        }
        if a.mer_method != b.mer_method {
            self.note(
                Incompatible,
                "Receiver measurement planes or methods differ.",
            );
        }
        if left.scope.playback != right.scope.playback {
            self.note(
                Incompatible,
                "Configured RxMER inputs or playback settings differ.",
            );
        }
        if left.scope.propagation != right.scope.propagation {
            self.note(Incompatible, "Channel or CM Pre-Eq settings differ.");
        }
        if left.scope.receiver != right.scope.receiver {
            self.note(
                Incompatible,
                "Receiver estimator, confidence or decoder settings differ.",
            );
        }
        if left.measurement_digest != right.measurement_digest {
            self.note(
                Qualified,
                "Original measurement provenance envelopes differ.",
            );
        }
        if a.observed_samples != b.observed_samples
            || a.verification.source_seed != b.verification.source_seed
            || a.verification.compared_source_bits != b.verification.compared_source_bits
            || a.carriers.iter().zip(&b.carriers).any(|(x, y)| {
                (x.data_pairs, x.complementary_pairs) != (y.data_pairs, y.complementary_pairs)
            })
        {
            self.note(
                Qualified,
                "Observed sample populations, source or grant coverage differ.",
            );
        }
    }
}

impl IucPerformanceHistory {
    /// Compares an explicit set of retained runs using original RF bins and receiver measurements.
    /// # Arguments
    /// * `selection` - Unique session/run identity pairs in the desired order.
    /// # Returns
    /// A bounded borrowed comparison, including scientific reasons and separate input references.
    /// # Errors
    /// Rejects an empty, oversized, unknown or duplicate selection.
    pub fn compare(&self, selection: &[(u64, u64)]) -> PhyResult<IucComparison<'_>> {
        if selection.is_empty() || selection.len() > self.max_runs {
            return Err(invalid("iuc_history.selection"));
        }
        let mut result = IucComparison {
            classification: IucCompatibility::Compatible,
            reasons: Vec::new(),
            runs: Vec::new(),
        };
        let mut selected = Vec::with_capacity(selection.len());
        for (index, key) in selection.iter().enumerate() {
            if selection[..index].contains(key) {
                return Err(invalid("iuc_history.duplicate_selection"));
            }
            let entry = self
                .entries
                .iter()
                .find(|e| (e.session_id, e.run_token) == *key)
                .ok_or_else(|| invalid("iuc_history.unknown_run"))?;
            result.inspect(entry);
            for &previous in &selected {
                result.pair(previous, entry);
            }
            selected.push(entry);
        }
        if result.classification != IucCompatibility::Incompatible {
            result.runs = selected;
        }
        Ok(result)
    }
}
