/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Canonical application identities and dispatch over existing direction owners.
mod project;
use super::{
    constants::{
        MAX_SESSION_CHANNELS, MAX_SESSION_CHANNEL_SLOTS, MAX_SESSION_OPEN_VIEWS,
        MAX_SESSION_ORDERED_ENTRIES, MAX_SESSION_PAYLOAD_BYTES, MAX_SESSION_PRESENTATION_ENTRIES,
        MAX_SESSION_PRESENTATION_UTF16_BYTES, MAX_SESSION_RETAINED_VIEWS, MAX_SESSION_SHARED_ROOTS,
    },
    input_paths::InputPaths,
    ActiveRun, Direction, DispatchError, DispatchGate, ProjectSnapshot, Retained,
    RetainedResources, RetentionBudget, RetentionError, RunCancellation, RunLease, RunToken,
    SessionError, SessionKey, ShellSessions,
};
use std::{
    mem::size_of,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, MutexGuard},
};

// These are direction-specific lifecycle metadata. Scientific configurations and
// actual reports stay in the existing Context/Model and upstream controller;
// readiness flags never establish scientific or aggregate-memory acceptance.
/// Records whether downstream inputs permit starting a run.
struct DownstreamReadiness(bool);
/// Records whether upstream inputs permit starting a run.
struct UpstreamReadiness(bool);
/// Pairs the independent readiness states under the application's session owner.
type Sessions = ShellSessions<DownstreamReadiness, (), UpstreamReadiness, ()>;

// The canonical lifecycle owner adds one shared Sessions pointee to the host.
const APPLICATION_SESSION_ROOTS: usize = 1;

/// Application-host failure preserving previously accepted ownership.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplicationError {
    Retention(RetentionError),
    Session(SessionError),
    NotConfigured(Direction),
}

/// One shared canonical lifecycle host for independent native direction adapters.
///
/// Clone handles only; no scientific input or report is cloned. Retained science,
/// presentation copies, controls and transport still require their actual owner
/// charges. This host's fixed infrastructure charges alone do not prove that closure.
#[derive(Clone)]
pub struct ApplicationSessions {
    sessions: Arc<Retained<Mutex<Sessions>>>,
    budget: RetentionBudget,
    gate: DispatchGate,
    input_paths: InputPaths,
}

impl ApplicationSessions {
    /// Creates two unconfigured direction identities with explicit shared limits.
    ///
    /// # Arguments
    /// * `maximum` - Nine independent Rust, channel and logical presentation ceilings.
    ///
    /// # Returns
    /// An idle host initially selecting downstream; no backend or worker starts.
    ///
    /// # Errors
    /// Rejects insufficient counter/gate/session/path-registry storage or exhausted identity space.
    pub fn new(maximum: RetainedResources) -> Result<Self, ApplicationError> {
        let budget =
            RetentionBudget::for_application(maximum).map_err(ApplicationError::Retention)?;
        Self::from_budget(budget)
    }

    // Production constructor seam: retain this exact admitted counter through any
    // partial construction so tests can observe real rollback without guessing bytes.
    fn from_budget(budget: RetentionBudget) -> Result<Self, ApplicationError> {
        let gate = DispatchGate::for_application(&budget).map_err(ApplicationError::Retention)?;
        let downstream = metadata(&budget, DownstreamReadiness(false))?;
        let upstream = metadata(&budget, UpstreamReadiness(false))?;
        // Readiness guards already cover these two actual inline fields. Charge
        // only the rest of their enclosing shared layout, including its own guard.
        let payload_bytes = size_of::<Retained<Mutex<Sessions>>>()
            .checked_sub(size_of::<Retained<DownstreamReadiness>>())
            .and_then(|bytes| bytes.checked_sub(size_of::<Retained<UpstreamReadiness>>()))
            .ok_or(ApplicationError::Retention(
                RetentionError::ArithmeticOverflow,
            ))?;
        let reservation = budget
            .reserve_resources(RetainedResources {
                payload_bytes,
                ordered_entries: 0,
                shared_roots: APPLICATION_SESSION_ROOTS,
                ..RetainedResources::default()
            })
            .map_err(ApplicationError::Retention)?;
        let sessions = ShellSessions::new(budget.clone(), gate.clone(), downstream, upstream)
            .map_err(ApplicationError::Session)?;
        let sessions = Arc::new(reservation.retain(Mutex::new(sessions)));
        let input_paths = InputPaths::new(&budget).map_err(ApplicationError::Retention)?;
        Ok(Self {
            sessions,
            budget,
            gate,
            input_paths,
        })
    }

