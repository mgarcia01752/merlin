/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local ownership; explicit MERLIN schema identities.
 */
//! Explicit source-preserving measured association and model projection.
mod derived;
mod ranging;
use super::{
    bounded_json, constants::MAX_CAPTURE_SOURCE_BYTES, reassemble_ucd, PreEqCapture,
    PreEqCaptureKind, RxmerCapture,
};
use docsis_ofdma::api::*;
pub(crate) use ranging::capture_epoch;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, sync::Arc};

/// One original file and local immutable identity, independent of trial count.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureSource {
    /// Nonzero unique source identity within its input family.
    pub id: u64,
    /// Exact original source bytes, never canonicalized.
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, MAX_CAPTURE_SOURCE_BYTES>"
    )]
    pub bytes: Vec<u8>,
}
/// External association facts missing from one or more capture formats.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureAssociation {
    /// Exact CCAP ID header octets, including all 256 bytes and padding.
    #[serde(
        default,
        deserialize_with = "docsis_ofdma::configuration::serde_limits::optional_vec::<_, _, 256>"
    )]
    pub ccap_id_raw: Option<Vec<u8>>,
    /// Explicit upstream CCAP interface mapping to selected UCD UCID.
    pub if_index: Option<u32>,
    /// Exact RPD identity, zeros for integrated CCAP.
    pub rpd_id: Option<merlin_api::types::RpdIdentifier>,
    /// Exact RPD port associated with that CCAP interface.
    pub rpd_port: Option<u8>,
    /// Downstream management MAC receiving MAP/UCD, explicitly supplied.
    pub cmts_mac: merlin_api::types::MacAddress,
    /// Inclusive source-time admission interval, Unix epoch seconds.
    pub earliest_epoch_seconds: merlin_api::types::CaptureTime,
    /// Inclusive upper bound; never converted to simulation symbol offsets.
    pub latest_epoch_seconds: merlin_api::types::CaptureTime,
    /// Source/exporter evidence for the selected MS-octet-first/Boolean0/1 profile.
    pub adapter_evidence: String,
}
/// Captured update activation; control semantics are explicit external facts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureEvent {
    /// Original applied-bank or last-update file and effective bank identity.
    pub source: CaptureSource,
    /// Strictly increasing physical-symbol activation after initial symbol zero.
    pub symbol: usize,
    /// snapshot, initialize, adjust, ranging_set or ranging_adjust. Source kind must agree.
    pub operation: String,
    /// Required for updates, absent for snapshots; corresponding probe bank.
    pub base_bank: Option<u64>,
    /// Required for updates, absent for snapshots; explicit corresponding probe.
    pub probe: Option<u64>,
    /// External CM-OSSI application status; only success(2) admits replay.
    pub application_status: u8,
}
/// A corresponding probe with immutable bank, source time and activation coordinate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptureProbe {
    /// Nonzero identity referenced by the update's control context.
    pub id: u64,
    /// Effective bank used at this probe, not the latest bank at update reception.
    pub bank_id: u64,
    /// Physical-symbol coordinate strictly before its corresponding update.
    pub symbol: usize,
    /// Source epoch of the observed probe, not synthetic activation time.
    pub epoch_seconds: u32,
}
/// Complete immutable measured candidate; original JSON and file bytes survive runs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasuredExperiment {
    /// Exactly merlin.upstream.measured-experiment, independent of all input/report formats.
    pub format: String,
    /// Exactly one; unknown typed fields/versions reject without implicit migration.
    pub schema_version: merlin_api::types::SchemaVersion,
    /// Complete generic source context including explicit CM/grant/bandwidth.
    pub configuration: ConfigurationDocument,
    /// Ordered complete multipart set, or empty for explicitly supplied JSON channel.
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, 16>"
    )]
    pub ucd_fragments: Vec<CaptureSource>,
    /// External mapping and explicit source interpretation evidence.
    pub association: CaptureAssociation,
    /// Exact source inventory, independent of the number of simulation grants.
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, 256>"
    )]
    pub rxmer: Vec<CaptureSource>,
    /// single, average, hold or interpolate when sources exist; none otherwise.
    pub rxmer_policy: String,
    /// Explicit physical-symbol offsets for hold/interpolate only.
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::optional_vec::<_, _, 256>"
    )]
    pub rxmer_offsets: Option<Vec<usize>>,
    /// Evidence-backed ordered original physical bins for every packed full-bank source.
    /// LastUpdate is independently contiguous and never inherits this map.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "docsis_ofdma::configuration::serde_limits::optional_vec::<_, _, 4096>"
    )]
    packed_applied_bins: Option<Vec<u16>>,
    /// Applied major1 bank, or explicit normative unity reset when absent.
    pub pre_eq_initial: Option<CaptureSource>,
    /// Immutable reset-bank identity, required even for default unity.
    pub pre_eq_initial_id: u64,
    /// Snapshot or externally controlled update activations.
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, 255>"
    )]
    pub pre_eq_events: Vec<CaptureEvent>,
    /// Explicit corresponding probe lineage; no inference from file ordering.
    #[serde(
        deserialize_with = "docsis_ofdma::configuration::serde_limits::bounded_vec::<_, _, 256>"
    )]
    pub probes: Vec<CaptureProbe>,
    #[serde(skip)]
    original: Option<Arc<[u8]>>,
    #[serde(skip)]
    derived: Option<derived::Derived>,
}
fn invalid(field: &'static str) -> ApiError {
    PhyError::Association { field }.into()
}
impl MeasuredExperiment {
    /// Reads the recorded origin of an admitted correction without copying capture bytes.
    /// # Arguments
    /// * `bank_id` - Original plan-local correction bank.
    /// # Returns
    /// Source SHA-256, octet count and optional captured multipart message count.
    /// The initial reset without a source returns None.
    /// # Errors
    /// A foreign bank ID, invalid source extent or malformed ranging envelope.
    pub fn pre_eq_origin(&self, bank_id: u64) -> ApiResult<Option<super::PreEqOrigin>> {
        let (source, multipart) = if bank_id == self.pre_eq_initial_id {
            let Some(source) = self.pre_eq_initial.as_ref() else {
                return Ok(None);
            };
            (source, false)
        } else {
            let event = self
                .pre_eq_events
                .iter()
                .find(|event| event.source.id == bank_id)
                .ok_or_else(|| invalid("pre_eq.bank_id"))?;
            (
                &event.source,
                matches!(event.operation.as_str(), "ranging_set" | "ranging_adjust"),
            )
        };
        source_ids(std::slice::from_ref(source))?;
        let captured_messages = if multipart {
            Some(ranging::captured_parts(source)?)
        } else {
            None
        };
        Ok(Some(super::PreEqOrigin {
            sha256: format!("{:x}", Sha256::digest(&source.bytes)),
            octets: source.bytes.len(),
            captured_messages,
        }))
    }

