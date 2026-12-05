/*
 * Copyright 2026 MORGANA contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local ownership; explicit MERLIN schema identities.
 */
//! Exclusive Rust session; validation and execution remain in the shared core.
mod basic;
mod report_retention;
use super::{
    ApiError, ApiResult, BatchReport, ExperimentConfig, ExperimentOptions, ExperimentPreview,
    RunControl,
};
use crate::{
    simulation::{preview, run_observed},
    PhyError,
};
use merlin_api::{
    retention_support::{sum, RetainedPayload},
    RetainedFootprint,
};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_id() -> ApiResult<u64> {
    NEXT_ID
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |id| id.checked_add(1))
        .map_err(|_| {
            ApiError::Domain(PhyError::ResourceLimit {
                field: "api.identity",
            })
        })
}

/// Idle mutable API session; scientific inputs/results are owned Rust values.
///
/// Rust's exclusive mutable borrow serializes configure/run operations. Native
/// adapters additionally expose Busy while executing without their session lock.
pub struct Simulation {
    options: ExperimentOptions,
    configuration: Option<ExperimentConfig>,
    generation: u64,
    document: Option<super::ConfigurationDocument>,
    measured_provenance: Option<String>,
    basic_source: Option<super::BasicOfdmaConfiguration>,
    receiver_observations: super::ReceiverObservationPolicy,
}

impl Simulation {
    /// Validates finite `options` and constructs an idle unconfigured session.
    ///
    /// Returns an owned session; no source, channel, thread or file is started.
    /// Invalid budgets reject without allocating simulation buffers.
    pub fn new(options: ExperimentOptions) -> ApiResult<Self> {
        options.validate()?;
        Ok(Self {
            options,
            configuration: None,
            generation: 0,
            document: None,
            measured_provenance: None,
            basic_source: None,
            receiver_observations: super::ReceiverObservationPolicy::default(),
        })
    }
    /// Atomically accepts typed synthetic `configuration` through shared admission.
    ///
    /// Returns unit; failed admission preserves the prior accepted configuration,
    /// generation and run settings. Loading never runs or consumes source.
    pub fn configure(&mut self, configuration: ExperimentConfig) -> ApiResult<()> {
        preview(&configuration, &self.options)?;
        self.receiver_observations
            .validate_mode(configuration.us_configuration.waveform().numerology())?;
        let generation = next_id()?;
        self.configuration = Some(configuration);
        self.document = None;
        self.measured_provenance = None;
        self.basic_source = None;
        self.generation = generation;
        Ok(())
    }
    /// Parses and atomically accepts a bounded generic US Configuration document.
    ///
    /// `bytes` is borrowed UTF-8 JSON. Returns unit; failure preserves accepted
    /// input/options/generation, and loading never starts work or consumes source.
    pub fn configure_json(&mut self, bytes: &[u8]) -> ApiResult<()> {
        let document = super::ConfigurationDocument::from_json(bytes)?;
        self.configure_document(document)
    }
    /// Atomically accepts a complete source-valid selected document and budgets.
    ///
    /// Returns unit; all preserved inventory/control fields remain inspectable.
    /// Unsupported selected execution modes reject before changing accepted state.
    pub fn configure_document(&mut self, document: super::ConfigurationDocument) -> ApiResult<()> {
        let (configuration, mut options) = document.prepare()?;
        if !self.options.execution_policy.is_allocation() {
            options.execution_policy = self.options.execution_policy;
            preview(&configuration, &options)?;
        }
        self.receiver_observations
            .validate_mode(configuration.us_configuration.waveform().numerology())?;
        let generation = next_id()?;
        self.configuration = Some(configuration);
        self.options = options;
        self.document = Some(document);
        self.measured_provenance = None;
        self.basic_source = None;
        self.generation = generation;
        Ok(())
    }
    /// Atomically accepts a capture-adapter-prepared measured configuration.
    ///
    /// Loading is idle. Original generic context remains separate from captured
    /// channel projection, and reports retain provenance on cancellation.
    ///
    /// # Arguments
    /// * `prepared` - Owned, fully admitted measured input and execution settings.
    ///
    /// # Returns
    /// Unit after replacing configuration, settings and generation together.
    ///
    /// # Errors
    /// Returns a resource error if no new session identity can be allocated;
    /// failure preserves all previously accepted input and settings.
    pub fn configure_measured(
        &mut self,
        mut prepared: super::MeasuredConfiguration,
    ) -> ApiResult<()> {
        if prepared.options.execution_policy.is_allocation()
            && !self.options.execution_policy.is_allocation()
        {
            prepared.options.execution_policy = self.options.execution_policy;
            preview(&prepared.configuration, &prepared.options)?;
        }
        self.receiver_observations.validate_mode(
            prepared
                .configuration
                .us_configuration
                .waveform()
                .numerology(),
        )?;
        let generation = next_id()?;
        self.configuration = Some(prepared.configuration);
        self.options = prepared.options;
        self.document = Some(prepared.document);
        self.measured_provenance = Some(prepared.provenance_json);
        self.basic_source = None;
        self.generation = generation;
        Ok(())
    }
    /// Borrows the retained original generic document, including unused presets.
    ///
    /// Returns None for a typed-only configuration; later option changes are
    /// separate accepted settings and never rewrite the source document.
    pub fn document(&self) -> Option<&super::ConfigurationDocument> {
        self.document.as_ref()
    }