    /// Creates the normal desktop host using named application safety policies.
    ///
    /// # Returns
    /// An idle host with independent Rust and logical presentation limits, not RSS
    /// or a scientific memory guarantee.
    ///
    /// # Errors
    /// Preserves fixed-admission or checked process-identity exhaustion failures.
    pub fn desktop() -> Result<Self, ApplicationError> {
        Self::new(RetainedResources {
            payload_bytes: MAX_SESSION_PAYLOAD_BYTES,
            ordered_entries: MAX_SESSION_ORDERED_ENTRIES,
            shared_roots: MAX_SESSION_SHARED_ROOTS,
            channel_count: MAX_SESSION_CHANNELS,
            slot_count: MAX_SESSION_CHANNEL_SLOTS,
            presentation_utf16_bytes: MAX_SESSION_PRESENTATION_UTF16_BYTES,
            presentation_entries: MAX_SESSION_PRESENTATION_ENTRIES,
            retained_views: MAX_SESSION_RETAINED_VIEWS,
            open_views: MAX_SESSION_OPEN_VIEWS,
        })
    }

    /// Borrows the same accounting policy used by actual admitted owner wrappers.
    ///
    /// # Returns
    /// Shared counters; callers must account their own complete retained payloads.
    pub fn budget(&self) -> &RetentionBudget {
        &self.budget
    }

    /// Registers one canonical imported original before editor/scientific staging.
    ///
    /// # Arguments
    /// * `direction` - Explicit original owner; current import adapters use downstream.
    /// * `path` - Actual filesystem-canonical PathBuf with its original owned capacity.
    ///
    /// # Returns
    /// Unit after admission, or adding an existing flag without another charge.
    ///
    /// # Errors
    /// Registry cap, checked overflow or aggregate admission before any old record changes.
    pub(crate) fn register_input_path(
        &self,
        direction: Direction,
        path: PathBuf,
    ) -> Result<(), String> {
        self.input_paths.register(&self.budget, direction, path)
    }

    /// Queries both direction owners without inferring the current selected tab.
    ///
    /// # Arguments
    /// * `path` - Borrowed canonical project destination from the filesystem adapter.
    ///
    /// # Returns
    /// True while this exact host still protects the imported original.
    pub(crate) fn protects_input_path(&self, path: &Path) -> bool {
        self.input_paths.contains(path)
    }

    /// Releases a direction's originals only after guarded self-contained adoption.
    ///
    /// # Arguments
    /// * `direction` - Successfully replaced owner; other direction flags remain.
    ///
    /// # Returns
    /// Unit after releasing records with no remaining owner; no I/O or readiness change.
    pub(crate) fn clear_input_paths(&self, direction: Direction) {
        self.input_paths.clear(direction);
    }

    /// Snapshots actual protected originals without inferring capture filenames.
    /// # Returns
    /// Independently admitted path buffers, including both direction flags.
    /// # Errors
    /// Capacity arithmetic or same-host retained admission failure.
    pub(crate) fn snapshot_input_paths(
        &self,
    ) -> Result<Box<Retained<Vec<crate::shared::update_recovery::OriginalPath>>>, String> {
        self.input_paths.snapshot(&self.budget)
    }

    /// Prepares a whole replacement path registry without publishing any record.
    /// # Arguments
    /// * `paths` - Validated private recovery records, retaining canonical spelling.
    /// # Returns
    /// Complete same-host registry for the final dual-project transaction.
    /// # Errors
    /// Invalid/duplicate paths, population bounds or retained admission.
    pub(crate) fn prepare_input_paths(
        &self,
        paths: Vec<crate::shared::update_recovery::OriginalPath>,
    ) -> Result<InputPaths, String> {
        InputPaths::prepare(paths, &self.budget)
    }

    /// Checks whether a recovery export still protects exactly its captured inputs.
    /// # Arguments
    /// * `paths` - Actual records captured for the write, including ownership flags.
    /// # Returns
    /// True only for an unchanged host inventory; no file is accessed.
    pub(crate) fn input_paths_match(
        &self,
        paths: &[crate::shared::update_recovery::OriginalPath],
    ) -> bool {
        self.input_paths.matches(paths)
    }

    /// Measures only the permanent application counter baseline for owner fixtures.
    ///
    /// # Returns
    /// Exact app-only counter bytes/root with no host, gate, readiness or Stores.
    /// Generic counters retain their original zero baseline. This constructs only
    /// an unbounded test probe; it supplies no scientific size or production policy.
    #[cfg(test)]
    pub(crate) fn fixture_counter_resources() -> RetainedResources {
        RetentionBudget::for_application(RetainedResources {
            payload_bytes: usize::MAX,
            ordered_entries: usize::MAX,
            shared_roots: usize::MAX,
            ..RetainedResources::default()
        })
        .expect("Application counter baseline probe must fit")
        .usage()
    }

