/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Project lifecycle and bounded Qt transport for the public upstream history.
use super::Model;
use crate::{
    shared::presentation::constants::MAX_VIEW_REQUEST_JSON_BYTES,
    shell::{Retained, RetentionReservation},
};
use merlin::upstream::{IucHistoryEntry, IucMerState, IucPerformanceHistory, MAX_IUC_HISTORY_RUNS};
use serde::Deserialize;
use serde_json::{json, Value};

/// The first queued entry transfers its maximum-byte reservation to the collection.
/// Later candidates hold separate guards until their move into the same collection.
/// Dropping the last item releases this project-level reservation and all capacity.
pub(super) struct Archive {
    science: IucPerformanceHistory,
    _guard: RetentionReservation,
}

/// Requests stored IUC history for selected runs within a session.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    session_id: String,
    selection: Vec<RunSelection>,
}

/// Identifies one retained run by session and run token.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunSelection {
    session_id: String,
    run_token: String,
}

impl Model {
    pub(super) fn retain_history(
        &mut self,
        candidate: Retained<Box<IucHistoryEntry>>,
    ) -> Result<(), String> {
        let (entry, guard) = candidate.into_parts();
        let result = if let Some(history) = &mut self.history {
            history.science.insert(*entry)
        } else {
            let mut science = IucPerformanceHistory::default();
            science.insert(*entry).map_err(history_error)?;
            self.history = Some(Archive {
                science,
                _guard: guard,
            });
            return Ok(());
        };
        result.map_err(history_error)
    }

    pub(super) fn history_count(&self) -> usize {
        self.history
            .as_ref()
            .map_or(0, |history| history.science.entries().len())
    }

    /// Resolves a bounded history operation against the current upstream project.
    /// # Arguments
    /// * `action` - List, compare, remove one run, or clear the collection.
    /// * `input` - Original project and decimal-string run selections.
    /// # Returns
    /// Inventory plus whole-run summaries and exact original curves on comparison.
    /// # Errors
    /// Rejects stale identity, invalid selectors and unsupported scientific queries.
    pub(crate) fn history_request(&mut self, action: &str, input: &str) -> Result<Value, String> {
        if input.len() > MAX_VIEW_REQUEST_JSON_BYTES {
            return Err("IUC history request exceeds its transport limit.".into());
        }
        let request: Request = serde_json::from_str(input).map_err(|error| error.to_string())?;
        let session = self
            .key
            .filter(|_| self.current())
            .ok_or("Open an upstream project first.")?
            .session;
        if session.to_string() != request.session_id {
            return Err("Upstream project changed. Reopen Compare IUCs.".into());
        }
        if request.selection.len() > MAX_IUC_HISTORY_RUNS {
            return Err("Selected runs exceed the history limit.".into());
        }
        let mut selected = Vec::with_capacity(request.selection.len());
        for row in request.selection {
            if row.session_id != request.session_id {
                return Err("Selected IUC run belongs to another project.".into());
            }
            let token = row
                .run_token
                .parse::<u64>()
                .map_err(|_| "Invalid IUC run token.")?;
            let identity = (session.into(), token);
            if selected.contains(&identity) {
                return Err("The same historical run was selected more than once.".into());
            }
            selected.push(identity);
        }
        let mut result = json!({"classification":null,"reasons":[],"runs":[],"error":""});
        match (action, selected.as_slice()) {
            ("list", []) => {}
            ("clear", []) => self.history = None,
            ("remove", &[(session, token)]) => {
                if !self
                    .history
                    .as_mut()
                    .is_some_and(|history| history.science.remove(session, token))
                {
                    return Err("Historical IUC run is no longer available.".into());
                }
                if self.history_count() == 0 {
                    self.history = None;
                }
            }
            ("compare", ids) => {
                let history = &self
                    .history
                    .as_ref()
                    .ok_or("No retained upstream runs.")?
                    .science;
                let comparison = history.compare(ids).map_err(|error| error.to_string())?;
                result["classification"] = json!(comparison.classification);
                result["reasons"] = json!(comparison.reasons);
                let mut rows = Vec::with_capacity(ids.len());
                for &(session, token) in ids {
                    let entry = history
                        .entries()
                        .iter()
                        .find(|run| run.session_id == session && run.run_token == token)
                        .ok_or("Historical IUC run is no longer available.")?;
                    let can_overlay = comparison
                        .runs
                        .iter()
                        .any(|run| run.session_id == session && run.run_token == token);
                    rows.push(detail(entry, can_overlay));
                }
                result["runs"] = Value::Array(rows);
            }
            _ => return Err("Invalid IUC history action or selection.".into()),
        }
        result["entries"] = self.history.as_ref().map_or_else(
            || json!([]),
            |history| Value::Array(history.science.entries().iter().map(summary).collect()),
        );
        Ok(result)
    }
}