    /// Parses and fully preflights a finite measured plan, without starting work.
    ///
    /// Accepts a legacy plan or source-preserving derived plan up to 16 MiB. Returns owned
    /// original provenance; bad source, mapping, lineage or composition rejects.
    ///
    /// # Arguments
    /// * `bytes` - Complete measured plan or one bounded non-recursive derivative.
    ///
    /// # Returns
    /// An owned fully preflighted plan with exact original JSON retained.
    ///
    /// # Errors
    /// Rejects unsupported schema, invalid associations, future schedules, incompatible
    /// composition, resource limits or serialization failure before source consumption.
    pub fn from_json(bytes: &[u8]) -> ApiResult<Self> {
        if bytes.len() > crate::common::constants::MAX_MEASURED_EXPERIMENT_BYTES {
            return Err(PhyError::ResourceLimit {
                field: "measured.document_bytes",
            }
            .into());
        }
        let mut plan = derived::Derived::parse(bytes)?;
        plan.original = Some(Arc::from(bytes));
        plan.prepare()?;
        Ok(plan)
    }
    /// Borrows exact admitted plan JSON, including the complete wrapper for a derived input.
    ///
    /// Returns None only for directly constructed typed candidates.
    ///
    /// # Returns
    /// Borrowed exact plan bytes, or None for directly constructed typed plans.
    pub fn original_bytes(&self) -> Option<&[u8]> {
        self.original.as_deref()
    }
    /// Returns the acquisition document carried through an admitted RxMER Designer edit.
    pub(crate) fn acquisition_document(&self) -> Option<&[u8]> {
        self.derived
            .as_ref()
            .map(|edit| edit.original_document.as_bytes())
            .or_else(|| self.original_bytes())
    }
    /// Exports the complete original-valued schema after full preflight.
    ///
    /// Returns bounded JSON; source files retain all original octets.
    ///
    /// # Returns
    /// Owned bounded JSON retaining original-valued fields and source octets.
    ///
    /// # Errors
    /// Rejects unsupported schema, invalid associations, future schedules, incompatible
    /// composition, resource limits or serialization failure before source consumption.
    pub fn to_json(&self) -> ApiResult<String> {
        self.prepare()?;
        if let Some(wrapper) = &self.derived {
            return bounded_json(
                wrapper,
                crate::common::constants::MAX_MEASURED_EXPERIMENT_BYTES,
            );
        }

        bounded_json(
            self,
            crate::common::constants::MAX_MEASURED_EXPERIMENT_BYTES,
        )
    }
    /// Projects measured observations into the existing bounded Rust model owners.
    ///
    /// Returns a frozen experiment/options pair. Raw time and grids stay retained;
    /// normalization/power synthesis are explicit models, never measured RF truth.
    /// Full preflight covers later events and every selected source before admission.
    ///
    /// # Returns
    /// Owned resolved engine input and options; no simulation has started.
    ///
    /// # Errors
    /// Rejects unsupported schema, invalid associations, future schedules, incompatible
    /// composition, resource limits or serialization failure before source consumption.
    pub fn prepare(&self) -> ApiResult<(ExperimentConfig, ExperimentOptions)> {
        let a = &self.association;
        if self.format != "merlin.upstream.measured-experiment" || self.schema_version != 1 {
            return Err(PhyError::Unsupported {
                field: "measured.format_version",
            }
            .into());
        }
        if a.adapter_evidence.trim().is_empty()
            || a.adapter_evidence.len() > 1024
            || a.earliest_epoch_seconds > a.latest_epoch_seconds
            || a.cmts_mac == [0; 6]
            || a.cmts_mac[0] & 1 != 0
            || a.if_index.is_some_and(|index| index == 0)
            || a.ccap_id_raw.as_ref().is_some_and(|id| id.len() != 256)
            || self.ucd_fragments.len() > 16
            || self.rxmer.len() > 256
            || self.pre_eq_events.len() > 255
            || self.probes.len() > 256
            || self.pre_eq_initial_id == 0
        {
            return Err(invalid("measured.association"));
        }
        self.configuration.validate()?;
        let mut document = self.configuration.clone();
        if document.simulation.synthetic_pre_eq.is_some()
            || document.simulation.synthetic_rxmer.is_some()
        {
            return Err(invalid("measured.duplicate_input_owner"));
        }
        let selected = document
            .presets
            .iter()
            .position(|p| p.id == document.selected_preset)
            .ok_or_else(|| invalid("measured.preset"))?;
        if !self.ucd_fragments.is_empty() {
            source_ids(&self.ucd_fragments)?;
            let fragments = self
                .ucd_fragments
                .iter()
                .map(|s| s.bytes.clone())
                .collect::<Vec<_>>();
            let captured = reassemble_ucd(&fragments)?;
            if captured.header().source != a.cmts_mac {
                return Err(invalid("measured.ucd_sender"));
            }
            document.presets[selected].channel = captured
                .project_channel(document.presets[selected].channel.encompassed_bandwidth_hz)?;
        }
        document.validate()?;
        let preset = &document.presets[selected];
        let (mut config, options) = document.prepare()?;
        let us = &config.us_configuration;
        source_ids(&self.rxmer)?;
        if let Some(wrapper) = &self.derived {
            wrapper.validate_inventory(self)?;
        }
        let n = us.waveform().numerology().fft_len();
        let mut targets = Vec::new();
        let mut pre_eq_flag = None;
        let mut previous_rxmer_epoch = None;
        for source in &self.rxmer {
            let captured = RxmerCapture::from_pnm(&source.bytes)?;
            let h = captured.header();
            self.check_time(h.capture_time_epoch_seconds)?;
            if matches!(self.rxmer_policy.as_str(), "hold" | "interpolate")
                && previous_rxmer_epoch.is_some_and(|epoch| epoch > h.capture_time_epoch_seconds)
            {
                return Err(invalid("measured.rxmer_time_order"));
            }
            previous_rxmer_epoch = Some(h.capture_time_epoch_seconds);
            if h.cm_mac != preset.assignment.cm_mac
                || Some(h.if_index) != a.if_index
                || Some(h.ccap_id_raw.as_slice()) != a.ccap_id_raw.as_deref()
                || Some(h.rpd_id) != a.rpd_id
                || Some(h.rpd_port) != a.rpd_port
                || h.number_of_averages == 0
                || h.number_of_averages > 255
                || h.pre_eq_on_off > 1
                || pre_eq_flag.is_some_and(|v| v != h.pre_eq_on_off)
                || h.subcarrier_zero_hz != preset.channel.subcarrier_zero_hz
                || h.subcarrier_spacing_khz != preset.channel.subcarrier_spacing_khz
            {
                return Err(invalid("measured.rxmer_identity_grid_or_profile"));
            }
            pre_eq_flag = Some(h.pre_eq_on_off);
            let mut grid = vec![None; n];
            let first = usize::from(h.first_active_subcarrier);
            let edited = self
                .derived
                .as_ref()
                .map(|plan| plan.capture(source.id, &captured))
                .transpose()?
                .flatten();
            let readings = edited.as_ref().unwrap_or(&captured).readings_db();
            let end = first
                .checked_add(readings.len())
                .filter(|_| first < n)
                .ok_or_else(|| invalid("measured.rxmer_subcarrier_grid"))?;
            grid.get_mut(first..end)
                .ok_or_else(|| invalid("measured.rxmer_subcarrier_grid"))?
                .copy_from_slice(readings);
            targets.push(SyntheticRxmer::new(us, source.id, grid)?);
        }
        config.rxmer = if targets.is_empty() {
            if self.rxmer_policy != "none" || self.rxmer_offsets.is_some() {
                return Err(invalid("measured.rxmer_policy"));
            }
            None
        } else {
            let policy = match (self.rxmer_policy.as_str(), &self.rxmer_offsets) {
                ("single", None) => RxmerPolicy::Single,
                ("average", None) => RxmerPolicy::Average,
                ("hold", Some(offsets)) => RxmerPolicy::Hold {
                    offsets: offsets.clone(),
                },
                ("interpolate", Some(offsets)) => RxmerPolicy::Interpolate {
                    offsets: offsets.clone(),
                },
                _ => return Err(invalid("measured.rxmer_policy")),
            };
            Some(RxmerPlayback::new(us, targets, policy)?)
        };
        if let Some(source) = &self.pre_eq_initial {
            if source.id != self.pre_eq_initial_id {
                return Err(ranging::failure(source.id, "measured.initial_identity"));
            }
            config.pre_eq = self.bank(source, preset, us)?;
        }
        let mut event_sources = Vec::new();
        let mut transactions = BTreeSet::new();
        let mut last_ranging_packet = None;
        let mut effective_ids = BTreeSet::from([self.pre_eq_initial_id]);
        let mut active = vec![(0, self.pre_eq_initial_id)];
        let mut bank_epochs = std::collections::BTreeMap::from([(
            self.pre_eq_initial_id,
            self.pre_eq_initial
                .as_ref()
                .map(|source| {
                    PreEqCapture::from_pnm(&source.bytes)
                        .map(|capture| capture.header().capture_time_epoch_seconds)
                })
                .transpose()?
                .unwrap_or(a.earliest_epoch_seconds),
        )]);
        let mut previous_event_epoch = bank_epochs[&self.pre_eq_initial_id];
        for event in &self.pre_eq_events {
            if event.application_status != 2
                || event.source.id == 0
                || !effective_ids.insert(event.source.id)
            {
                return Err(ranging::failure(
                    event.source.id,
                    "measured.event_status_or_identity",
                ));
            }
            let fail = |field| ranging::failure(event.source.id, field);
            if active
                .last()
                .is_some_and(|(symbol, _)| *symbol >= event.symbol)
                || event.symbol >= us.grant().frames * us.waveform().frame_symbols()
            {
                return Err(fail("pre_eq.activation_symbol"));
            }
            let (event_epoch, operation) = match event.operation.as_str() {
                "ranging_set" | "ranging_adjust" => {
                    let set = event.operation == "ranging_set";
                    let command = ranging::assemble(&event.source, preset, a.cmts_mac, us, set)?;
                    if !transactions.insert(command.transaction) {
                        return Err(fail("ranging.repeated_transaction"));
                    }
                    if last_ranging_packet.is_some_and(|previous| previous >= command.first_packet)
                    {
                        return Err(fail("ranging.transaction_sequence"));
                    }
                    last_ranging_packet = Some(command.last_packet);
                    let (base_bank, probe) =
                        self.probe_base(event, command.epoch, &active, &bank_epochs)?;
                    let operation = if set {
                        PreEqOperation::Initialize {
                            base_bank,
                            probe,
                            values: command.values,
                        }
                    } else {
                        PreEqOperation::RangingAdjust {
                            base_bank,
                            probe,
                            values: command.values,
                        }
                    };
                    (command.epoch, operation)
                }
                operation => {
                    let captured = PreEqCapture::from_pnm(&event.source.bytes)?;
                    self.check_pre_eq(&captured, preset, event.source.id)?;
                    let epoch = captured.header().capture_time_epoch_seconds;
                    let next = match (operation, captured.kind(), event.base_bank, event.probe) {
                        ("snapshot", PreEqCaptureKind::Applied, None, None) => {
                            PreEqOperation::Snapshot(self.project_bank(
                                &captured,
                                event.source.id,
                                us,
                            )?)
                        }
                        (
                            "initialize" | "adjust",
                            PreEqCaptureKind::LastUpdate,
                            Some(_),
                            Some(_),
                        ) => {
                            let (base_bank, probe) =
                                self.probe_base(event, epoch, &active, &bank_epochs)?;
                            let first = usize::from(captured.header().first_active_subcarrier);
                            let mut values = Vec::new();
                            for (offset, &value) in captured.coefficients().iter().enumerate() {
                                let bin = first + offset;
                                if us.excluded().contains(&bin) {
                                    if value != Iq::default() {
                                        return Err(fail("measured.excluded_update"));
                                    }
                                } else {
                                    values.push((bin, value));
                                }
                            }
                            if self.packed_applied_bins.is_some()
                                && values.len()
                                    != us.waveform().numerology().fft_len() - us.excluded().len()
                            {
                                return Err(fail("pre_eq.last_update_incomplete_coverage"));
                            }
                            if operation == "initialize" {
                                PreEqOperation::Initialize {
                                    base_bank,
                                    probe,
                                    values,
                                }
                            } else {
                                PreEqOperation::Adjust {
                                    base_bank,
                                    probe,
                                    values,
                                }
                            }
                        }
                        _ => return Err(fail("measured.operation_context")),
                    };
                    (epoch, next)
                }
            };
            if event_epoch < previous_event_epoch {
                return Err(fail("measured.event_time_order"));
            }
            self.check_time(event_epoch)
                .map_err(|_| fail("measured.capture_time"))?;
            previous_event_epoch = event_epoch;
            active.push((event.symbol, event.source.id));
            bank_epochs.insert(event.source.id, event_epoch);
            event_sources.push(PreEqEvent {
                id: event.source.id,
                symbol: event.symbol,
                operation,
            });
        }
        for probe in &self.probes {
            self.check_time(probe.epoch_seconds)?;
            let effective = active
                .iter()
                .rev()
                .find(|(symbol, _)| *symbol <= probe.symbol)
                .map(|(_, id)| *id);
            if effective != Some(probe.bank_id)
                || probe.symbol >= us.grant().frames * us.waveform().frame_symbols()
                || bank_epochs
                    .get(&probe.bank_id)
                    .is_none_or(|epoch| *epoch > probe.epoch_seconds)
            {
                return Err(invalid("measured.probe_bank_or_time"));
            }
        }
        let probes = self
            .probes
            .iter()
            .map(|p| ProbeReference {
                id: p.id,
                bank_id: p.bank_id,
            })
            .collect();
        config.pre_eq_updates = Some(PreEqPlayback::new(
            us,
            self.pre_eq_initial_id,
            config.pre_eq.clone(),
            event_sources,
            probes,
        )?);
        docsis_ofdma::simulation::preview(&config, &options)?;
        Ok((config, options))
    }
    fn probe_base(
        &self,
        event: &CaptureEvent,
        epoch: u32,
        active: &[(usize, u64)],
        epochs: &std::collections::BTreeMap<u64, u32>,
    ) -> ApiResult<(u64, u64)> {
        let fail = |field| ranging::failure(event.source.id, field);
        let (base, probe) = event
            .base_bank
            .zip(event.probe)
            .ok_or_else(|| fail("measured.operation_context"))?;
        let reference = self
            .probes
            .iter()
            .find(|p| p.id == probe)
            .ok_or_else(|| fail("measured.missing_probe"))?;
        let effective = active
            .iter()
            .rev()
            .find(|(symbol, _)| *symbol <= reference.symbol)
            .map(|(_, id)| *id);
        if reference.bank_id != base
            || effective != Some(base)
            || reference.symbol >= event.symbol
            || reference.epoch_seconds > epoch
            || epochs
                .get(&base)
                .is_none_or(|base_epoch| *base_epoch > reference.epoch_seconds)
        {
            return Err(fail("measured.stale_probe"));
        }
        self.check_time(reference.epoch_seconds)
            .map_err(|_| fail("measured.probe_time"))?;
        Ok((base, probe))
    }
    fn check_time(&self, epoch: u32) -> ApiResult<()> {
        if !(self.association.earliest_epoch_seconds..=self.association.latest_epoch_seconds)
            .contains(&epoch)
        {
            return Err(invalid("measured.capture_time"));
        }
        Ok(())
    }
    fn check_pre_eq(
        &self,
        capture: &PreEqCapture,
        preset: &ConfigurationPreset,
        id: u64,
    ) -> ApiResult<()> {
        let h = capture.header();
        let fail = |field| ranging::failure(id, field);
        self.check_time(h.capture_time_epoch_seconds)
            .map_err(|_| fail("measured.capture_time"))?;
        for (valid, field) in [
            (h.cm_mac == preset.assignment.cm_mac, "pre_eq.cm_mac"),
            (h.cmts_mac == self.association.cmts_mac, "pre_eq.cmts_mac"),
            (
                h.upstream_channel_id == preset.channel.upstream_channel_id,
                "pre_eq.upstream_channel_id",
            ),
            (
                h.subcarrier_zero_hz == preset.channel.subcarrier_zero_hz,
                "pre_eq.subcarrier_zero_hz",
            ),
            (
                h.subcarrier_spacing_khz == preset.channel.subcarrier_spacing_khz,
                "pre_eq.subcarrier_spacing_khz",
            ),
        ] {
            if !valid {
                return Err(fail(field));
            }
        }
        Ok(())
    }
    fn bank(
        &self,
        source: &CaptureSource,
        preset: &ConfigurationPreset,
        us: &UsConfiguration,
    ) -> ApiResult<PreEqBank> {
        let capture = PreEqCapture::from_pnm(&source.bytes)?;
        self.check_pre_eq(&capture, preset, source.id)?;
        self.project_bank(&capture, source.id, us)
    }
    fn project_bank(
        &self,
        capture: &PreEqCapture,
        id: u64,
        us: &UsConfiguration,
    ) -> ApiResult<PreEqBank> {
        if capture.kind() != PreEqCaptureKind::Applied {
            return Err(invalid("measured.expected_applied_bank"));
        }
        let mut raw = vec![Iq::default(); us.waveform().numerology().fft_len()];
        let first = usize::from(capture.header().first_active_subcarrier);
        if let Some(bins) = &self.packed_applied_bins {
            let expected = (0..raw.len()).filter(|bin| !us.excluded().contains(bin));
            if bins.first().copied().map(usize::from) != Some(first)
                || bins.len() != capture.coefficients().len()
                || !bins.iter().map(|&bin| usize::from(bin)).eq(expected)
            {
                return Err(ranging::failure(id, "pre_eq.packed_bin_map"));
            }
            for (&bin, &value) in bins.iter().zip(capture.coefficients()) {
                raw[usize::from(bin)] = value;
            }
            return Ok(PreEqBank::normalized(us, raw, id)?);
        }
        let end = first + capture.coefficients().len();
        if (0..raw.len()).any(|bin| !us.excluded().contains(&bin) && !(first..end).contains(&bin)) {
            return Err(ranging::failure(id, "measured.incomplete_bank"));
        }
        raw[first..end].copy_from_slice(capture.coefficients());
        Ok(PreEqBank::normalized(us, raw, id)?)
    }
    /// Admits this complete capture plan as a typed core configuration.
    ///
    /// # Returns
    /// Owned resolved input, original generic context and immutable provenance.
    /// Loading remains idle and does not advance a source or noise generator.
    ///
    /// # Errors
    /// Rejects any invalid association, future update, composition, provenance
    /// serialization or resource budget before a session can be changed.
    pub fn admit(&self) -> ApiResult<MeasuredConfiguration> {
        let (configuration, options) = self.prepare()?;
        MeasuredConfiguration::new(
            configuration,
            options,
            self.configuration.clone(),
            self.provenance_json()?,
        )
    }
    /// Returns a source-preserving provenance document for completed/partial reports.
    ///
    /// Contains exact plan JSON and file bytes plus their independent SHA-256 hashes.
    ///
    /// # Returns
    /// Owned versioned JSON with original plan, source hashes and model assumptions.
    ///
    /// # Errors
    /// Rejects unsupported schema, invalid associations, future schedules, incompatible
    /// composition, resource limits or serialization failure before source consumption.
    pub fn provenance_json(&self) -> ApiResult<String> {
        self.prepare()?;
        self.configuration.to_json()?;
        /// Associates an input family and source ID with its original capture checksum.
        #[derive(Serialize)]
        struct SourceDigest {
            family: &'static str,
            id: u64,
            sha256: String,
        }
        /// Records the measured plan, original source identities and derived measurement edits.
        #[derive(Serialize)]
        struct Provenance<'plan> {
            format: &'static str,
            schema_version: merlin_api::types::SchemaVersion,
            plan: &'plan MeasuredExperiment,
            original_plan_bytes: Option<&'plan [u8]>,
            source_hashes: Vec<SourceDigest>,
            #[serde(skip_serializing_if = "Option::is_none")]
            derived_rxmer_edits: Option<&'plan [derived::Edit]>,
            model: &'static str,
        }
        let sources = self
            .ucd_fragments
            .iter()
            .map(|source| ("ucd", source))
            .chain(self.rxmer.iter().map(|source| ("rxmer", source)))
            .chain(
                self.pre_eq_initial
                    .iter()
                    .map(|source| ("pre_eq_initial", source)),
            )
            .chain(
                self.pre_eq_events
                    .iter()
                    .map(|e| ("pre_eq_event", &e.source)),
            );
        let hashes = sources
            .map(|(family, source)| SourceDigest {
                family,
                id: source.id,
                sha256: format!("{:x}", Sha256::digest(&source.bytes)),
            })
            .collect();
        bounded_json(
            &Provenance {
                format: "merlin.upstream.measured-provenance",
                schema_version: 1,
                plan: self,
                original_plan_bytes: self
                    .derived
                    .as_ref()
                    .map(|w| w.original_document.as_bytes())
                    .or_else(|| self.original_bytes()),
                derived_rxmer_edits: self.derived.as_ref().map(|w| w.rxmer_edits.as_slice()),
                source_hashes: hashes,
                model: "normalized-corrective-bank-and-equalized-probe-target-unity-residual",
            },
            crate::common::constants::MAX_MEASURED_PROVENANCE_BYTES,
        )
    }
}
fn source_ids(sources: &[CaptureSource]) -> ApiResult<()> {
    let mut ids = BTreeSet::new();
    if sources
        .iter()
        .any(|s| s.id == 0 || s.bytes.len() > MAX_CAPTURE_SOURCE_BYTES || !ids.insert(s.id))
    {
        return Err(invalid("measured.source_identity_or_size"));
    }
    Ok(())
}
