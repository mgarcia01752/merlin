/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Strict persisted upstream settings composed through existing public owners.
mod basic;
use self::basic::BasicInput;
use super::{invalid, limit, ProjectError};
use crate::common::constants::{BASIC_PROJECT_SCHEMA_VERSION, PROJECT_SCHEMA_VERSION};
use crate::{common::constants::MAX_MEASURED_EXPERIMENT_BYTES, upstream::MeasuredExperiment};
use docsis_ofdma::api;
use serde::{Deserialize, Serialize};

/// Specifies how a desktop run distributes its payload across checked upstream profiles.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IucPayloadScope {
    /// Each checked IUC transmits the full requested amount.
    #[default]
    PerIuc,
    /// The checked IUCs divide the requested meaningful bits in ascending code order.
    SharedTotal,
}

/// Saves the desktop IUC selection and its original total or per-IUC execution intent.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IucRunSelection {
    /// Each set bit selects the IUC with the corresponding DOCSIS code.
    pub checked_mask: u16,
    /// Interpretation of the exact meaningful bit count.
    pub payload_scope: IucPayloadScope,
    /// Original user request before splitting it into per-IUC scientific runs.
    pub policy: merlin_api::ExecutionPolicy,
}

/// Holds an upstream source, execution settings and receiver observation budget.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct UpstreamContents {
    #[serde(default, skip_serializing_if = "api::SpectrumSettings::is_default")]
    pub(super) spectrum_analyzer: api::SpectrumSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) iuc_run_selection: Option<IucRunSelection>,
    input: Input,
    options: Options,
    receiver_observations: Observations,
}
/// Selects Basic, canonical or measured input from a saved project.
#[derive(Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum Input {
    BasicOfdma(Box<BasicInput>),
    Configuration {
        document: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        original_document: Option<String>,
    },
    Measured {
        document: String,
    },
}
/// Decodes execution policy, grants and sample and time limits.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Options {
    #[serde(
        default,
        skip_serializing_if = "merlin_api::ExecutionPolicy::is_allocation"
    )]
    execution_policy: merlin_api::ExecutionPolicy,
    grants: usize,
    maximum_samples: usize,
    chunk_samples: usize,
    timeout_ms: u64,
    retained_points: usize,
    retained_taps: Vec<api::Tap>,
}
/// Decodes the allowed receiver frame, scalar and soft-data retention.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Observations {
    maximum_frames: usize,
    maximum_scalar_slots: usize,
    soft: Option<Soft>,
}
/// Decodes the cell and value limits for retained soft-demapper observations.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Soft {
    maximum_cells: usize,
    maximum_words: usize,
    maximum_word_llrs: usize,
}

impl Observations {
    fn policy(&self) -> Result<api::ReceiverObservationPolicy, ProjectError> {
        let mut observations =
            api::ReceiverObservationPolicy::new(self.maximum_frames, self.maximum_scalar_slots)
                .map_err(api::ApiError::from)?;
        if let Some(soft) = &self.soft {
            observations = observations.with_soft_metrics(
                api::SoftObservationPolicy::new(
                    soft.maximum_cells,
                    soft.maximum_words,
                    soft.maximum_word_llrs,
                )
                .map_err(api::ApiError::from)?,
            );
        }
        Ok(observations)
    }
}

impl UpstreamContents {
    pub(super) fn measured_document(&self) -> Option<&[u8]> {
        match &self.input {
            Input::Measured { document } => Some(document.as_bytes()),
            _ => None,
        }
    }

    pub(super) fn version(&self) -> u32 {
        match self.input {
            Input::BasicOfdma(_) => BASIC_PROJECT_SCHEMA_VERSION,
            _ => PROJECT_SCHEMA_VERSION,
        }
    }

    pub(super) fn from_basic(simulation: &api::Simulation) -> Result<Self, ProjectError> {
        let options = simulation.options();
        let policy = simulation.receiver_observation_policy().info();
        Ok(Self {
            iuc_run_selection: None,
            spectrum_analyzer: Default::default(),
            input: Input::BasicOfdma(Box::new(BasicInput::capture(simulation)?)),
            options: Options {
                execution_policy: options.execution_policy,
                grants: options.grants,
                maximum_samples: options.maximum_samples,
                chunk_samples: options.chunk_samples,
                timeout_ms: options.timeout_ms,
                retained_points: options.retained_points,
                retained_taps: options.retained_taps.clone(),
            },
            receiver_observations: Observations {
                maximum_frames: policy.maximum_frames,
                maximum_scalar_slots: policy.maximum_scalar_slots,
                soft: policy.soft_metrics.map(|soft| Soft {
                    maximum_cells: soft.maximum_cells,
                    maximum_words: soft.maximum_words,
                    maximum_word_llrs: soft.maximum_word_llrs,
                }),
            },
        })
    }

