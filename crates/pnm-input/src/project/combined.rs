/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Paired executable projects. Members retain their exact original UTF-8 documents.
use super::{
    invalid, limit, malformed, read_document, Project, ProjectCollectionInfo, ProjectDirection,
    ProjectError,
};
use crate::common::constants::{MAX_PROJECT_COLLECTION_BYTES, MAX_WORKBENCH_BYTES};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{borrow::Cow, path::Path, sync::Arc};

/// Paired Workbench envelope, following single-direction schemas 1 through 4.
pub const COMBINED_PROJECT_SCHEMA_VERSION: u32 = 5;
const APPLICATION: &str = "MERLIN";
const PROJECT_TYPE: &str = "combined";

/// Borrows or owns the two direction documents embedded in a combined workbench.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Members<'a> {
    #[serde(borrow)]
    downstream: Cow<'a, str>,
    #[serde(borrow)]
    upstream: Cow<'a, str>,
}
/// Writes both project members with the combined format identity and schema revision.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope<'a> {
    application: &'a str,
    schema_version: merlin_api::types::SchemaVersion,
    project_type: &'a str,
    #[serde(borrow)]
    projects: Members<'a>,
}

/// A frozen pair of independently executable project handles, with no live results.
pub struct CombinedProject {
    downstream: Arc<Project>,
    upstream: Arc<Project>,
    info: ProjectCollectionInfo,
}
impl CombinedProject {
    /// Compose existing immutable component handles in direction order.
    /// Checks direction, collection budgets and whether the escaped container fits on export.
    pub fn new(downstream: Arc<Project>, upstream: Arc<Project>) -> Result<Self, ProjectError> {
        let pair = Self::admit(downstream, upstream)?;
        pair.to_json()?;
        Ok(pair)
    }
    fn admit(downstream: Arc<Project>, upstream: Arc<Project>) -> Result<Self, ProjectError> {
        if downstream.direction() != ProjectDirection::Downstream
            || upstream.direction() != ProjectDirection::Upstream
        {
            return Err(invalid(
                "Combined project members have incorrect directions",
            ));
        }
        if upstream.is_measurement_project() && upstream.measurement_base().is_none() {
            return Err(invalid("A combined project requires an executable upstream configuration. Save inspection-only measurements as an individual Workbench."));
        }
        let info = Project::collection_info(&[&downstream, &upstream])?;
        Ok(Self {
            downstream,
            upstream,
            info,
        })
    }
    /// Admit the complete strict envelope and both nested projects before returning either handle.
    /// Duplicate keys, wrong tags, invalid science and exhausted limits produce project errors.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, ProjectError> {
        if bytes.len() > MAX_PROJECT_COLLECTION_BYTES {
            return Err(limit("Combined project exceeds its serialized byte limit"));
        }
        let wire: Envelope = serde_json::from_slice(bytes).map_err(malformed)?;
        if wire.schema_version != COMBINED_PROJECT_SCHEMA_VERSION
            || wire.application != APPLICATION
            || wire.project_type != PROJECT_TYPE
        {
            return Err(invalid("Unsupported combined project envelope"));
        }
        let members = wire.projects;
        if members.downstream.len() > MAX_WORKBENCH_BYTES
            || members.upstream.len() > MAX_WORKBENCH_BYTES
        {
            return Err(limit(
                "Combined project member exceeds the direction document limit",
            ));
        }
        Self::admit(
            Arc::new(Project::from_bytes(members.downstream.as_bytes())?),
            Arc::new(Project::from_bytes(members.upstream.as_bytes())?),
        )
    }
    /// Read and admit a regular file under the same aggregate limit as byte input.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, ProjectError> {
        Self::from_bytes(&read_document(path.as_ref(), MAX_PROJECT_COLLECTION_BYTES)?)
    }
    /// Obtain either admitted component independently of the combined handle's lifetime.
    pub fn component(&self, direction: ProjectDirection) -> Arc<Project> {
        match direction {
            ProjectDirection::Downstream => Arc::clone(&self.downstream),
            ProjectDirection::Upstream => Arc::clone(&self.upstream),
        }
    }
    /// Inspect the checked sum of original documents and captured input sizes.
    pub fn info(&self) -> &ProjectCollectionInfo {
        &self.info
    }
    /// Identify the exact ordered document pair, independently of external paths and envelope whitespace.
    pub fn identity(&self) -> String {
        let mut pair = Sha256::new();
        pair.update(Sha256::digest(self.downstream.original_document()));
        pair.update(Sha256::digest(self.upstream.original_document()));
        format!("{:x}", pair.finalize())
    }
    /// Serialize both original documents losslessly into a bounded schema-5 envelope.
    pub fn to_json(&self) -> Result<String, ProjectError> {
        let text = |bytes| {
            std::str::from_utf8(bytes)
                .map(Cow::Borrowed)
                .map_err(|_| invalid("Project document requires UTF-8"))
        };
        Ok(crate::upstream::bounded_json(
            &Envelope {
                application: APPLICATION,
                project_type: PROJECT_TYPE,
                schema_version: COMBINED_PROJECT_SCHEMA_VERSION,
                projects: Members {
                    downstream: text(self.downstream.original_document())?,
                    upstream: text(self.upstream.original_document())?,
                },
            },
            MAX_PROJECT_COLLECTION_BYTES,
        )?)
    }
}
