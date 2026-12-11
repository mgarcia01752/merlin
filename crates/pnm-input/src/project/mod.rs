/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Direction-tagged original-preserving project admission; no scientific implementation.
mod combined;
mod measurements;
pub use combined::{CombinedProject, COMBINED_PROJECT_SCHEMA_VERSION};
mod error;
#[cfg(test)]
mod tests;
mod upstream;
use crate::common::constants::*;
use docsis_ofdm_fec::api::{ApiError, ErrorCode, FullLoopObservationInput, FullLoopSweepPlan};
use docsis_ofdma::api::Simulation;
pub use error::ProjectError;
use serde::{Deserialize, Serialize};
use std::{io::Read, path::Path, sync::Arc};
use upstream::UpstreamContents;
pub use upstream::{IucPayloadScope, IucRunSelection};

/// Scientific direction of one independently saved project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProjectDirection {
    /// Downstream OFDM, including original schema 1/2 documents.
    Downstream,
    /// Upstream OFDMA using its separate configuration and measured-input owners.
    Upstream,
}
/// Checked original input inventory, separate from execution/result memory budgets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProjectCollectionInfo {
    /// Number of distinct direction projects, at most two.
    pub projects: usize,
    /// Sum of exact originally admitted complete document sizes.
    pub serialized_bytes: usize,
    /// Combined original input budget, including every dormant/unselected original.
    pub original_input_bytes: usize,
    /// Directions in the caller's collection order; no duplicates.
    pub directions: Vec<ProjectDirection>,
}
/// Reads the schema revision before decoding project contents.
#[derive(Deserialize)]
struct Header {
    schema_version: merlin_api::types::SchemaVersion,
}
/// Reads an individual project and preserves its direction-specific raw contents.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Wire {
    schema_version: merlin_api::types::SchemaVersion,
    application: String,
    direction: ProjectDirection,
    contents: Box<serde_json::value::RawValue>,
}
/// Writes the version, application, direction and associated contents.
#[derive(Serialize)]
struct Output<'project> {
    schema_version: merlin_api::types::SchemaVersion,
    application: &'static str,
    direction: ProjectDirection,
    contents: &'project Contents,
}
/// Selects direction-specific saved settings according to the project type.
#[derive(Serialize)]
#[serde(untagged)]
enum Contents {
    Downstream(DownstreamContents),
    Upstream(UpstreamContents),
    Measurements(measurements::Measurements),
}
/// Contains the embedded downstream workbench and its observation settings.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DownstreamContents {
    workbench: String,
    observations: Option<FullLoopObservationInput>,
}

