/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Immutable ordinary-coax v1 choices documented in the Basic field ledger.
use super::{
    geometry::Geometry,
    profiles::{assignment, Profile},
    wire::{decode, Fields},
    BasicOfdmaError as Error, Result,
};
use crate::{
    api::{ChannelConfig, ReceiverObservationPolicy, SoftObservationPolicy},
    configuration::{
        ucd::{CmAssignment, OfdmaChannel, TimestampSnapshot},
        ConfigurationDocument, ConfigurationPreset, PreEqDocument, RunSettings, MAX_JOB_SAMPLES,
    },
};
use serde::{de::DeserializeOwned, Serialize};

pub(super) const TEMPLATE: &str = "ordinary-coax-3.1-v1";
pub(super) const SIMULATION_FIELDS: &[&str] = &[
    "selected_iuc",
    "assigned_iucs",
    "frames",
    "grants",
    "minislot_allocation",
    "source",
];
pub(super) const RECEIVER_FIELDS: &[&str] = &[
    "channel_estimation",
    "maximum_pilot_gap",
    "ldpc_max_iterations",
];
pub(super) const OUTPUT_FIELDS: &[&str] = &[
    "fec_report",
    "rxmer",
    "qam_constellation",
    "spectrum",
    "resource_grid",
];
const TEMPLATE_PREFIX: usize = 192;
const TEMPLATE_ROLLOFF: usize = 64;
const TEMPLATE_SYMBOLS: usize = 6;
const TEMPLATE_RANDOMIZATION_SEED: u32 = 0x7f_ffff; // All 23 PHY randomizer stages set.
const SYNTHETIC_SID: u16 = 7;
const CW_MAX_LLRS: usize = 16_200;
const ESTIMATE_SCALARS: usize = 8192;
const SOFT_CELLS: usize = 4;
const ESTIMATE_FRAMES: usize = 1;
const SOFT_WORDS: usize = 1;
const SPECTRUM_TAPS: &[&str] = &["TxOutput", "RxInput"];
const QAM_TAPS: &[&str] = &["TxGrid", "TxPreEq", "RxFft", "RxEqualized"];
const DEFAULT_FRAMES: usize = 2;
const DEFAULT_GRANTS: usize = 1;
const TEMPLATE_CHUNK: usize = 997;
const TEMPLATE_TIMEOUT_MS: u64 = 30_000;
const TEMPLATE_PILOT_GAP: usize = 64;
const TEMPLATE_ITERATIONS: usize = 50;
const DEMAPPER_REFERENCE_VARIANCE: f64 = 0.02;
const EQUALIZER_POWER_FLOOR: f64 = 1e-12;
const DEFAULT_PRBS_SEED: u16 = 1;

/// Selects which instrument outputs a Basic recipe requests.
#[derive(Debug, Serialize)]
pub(super) struct Outputs {
    pub fec_report: bool,
    pub rxmer: bool,
    pub qam_constellation: bool,
    pub spectrum: bool,
    pub resource_grid: bool,
}
impl Outputs {
    pub(super) fn read(fields: &Fields<'_>) -> Result<Self> {
        let enabled = |key| {
            fields
                .optional(key, "output.enabled")
                .map(|value| value.unwrap_or(true))
        };
        Ok(Self {
            fec_report: enabled("fec_report")?,
            rxmer: enabled("rxmer")?,
            qam_constellation: enabled("qam_constellation")?,
            spectrum: enabled("spectrum")?,
            resource_grid: enabled("resource_grid")?,
        })
    }
    fn taps(&self) -> Vec<String> {
        let mut taps = Vec::new();
        if self.spectrum {
            taps.extend(SPECTRUM_TAPS.iter().map(|&name| name.to_owned()));
        }
        if self.qam_constellation {
            taps.extend(QAM_TAPS.iter().map(|&name| name.to_owned()));
        }
        taps
    }
    pub(super) fn policy(&self, geometry: &Geometry) -> Result<ReceiverObservationPolicy> {
        let mut policy = ReceiverObservationPolicy::default();
        if self.rxmer {
            policy = ReceiverObservationPolicy::new(ESTIMATE_FRAMES, ESTIMATE_SCALARS)
                .map_err(|err| Error::native("/output/rxmer", err))?;
        }
        if self.fec_report {
            let soft = SoftObservationPolicy::new(SOFT_CELLS, SOFT_WORDS, CW_MAX_LLRS)
                .map_err(|err| Error::native("/output/fec_report", err))?;
            policy = policy.with_soft_metrics(soft);
        }
        policy
            .validate_mode(geometry.mode)
            .map_err(|err| Error::native("/output/rxmer", err))?;
        Ok(policy)
    }
}

