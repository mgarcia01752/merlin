/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Byte-preserving selection edits stage a new independent Basic recipe.
use super::{
    template::SIMULATION_FIELDS, wire::Fields, BasicOfdmaConfiguration, BasicOfdmaError, Result,
    TOP_LEVEL,
};
use crate::{api::ErrorCode, common::constants::MAX_CONFIGURATION_DOCUMENT_BYTES};
use serde_json::value::RawValue;

impl BasicOfdmaConfiguration {
    /// Builds an independent candidate with a new selected advertised IUC.
    ///
    /// # Arguments
    /// * `iuc` - Requested data IUC. An explicit CM assignment must permit it.
    /// # Returns
    /// A freshly admitted recipe preserving the original formatting and every other
    /// byte. Omitted assignment derives its singleton from the new selection.
    /// # Errors
    /// Rejection preserves this source, its scientific state and its lineage.
    pub fn with_selected_iuc(&self, iuc: crate::types::IntervalUsageCode) -> Result<Self> {
        if self.document().simulation.selected_iuc == iuc {
            return Ok(self.clone());
        }
        let original = self.original_bytes();
        let raw: &RawValue =
            serde_json::from_slice(original).map_err(|err| BasicOfdmaError::native("", err))?;
        let root = Fields::read(raw, "", TOP_LEVEL)?;
        let settings = Fields::read(
            root.required("simulation")?,
            "/simulation",
            SIMULATION_FIELDS,
        )?;
        let token = settings.required("selected_iuc")?.get();
        // Both addresses belong to the same immutable recipe. Subtract only after
        // conversion to integer and check every offset before accessing the slice.
        let invalid =
            || BasicOfdmaError::invalid("document.selection_location", "/simulation/selected_iuc");
        let start = (token.as_ptr() as usize)
            .checked_sub(original.as_ptr() as usize)
            .ok_or_else(invalid)?;
        let end = start.checked_add(token.len()).ok_or_else(invalid)?;
        let suffix = original.get(end..).ok_or_else(invalid)?;
        let replacement = iuc.to_string();
        let length = original.len() - token.len() + replacement.len();
        if length > MAX_CONFIGURATION_DOCUMENT_BYTES {
            return Err(BasicOfdmaError::new(
                ErrorCode::ResourceLimit,
                "document.bytes",
                "",
            ));
        }
        let mut candidate = Vec::with_capacity(length);
        candidate.extend_from_slice(&original[..start]);
        candidate.extend_from_slice(replacement.as_bytes());
        candidate.extend_from_slice(suffix);
        Self::from_json(&candidate)
    }
}
