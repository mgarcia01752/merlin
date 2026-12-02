/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Bounded projection of the admitted run's frozen allocation and observed receiver ledger.
use super::{
    store::CarrierEnergy, IucAllocation, IucCarrierPerformance, IucMerState,
    IucPerformanceSnapshot, IucRxmerReference,
};
use crate::{
    error::{invalid, limit},
    instruments::MerValue,
    measurements::{PowerSnapshot, RxmerPolicy},
    resources::{
        pilot_view::{project, PilotPatternDetail, PilotPatternMode, PilotPatternRole},
        view::ResourceGridRequest,
    },
    simulation::{sample_duration_ns, BatchReport, RunStatus},
    PhyError, PhyResult,
};

/// Frozen grant-relative comparison coordinate for the optional configured reference.
const REFERENCE_PLAYBACK_SYMBOL: usize = 0;

impl BatchReport {
    /// Checks whether this terminal report owns usable receiver measurements or completed words.
    ///
    /// # Returns
    /// Constant-time availability including decoder failures and observed partial runs.
    pub fn has_iuc_performance(&self) -> bool {
        let store = &self.observations.performance;
        matches!(
            self.status,
            RunStatus::Completed | RunStatus::Cancelled | RunStatus::TimeLimit | RunStatus::Failed
        ) && !self.grants.is_empty()
            && (store.pair_count() > 0 || store.fec.total_cw > 0)
    }

    /// Returns receiver MER, frozen allocation, FEC and independent recovery for the transmitted IUC.
    ///
    /// # Arguments
    /// * `first_carrier` - Original zero-based physical carrier in the admitted FFT.
    /// * `carrier_count` - Number of bins to return, or zero for the remaining spectrum.
    ///
    /// # Returns
    /// An owned bounded window with whole-run scalar coverage. Missing carrier observations
    /// remain missing. Repeated calls do not restart the receiver or consult the live session.
    ///
    /// # Errors
    /// Unavailable receiver result, invalid report extent or invalid requested FFT range.
    pub fn iuc_performance(
        &self,
        first_carrier: usize,
        carrier_count: usize,
    ) -> PhyResult<IucPerformanceSnapshot> {
        if !self.has_iuc_performance() {
            return Err(PhyError::Unsupported {
                field: "iuc_performance.no_receiver_result",
            });
        }
        let identity = self.grants[0].identity;
        let verification = self.verification()?;
        let configuration = &self.configuration.us_configuration;
        let profile = configuration.selected_profile();
        let grid = project(
            configuration,
            identity.generation,
            profile.iuc(),
            PilotPatternMode::Scheduled,
            ResourceGridRequest {
                first_carrier,
                carrier_count,
                ..Default::default()
            },
        )?;
        let (rxmer_reference, configured) = self.configured_performance_reference()?;
        let store = &self.observations.performance;
        let mut carriers = Vec::with_capacity(grid.carrier_count);
        for cell in grid.cells {
            let index = cell.physical_carrier;
            let context = cell
                .detail
                .ok_or_else(|| invalid("iuc_performance.carrier"))?;
            let power = configured.get(index).copied().flatten();
            carriers.push(carrier_projection(
                index,
                context,
                store.carriers.get(index),
                power,
            ));
        }
        let mut fec = store.fec.clone();
        if fec.total_cw != verification.completed_codewords {
            return Err(invalid("iuc_performance.completed_words"));
        }
        if fec.total_cw > 0 {
            let iterations = fec
                .iterations_histogram
                .iter()
                .enumerate()
                .map(|(iterations, count)| iterations as f64 * *count as f64)
                .sum::<f64>();
            fec.mean_iterations = Some(iterations / fec.total_cw as f64);
        }
        let observed_samples = match self.streamed_grants {
            Some(summary) => summary.received_samples,
            None => self.grants.iter().try_fold(0_usize, |sum, grant| {
                sum.checked_add(grant.received_samples)
                    .ok_or_else(|| limit("iuc_performance.received_samples"))
            })?,
        };
        Ok(IucPerformanceSnapshot {
            run_id: identity.run,
            configuration_generation: identity.generation,
            iuc: grid.iuc,
            profile_id: grid.profile_id,
            upstream_channel_id: configuration.ucd_channel_id(),
            spacing_hz: grid.spacing_hz,
            fft_bins: grid.fft_samples,
            first_carrier,
            first_grant_id: identity.grant,
            started_grants: verification.started_grants,
            completed_grants: verification.completed_grants,
            status: self.status,
            elapsed_ms: self.elapsed_ms,
            observed_samples,
            observation_duration_ns: sample_duration_ns(observed_samples)?,
            mer_method: "reference_aided_equalized_payload_and_complementary",
            rxmer_reference,
            carriers,
            fec,
            verification,
            transmitted_source_bits: self.execution.transmitted_bits,
        })
    }