/// Immutable admitted original project; loading never starts a worker or consumes source.
pub struct Project {
    spectrum_analyzer: docsis_ofdm_fec::api::SpectrumSettings,
    original: Arc<[u8]>,
    contents: Contents,
    original_input_bytes: usize,
}
fn invalid(message: impl Into<String>) -> ProjectError {
    ApiError::new(ErrorCode::InvalidInput, message).into()
}
fn limit(message: &str) -> ProjectError {
    ApiError::new(ErrorCode::ResourceLimit, message).into()
}
fn malformed(cause: serde_json::Error) -> ProjectError {
    invalid(cause.to_string())
}
fn io(cause: std::io::Error) -> ProjectError {
    ApiError::new(ErrorCode::Io, cause.to_string()).into()
}
fn read_document(path: &Path, maximum: usize) -> Result<Vec<u8>, ProjectError> {
    let metadata = std::fs::metadata(path).map_err(io)?;
    if !metadata.is_file() {
        return Err(ApiError::new(ErrorCode::Io, "Project input must be a regular file").into());
    }
    let file = std::fs::File::open(path).map_err(io)?;
    let metadata = file.metadata().map_err(io)?;
    if !metadata.is_file() {
        return Err(ApiError::new(ErrorCode::Io, "Project input must be a regular file").into());
    }
    if metadata.len() > maximum as u64 {
        return Err(limit("Project file exceeds the saved-document byte budget"));
    }
    let mut bytes = Vec::new();
    file.take((maximum + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(io)?;
    Ok(bytes)
}
impl Project {
    /// Admits complete original legacy or direction-tagged project bytes while idle.
    /// # Arguments
    /// * `bytes` - UTF-8 JSON within the inclusive saved-document byte ceiling.
    /// # Returns
    /// Owned immutable project with exact original bytes and validated scientific settings.
    /// Legacy schema 1/2 retain downstream interpretation. No simulation executes.
    /// # Errors
    /// Rejects unknown schemas/fields, corrupt originals, incompatible settings and budgets.
    /// Failure does not mutate any previously accepted project or consumer session.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ProjectError> {
        if bytes.len() > MAX_WORKBENCH_BYTES {
            return Err(limit("Project exceeds the saved-document byte budget"));
        }
        let header: Header = serde_json::from_slice(bytes).map_err(malformed)?;
        let contents = match header.schema_version {
            WORKBENCH_SCHEMA_V1 | WORKBENCH_SCHEMA_V2 => Contents::Downstream(DownstreamContents {
                workbench: std::str::from_utf8(bytes)
                    .map_err(|cause| invalid(cause.to_string()))?
                    .into(),
                observations: None,
            }),
            PROJECT_SCHEMA_VERSION | BASIC_PROJECT_SCHEMA_VERSION => {
                let wire: Wire = serde_json::from_slice(bytes).map_err(malformed)?;
                if wire.application != "MERLIN" {
                    return Err(invalid("Invalid project schema/application"));
                }
                match wire.direction {
                    ProjectDirection::Downstream
                        if wire.schema_version == BASIC_PROJECT_SCHEMA_VERSION =>
                    {
                        return Err(invalid("Basic project requires the upstream direction"));
                    }
                    ProjectDirection::Downstream => Contents::Downstream(
                        serde_json::from_str(wire.contents.get()).map_err(malformed)?,
                    ),
                    ProjectDirection::Upstream => {
                        let saved: UpstreamContents =
                            serde_json::from_str(wire.contents.get()).map_err(malformed)?;
                        if saved.version() != wire.schema_version {
                            return Err(invalid(
                                "Upstream project version differs from its input kind",
                            ));
                        }
                        Contents::Upstream(saved)
                    }
                }
            }
            MEASUREMENT_PROJECT_SCHEMA_VERSION => {
                let wire: Wire = serde_json::from_slice(bytes).map_err(malformed)?;
                if wire.application != "MERLIN" || wire.direction != ProjectDirection::Upstream {
                    return Err(invalid("Invalid measurement project direction/application"));
                }
                Contents::Measurements(
                    serde_json::from_str(wire.contents.get()).map_err(malformed)?,
                )
            }
            _ => {
                return Err(ApiError::new(
                    ErrorCode::UnsupportedCapability,
                    "Unsupported project schema version",
                )
                .into())
            }
        };
        let (original_input_bytes, spectrum_analyzer) = match &contents {
            Contents::Downstream(saved) => {
                crate::workbench::prepare(saved.workbench.as_bytes(), saved.observations.clone())?;
                crate::workbench::project_metadata(saved.workbench.as_bytes())?
            }
            Contents::Measurements(saved) => saved.metadata()?,
            Contents::Upstream(saved) => (saved.simulation()?.1, saved.spectrum_analyzer),
        };
        if original_input_bytes > MAX_TOTAL_ORIGINAL_BYTES {
            return Err(limit(
                "Project originals exceed the combined input byte budget",
            ));
        }
        Ok(Self {
            spectrum_analyzer,
            original: Arc::from(bytes),
            contents,
            original_input_bytes,
        })
    }

    /// Reads and admits one regular project file without changing its contents.
    /// # Arguments
    /// * `path` - Caller-selected existing regular file; extensions never select direction.
    /// # Returns
    /// Owned idle project retaining the exact original bytes.
    /// # Errors
    /// Returns structured I/O, size, schema, integrity and scientific admission errors.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        let bytes = read_document(path.as_ref(), MAX_WORKBENCH_BYTES)?;
        Self::from_bytes(&bytes)
    }

    /// Inspects the scientific direction without starting admission or execution again.
    /// # Returns
    /// Direction of this independently owned project.
    pub fn direction(&self) -> ProjectDirection {
        match &self.contents {
            Contents::Downstream(_) => ProjectDirection::Downstream,
            Contents::Upstream(_) | Contents::Measurements(_) => ProjectDirection::Upstream,
        }
    }

    /// Returns the directional analyzer settings, including legacy defaults.
    pub fn spectrum_analyzer(&self) -> docsis_ofdm_fec::api::SpectrumSettings {
        self.spectrum_analyzer
    }

    /// Produces a newly admitted project with only the analyzer setting changed.
    /// # Arguments
    /// * `settings` - Validated bandwidth, periodic window and optional shape.
    /// # Returns
    /// A separate project in the original schema, preserving embedded source data.
    /// # Errors
    /// Invalid settings, document size limits and admission errors leave the original intact.
    pub fn with_spectrum_analyzer(
        &self,
        settings: docsis_ofdm_fec::api::SpectrumSettings,
    ) -> Result<Self, ProjectError> {
        let settings = settings
            .validated()
            .map_err(|_| invalid("Invalid spectrum analyzer settings"))?;
        let mut document: serde_json::Value =
            serde_json::from_slice(self.original_document()).map_err(malformed)?;
        let value = serde_json::to_value(settings).map_err(malformed)?;
        match &self.contents {
            Contents::Measurements(m) => {
                let base = m
                    .base()?
                    .ok_or_else(|| {
                        invalid("Set spectrum options after admitting an executable configuration")
                    })?
                    .with_spectrum_analyzer(settings)?;
                return Self::from_measurements(
                    Some(base.original_document()),
                    &self.measurements()?,
                );
            }
            Contents::Upstream(_) => document["contents"]["spectrum_analyzer"] = value,
            Contents::Downstream(saved) if document.get("contents").is_some() => {
                let mut member: serde_json::Value =
                    serde_json::from_str(&saved.workbench).map_err(malformed)?;
                member["spectrum_analyzer"] = value;
                document["contents"]["workbench"] =
                    crate::upstream::bounded_json(&member, MAX_WORKBENCH_BYTES)?.into();
            }
            Contents::Downstream(_) => document["spectrum_analyzer"] = value,
        }
        Self::from_bytes(crate::upstream::bounded_json(&document, MAX_WORKBENCH_BYTES)?.as_bytes())
    }

    /// Records an upstream desktop run selection while preserving the admitted scientific input.
    /// The underlying single-run policy represents the allocation for the project's scheduled IUC.
    pub fn with_iuc_run_selection(&self, selection: IucRunSelection) -> Result<Self, ProjectError> {
        if !matches!(&self.contents, Contents::Upstream(_)) {
            return Err(invalid(
                "IUC selection requires an executable upstream member",
            ));
        }
        let mut document: serde_json::Value =
            serde_json::from_slice(self.original_document()).map_err(malformed)?;
        document["contents"]["iuc_run_selection"] =
            serde_json::to_value(selection).map_err(malformed)?;
        Self::from_bytes(crate::upstream::bounded_json(&document, MAX_WORKBENCH_BYTES)?.as_bytes())
    }

    /// Borrows the exact originally admitted complete document bytes.
    /// # Returns
    /// Immutable original bytes, valid for this project borrow; no canonicalization occurs.
    pub fn original_document(&self) -> &[u8] {
        &self.original
    }

    /// Serializes the direction envelope while preserving each embedded original document string.
    /// # Returns
    /// Bounded owned UTF-8 JSON; no destination is opened or overwritten.
    /// # Errors
    /// Rejects export overhead exceeding the unchanged per-document byte budget.
    /// A maximal legacy input remains readable even if its schema 3 wrapper cannot fit.
    pub fn to_json(&self) -> Result<String, ProjectError> {
        Ok(crate::upstream::bounded_json(
            &Output {
                schema_version: match &self.contents {
                    Contents::Measurements(_) => MEASUREMENT_PROJECT_SCHEMA_VERSION,
                    Contents::Upstream(saved) => saved.version(),
                    Contents::Downstream(_) => PROJECT_SCHEMA_VERSION,
                },
                application: "MERLIN",
                direction: self.direction(),
                contents: &self.contents,
            },
            MAX_WORKBENCH_BYTES,
        )?)
    }

    /// Constructs an admitted schema-4 project from an idle Basic-origin simulation.
    ///
    /// # Arguments
    /// * `simulation` - Configured upstream session, optionally with accepted Advanced edits.
    /// # Returns
    /// A self-contained project with original recipe, generated base, current configuration
    /// and effective runtime/observation policies. No worker starts or file is opened.
    /// # Errors
    /// Rejects absent Basic lineage, input and envelope size limits, or invalid settings.
    pub fn from_upstream_basic(simulation: &Simulation) -> Result<Self, ProjectError> {
        let contents = Contents::Upstream(UpstreamContents::from_basic(simulation)?);
        let encoded = crate::upstream::bounded_json(
            &Output {
                schema_version: BASIC_PROJECT_SCHEMA_VERSION,
                application: "MERLIN",
                direction: ProjectDirection::Upstream,
                contents: &contents,
            },
            MAX_WORKBENCH_BYTES,
        )?;
        Self::from_bytes(encoded.as_bytes())
    }

    /// Prepares an independent owned downstream sweep through its existing public owners.
    /// # Returns
    /// Idle request plan preserving every saved simulation and observation setting.
    /// # Errors
    /// Rejects an upstream project with InvalidInput; preserves all accepted project state.
    pub fn downstream_plan(&self) -> Result<FullLoopSweepPlan, ProjectError> {
        match &self.contents {
            Contents::Downstream(saved) => Ok(crate::workbench::prepare(
                saved.workbench.as_bytes(),
                saved.observations.clone(),
            )?),
            Contents::Upstream(_) | Contents::Measurements(_) => {
                Err(invalid("Project direction is upstream"))
            }
        }
    }

    /// Creates a separate idle upstream session using existing validated source owners.
    /// # Returns
    /// Owned configured session, independent of this project and later returned sessions.
    /// # Errors
    /// Rejects a downstream project with InvalidInput; no existing state is changed.
    pub fn upstream_simulation(&self) -> Result<Simulation, ProjectError> {
        match &self.contents {
            Contents::Measurements(m) => m
                .base()?
                .ok_or_else(|| {
                    invalid(
                        "Inspection only: supply an associated upstream configuration and grants",
                    )
                })?
                .upstream_simulation(),
            Contents::Upstream(saved) => Ok(saved.simulation()?.0),
            Contents::Downstream(_) => Err(invalid("Project direction is downstream")),
        }
    }

    /// Admits aggregate original-input storage for independent direction projects.
    /// # Arguments
    /// * `projects` - At most two immutable references with distinct directions; empty is valid.
    /// # Returns
    /// Owned checked counts in caller order. No session runs or caller storage changes.
    /// # Errors
    /// Rejects repeated directions, count/byte ceilings and arithmetic overflow.
    /// Runtime, retained results and simultaneous execution need separate admission.
    pub fn collection_info(projects: &[&Self]) -> Result<ProjectCollectionInfo, ProjectError> {
        if projects.len() > MAX_PROJECT_COLLECTION_COUNT {
            return Err(limit(
                "Project collection exceeds the direction count budget",
            ));
        }
        let mut info = ProjectCollectionInfo {
            projects: projects.len(),
            serialized_bytes: 0,
            original_input_bytes: 0,
            directions: Vec::new(),
        };
        for project in projects {
            if info.directions.contains(&project.direction()) {
                return Err(invalid("Project collection repeats a direction"));
            }
            info.directions.push(project.direction());
            info.serialized_bytes = info
                .serialized_bytes
                .checked_add(project.original.len())
                .ok_or_else(|| limit("Project serialized byte count overflow"))?;
            info.original_input_bytes = info
                .original_input_bytes
                .checked_add(project.original_input_bytes)
                .ok_or_else(|| limit("Project original input byte count overflow"))?;
        }
        if info.serialized_bytes > MAX_PROJECT_COLLECTION_BYTES
            || info.original_input_bytes > MAX_TOTAL_ORIGINAL_BYTES
        {
            return Err(limit(
                "Project collection exceeds the combined byte budgets",
            ));
        }
        Ok(info)
    }
}
