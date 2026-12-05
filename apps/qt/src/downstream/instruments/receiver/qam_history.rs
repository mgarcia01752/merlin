/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Independent application identities around detached authoritative public receiver histories.
mod registry_retention;
mod retention;
use crate::downstream::simulation::closed_loop::ResultData;
use crate::downstream::workbench::session::Context;
use crate::shell::{Retained, RetentionBudget, RetentionError};
use merlin::downstream::{
    FullLoopReceiverArchive, FullLoopReceiverArchivePolicy, SourceProfileFrame,
};
use serde_json::{json, Value};
use std::sync::Arc;

/// One independent run identity and its bounded scientific owner; no live job/input retention.
pub(crate) struct Snapshot {
    pub id: u8,
    pub backend: FullLoopReceiverArchive,

    // All charged archive data drops before its reservation.
    _retained: Retained<()>,
}
/// Associates a profile's completion status with its retained constellation snapshot.
#[derive(Clone)]
pub(crate) struct Entry {
    id: u8,
    status: String,
    snapshot: Option<Arc<Snapshot>>,
}

/// Concrete registry buffers; immutable Snapshot pointees retain their own guards.
#[derive(Default)]
pub(crate) struct Registry {
    entries: Vec<Entry>,

    // Destroy all slots/statuses before releasing their aggregate reservation.
    _retained: Option<Retained<()>>,
}

impl Registry {
    fn admit(entries: Vec<Entry>, budget: &RetentionBudget) -> Result<Self, RetentionError> {
        let reservation = budget.reserve_resources(registry_retention::resources(&entries)?)?;
        Ok(Self {
            entries,
            _retained: Some(reservation.retain(())),
        })
    }
}

impl std::ops::Deref for Registry {
    /// The retained list of receiver constellation history entries.
    type Target = Vec<Entry>;

    /// Borrows current entries without exposing a mutation that could bypass admission.
    /// # Returns
    /// Read-only catalog; each selected Snapshot keeps its original separate charge.
    fn deref(&self) -> &Self::Target {
        &self.entries
    }
}

/// Prepares and admits an entire finite catalog before either history is replaced.
/// # Arguments
/// * `'profile`, `profiles` - Borrowed captured identities bounded by the history policy.
/// * `budget` - Canonical host, also covering old registries and scientific roots.
/// # Returns
/// Complete registry whose slots/statuses drop before their reservation.
/// # Errors
/// Checked current-capacity overflow or host rejection; no Context is mutated.
pub(super) fn prepare<'profile>(
    profiles: impl IntoIterator<Item = &'profile SourceProfileFrame>,
    budget: &RetentionBudget,
) -> Result<Registry, RetentionError> {
    Registry::admit(
        profiles
            .into_iter()
            .take(super::performance::MAX_PROFILES)
            .map(|profile| Entry {
                id: profile.profile_id,
                status: "not_started".into(),
                snapshot: None,
            })
            .collect(),
        budget,
    )
}

/// Clears history after accepted-input invalidation or a fresh run.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// # Returns
/// Unit; dropping the last archive releases only its detached observations.
pub(crate) fn clear(context: &Context) {
    *context.qam.borrow_mut() = Registry::default();
}
/// Registers independently selected source profiles with explicit unstarted states.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// * `profiles` - Source-catalog identities, bounded by the shared application history policy.
/// # Returns
/// Unit after complete admission; no backend query/source/simulation is executed.
/// # Errors
/// Metadata or host failure preserves the old registry and every selected alias.
#[cfg(test)]
pub(crate) fn begin(
    context: &Context,
    profiles: &[SourceProfileFrame],
) -> Result<(), RetentionError> {
    *context.qam.borrow_mut() = prepare(profiles, context.application.budget())?;
    Ok(())
}
/// Retains finite actual history through the public backend without copying whole results.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// * `id` - Application source-profile identity, separate from actual wire profile IDs.
/// * `result` - Immutable complete/partial high-level result; no scientific work is rerun.
/// # Returns
/// Unit on retention; actual job/performance/FEC ownership remains unchanged on failure.
/// # Errors
/// Preserves public archive-policy, checked-byte and observation failures as instrument errors.
/// Host retention rejection preserves the prior accepted entry and every existing alias.
pub(crate) fn retain(context: &Context, id: u8, result: &ResultData) -> Result<(), String> {
    let policy = FullLoopReceiverArchivePolicy::new(Default::default())
        .map_err(|cause| cause.to_string())?;
    let archived = retention::snapshot(id, result.backend(), policy, context.application.budget());
    let (snapshot, error) = match archived {
        Ok(snapshot) => (Some(snapshot), None),

        // Host rejection is transactional: do not relabel or discard old accepted history.
        Err(error @ retention::ArchiveError::Retention(_)) => return Err(error.into_message()),

        // Original backend failures retain their existing unavailable-history behavior.
        Err(error) => (None, Some(error)),
    };
    let status = serde_json::to_value(result.job.status).map_err(|cause| cause.to_string())?;
    context.qam.with(|entries| {
        let mut current = entries.borrow_mut();
        let mut candidate = current.entries.clone();
        if let Some(entry) = candidate.iter_mut().find(|entry| entry.id == id) {
            entry.status = status.as_str().unwrap_or("unavailable").to_owned();
            entry.snapshot = snapshot;
            let admitted = Registry::admit(candidate, context.application.budget())
                .map_err(|_| "The session retained-data limit would be exceeded.".to_owned())?;
            *current = admitted;
        }
        Ok::<_, String>(())
    })?;
    match error {
        Some(error) => Err(error.into_message()),
        None => Ok(()),
    }
}
/// Resolves exactly the requested archived run with no fallback to current observations.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// * `id` - Application source-profile ID selected by the instrument.
/// # Returns
/// Shared immutable history; independent plots never pool separate runs.
/// # Errors
/// Reports unstarted/missing/unavailable history for that exact source profile.
pub(crate) fn get(context: &Context, id: i32) -> Result<Arc<Snapshot>, String> {
    context.qam.with(|entries|entries.borrow().iter().find(|entry|i32::from(entry.id)==id).and_then(|entry|entry.snapshot.clone()))
        .ok_or_else(||format!("Profile {id} has no retained QAM result. Select it in Configure WorkBench and run it."))
}
/// Formats original imported run IDs and actual availability, including unstarted selections.
/// # Arguments
/// * `context` - Exact downstream owner; never inferred from tab selection.
/// # Returns
/// Existing bounded catalog JSON, without scientific or captured-profile-ID reconstruction.
pub(crate) fn catalog(context: &Context) -> Value {
    let (mut ids, _) = crate::downstream::workbench::session::profile_catalog(context);
    context.qam.with(|entries| {
        let entries=entries.borrow();ids.extend(entries.iter().map(|entry|entry.id));ids.sort_unstable();ids.dedup();
        json!(ids.into_iter().map(|id| {
            let entry=entries.iter().find(|entry|entry.id==id);
            json!({"id":id,"status":entry.map_or("not_run",|entry|entry.status.as_str()),"available":entry.is_some_and(|entry|entry.snapshot.is_some())})
        }).collect::<Vec<_>>())
    })
}