    /// Borrows the current validated runtime options without advancing the source.
    ///
    /// This includes construction options before configuration and overrides
    /// accepted by `set_options`, which may differ from the original document.
    /// No allocation, validation, configuration or execution occurs.
    ///
    /// # Returns
    /// The actual immutable options, valid for this session borrow. Clone them
    /// when an owned snapshot must survive later mutation or session disposal.
    pub fn options(&self) -> &ExperimentOptions {
        &self.options
    }

    /// Atomically replaces runtime `options`, retaining accepted scientific input.
    ///
    /// Returns unit; invalid budgets or incompatible aggregate work preserve state.
    /// No accepted source/RNG state advances during this operation.
    pub fn set_options(&mut self, options: ExperimentOptions) -> ApiResult<()> {
        options.validate()?;
        if let Some(config) = &self.configuration {
            preview(config, &options)?;
        }
        self.options = options;
        Ok(())
    }
    /// Replaces only the run intent, preserving channel configuration and all execution budgets.
    /// # Arguments
    /// * `policy` - The original allocation or a positive meaningful-bit target.
    /// # Returns
    /// Unit after the existing option validator admits this change.
    /// # Errors
    /// Invalid or unaffordable requests preserve the previously accepted options.
    pub fn set_execution_policy(&mut self, policy: merlin_api::ExecutionPolicy) -> ApiResult<()> {
        let mut options = self.options.clone();
        options.execution_policy = policy;
        self.set_options(options)
    }
    /// Atomically replaces optional completed receiver-estimate retention budgets.
    /// # Arguments
    /// * `policy` - Validated aggregate frame/scalar policy, independent of runtime options.
    /// # Returns
    /// Unit without changing accepted generation, source, configuration or existing reports.
    /// # Errors
    /// Rejects insufficient scalar space for the accepted numerology, preserving the old policy.
    pub fn set_receiver_observation_policy(
        &mut self,
        policy: super::ReceiverObservationPolicy,
    ) -> ApiResult<()> {
        if let Some(configuration) = &self.configuration {
            policy.validate_mode(configuration.us_configuration.waveform().numerology())?;
        }
        self.receiver_observations = policy;
        Ok(())
    }

    /// Inspects optional receiver observation budgets without starting work.
    /// # Returns
    /// An owned immutable policy; default disables retention independently of I/Q taps.
    pub fn receiver_observation_policy(&self) -> super::ReceiverObservationPolicy {
        self.receiver_observations
    }