    /// Reads the exact current direction identity, independent of tab selection.
    ///
    /// # Arguments
    /// * `direction` - Owner to inspect; no scientific readiness is inferred.
    ///
    /// # Returns
    /// Current configuration generation and dirty revision for this direction.
    pub fn snapshot(&self, direction: Direction) -> ProjectSnapshot {
        lock(self.sessions.value()).open_target(direction)
    }

    /// Reads the existing presentation cursor without consulting an active worker.
    ///
    /// # Returns
    /// The selected direction, including when both native owners are unconfigured.
    pub(crate) fn selected_direction(&self) -> Direction {
        lock(self.sessions.value()).save_target().key.direction
    }

    /// Selects a presentation context without changing configuration or execution.
    ///
    /// # Arguments
    /// * `direction` - Existing direction whose own controls should be presented.
    ///
    /// Selection does not cancel, pause, resume or release the global run lease.
    pub(crate) fn select_direction(&self, direction: Direction) {
        lock(self.sessions.value()).select(direction);
    }

    /// Adopts readiness after the downstream owner accepts a configuration change.
    ///
    /// # Arguments
    /// * `ready` - Whether that exact owner holds a validated public request.
    ///
    /// # Returns
    /// The new checked key; old work retains global admission until termination.
    ///
    /// # Errors
    /// Rejects metadata limits, shutdown or revision exhaustion before cancellation.
    pub fn configure_downstream(&self, ready: bool) -> Result<SessionKey, ApplicationError> {
        let candidate = metadata(&self.budget, DownstreamReadiness(ready))?;
        let mut sessions = lock(self.sessions.value());
        sessions
            .configure_downstream_cancelling(candidate)
            .map_err(ApplicationError::Session)?;
        Ok(sessions.open_target(Direction::Downstream).key)
    }

    /// Commits downstream project readiness only while its captured key is current.
    ///
    /// # Arguments
    /// * `expected` - Exact downstream session/generation captured before preparation.
    /// * `ready` - Whether all pre-admitted project receiver roots are usable.
    ///
    /// # Returns
    /// New genuine key after the guarded revision/cancellation transition. The old
    /// worker retains its execution lease until actual terminal acknowledgement.
    ///
    /// # Errors
    /// Rejects wrong/stale keys, metadata admission, shutdown or revision exhaustion
    /// before changing readiness or requesting cancellation.
    pub fn configure_downstream_if(
        &self,
        expected: SessionKey,
        ready: bool,
    ) -> Result<SessionKey, ApplicationError> {
        let candidate = metadata(&self.budget, DownstreamReadiness(ready))?;
        let mut sessions = lock(self.sessions.value());
        if expected.direction != Direction::Downstream
            || sessions.open_target(Direction::Downstream).key != expected
        {
            return Err(ApplicationError::Session(SessionError::StaleGuard));
        }
        sessions
            .configure_downstream_cancelling(candidate)
            .map_err(ApplicationError::Session)?;
        Ok(sessions.open_target(Direction::Downstream).key)
    }

    /// Adopts readiness after the upstream owner accepts its public configuration.
    ///
    /// # Arguments
    /// * `ready` - Whether a real prepared upstream session is available.
    ///
    /// # Returns
    /// The new checked key; downstream configuration/control is untouched.
    ///
    /// # Errors
    /// Rejects metadata limits, shutdown or revision exhaustion before cancellation.
    pub fn configure_upstream(&self, ready: bool) -> Result<SessionKey, ApplicationError> {
        let candidate = metadata(&self.budget, UpstreamReadiness(ready))?;
        let mut sessions = lock(self.sessions.value());
        sessions
            .configure_upstream_cancelling(candidate)
            .map_err(ApplicationError::Session)?;
        Ok(sessions.open_target(Direction::Upstream).key)
    }

    /// Adopts an upstream candidate only if its original configuration is current.
    ///
    /// # Arguments
    /// * `expected` - Exact key captured before configuration editing/preparation.
    /// * `ready` - Actual public candidate readiness; no readiness is inferred here.
    ///
    /// # Returns
    /// A new key after the original guard and commit pass under one existing lock.
    ///
    /// # Errors
    /// Stale/foreign key, metadata admission, shutdown or revision exhaustion,
    /// before changing accepted configuration or requesting cancellation.
    pub(crate) fn configure_upstream_if(
        &self,
        expected: SessionKey,
        ready: bool,
    ) -> Result<SessionKey, ApplicationError> {
        self.configure_guarded_upstream(expected, ready, false)
    }

    /// Applies a prepared Simulation Setup pair under the same lock as Start.
    /// # Arguments
    /// * `expected`, `ready` - Original source revision and admitted upstream readiness.
    /// # Returns
    /// The new revision after committing an idle project.
    /// # Errors
    /// Stale sources or any active direction preserve the configuration and run.
    pub(crate) fn configure_idle_upstream_if(
        &self,
        expected: SessionKey,
        ready: bool,
    ) -> Result<SessionKey, ApplicationError> {
        self.configure_guarded_upstream(expected, ready, true)
    }