    fn configured_performance_reference(
        &self,
    ) -> PhyResult<(Option<IucRxmerReference>, Vec<Option<f64>>)> {
        let Some(playback) = &self.configuration.rxmer else {
            return Ok((None, Vec::new()));
        };
        let (policy, time_varying) = match playback.reference_policy() {
            RxmerPolicy::Single => ("single", false),
            RxmerPolicy::Average => ("average", false),
            RxmerPolicy::Hold { .. } => ("hold", true),
            RxmerPolicy::Interpolate { .. } => ("interpolate", true),
        };
        let PowerSnapshot {
            powers,
            contributors,
        } = playback.at(REFERENCE_PLAYBACK_SYMBOL)?;
        let provenance = if self.measurement_provenance_json.is_some() {
            "accepted_playback_with_measurement_provenance"
        } else {
            "accepted_synthetic_playback"
        };
        Ok((
            Some(IucRxmerReference {
                policy,
                source_ids: playback.source_ids(),
                playback_symbol: REFERENCE_PLAYBACK_SYMBOL,
                contributors,
                time_varying,
                provenance,
            }),
            powers,
        ))
    }
}

fn carrier_projection(
    carrier: usize,
    context: PilotPatternDetail,
    observations: Option<&CarrierEnergy>,
    configured_power: Option<f64>,
) -> IucCarrierPerformance {
    let allocation = match context.role {
        PilotPatternRole::Data | PilotPatternRole::Complementary | PilotPatternRole::KnownPilot => {
            IucAllocation::Allocated
        }
        PilotPatternRole::ZeroLoaded => IucAllocation::ZeroLoaded,
        PilotPatternRole::Excluded => IucAllocation::Excluded,
        PilotPatternRole::Unused => IucAllocation::Unused,
        PilotPatternRole::Unallocated => IucAllocation::Unallocated,
    };
    let (mer_state, mer_db) = match observations {
        None => (IucMerState::TapDisabled, None),
        Some(entry) if entry.energy_overflow => (IucMerState::EnergyOverflow, None),
        Some(energy) => match energy.matched.value() {
            MerValue::FiniteDb(value) => (IucMerState::Finite, Some(value)),
            MerValue::ZeroError => (IucMerState::ZeroError, None),
            MerValue::Unavailable if energy.matched.pairs == 0 => {
                (IucMerState::NoObservations, None)
            }
            MerValue::Unavailable => (IucMerState::NoReferenceEnergy, None),
        },
    };
    IucCarrierPerformance {
        carrier,
        frequency_hz: context.frequency_hz,
        allocation,
        group_index: context.modulation_group,
        pilot_pattern: context.pilot_pattern,
        loading: context.configured_data_loading,
        role_first_symbol: context.role,
        data_pairs: observations.map_or(0, |entry| entry.matched.pairs - entry.complementary_pairs),
        complementary_pairs: observations.map_or(0, |entry| entry.complementary_pairs),
        reference_energy: observations
            .filter(|entry| !entry.energy_overflow)
            .map(|entry| entry.matched.reference_energy),
        error_energy: observations
            .filter(|entry| !entry.energy_overflow)
            .map(|entry| entry.matched.error_energy),
        mer_db,
        mer_state,
        configured_rxmer_db: configured_power.map(|power| {
            -merlin_dsp::common::constants::POWER_RATIO_DECIBEL_FACTOR * power.log10()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        instruments::iuc_performance::PerformanceStore,
        resources::{Cell, CellRole},
        types::Iq,
    };

    #[test]
    fn multigrant_energy_overflow_preserves_counts_and_marks_measurement_unavailable() {
        let mut store = PerformanceStore::new(1, 1);
        let source = Iq { re: 1.0, im: 0.0 };
        // Each per-grant squared error is representable. Their sum exceeds f64::MAX.
        let received = Iq { re: 1e154, im: 0.0 };
        let cell = Cell {
            symbol: 0,
            carrier: 0,
            role: CellRole::Complementary,
            loading: 1,
            gain: 1.0,
            bit_offset: 0,
        };
        for _ in 0..3 {
            store.observe_pair(&cell, source, received);
        }
        let context = PilotPatternDetail {
            role: PilotPatternRole::Complementary,
            frequency_hz: None,
            minislot_index: Some(0),
            modulation_group: Some(0),
            configured_data_loading: Some(1),
            pilot_pattern: None,
            edge: None,
            grant_id: Some(1),
        };
        let row = carrier_projection(0, context, store.carriers.first(), None);
        assert_eq!(store.pair_count(), 3);
        assert_eq!(row.complementary_pairs, 3);
        assert_eq!(row.mer_state, IucMerState::EnergyOverflow);
        assert_eq!(
            (row.reference_energy, row.error_energy, row.mer_db),
            (None, None, None)
        );
    }
}
