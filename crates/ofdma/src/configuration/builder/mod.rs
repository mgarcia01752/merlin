/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Additive Basic configuration projects complete scheduled-data recipes into canonical inputs.
mod edit;
mod effective;
pub(crate) use effective::EffectiveCarrierRole;
mod error;
mod fm;
pub use fm::FmExclusionPlan;
mod geometry;
mod inspection;
mod profiles;
mod region;
pub use region::OperatingRegion;
mod template;
mod wire;
use crate::{
    api::{ApiResult, ErrorCode, ExperimentOptions, ReceiverObservationPolicy},
    common::constants::MAX_CONFIGURATION_DOCUMENT_BYTES,
    configuration::ConfigurationDocument,
};
pub use error::BasicOfdmaError;
pub use inspection::BasicProfileInspection;
use merlin_api::{
    retention_support::{sum, RetainedPayload},
    RetainedFootprint,
};
use serde_json::value::RawValue;
use sha2::{Digest, Sha256};
use std::sync::Arc;
use template::{Inputs, TEMPLATE};
use wire::Fields;
/// Returns a generated Basic configuration value or a field-specific admission error.
type Result<T> = std::result::Result<T, BasicOfdmaError>;

/// Versioned Basic OFDMA wire-format discriminator, distinct from canonical documents.
pub const BASIC_OFDMA_FORMAT: &str = "merlin.ofdma";
const BASIC_SCHEMA_VERSION: u32 = 1;
const TOP_LEVEL: &[&str] = &[
    "format",
    "schema_version",
    "template",
    "channel",
    "iuc_profiles",
    "simulation",
    "receiver",
    "output",
    "channel_model",
    "pre_equalization",
];

/// Immutable accepted Basic source, generated canonical state and presentation policies.
#[derive(Debug, Clone, PartialEq)]
pub struct BasicOfdmaConfiguration(Arc<BasicData>);

/// Keeps the original recipe bytes, generated configuration, budgets and profile inspections.
#[derive(Debug, Clone, PartialEq)]
struct BasicData {
    original: Arc<[u8]>,
    document: ConfigurationDocument,
    options: ExperimentOptions,
    policy: ReceiverObservationPolicy,
    profiles: Vec<BasicProfileInspection>,
}

impl BasicOfdmaConfiguration {
    fn bounded_json(bytes: &[u8]) -> Result<&RawValue> {
        if bytes.len() > MAX_CONFIGURATION_DOCUMENT_BYTES {
            return Err(BasicOfdmaError::new(
                ErrorCode::ResourceLimit,
                "document.bytes",
                "",
            ));
        }
        let text = std::str::from_utf8(bytes).map_err(|err| {
            let mut error = BasicOfdmaError::invalid("document.utf8", "");
            error.cause = Some(err.to_string());
            error
        })?;
        wire::check_depth(text)?;
        let raw: &RawValue = serde_json::from_str(text).map_err(|err| {
            let mut error = BasicOfdmaError::invalid("document.json", "");
            error.cause = Some(err.to_string());
            error
        })?;
        Ok(raw)
    }

    /// Admits exact UTF-8 recipe bytes and builds a passive native grant preview.
    ///
    /// # Arguments
    /// * `bytes` - Basic v1 JSON, bounded before decoding or expanding any arrays.
    /// # Returns
    /// Immutable source and generated state with bounded per-profile inspections.
    /// # Errors
    /// Returns the source pointer, stable field, category and available scientific cause.
    pub fn from_json(bytes: &[u8]) -> Result<Self> {
        let raw = Self::bounded_json(bytes)?;
        let root = Fields::read(raw, "", TOP_LEVEL)?;
        if root.value::<String>("format", "document.format")? != BASIC_OFDMA_FORMAT {
            return Err(BasicOfdmaError::invalid("document.format", "/format"));
        }
        if root.value::<u32>("schema_version", "document.version")? != BASIC_SCHEMA_VERSION {
            return Err(BasicOfdmaError::new(
                ErrorCode::UnsupportedCapability,
                "document.version",
                "/schema_version",
            ));
        }
        if root
            .optional::<String>("template", "document.template")?
            .is_some_and(|v| v != TEMPLATE)
        {
            return Err(BasicOfdmaError::new(
                ErrorCode::UnsupportedCapability,
                "document.template",
                "/template",
            ));
        }
        let input = Inputs {
            channel: Fields::read(
                root.required("channel")?,
                "/channel",
                geometry::CHANNEL_FIELDS,
            )?,
            simulation: Fields::read(
                root.required("simulation")?,
                "/simulation",
                template::SIMULATION_FIELDS,
            )?,
            receiver: root.optional_object("receiver", template::RECEIVER_FIELDS)?,
            output: root.optional_object("output", template::OUTPUT_FIELDS)?,
            root,
        };
        let geometry = geometry::Geometry::new(&input.channel)?;
        let profiles = profiles::inventory(&input.root, &geometry)?;
        let outputs = template::Outputs::read(&input.output)?;
        let document = input.document(&geometry, &profiles, &outputs)?;
        let selected = document.simulation.selected_iuc;
        let no_transmit = || {
            BasicOfdmaError::invalid("grant.no_transmit", "/simulation/selected_iuc").iuc(selected)
        };
        if profiles
            .iter()
            .any(|p| p.iuc == selected && p.groups.iter().all(|group| group.modulation_index == 0))
        {
            return Err(no_transmit());
        }
        let (_, options, preview) = document
            .prepare_with_preview()
            .map_err(|err| BasicOfdmaError::native_for_run(err, selected))?;
        if !preview.grant_plan.transmit {
            return Err(no_transmit());
        }
        let policy = outputs.policy(&geometry)?;
        let profiles = inspection::inspections(
            &input, &geometry, &profiles, &document, &options, policy, &outputs,
        )?;
        Ok(Self(Arc::new(BasicData {
            original: Arc::from(bytes),
            document,
            options,
            policy,
            profiles,
        })))
    }