fn history_error(error: impl std::fmt::Display) -> String {
    format!("IUC history admission rejected: {error}. The current run is still available. Remove a retained run to free space.")
}

fn summary(entry: &IucHistoryEntry) -> Value {
    let performance = &entry.performance;
    let mut loadings = Vec::new();
    for row in &performance.carriers {
        if let Some(loading) = row.loading {
            if loading > 0 && !loadings.contains(&loading) {
                loadings.push(loading);
            }
        }
    }
    let mut allocated_frequencies = performance
        .carriers
        .iter()
        .filter(|row| row.group_index.is_some())
        .filter_map(|row| row.frequency_hz);
    let first = allocated_frequencies.next();
    let last = allocated_frequencies.next_back().or(first);
    json!({"session_id":entry.session_id.to_string(), "run_token":entry.run_token.to_string(),
        "iuc":performance.iuc, "run_id":performance.run_id.to_string(),
        "run_status":performance.status, "spacing_hz":performance.spacing_hz,
        "configuration_generation":performance.configuration_generation.to_string(),
        "loading":loadings, "first_hz":first, "last_hz":last})
}

fn detail(entry: &IucHistoryEntry, can_overlay: bool) -> Value {
    let mut row = summary(entry);
    let performance = &entry.performance;
    let verification = &performance.verification;
    let projection = if can_overlay {
        &performance.carriers[..]
    } else {
        &[]
    };
    let has_reference = performance.rxmer_reference.is_some();
    let frequencies: Vec<_> = projection.iter().map(|bin| bin.frequency_hz).collect();
    let mer: Vec<_> = projection.iter().map(|bin| bin.mer_db).collect();
    // Consecutive equal floors share one graphical segment, preserving physical holes.
    let mut floors: Vec<Value> = Vec::new();
    for group in projection.chunk_by(|a, b| {
        a.carrier + 1 == b.carrier && a.allocation == b.allocation && a.loading == b.loading
    }) {
        let first = &group[0];
        if let Some(db) = crate::shared::presentation::loading_overlay::scheduled_floor(first) {
            floors.push(json!({"first":first.carrier, "last":group[group.len()-1].carrier, "shannon_db":db}));
        }
    }
    let reference: Vec<_> = projection
        .iter()
        .filter(|_| has_reference)
        .map(|bin| bin.configured_rxmer_db)
        .collect();
    let zero_error: Vec<_> = projection
        .iter()
        .filter(|bin| bin.mer_state == IucMerState::ZeroError)
        .filter_map(|bin| bin.frequency_hz)
        .collect();
    let values = json!({
        "requested_bits":entry.execution.requested_bits.map(|value| value.to_string()),
        "planned_source_bits":verification.planned_source_bits.to_string(),
        "compared_bits":verification.compared_source_bits.to_string(),
        "unverified_bits":verification.unverified_source_bits.to_string(),
        "bit_errors":verification.bit_errors.to_string(),"ber":verification.ber,
        "grants":performance.completed_grants.to_string(),"started_grants":performance.started_grants.to_string(),
        "frames":entry.execution.frames.map(|value|value.to_string()), "symbols":entry.execution.symbols.map(|value|value.to_string()),
        "duration_ns":performance.observation_duration_ns.to_string(), "fec":performance.fec,
        "mer_method":performance.mer_method,"rxmer_reference":performance.rxmer_reference.as_ref().map(|source|json!({
            "policy":source.policy,"time_varying":source.time_varying,"provenance":source.provenance,
            "playback_symbol":source.playback_symbol.to_string(),
            "source_ids":source.source_ids.iter().map(u64::to_string).collect::<Vec<_>>()
        })),
        "frequency_hz":frequencies,"shannon_spans":floors,"mer_db":mer,"reference_db":reference,"zero_error_hz":zero_error
    });
    if let (Some(row), Value::Object(values)) = (row.as_object_mut(), values) {
        row.extend(values);
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        shell::{ApplicationSessions, Direction, ReplacePermission},
        upstream::workbench::tests::{configured, wait_for},
    };

    #[test]
    fn historical_runs_keep_original_reports_and_release_only_on_project_replacement_or_request() {
        let application = ApplicationSessions::desktop().unwrap();
        let downstream = application.snapshot(Direction::Downstream);
        let mut model = configured(application.clone());
        let session_id = model.key.unwrap().session.to_string();
        let list = json!({"session_id":session_id,"selection":[]}).to_string();
        let mut ids = Vec::new();
        let mut originals = Vec::new();
        for _ in 0..2 {
            model.start().unwrap();
            wait_for(|| model.poll()["busy"] == false);
            let (token, report) = model.report.as_ref().unwrap();
            originals.push(report.value().iuc_performance(0, 0).unwrap());
            ids.push(json!({"session_id":session_id,"run_token":token.run.to_string()}));
            assert_eq!(model.history_count(), ids.len());
        }
        application.select_direction(Direction::Downstream);
        application.select_direction(Direction::Upstream);
        let selection = json!({"session_id":session_id,"selection":ids}).to_string();
        let comparison = model.history_request("compare", &selection).unwrap();
        assert_eq!(comparison["classification"], "compatible");
        for (row, original) in comparison["runs"]
            .as_array()
            .unwrap()
            .iter()
            .zip(&originals)
        {
            let spans = row["shannon_spans"].as_array().unwrap();
            assert!(!spans.is_empty());
            for carrier in &original.carriers {
                let index = u64::try_from(carrier.carrier).unwrap();
                let actual = spans.iter().find(|span| {
                    span["first"].as_u64().unwrap() <= index
                        && index <= span["last"].as_u64().unwrap()
                });
                let expected =
                    crate::shared::presentation::loading_overlay::scheduled_floor(carrier);
                assert_eq!(
                    actual.and_then(|span| span["shannon_db"].as_f64()),
                    expected
                );
            }
            assert_eq!(row["run_id"], original.run_id.to_string());
            assert_eq!(row["fec"], json!(original.fec));
            assert_eq!(row["ber"], json!(original.verification.ber));
            assert_eq!(
                row["compared_bits"],
                original.verification.compared_source_bits.to_string()
            );
            assert_eq!(
                row["mer_db"],
                json!(original
                    .carriers
                    .iter()
                    .map(|bin| bin.mer_db)
                    .collect::<Vec<_>>())
            );
            assert_eq!(
                row["frequency_hz"],
                json!(original
                    .carriers
                    .iter()
                    .map(|bin| bin.frequency_hz)
                    .collect::<Vec<_>>())
            );
        }
        let foreign = json!({"session_id":"0","selection":[]}).to_string();
        assert!(model.history_request("clear", &foreign).is_err());
        assert_eq!(
            model.history_request("list", &list).unwrap()["entries"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
        let remove = json!({"session_id":session_id, "selection":[ids[0]]}).to_string();
        assert_eq!(
            model.history_request("remove", &remove).unwrap()["entries"][0]["run_token"],
            ids[1]["run_token"]
        );
        assert!(model.history_request("compare", &selection).is_err());
        assert!(model.current_performance_run());
        let example = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../examples/workbench/upstream/ideal-25khz/workbench.merlin.json");
        model
            .open_project(
                example,
                application.snapshot(Direction::Upstream),
                ReplacePermission::DiscardConfirmed,
            )
            .unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        assert_eq!(model.history_count(), 0);
        assert!(model.history_request("list", &list).is_err());
        assert_eq!(application.snapshot(Direction::Downstream), downstream);
    }

    #[test]
    fn saved_configuration_bytes_ignore_history_and_edits_preserve_the_archive() {
        use crate::upstream::workbench::tests::Directory;
        use std::sync::Arc;

        let mut model = configured(ApplicationSessions::desktop().unwrap());
        let session = model.key.unwrap().session;
        let list = json!({"session_id":session.to_string(), "selection":[]}).to_string();
        let directory = Directory::new();
        let save = |model: &mut Model, name: &str| {
            let path = directory.0.join(name);
            model.save_project(Some(path.clone())).unwrap();
            wait_for(|| model.poll()["preparing"] == false);
            assert_eq!(model.project_state()["status"], "saved");
            std::fs::read(path).unwrap()
        };
        let before = save(&mut model, "before.merlin.json");
        model.start().unwrap();
        wait_for(|| model.poll()["busy"] == false);
        let active = Arc::clone(&model.report.as_ref().unwrap().1);
        assert_eq!(model.history_count(), 1);
        assert_eq!(save(&mut model, "after.merlin.json"), before);
        assert_eq!(model.history_count(), 1);

        model
            .execution_control(r#"{"mode":"payload","value":"1","unit":"bytes"}"#, true)
            .unwrap();
        wait_for(|| model.poll()["preparing"] == false);
        assert_eq!(model.key.unwrap().session, session);
        assert!(model.report.is_none());
        assert_eq!(model.history_count(), 1);
        let first = model.history_request("list", &list).unwrap()["entries"][0].clone();
        let selection = json!({"session_id":session.to_string(), "selection":[
            {"session_id":first["session_id"], "run_token":first["run_token"]}
        ]})
        .to_string();
        assert_eq!(
            model.history_request("compare", &selection).unwrap()["runs"][0]["ber"],
            json!(active.value().ber)
        );
        model.start().unwrap();
        wait_for(|| model.poll()["busy"] == false);
        let new = Arc::clone(&model.report.as_ref().unwrap().1);
        assert_eq!(model.history_count(), 2);
        assert_eq!(
            model.history_request("clear", &list).unwrap()["entries"],
            json!([])
        );
        assert!(Arc::ptr_eq(&new, &model.report.as_ref().unwrap().1));
        assert!(model.current_performance_run());
    }

    #[test]
    fn exhausted_history_preserves_the_first_entry_and_the_new_active_receiver() {
        use crate::shell::RetainedBytes;
        use merlin::upstream::MAX_IUC_HISTORY_BYTES;

        let application = ApplicationSessions::desktop().unwrap();
        let mut model = configured(application.clone());
        model.history = Some(Archive {
            science: IucPerformanceHistory::new(1, MAX_IUC_HISTORY_BYTES).unwrap(),
            _guard: application
                .budget()
                .reserve(RetainedBytes(MAX_IUC_HISTORY_BYTES))
                .unwrap(),
        });
        model.start().unwrap();
        wait_for(|| model.poll()["busy"] == false);
        let first = model.report.as_ref().unwrap().0;
        assert_eq!(model.history_count(), 1);
        model.start().unwrap();
        wait_for(|| model.poll()["busy"] == false);
        let second = model.report.as_ref().unwrap().0;
        assert_ne!(second, first);
        assert!(model.current_performance_run());
        assert!(model.error.message().contains("iuc_history.count"));
        let history = &model.history.as_ref().unwrap().science;
        assert_eq!(history.entries().len(), 1);
        assert_eq!(history.entries()[0].run_token, u64::from(first.run));
    }
}
