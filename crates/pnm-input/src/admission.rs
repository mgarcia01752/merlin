/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Measurement-file admission. Detection selects a decoder; only validated bytes establish identity.
mod classify;
mod validate;

pub use crate::common::constants::{MAX_CAPTURES, MAX_EMBEDDED_BYTES, MAX_TOTAL_ORIGINAL_BYTES};
use crate::{project::ProjectDirection, upstream::MeasuredExperiment};
use docsis_ofdm_fec::api::{FrequencyGrid, NamedCapture, ScenarioKey};
use merlin_api::types::{CaptureTime, MacAddress};
use serde::Serialize;
use std::sync::Arc;
pub use validate::{associate, associate_with_plan, check_configuration};

/// Bounded phases of one independent delivery, including terminal rejection before classification.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
pub enum AdmissionStage {
    Received,
    Decoding,
    Classified,
    Validating,
    Accepted,
    Rejected,
}

/// Native capture families ordered by their dependencies within one gesture.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, PartialOrd, Ord)]
pub enum MeasurementKind {
    Profile,
    ChannelEstimate,
    DownstreamRxmer,
    Ucd,
    AppliedBank,
    UpstreamRxmer,
    LastUpdate,
    Ranging,
    MeasuredPlan,
}

impl MeasurementKind {
    /// Returns the only Workbench direction in which this source can be admitted.
    pub fn direction(self) -> ProjectDirection {
        match self {
            Self::Profile | Self::ChannelEstimate | Self::DownstreamRxmer => {
                ProjectDirection::Downstream
            }
            _ => ProjectDirection::Upstream,
        }
    }
}

/// Field-level diagnostics for recovery; values are original metadata where available.
#[derive(Debug, Clone, Serialize)]
pub struct AdmissionIssue {
    pub category: &'static str,
    pub field: &'static str,
    pub accepted: Option<String>,
    pub incoming: Option<String>,
    pub explanation: String,
}

impl AdmissionIssue {
    /// Describes an issue for which there is no comparable pair of source fields.
    pub fn new(category: &'static str, field: &'static str, explanation: impl ToString) -> Self {
        Self {
            category,
            field,
            accepted: None,
            incoming: None,
            explanation: explanation.to_string(),
        }
    }
    /// Retains both values of a conflicting physical coordinate or source identity.
    pub fn mismatch(
        field: &'static str,
        accepted: impl std::fmt::Debug,
        incoming: impl std::fmt::Debug,
    ) -> Self {
        Self {
            category: "Incompatible measurements",
            field,
            accepted: Some(format!("{accepted:?}")),
            incoming: Some(format!("{incoming:?}")),
            explanation: "The incoming field differs from the accepted source.".into(),
        }
    }
}

/// Observed association fields; an absent coordinate never supplies an inferred identity.
#[derive(Debug, Clone, Default)]
struct Identity {
    cm: Option<MacAddress>,
    cmts: Option<MacAddress>,
    channel: Option<u8>,
    grid: Option<FrequencyGrid>,
    ucd_origin_hz: Option<u32>,
    ucd_spacing_hz: Option<u32>,
    interface: Option<(u32, Vec<u8>, MacAddress, u8)>,
}

/// One classified and decoded source. Delivery and original binary identities can differ.
#[derive(Debug, Clone)]
pub struct MeasurementInput {
    pub kind: MeasurementKind,
    pub delivery: NamedCapture,
    pub sha256: String,
    pub epoch: Option<CaptureTime>,
    pub profile: Option<u8>,
    identity: Identity,
    pub plan: Option<Arc<MeasuredExperiment>>,
}

impl MeasurementInput {
    /// Returns the measured cable-modem and downstream channel identity when present.
    pub fn downstream_identity(&self) -> Option<(MacAddress, u8)> {
        Some((self.identity.cm?, self.identity.channel?))
    }
    /// Exact observed carrier coverage when the decoded source represents it.
    pub fn grid(&self) -> Option<&FrequencyGrid> {
        self.identity.grid.as_ref()
    }
    /// Classifies and validates exact binary or source JSON through its format owner.
    /// The error retains any recognized type even when decoding fails.
    pub fn decode(
        input: NamedCapture,
        direction: ProjectDirection,
    ) -> Result<Self, (Option<MeasurementKind>, AdmissionIssue)> {
        let (kind, json) = classify::detect(input.bytes()).map_err(|e| (None, e))?;
        if kind.direction() != direction {
            return Err((
                Some(kind),
                AdmissionIssue::mismatch("direction", direction, kind.direction()),
            ));
        }
        classify::decode(input, kind, json).map_err(|e| (Some(kind), e))
    }
}

impl From<&ScenarioKey> for Identity {
    fn from(key: &ScenarioKey) -> Self {
        Self {
            cm: Some(key.mac_address),
            channel: Some(key.channel_id),
            grid: Some(key.grid.clone()),
            ..Default::default()
        }
    }
}