    /// Probes the top-level format member within the bounded configuration prefix.
    ///
    /// # Returns
    /// True once a Basic identity is recognized. Call `from_json` for full admission
    /// including byte, version and duplicate-field checks.
    pub fn is_basic_json(bytes: &[u8]) -> bool {
        wire::has_basic_format(bytes)
    }

    /// Borrows the original recipe bytes including whitespace and final newline.
    ///
    /// # Returns
    /// An immutable view with the same lifetime as this admitted recipe.
    pub fn original_bytes(&self) -> &[u8] {
        &self.0.original
    }

    /// Computes the lowercase SHA-256 of the immutable original recipe.
    ///
    /// # Returns
    /// A new hexadecimal string independent of canonical serialization.
    pub fn original_sha256(&self) -> String {
        format!("{:x}", Sha256::digest(self.original_bytes()))
    }

    /// Borrows the generated canonical source-valid inventory and execution settings.
    ///
    /// # Returns
    /// The accepted template projection, distinct from later session overrides.
    pub fn document(&self) -> &ConfigurationDocument {
        &self.0.document
    }

    /// Borrows all six effective execution budgets and tap choices at original Apply.
    ///
    /// # Returns
    /// The native experiment options corresponding to this recipe.
    pub fn options(&self) -> &ExperimentOptions {
        &self.0.options
    }

    /// Retrieves the immutable observation and soft-metric policy at original Apply.
    ///
    /// # Returns
    /// The validated policy, including independently disabled observers.
    pub fn receiver_observation_policy(&self) -> ReceiverObservationPolicy {
        self.0.policy
    }

    /// Identifies the immutable template used to project this accepted input.
    ///
    /// # Returns
    /// Its stable Basic v1 template identifier.
    pub fn template(&self) -> &'static str {
        TEMPLATE
    }

    /// Looks up one advertised profile without changing selection, source or receiver.
    ///
    /// # Returns
    /// A bounded view of logical groups and every corresponding physical run.
    /// # Errors
    /// An unadvertised IUC returns a diagnostic and leaves all state intact.
    pub fn inspect_profile(
        &self,
        iuc: crate::types::IntervalUsageCode,
    ) -> Result<BasicProfileInspection> {
        self.0
            .profiles
            .iter()
            .find(|p| p.iuc == iuc)
            .cloned()
            .ok_or_else(|| {
                BasicOfdmaError::invalid("profile.unadvertised_iuc", "/iuc_profiles").iuc(iuc)
            })
    }

    /// Restores an independently decoded canonical base with its exact stored bytes.
    ///
    /// # Returns
    /// The same Basic lineage carrying the validated serialization from the project.
    /// # Errors
    /// Missing original bytes or differing typed state, including ordered arrays,
    /// reject before replacing any retained owner.
    pub fn with_generated_document(mut self, document: ConfigurationDocument) -> ApiResult<Self> {
        let invalid = || crate::PhyError::InvalidInput {
            field: "configuration.basic_generated_mismatch",
        };
        let original = document.original_bytes().ok_or_else(invalid)?;
        let verified = ConfigurationDocument::from_json(original)?;
        if verified != document || !self.document().same_contents(&document) {
            return Err(invalid().into());
        }
        Arc::make_mut(&mut self.0).document = document;
        Ok(self)
    }
}
impl RetainedPayload for BasicData {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            original,
            document,
            options,
            policy,
            profiles,
        } = self;
        sum([
            original.retained_children(),
            document.retained_children(),
            options.retained_children(),
            policy.retained_children(),
            profiles.retained_children(),
        ])
    }
}
impl RetainedPayload for BasicOfdmaConfiguration {
    fn retained_children(&self) -> Option<RetainedFootprint> {
        self.0.retained_children()
    }
}