    /// Composes a fresh idle session from existing configuration and policy owners.
    /// # Returns
    /// Owned configured session and checked original input byte count.
    /// # Errors
    /// Preserves source, association, execution-budget and observation-policy failures.
    pub(super) fn simulation(&self) -> Result<(api::Simulation, usize), ProjectError> {
        if let Some(selection) = self.iuc_run_selection {
            if selection.checked_mask == 0
                || (selection.payload_scope == IucPayloadScope::SharedTotal
                    && selection
                        .policy
                        .requested_bits()
                        .is_some_and(|bits| bits < u64::from(selection.checked_mask.count_ones())))
            {
                return Err(invalid("Invalid checked IUC payload selection"));
            }
        }
        let options = api::ExperimentOptions {
            execution_policy: self.options.execution_policy,
            grants: self.options.grants,
            maximum_samples: self.options.maximum_samples,
            chunk_samples: self.options.chunk_samples,
            timeout_ms: self.options.timeout_ms,
            retained_points: self.options.retained_points,
            retained_taps: self.options.retained_taps.clone(),
        };
        let mut simulation = api::Simulation::new(api::ExperimentOptions::default())?;
        let original_bytes = match &self.input {
            Input::BasicOfdma(saved) => {
                return saved.restore(simulation, options, self.receiver_observations.policy()?);
            }
            Input::Configuration {
                document,
                original_document,
            } => {
                let accepted = configuration(document, original_document.as_deref())?;
                simulation.configure_document(accepted)?;
                original_document.as_ref().unwrap_or(document).len()
            }
            Input::Measured { document } => {
                if document.len() > MAX_MEASURED_EXPERIMENT_BYTES {
                    return Err(limit("Upstream measured input exceeds its byte budget"));
                }
                let measured = MeasuredExperiment::from_json(document.as_bytes())?;
                let mut sources = measured
                    .ucd_fragments
                    .iter()
                    .chain(measured.rxmer.iter())
                    .chain(measured.pre_eq_initial.iter())
                    .chain(measured.pre_eq_events.iter().map(|event| &event.source));
                let bytes = sources
                    .try_fold(document.len(), |total, source| {
                        total.checked_add(source.bytes.len())
                    })
                    .ok_or_else(|| limit("Upstream original input byte count overflow"))?;
                simulation.configure_measured(measured.admit()?)?;
                bytes
            }
        };
        // Original document options remain inspectable; these saved overrides are explicit.
        simulation.set_options(options)?;
        simulation.set_receiver_observation_policy(self.receiver_observations.policy()?)?;
        // A validated but unconfigured session is not a valid saved upstream project.
        if simulation.configuration().is_none() {
            return Err(invalid("Upstream project has no accepted configuration"));
        }
        Ok((simulation, original_bytes))
    }
}

/// Restores accepted public fields without changing their independent source provenance.
///
/// # Arguments
/// * `document` - Complete current configuration JSON; the public owner validates it.
/// * `original` - Optional exact earlier configuration source, independently bounded
///   and validated. Absent preserves the original single-document contract.
///
/// # Returns
/// Current public fields attached to the original owner's private byte/hash identity.
/// This copies the public transport model only; `configure_document` still owns
/// scientific preparation, execution compatibility and observation validation.
///
/// # Errors
/// Preserves either document's public format, domain and byte-limit errors.
fn configuration(
    document: &str,
    original: Option<&str>,
) -> Result<api::ConfigurationDocument, ProjectError> {
    let current = api::ConfigurationDocument::from_json(document.as_bytes())?;
    let Some(original) = original else {
        return Ok(current);
    };
    let mut source = api::ConfigurationDocument::from_json(original.as_bytes())?;

    // Keep the source owner's private original Arc; assign every public field.
    source.format = current.format;
    source.schema_version = current.schema_version;
    source.presets = current.presets;
    source.selected_preset = current.selected_preset;
    source.simulation = current.simulation;
    Ok(source)
}