    /// Returns owned current readiness, resource counts and discovered inventory.
    ///
    /// Missing configuration returns MissingSetting; no processing is triggered.
    pub fn preview(&self) -> ApiResult<ExperimentPreview> {
        Ok(preview(
            self.configuration
                .as_ref()
                .ok_or(ApiError::MissingSetting)?,
            &self.options,
        )?)
    }
    /// Plans independent run intent against the current upstream allocation and resource caps.
    /// # Arguments
    /// * `policy` - Full configured allocation or a positive meaningful payload target in bits.
    /// # Returns
    /// Passive native counts and TX waveform duration including guards and rolloff.
    /// # Errors
    /// Missing configuration, unsupported schedule or the same admission limit as Start.
    pub fn execution_plan(
        &self,
        policy: merlin_api::ExecutionPolicy,
    ) -> ApiResult<merlin_api::ExecutionPlan> {
        let mut options = self.options.clone();
        options.execution_policy = policy;
        Ok(preview(
            self.configuration
                .as_ref()
                .ok_or(ApiError::MissingSetting)?,
            &options,
        )?
        .execution)
    }

    /// Inspects the authoritative configured base-grant allocation without executing science.
    /// # Arguments
    /// * `request` - Original frame/symbol/carrier viewport and at-most-16384 cell budget.
    /// # Returns
    /// Owned resource roles, original visits/timing and unchanged accepted generation.
    /// No source/RNG advances and no receiver or transmitter is started.
    /// # Errors
    /// MissingSetting before configure; shared frame/extent/resource/overflow errors otherwise.
    pub fn resource_grid(
        &self,
        request: super::ResourceGridRequest,
    ) -> ApiResult<super::ResourceGridSnapshot> {
        let configuration = self
            .configuration
            .as_ref()
            .ok_or(ApiError::MissingSetting)?;
        let grid = crate::resources::view::view(&configuration.us_configuration, request)?;
        let transmission_planned = crate::grant::select(grid.grant_bits)?.transmit;
        Ok(super::ResourceGridSnapshot {
            format: super::resources::RESOURCE_GRID_FORMAT,
            schema_version: super::resources::RESOURCE_GRID_SCHEMA_VERSION,
            configuration_generation: self.generation,
            transmission_planned,
            grid,
        })
    }
    /// Inspects an advertised IUC using the same pilot geometry as the upstream transmitter.
    /// # Arguments
    /// * `iuc` - Advertised profile identity, independent of the current grant choice.
    /// * `mode` - A full-profile pattern template, or the actual admitted base grant.
    /// * `request` - Physical viewport and positive output bin budget. Each symbol retains a column.
    /// # Returns
    /// Owned exact cells or bounded carrier aggregates, leaving generation, source and scheduling unchanged.
    /// # Errors
    /// Rejects absent settings, unsupported profile, unmatched scheduled IUC, invalid frame, extent or budget.
    pub fn pilot_pattern(
        &self,
        iuc: crate::types::IntervalUsageCode,
        mode: super::PilotPatternMode,
        request: super::ResourceGridRequest,
    ) -> ApiResult<super::PilotPatternSnapshot> {
        let configuration = self
            .configuration
            .as_ref()
            .ok_or(ApiError::MissingSetting)?;
        Ok(crate::resources::pilot_view::project(
            &configuration.us_configuration,
            self.generation,
            iuc,
            mode,
            request,
        )?)
    }
    /// Inspects configured C, deterministic H or their composite without starting a simulation.
    /// # Arguments
    /// * `request` - Original base-grant symbol/frequency window, finite budget and impulse opt-in.
    /// # Returns
    /// Owned configured transfer and optional periodic inverse with the unchanged accepted generation.
    /// Source, receiver, channel stream and RNG state do not advance.
    /// # Errors
    /// MissingSetting before configure; shared extent, budget, finite-arithmetic and static-H
    /// capability failures otherwise. Nonzero frequency offset rejects H/composite queries.
    pub fn configured_response(
        &self,
        request: super::ConfiguredResponseRequest,
    ) -> ApiResult<super::ConfiguredResponseSnapshot> {
        let configuration = self
            .configuration
            .as_ref()
            .ok_or(ApiError::MissingSetting)?;
        let mut response = crate::instruments::response::configured(configuration, request)?;
        response.configuration_generation = Some(self.generation);
        Ok(response)
    }