/// Reads assigned archive charges for surrounding lifecycle fixtures.
///
/// # Arguments
/// * `context` - Actual registry; selected external aliases are not counted again.
///
/// # Returns
/// Existing reservations only, not an independent scientific footprint oracle.
#[cfg(test)]
pub(crate) fn fixture_reserved_resources(context: &Context) -> crate::shell::RetainedResources {
    context.qam.with(|entries| {
        let mut total = crate::shell::RetainedResources::default();
        if let Some(retained) = &entries.borrow()._retained {
            total = retained.fixture_reserved_resources();
        }
        for snapshot in entries
            .borrow()
            .iter()
            .filter_map(|entry| entry.snapshot.as_ref())
        {
            let charge = snapshot._retained.fixture_reserved_resources();
            total.payload_bytes = total
                .payload_bytes
                .checked_add(charge.payload_bytes)
                .unwrap();
            total.ordered_entries = total
                .ordered_entries
                .checked_add(charge.ordered_entries)
                .unwrap();
            total.shared_roots = total.shared_roots.checked_add(charge.shared_roots).unwrap();
        }
        total
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_reduction_preserves_real_identity_and_missing_runs_never_fall_back() {
        let context = &crate::downstream::workbench::session::Context::default();
        // The original10003→8192/last10001 oracle is preserved by the public archive's
        // independent core test. Here the actual public saved-run owner exercises
        // the application registry, bounded retention and missing-run isolation.
        let mut document: Value = serde_json::from_slice(include_bytes!(
            "../../../../../../examples/workbench/downstream/single/workbench.merlin.json"
        ))
        .unwrap();
        document["receiver"]["duration_ms"] = json!(1);
        let plan = merlin::downstream::inputs::Workbench::prepare_full_loop(
            &serde_json::to_vec(&document).unwrap(),
        )
        .unwrap();
        let result = ResultData::new(
            plan.request(0)
                .unwrap()
                .run(&merlin::downstream::FullLoopControl::new())
                .unwrap(),
        );
        let archive = result
            .backend()
            .receiver_archive(FullLoopReceiverArchivePolicy::new(Default::default()).unwrap())
            .unwrap();
        let info = archive.info();
        assert!(info.payload_cells <= 8192 && info.ncp_cells <= 1024);
        clear(context);
        context.qam.with(|entries| {
            *entries.borrow_mut() = Registry::admit(
                vec![Entry {
                    id: 3,
                    status: "complete".into(),
                    snapshot: Some(retention::retain_fixture(3, archive)),
                }],
                context.application.budget(),
            )
            .unwrap();
        });
        assert_eq!(get(context, 3).unwrap().id, 3);
        assert!(get(context, 0).is_err());
        clear(context);
        assert!(get(context, 3).is_err());
    }
}

#[cfg(test)]
#[path = "qam_history/retention_tests.rs"]
mod retention_tests;

#[cfg(test)]
#[path = "qam_history/registry_tests.rs"]
mod registry_tests;