fn model<T: DeserializeOwned>(
    root: &Fields<'_>,
    name: &str,
    discriminator: &str,
    default_model: &str,
    allowed: &'static [&'static str],
) -> Result<Option<T>> {
    let Some(raw) = root.member(name) else {
        return Ok(None);
    };
    let fields = Fields::read(raw, &root.path(name), allowed)?;
    let kind: String = fields.value(discriminator, "model.kind")?;
    if kind == default_model {
        if fields.member("parameters").is_some() {
            return Err(Error::invalid(
                "document.unknown_field",
                fields.path("parameters"),
            ));
        }
        return Ok(None);
    }
    if kind != "synthetic" {
        return Err(Error::invalid("model.kind", fields.path(discriminator)));
    }
    decode(
        fields.required("parameters")?,
        &fields.path("parameters"),
        "model.parameters",
    )
    .map(Some)
}

fn payload_seed(sim: &Fields<'_>) -> Result<u16> {
    let Some(raw) = sim.member("source") else {
        return Ok(DEFAULT_PRBS_SEED);
    };
    let source = Fields::read(raw, "/simulation/source", &["type", "seed"])?;
    if source.value::<String>("type", "source.type")? != "prbs15" {
        return Err(Error::invalid("source.type", source.path("type")));
    }
    let seed = source.value("seed", "source.seed")?;
    crate::source::Prbs15::new(seed)
        .map_err(|err| Error::native("/simulation/source/seed", err))?;
    Ok(seed)
}

