/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded projections of authoritative upstream lifecycle, configuration and outcomes.
use super::Model;
use crate::shell::Direction;
use serde_json::{json, Value};

impl Model {
    /// Reads current accepted state without copying source or observation buffers.
    /// # Returns
    /// Lifecycle scalars and configuration draft/view DTOs; missing BER remains
    /// null and application identities are lossless strings. Source/sample
    /// buffers are never copied into this transient presentation.
    pub(crate) fn state(&self) -> Value {
        let active = self.application.active();
        let progress = self
            .controller
            .as_ref()
            .and_then(|controller| controller.progress());
        let result = self.report.as_ref().map(|(token, retained)| {
            let report = retained.value();
            json!({"run":token.run.to_string(),"status":report.status,
                "bits_tested":report.compared_source_bits,"bit_errors":report.bit_errors,
                "ber":report.ber,"reference_recovered":report.reference_recovered,
                "completed_grants":report.execution.grants,
                "iuc_performance_available":self.current_performance_run(),
                "unverified_source_bits":report.unverified_source_bits})
        });
        let activity = progress
            .as_ref()
            .filter(|(token, _)| Some(token.key) == self.key)
            .and_then(|(token, snapshot)| {
                use merlin::upstream::RunStatus;
                matches!(snapshot.status, RunStatus::Running | RunStatus::Paused).then(|| {
                    crate::shared::presentation::execution::payload_activity(
                        active,
                        *token,
                        None,
                        snapshot.status == RunStatus::Running,
                        snapshot.execution,
                    )
                })
            });
        let execution = self.execution_presentation(progress.as_ref());
        let mut configuration = self.configuration_presentation();
        configuration["details"]["verification"] = execution["verification"].clone();
        configuration["blocks"]["verification"] = execution["verification_block"].clone();
        json!({"configured":self.current(),"preparing":self.pending.is_some(),
            "busy":self.is_running()||self.pending.is_some(),"application_busy":active.is_some(),
            "active_direction":active.map(|run|match run.token.key.direction{Direction::Downstream=>"downstream",Direction::Upstream=>"upstream"}),
            "can_start":self.current()&&self.pending.is_none()&&!self.is_running()&&active.is_none(),
            "session":self.key.map(|key|key.session.to_string()),
            "generation":self.key.map(|key|key.generation.to_string()),
            "payload_activity":activity, "progress":progress.map(|(token,snapshot)|json!({"run":token.run.to_string(),"status":snapshot.status,
                "completed_grants":snapshot.completed_grants,"completed_grants_text":snapshot.completed_grants.to_string(),"emitted_samples":snapshot.emitted_samples,
                "compared_bits":snapshot.compared_bits,"elapsed_ms":snapshot.elapsed_ms})),
            "history_count":self.history_count(),
            "has_result":self.report.is_some(),"result":result,"error":self.error.message(),
            "transmit_iuc": self.transmit_iuc_state(),
            "draft":self.draft_state(),"configuration_view":configuration,"execution_view":execution,
            "capture_view":self.capture_state(),"rxmer_designer_view":self.designer_state(),"resource_grid_view":self.grid_state(),
            "instrument_view":self.instrument_state(),"rxmer_export":self.rxmer_export_status(),"project":self.project_state()})
    }
}
