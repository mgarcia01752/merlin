/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Basic project's integrity, independent regeneration and effective configuration.
use super::{api, invalid, limit, ProjectError};
use crate::common::constants::{MAX_EMBEDDED_BYTES, MAX_TOTAL_ORIGINAL_BYTES};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Preserves the recipe, generated configuration and corresponding digests for Basic input.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct BasicInput {
    template: String,
    basic_document: String,
    basic_sha256: String,
    generated_document: String,
    generated_sha256: String,
    document: String,
    document_sha256: String,
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Preserve the saved spelling of a semantically unchanged document after reopening.
fn document_text(document: &api::ConfigurationDocument) -> Result<String, ProjectError> {
    let canonical = document.to_json()?;
    if let Some(source) = document.original_bytes() {
        if api::ConfigurationDocument::from_json(source)?.to_json()? == canonical {
            return String::from_utf8(source.to_vec()).map_err(|err| invalid(err.to_string()));
        }
    }
    Ok(canonical)
}

impl BasicInput {
    pub(super) fn capture(simulation: &api::Simulation) -> Result<Self, ProjectError> {
        let basic = simulation
            .basic_source()
            .ok_or_else(|| invalid("Missing Basic project source"))?;
        let current = simulation
            .document()
            .ok_or_else(|| invalid("Missing canonical document"))?;
        let generated_document = document_text(basic.document())?;
        let document = document_text(current)?;
        Ok(Self {
            template: basic.template().to_owned(),
            basic_document: std::str::from_utf8(basic.original_bytes())
                .map_err(|err| invalid(err.to_string()))?
                .to_owned(),
            basic_sha256: basic.original_sha256(),
            generated_sha256: digest(generated_document.as_bytes()),
            document_sha256: digest(document.as_bytes()),
            generated_document,
            document,
        })
    }

    pub(super) fn restore(
        &self,
        mut simulation: api::Simulation,
        options: api::ExperimentOptions,
        observations: api::ReceiverObservationPolicy,
    ) -> Result<(api::Simulation, usize), ProjectError> {
        let mut total = 0usize;
        for (source, expected) in [
            (&self.basic_document, &self.basic_sha256),
            (&self.generated_document, &self.generated_sha256),
            (&self.document, &self.document_sha256),
        ] {
            if source.len() > MAX_EMBEDDED_BYTES {
                return Err(limit(
                    "Basic project embedded document exceeds its byte budget",
                ));
            }
            total = total
                .checked_add(source.len())
                .filter(|total| *total <= MAX_TOTAL_ORIGINAL_BYTES)
                .ok_or_else(|| limit("Basic project original input byte limit"))?;
            if digest(source.as_bytes()) != *expected {
                return Err(invalid("Basic project embedded document SHA-256 mismatch"));
            }
        }
        let basic = api::BasicOfdmaConfiguration::from_json(self.basic_document.as_bytes())
            .map_err(|error| {
                docsis_ofdm_fec::api::ApiError::new(error.category, error.to_string())
            })?;
        if basic.template() != self.template {
            return Err(invalid(
                "Basic project template differs from its source recipe",
            ));
        }
        let generated = api::ConfigurationDocument::from_json(self.generated_document.as_bytes())?;
        let current = api::ConfigurationDocument::from_json(self.document.as_bytes())?;
        simulation.configure_basic(basic.with_generated_document(generated)?)?;
        simulation.configure_basic_edit(current, options, observations)?;
        Ok((simulation, total))
    }
}
