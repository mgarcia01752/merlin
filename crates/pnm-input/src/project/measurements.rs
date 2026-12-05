/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Lossless upstream inspection inventory around an optional independently admitted project.
use super::*;
use crate::admission::{associate_with_plan, check_configuration, MeasurementInput};
use base64::{engine::general_purpose::STANDARD, Engine};
use docsis_ofdm_fec::api::NamedCapture;
use sha2::{Digest, Sha256};

/// Original delivery distinct from the decoded binary inside a capture-source envelope.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Original {
    name: String,
    sha256: String,
    base64: String,
}

/// Wire contents of a nonrecursive upstream measurement workbench.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Measurements {
    base_project: Option<String>,
    originals: Vec<Original>,
}

impl Measurements {
    pub(super) fn base(&self) -> Result<Option<Project>, ProjectError> {
        self.base_project
            .as_ref()
            .map(|text| {
                let header: Header = serde_json::from_str(text).map_err(malformed)?;
                if !matches!(
                    header.schema_version,
                    PROJECT_SCHEMA_VERSION | BASIC_PROJECT_SCHEMA_VERSION
                ) {
                    return Err(invalid("Invalid nested upstream project version"));
                }
                let project = Project::from_bytes(text.as_bytes())?;
                if project.direction() != ProjectDirection::Upstream {
                    return Err(invalid("Expected upstream base project"));
                }
                Ok(project)
            })
            .transpose()
    }
    fn sources(&self, base: Option<&Project>) -> Result<Vec<MeasurementInput>, ProjectError> {
        if self.originals.is_empty() || self.originals.len() > MAX_CAPTURES {
            return Err(limit("Invalid upstream measurement inventory size"));
        }
        let measured = base
            .and_then(Project::measured_document)
            .map(crate::upstream::MeasuredExperiment::from_json)
            .transpose()?;
        let simulation = if measured.is_none() {
            base.map(Project::upstream_simulation).transpose()?
        } else {
            None
        };
        let mut sources = Vec::new();
        let mut total = 0;
        for item in &self.originals {
            if item.name.len() > MAX_EMBEDDED_NAME_BYTES
                || item.base64.len() > MAX_EMBEDDED_BASE64_BYTES
            {
                return Err(limit("Embedded measurement exceeds limits"));
            }
            let bytes = STANDARD
                .decode(&item.base64)
                .map_err(|e| invalid(e.to_string()))?;
            total += bytes.len();
            if total > MAX_TOTAL_ORIGINAL_BYTES
                || item.sha256 != format!("{:x}", Sha256::digest(&bytes))
            {
                return Err(invalid("Embedded measurement size or SHA-256 differs"));
            }
            let input = NamedCapture::new(&item.name, bytes)?;
            let measurement = MeasurementInput::decode(input, ProjectDirection::Upstream)
                .map_err(|(_, e)| invalid(e.explanation))?;
            if let Some(config) = simulation.as_ref().and_then(Simulation::document) {
                check_configuration(&measurement, config)
                    .map_err(|issue| invalid(format!("{}: {}", issue.field, issue.explanation)))?;
            }
            associate_with_plan(&sources, &measurement, 0, 0, measured.as_ref())
                .map_err(|issue| invalid(format!("{}: {}", issue.field, issue.explanation)))?;
            sources.push(measurement);
        }
        Ok(sources)
    }
    pub(super) fn metadata(
        &self,
    ) -> Result<(usize, docsis_ofdm_fec::api::SpectrumSettings), ProjectError> {
        let base = self.base()?;
        let sources = self.sources(base.as_ref())?;
        let size = sources
            .iter()
            .map(|s| s.delivery.bytes().len())
            .sum::<usize>();
        Ok((
            size + base.as_ref().map_or(0, |p| p.original_input_bytes),
            base.map(|p| p.spectrum_analyzer()).unwrap_or_default(),
        ))
    }
}

impl Project {
    /// Saves accepted upstream deliveries around an optional existing executable project.
    /// Original file bytes and names are embedded and revalidated before return.
    pub fn from_measurements(
        base: Option<&[u8]>,
        inputs: &[MeasurementInput],
    ) -> Result<Self, ProjectError> {
        if inputs.is_empty() || inputs.len() > MAX_CAPTURES {
            return Err(limit("Invalid measurement count"));
        }
        if base.is_some_and(|bytes| bytes.len() > MAX_WORKBENCH_BYTES)
            || inputs.iter().any(|m| {
                m.delivery.name().len() > MAX_EMBEDDED_NAME_BYTES
                    || m.delivery.bytes().len() > MAX_EMBEDDED_BYTES
            })
            || inputs
                .iter()
                .try_fold(0usize, |size, m| size.checked_add(m.delivery.bytes().len()))
                .is_none_or(|size| size > MAX_TOTAL_ORIGINAL_BYTES)
        {
            return Err(limit(
                "Upstream measurement input exceeds the project budget",
            ));
        }
        let contents = Measurements {
            base_project: base
                .map(|b| {
                    std::str::from_utf8(b)
                        .map(str::to_owned)
                        .map_err(|e| invalid(e.to_string()))
                })
                .transpose()?,
            originals: inputs
                .iter()
                .map(|i| Original {
                    name: i.delivery.name().into(),
                    sha256: format!("{:x}", Sha256::digest(i.delivery.bytes())),
                    base64: STANDARD.encode(i.delivery.bytes()),
                })
                .collect(),
        };
        let envelope = Output {
            schema_version: MEASUREMENT_PROJECT_SCHEMA_VERSION,
            application: "MERLIN",
            direction: ProjectDirection::Upstream,
            contents: &Contents::Measurements(contents),
        };
        Self::from_bytes(crate::upstream::bounded_json(&envelope, MAX_WORKBENCH_BYTES)?.as_bytes())
    }
    /// Restores the inspection inventory without creating a scientific session.
    pub fn measurements(&self) -> Result<Vec<MeasurementInput>, ProjectError> {
        match &self.contents {
            Contents::Measurements(m) => m.sources(m.base()?.as_ref()),
            _ => Ok(Vec::new()),
        }
    }
    /// Borrows the exact measured experiment in an ordinary executable upstream project.
    pub fn measured_document(&self) -> Option<&[u8]> {
        match &self.contents {
            Contents::Upstream(contents) => contents.measured_document(),
            _ => None,
        }
    }
    /// Borrows the original executable base, if supplied in a measurement workbench.
    pub fn measurement_base(&self) -> Option<&[u8]> {
        match &self.contents {
            Contents::Measurements(m) => m.base_project.as_deref().map(str::as_bytes),
            _ => None,
        }
    }
    /// Identifies a measurement project even when every capture is inspection-only.
    pub fn is_measurement_project(&self) -> bool {
        matches!(self.contents, Contents::Measurements(_))
    }
}