/// Borrows the validated sections used to construct an upstream experiment from a recipe.
pub(super) struct Inputs<'a> {
    pub root: Fields<'a>,
    pub channel: Fields<'a>,
    pub simulation: Fields<'a>,
    pub receiver: Fields<'a>,
    pub output: Fields<'a>,
}
impl Inputs<'_> {
    pub(super) fn document(
        &self,
        g: &Geometry,
        profiles: &[Profile],
        outputs: &Outputs,
    ) -> Result<ConfigurationDocument> {
        let (selected, assigned) = assignment(&self.simulation, profiles)?;
        if self
            .simulation
            .optional::<String>("minislot_allocation", "grant.allocation")?
            .is_some_and(|value| value != "all_available")
        {
            return Err(Error::invalid(
                "grant.allocation",
                "/simulation/minislot_allocation",
            ));
        }
        let channel = OfdmaChannel {
            message_type: 51,      // Type 51 OFDMA UCD, MULPI 3.1 §6.4.3.
            management_version: 5, // DOCSIS 3.1 management version.
            upstream_channel_id: 1,
            downstream_channel_id: 1, // Independent synthetic link identities.
            configuration_change_count: 0,
            minislot_size_ticks: 0,
            change_indicator_bitmask: 0,
            preamble_pattern: None,
            ranging_required: None,
            ranging_holdoff_priority: None,
            channel_class_id: None,
            timestamp_snapshot: TimestampSnapshot {
                reserved: 0,
                docsis_timestamp: 0,
                divide_by_20_msb: 0,
                minislot_count: 0,
            },
            cyclic_prefix_samples: self
                .channel
                .optional("cyclic_prefix_samples", "geometry.prefix")?
                .unwrap_or(TEMPLATE_PREFIX),
            rolloff_samples: self
                .channel
                .optional("rolloff_samples", "geometry.rolloff")?
                .unwrap_or(TEMPLATE_ROLLOFF),
            frame_symbols: self
                .channel
                .optional("symbols_per_frame", "geometry.symbols")?
                .unwrap_or(TEMPLATE_SYMBOLS),
            subcarrier_spacing_khz: self
                .channel
                .value("subcarrier_spacing_khz", "geometry.spacing")?,
            subcarrier_zero_hz: g.origin,
            excluded_bands: g.bands(false)?,
            unused_bands: g.bands(true)?,
            randomization_seed: TEMPLATE_RANDOMIZATION_SEED,
            encompassed_bandwidth_hz: g.edges[1] - g.edges[0],
            bursts: profiles.iter().map(Profile::descriptor).collect(),
        };
        let preset = ConfigurationPreset {
            id: TEMPLATE.into(),
            description: "Synthetic ordinary DOCSIS 3.1 scheduled data.".into(),
            vendor_template_id: None,
            channel,
            assignment: CmAssignment {
                cm_mac: [2, 0, 0, 0, 0, 1],
                registered: true,
                assigned_iucs: assigned,
                ranging_sid: SYNTHETIC_SID,
                testing_sid: None,
                sid_cluster: vec![SYNTHETIC_SID],
            },
            map: None,
            probe_map: None,
        };
        let estimator = self
            .receiver
            .optional::<String>("channel_estimation", "receiver.estimator")?
            .unwrap_or_else(|| "frame_flat_ls".into());
        if !matches!(estimator.as_str(), "frame_flat_ls" | "frame_pilot_linear") {
            return Err(Error::invalid(
                "receiver.estimator",
                self.receiver.path("channel_estimation"),
            ));
        }
        let pilot_gap = self
            .receiver
            .optional("maximum_pilot_gap", "receiver.maximum_pilot_gap")?;
        if pilot_gap.is_some() && estimator != "frame_pilot_linear" {
            return Err(Error::invalid(
                "receiver.maximum_pilot_gap",
                self.receiver.path("maximum_pilot_gap"),
            ));
        }
        let retained_taps = outputs.taps();
        let channel = model::<ChannelConfig>(
            &self.root,
            "channel_model",
            "type",
            "ideal",
            &["type", "parameters"],
        )?;
        if let Some(model) = &channel {
            model
                .validate()
                .map_err(|err| Error::native("/channel_model/parameters", err))?;
        }
        let pre_eq = model::<PreEqDocument>(
            &self.root,
            "pre_equalization",
            "mode",
            "unity",
            &["mode", "parameters"],
        )?;
        let run = RunSettings {
            mode: "scheduled_data".into(),
            selected_iuc: selected,
            source_seed: payload_seed(&self.simulation)?,
            grant_id: 1,
            epoch_sample: 0,
            first_frame: 0,
            frames: self
                .simulation
                .optional("frames", "grant.frames")?
                .unwrap_or(DEFAULT_FRAMES),
            grants: self
                .simulation
                .optional("grants", "grant.count")?
                .unwrap_or(DEFAULT_GRANTS),
            minislots: (0..g.slots.len()).collect(),
            maximum_samples: MAX_JOB_SAMPLES,
            chunk_samples: TEMPLATE_CHUNK,
            timeout_ms: TEMPLATE_TIMEOUT_MS,
            retained_points: g.mode.fft_len() * retained_taps.len(),
            retained_taps,
            estimator,
            maximum_pilot_gap: pilot_gap.unwrap_or(TEMPLATE_PILOT_GAP),
            reference_variance: DEMAPPER_REFERENCE_VARIANCE,
            equalizer_power_floor: EQUALIZER_POWER_FLOOR,
            ldpc_iterations: self
                .receiver
                .optional("ldpc_max_iterations", "receiver.ldpc_iterations")?
                .unwrap_or(TEMPLATE_ITERATIONS),
            channel,
            guards: None,
            synthetic_rxmer: None,
            synthetic_pre_eq: pre_eq,
        };
        Ok(ConfigurationDocument::generated(preset, run))
    }
}
