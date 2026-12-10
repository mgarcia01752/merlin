/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Atomic application of Basic inputs and lineage-preserving Advanced edits.
use super::Simulation;
use crate::api::{
    ApiError, ApiResult, BasicOfdmaConfiguration, ConfigurationDocument, ExperimentOptions,
    ReceiverObservationPolicy,
};

impl Simulation {
    /// Replaces the accepted input with a fully validated, idle Basic configuration.
    ///
    /// # Arguments
    /// * `basic` - Owned source recipe and generated canonical settings.
    /// # Returns
    /// Unit once canonical input, execution options and observation policy are accepted together.
    /// # Errors
    /// A rejected preparation leaves the prior session and its generation intact.
    pub fn configure_basic(&mut self, basic: BasicOfdmaConfiguration) -> ApiResult<()> {
        *self = self.prepare_basic(basic)?;
        Ok(())
    }

    /// Prepares a replacement Basic session for passive inspection before Apply.
    ///
    /// The returned session owns its candidate configuration and preserves the
    /// current execution policy. The caller can inspect the native grant plan
    /// and advertised profiles without modifying the current session.
    /// # Errors
    /// Rejects unsupported configuration, observation or execution settings.
    pub fn prepare_basic(&self, basic: BasicOfdmaConfiguration) -> ApiResult<Self> {
        let mut candidate = Self::new(basic.options().clone())?;
        candidate.set_receiver_observation_policy(basic.receiver_observation_policy())?;
        candidate.configure_document(basic.document().clone())?;
        candidate.set_execution_policy(self.options.execution_policy)?;
        candidate.basic_source = Some(basic);
        Ok(candidate)
    }

    /// Borrows the accepted Basic recipe and the canonical state it originally generated.
    ///
    /// # Returns
    /// The immutable lineage, including after a successful Advanced edit, or None for other inputs.
    pub fn basic_source(&self) -> Option<&BasicOfdmaConfiguration> {
        self.basic_source.as_ref()
    }

    /// Applies Advanced settings while retaining the accepted Basic recipe and generated base.
    ///
    /// # Arguments
    /// * `document` - Current canonical document after the edit.
    /// * `options` - Actual runtime and tap limits, including independent saved overrides.
    /// * `observations` - Independently validated receiver retention settings.
    /// # Returns
    /// Unit after admission of the complete replacement. No source or worker starts.
    /// # Errors
    /// Missing Basic lineage or invalid settings preserve the previous session.
    pub fn configure_basic_edit(
        &mut self,
        document: ConfigurationDocument,
        options: ExperimentOptions,
        observations: ReceiverObservationPolicy,
    ) -> ApiResult<()> {
        let basic = self.basic_source.as_ref().ok_or(ApiError::MissingSetting)?;
        let mut candidate = Self::new(ExperimentOptions::default())?;
        candidate.set_receiver_observation_policy(observations)?;
        candidate.configure_document(document)?;
        candidate.set_options(options)?;
        candidate.basic_source = Some(basic.clone());
        *self = candidate;
        Ok(())
    }
}