    fn configure_guarded_upstream(
        &self,
        expected: SessionKey,
        ready: bool,
        require_idle: bool,
    ) -> Result<SessionKey, ApplicationError> {
        let candidate = metadata(&self.budget, UpstreamReadiness(ready))?;
        let mut sessions = lock(self.sessions.value());
        if expected.direction != Direction::Upstream
            || sessions.open_target(Direction::Upstream).key != expected
        {
            return Err(ApplicationError::Session(SessionError::StaleGuard));
        }
        if require_idle {
            if let Some(active) = self.gate.active() {
                return Err(ApplicationError::Session(SessionError::Dispatch(
                    DispatchError::Busy(active),
                )));
            }
        }
        sessions
            .configure_upstream_cancelling(candidate)
            .map_err(ApplicationError::Session)?;
        Ok(sessions.open_target(Direction::Upstream).key)
    }

    /// Acquires the one global run lease for an exact already prepared owner.
    ///
    /// # Arguments
    /// * `key` - Immutable direction/session/generation accepted by the caller.
    /// * `control` - That run's actual nonblocking public-control adapter.
    ///
    /// # Returns
    /// Sole genuine lease; no scientific operation or thread starts here.
    ///
    /// # Errors
    /// Rejects stale keys, unconfigured owners, shutdown, exhaustion or global Busy.
    pub fn begin(
        &self,
        key: SessionKey,
        control: Arc<dyn RunCancellation>,
    ) -> Result<RunLease, ApplicationError> {
        let mut sessions = lock(self.sessions.value());
        if sessions.open_target(key.direction).key != key {
            return Err(ApplicationError::Session(SessionError::StaleGuard));
        }
        let ready = match key.direction {
            Direction::Downstream => sessions.downstream().configuration().0,
            Direction::Upstream => sessions.upstream().configuration().0,
        };
        if !ready {
            return Err(ApplicationError::NotConfigured(key.direction));
        }
        sessions
            .begin(key.direction, control)
            .map_err(ApplicationError::Session)
    }

    /// Revalidates a callback immediately before its actual direction-store adoption.
    ///
    /// # Arguments
    /// * `token` - Genuine worker identity carried by the common transport.
    ///
    /// # Errors
    /// Rejects shutdown and any stale session, generation, run or direction.
    pub fn validate_callback(&self, token: RunToken) -> Result<(), ApplicationError> {
        lock(self.sessions.value())
            .validate_callback(token)
            .map_err(ApplicationError::Session)
    }

    /// Consumes a genuine lease after known termination or unstarted spawn failure.
    ///
    /// # Arguments
    /// * `lease` - Sole ownership received from the common terminal/spawn result.
    ///
    /// # Errors
    /// Reports stale/shutdown callbacks while still acknowledging actual termination.
    pub fn finish(&self, lease: RunLease) -> Result<(), ApplicationError> {
        let mut sessions = lock(self.sessions.value());
        match lease.token().key.direction {
            Direction::Downstream => sessions.finish_downstream(lease, None),
            Direction::Upstream => sessions.finish_upstream(lease, None),
        }
        .map_err(ApplicationError::Session)
    }

    /// Reads the one active owner, including pause and cancellation until termination.
    ///
    /// # Returns
    /// None only while no global lease is held.
    pub fn active(&self) -> Option<ActiveRun> {
        self.gate.active()
    }

    /// Requests cancellation of only the exact active owner without releasing it.
    ///
    /// # Arguments
    /// * `token` - Original genuine worker identity, never the selected tab.
    ///
    /// # Errors
    /// Rejects stale identities without changing another run's public control.
    pub fn cancel(&self, token: RunToken) -> Result<(), DispatchError> {
        self.gate.request_cancel(token)
    }

    /// Records pause/resume already acknowledged by the actual backend control.
    ///
    /// # Arguments
    /// * `token` - Exact active worker identity.
    /// * `paused` - Observed backend state; a pending request is insufficient.
    ///
    /// # Errors
    /// Rejects stale or cancelling runs without releasing the global slot.
    pub fn acknowledge_pause(&self, token: RunToken, paused: bool) -> Result<(), DispatchError> {
        self.gate.acknowledge_pause(token, paused)
    }
}

fn metadata<T>(budget: &RetentionBudget, value: T) -> Result<Retained<T>, ApplicationError> {
    budget
        .reserve_resources(RetainedResources {
            payload_bytes: size_of::<Retained<T>>(),
            ..Default::default()
        })
        .map(|reservation| reservation.retain(value))
        .map_err(ApplicationError::Retention)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|cause| cause.into_inner())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod retention_tests;