    /// Reads an accepted upstream RxMER input on the physical carrier grid.
    ///
    /// # Arguments
    /// * `source_index` - Zero-based admitted source, or None for effective power playback.
    /// * `symbol` - Physical symbol in the finite base grant.
    /// # Returns
    /// The dB series, optional RF centers and provenance weights, or None when the
    /// configured channel has no RxMER input. This read leaves simulation state unchanged.
    /// # Errors
    /// Missing configuration, invalid source/symbol selection or unrepresentable combined power.
    pub fn configured_rxmer(
        &self,
        source_index: Option<usize>,
        symbol: usize,
    ) -> ApiResult<Option<super::ConfiguredRxmerSnapshot>> {
        let config = self.configuration().ok_or(ApiError::MissingSetting)?;
        config
            .rxmer
            .as_ref()
            .map(|playback| {
                playback.configured_snapshot(
                    &config.us_configuration,
                    self.generation,
                    source_index,
                    symbol,
                )
            })
            .transpose()
            .map_err(ApiError::from)
    }

    /// Runs the complete finite experiment using a fresh cancellation handle.
    ///
    /// Returns owned completed/partial report; shared engine errors retain causes.
    /// Each call starts the accepted source seed anew, independently of old reports.
    pub fn run(&mut self) -> ApiResult<BatchReport> {
        self.run_with_control(&RunControl::new())
    }
    /// Executes the same frozen engine with independently shared `control`.
    ///
    /// Returns owned science, preserving completed FEC/source outcomes on cancel.
    /// Missing settings, admission or an already-running control return typed errors.
    pub fn run_with_control(&mut self, control: &RunControl) -> ApiResult<BatchReport> {
        let config = self
            .configuration
            .as_ref()
            .ok_or(ApiError::MissingSetting)?;
        let mut report = run_observed(
            config,
            &self.options,
            next_id()?,
            self.generation,
            control,
            self.receiver_observations,
        )?;
        report.measurement_provenance_json = self.measured_provenance.clone();
        report.source_configuration_json = self
            .document
            .as_ref()
            .map(|document| document.to_json())
            .transpose()?;
        if let Some(document) = &self.document {
            report.source_configuration_original = document.original_bytes().map(<[u8]>::to_vec);
            report.source_configuration_sha256 = document.original_sha256();
        }
        Ok(report)
    }
    /// Borrows accepted typed input for inspection without executing work.
    ///
    /// Returns None before configure; caller cannot mutate session state here.
    pub fn configuration(&self) -> Option<&ExperimentConfig> {
        self.configuration.as_ref()
    }
}

impl RetainedPayload for Simulation {
    /// Visits all owned children, including spare capacity and private caches.
    ///
    /// # Returns
    /// Checked additional payload/entry/shared-root quantities; no cloning or science.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            options,
            configuration,
            generation,
            document,
            measured_provenance,
            basic_source,
            receiver_observations,
        } = self;
        sum([
            options.retained_children(),
            configuration.retained_children(),
            generation.retained_children(),
            document.retained_children(),
            measured_provenance.retained_children(),
            basic_source.retained_children(),
            receiver_observations.retained_children(),
        ])
    }
}

impl Simulation {
    /// Measures the complete currently retained session without advancing science.
    ///
    /// # Returns
    /// Target-layout fixed root plus requested payload capacities, ordered-entry
    /// counts and conservatively repeated shared roots. Includes original source,
    /// options, configuration, provenance and private caches. Excludes allocator,
    /// tree-node and reference-count headers; this is not heap/RSS or a future
    /// output/workspace bound. No serialization, allocation or mutation occurs.
    ///
    /// # Errors
    /// ResourceLimit with field `retained_footprint` on checked arithmetic overflow.
    pub fn retained_footprint(&self) -> ApiResult<RetainedFootprint> {
        merlin_api::retention_support::retained_footprint(self)
            .ok_or_else(|| crate::error::limit("retained_footprint").into())
    }
}
