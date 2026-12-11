/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Correlated configuration edits over the existing immutable upstream owner.
mod constants;
mod fields;
pub(super) use constants::MEASURED_READ_ONLY_MESSAGE;
use constants::{DRAFT_SHARED_ROOTS, FIRST_DRAFT_ID};
pub(crate) use constants::{MAX_DRAFT_CHANGE_BYTES, MAX_DRAFT_ID_CHARACTERS};

use super::{Model, Pending};
use crate::shell::{Direction, Retained, RetentionBudget, SessionKey};
use crate::upstream::{PreparedSession, UpstreamController};
use merlin::upstream::Simulation;
use serde_json::{json, Value};
use std::{
    mem::size_of,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};

// Zero denotes an unissued draft. Process-wide tokens never wrap or reuse.
static NEXT_DRAFT_ID: AtomicU64 = AtomicU64::new(FIRST_DRAFT_ID);

/// Shares one budgeted upstream editor draft across preparation and display.
pub(super) type SharedDraft = Arc<Retained<Draft>>;

/// Binds editable fields and loaded RxMER identity to their source revision.
pub(super) struct Draft {
    id: u64,
    pub(super) base: SessionKey,
    section: &'static str,
    pub(super) loaded_rxmer_id: Option<u64>,
    fields: fields::Fields,
    has_source: bool,
}

/// Distinguishes previewing an edit from applying it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum EditIntent {
    Preview,
    Apply,
}

/// Reports the draft lifecycle including rejection and stale inputs.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum Outcome {
    #[default]
    Editing,
    Pending,
    Previewed,
    Accepted,
    Rejected,
    Cancelled,
    Stale,
}

impl Outcome {
    fn name(self) -> &'static str {
        match self {
            Self::Editing => "editing",
            Self::Previewed => "previewed",
            Self::Pending => "pending",
            Self::Accepted => "accepted",
            Self::Rejected => "rejected",
            Self::Cancelled => "cancelled",
            Self::Stale => "stale",
        }
    }
}

impl Draft {
    fn read_only(&self) -> bool {
        self.fields.presentation["options"]["read_only"] == true
    }

    /// Checks a new synthetic source against the channel and CM bound at draft creation.
    fn check_cmts_rxmer_grid(&self, bytes: &[u8]) -> Result<(), String> {
        if self.fields.presentation["options"]["initial_grid_from_cmts"] != true {
            return Ok(());
        }
        let baseline = self.fields.presentation["values"]["field/0"]
            .as_str()
            .ok_or("Missing accepted CMTS grid.")?;
        let original: Value = serde_json::from_str(baseline).map_err(|err| err.to_string())?;
        let edited: Value = serde_json::from_slice(bytes).map_err(|err| err.to_string())?;
        let basis = &original["request"];
        let candidate = &edited["request"];
        for key in [
            "subcarrier_spacing_khz",
            "first_active_subcarrier",
            "subcarrier_zero_hz",
            "cm_mac",
        ] {
            if candidate[key] != basis[key] {
                return Err(format!(
                    "The CMTS configuration fixes {key}. Change the upstream configuration first."
                ));
            }
        }
        let expected = &basis["values"];
        let supplied = &candidate["values"];
        let valid = match supplied["kind"].as_str() {
            Some("flat") => {
                supplied["count"] == expected["count"]
                    && supplied["missing_subcarriers"] == expected["missing_subcarriers"]
            }
            Some("samples") => supplied["readings_db"].as_array().is_some_and(|readings| {
                let first = basis["first_active_subcarrier"].as_u64();
                let gaps = expected["missing_subcarriers"].as_array();
                expected["count"].as_u64() == Some(readings.len() as u64)
                    && first.zip(gaps).is_some_and(|(first, gaps)| {
                        gaps.iter().all(|carrier| {
                            carrier
                                .as_u64()
                                .and_then(|index| index.checked_sub(first))
                                .and_then(|index| usize::try_from(index).ok())
                                .and_then(|index| readings.get(index))
                                .is_some_and(Value::is_null)
                        })
                    })
            }),
            _ => false,
        };
        if !valid {
            return Err("Use one reading per configured channel carrier and keep the CMTS exclusions missing.".into());
        }
        Ok(())
    }

    /// Formats this exact native draft as lossless opaque text.
    /// # Returns
    /// A process-unique token; QML must retain it without parsing or alteration.
    pub(super) fn token(&self) -> String {
        format!("upstream-draft/{}", self.id)
    }

    /// Merges changed fields into a temporary typed candidate off the GUI thread.
    /// # Arguments
    /// * `simulation` - Borrowed accepted source, held by its original controller guard.
    /// * `measured` - Immutable measured-plan bytes from the same controller lease.
    /// * `changes` - Separately admitted changed strings/ordered selections.
    /// * `budget` - Existing aggregate counter shared by old and candidate owners.
    /// # Returns
    /// A fully public-API-validated, admitted immutable candidate; no run is started.
    /// # Errors
    /// Missing source, bad field/number/choice, scientific validation or admission.
    /// Imported original bytes remain shared and unchanged through the typed clone.
    pub(super) fn prepare(
        &self,
        simulation: &Simulation,
        measured: Option<&[u8]>,
        changes: &Value,
        budget: &RetentionBudget,
    ) -> Result<PreparedSession, String> {
        if let Some(source_id) = self.loaded_rxmer_id {
            use merlin::upstream::inputs::{MeasuredExperiment, SyntheticRxmerCapture};
            let field = changes
                .as_object()
                .filter(|fields| fields.len() == 1)
                .and_then(|fields| fields.get("field/0"))
                .and_then(Value::as_str)
                .ok_or("Supply one edited RxMER design for this source.")?;
            let options = simulation.options().clone();
            let observations = simulation.receiver_observation_policy();
            if let Some(bytes) = measured {
                let plan = MeasuredExperiment::from_json(bytes)
                    .and_then(|plan| plan.with_rxmer_source_design(source_id, field))
                    .map_err(|error| error.to_string())?;
                return PreparedSession::from_measured_with_options(
                    plan,
                    Some(options),
                    observations,
                    budget,
                )
                .map_err(|error| format!("{error:?}"));
            }
            let document = simulation
                .document()
                .ok_or("The source configuration is unavailable.")?;
            let edited =
                SyntheticRxmerCapture::apply_to_configuration_source(document, source_id, field)
                    .map_err(|error| error.to_string())?;
            return PreparedSession::from_edited_document(
                edited,
                simulation.basic_source(),
                options,
                observations,
                budget,
            )
            .map_err(|error| format!("{error:?}"));
        }
        if self.section == "basic" {
            /// Reads the selected transmit IUC from an edit.
            #[derive(serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Selection {
                selected_iuc: merlin::upstream::IntervalUsageCode,
            }
            let selection: Selection =
                serde_json::from_value(changes.clone()).map_err(|error| error.to_string())?;
            let source = simulation
                .basic_source()
                .ok_or("Load a Basic recipe to change its scheduled IUC.")?;
            let candidate = source
                .with_selected_iuc(selection.selected_iuc)
                .map_err(crate::upstream::workbench::basic_diagnostic)?;
            return PreparedSession::from_basic_with_options(
                candidate,
                simulation.options().clone(),
                simulation.receiver_observation_policy(),
                budget,
            )
            .map_err(|error| format!("{error:?}"));
        }
        if self.section == "rxmerDesigner" {
            let design = changes["field/0"].as_str().ok_or("Missing RxMER design.")?;
            self.check_cmts_rxmer_grid(design.as_bytes())?;
        }
        let mut document = simulation
            .document()
            .ok_or("Load a source configuration before applying edits.")?
            .clone();
        fields::merge(&mut document, &self.fields, changes)?;
        // Draft bindings edit the scientific document. Runtime options and
        // receiver observation budgets belong to the accepted session.
        PreparedSession::from_edited_document(
            document,
            simulation.basic_source(),
            simulation.options().clone(),
            simulation.receiver_observation_policy(),
            budget,
        )
        .map_err(|error| format!("{error:?}"))
    }
}

impl Model {
    /// Verifies that a loaded-source preview still belongs to the current admitted draft.
    /// The capture worker validates the recipe and computes the observations separately.
    pub(super) fn check_rxmer_preview_source(&self, bytes: &[u8]) -> Result<(), String> {
        /// Extracts source metadata from the serialized draft input.
        #[derive(serde::Deserialize)]
        struct Envelope {
            source: Option<Value>,
        }
        let current = self
            .draft
            .as_ref()
            .map(|draft| draft.value())
            .filter(|draft| {
                draft.section == "rxmerDesigner"
                    && draft.base == self.application.snapshot(Direction::Upstream).key
                    && matches!(
                        self.draft_outcome,
                        Outcome::Editing | Outcome::Previewed | Outcome::Rejected
                    )
            });
        if let Some(draft) = current {
            draft.check_cmts_rxmer_grid(bytes)?;
        } else if self.current() {
            return Err("Reopen the RxMER Designer for the current upstream configuration.".into());
        }
        let current = current.filter(|draft| draft.loaded_rxmer_id.is_some());
        let supplied = serde_json::from_slice::<Envelope>(bytes)
            .ok()
            .and_then(|envelope| envelope.source);
        let accepted = current
            .and_then(|draft| draft.fields.presentation["values"]["field/0"].as_str())
            .and_then(|design| serde_json::from_str::<Envelope>(design).ok())
            .and_then(|envelope| envelope.source);
        if supplied != accepted || (current.is_some() && accepted.is_none()) {
            return Err(
                "The source selected for this RxMER preview changed. Reopen its Designer.".into(),
            );
        }
        Ok(())
    }

    /// Opens an isolated display draft without changing either accepted direction.
    /// # Arguments
    /// * `section` - One existing upstream configuration window.
    /// # Returns
    /// Unit after publishing a fresh token/base and actual native values.
    /// An unconfigured owner supplies no invented scientific defaults.
    /// # Errors
    /// Unknown section, owned preparation/run, exhausted identity or DTO admission.
    pub(crate) fn begin_draft(&mut self, section: &str) -> Result<(), String> {
        let (section, loaded_rxmer_id) = match section.strip_prefix("rxmerDesigner/") {
            Some(raw) => (
                "rxmerDesigner",
                Some(
                    raw.parse::<u64>()
                        .map_err(|_| "Invalid upstream RxMER source identity.")?,
                ),
            ),
            None => (
                section_tag(section).ok_or("Unknown upstream configuration section.")?,
                None,
            ),
        };
        if self.pending.is_some() || self.is_running() {
            return Err(
                "Wait for upstream work before opening another configuration draft.".into(),
            );
        }
        let measured = self.current()
            && self
                .controller
                .as_ref()
                .is_some_and(UpstreamController::has_measured_input);
        let fields = if section == "rxmerDesigner" {
            let mut fields = if let Some(id) = loaded_rxmer_id {
                let unavailable = "The RxMER selection changed. Reopen the current source.";
                if !matches!(self.instrument_status, super::ObservationStatus::Ready) {
                    return Err(unavailable.into());
                }
                let (_, envelope) = self
                    .current_observation()
                    .and_then(|value| value.display.value().rxmer_edit.as_ref())
                    .filter(|(source_id, _)| *source_id == id)
                    .ok_or(unavailable)?;
                fields::designer_fields(envelope.clone()?, false, Some(id))?
            } else if self.current() {
                self.controller
                    .as_ref()
                    .ok_or("Upstream source is unavailable.")?
                    .inspect(|simulation| fields::designer_template(Some(simulation)))
                    .map_err(|error| format!("{error:?}"))??
            } else {
                fields::designer_template(None)?
            };
            if let Some(controller) = self.controller.as_ref().filter(|_| self.current()) {
                let envelope = fields.presentation["values"]["field/0"]
                    .as_str()
                    .unwrap_or_default();
                fields.presentation["options"]["loading_overlay"] = controller
                    .inspect(|simulation| {
                        crate::shared::presentation::loading_overlay::upstream(simulation, envelope)
                    })
                    .map_err(|error| format!("{error:?}"))?;
            }
            fields.presentation["options"]["read_only"] =
                (measured && loaded_rxmer_id.is_none()).into();
            fields
        } else if section == "basic" {
            fields::Fields {
                bindings: Vec::new(),
                presentation: json!({"options":{"fields":[],"read_only":measured},"values":{}}),
            }
        } else if measured && section == "channel" {
            self.controller
                .as_ref()
                .ok_or("Upstream source is unavailable.")?
                .inspect(|simulation| {
                    fields::channel_fields(
                        &simulation
                            .configuration()
                            .ok_or("Missing accepted channel.")?
                            .channel,
                        true,
                    )
                })
                .map_err(|error| format!("{error:?}"))??
        } else if measured {
            let mut options = json!({"fields":[],"read_only":true});
            if section == "source" {
                let seed = self
                    .controller
                    .as_ref()
                    .ok_or("Upstream source is unavailable.")?
                    .inspect(|simulation| {
                        simulation.configuration().map(|config| config.source_seed)
                    })
                    .map_err(|error| format!("{error:?}"))?;
                if let Some(seed) = seed {
                    options["read_only_values"] = json!({"source_seed":seed.to_string()});
                }
            }
            fields::Fields {
                bindings: Vec::new(),
                presentation: json!({"section":section,"options":options,
                    "values":{},"summary":MEASURED_READ_ONLY_MESSAGE}),
            }
        } else if self.current() {
            self.controller
                .as_ref()
                .ok_or("Upstream source is unavailable.")?
                .inspect(|simulation| fields::build(simulation, section))
                .map_err(|error| format!("{error:?}"))??
        } else {
            fields::Fields {
                bindings: Vec::new(),
                presentation: json!({"options":{"fields":[]},"values":{}}),
            }
        };
        let id = NEXT_DRAFT_ID
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |next| {
                next.checked_add(1)
            })
            .map_err(|_| "Upstream draft identity space is exhausted.")?;
        let data = Draft {
            id,
            base: self.application.snapshot(Direction::Upstream).key,
            section,
            loaded_rxmer_id,
            fields,
            has_source: self.current(),
        };
        let mut resources =
            crate::downstream::inputs::retention::json_children(&data.fields.presentation)?;
        resources.payload_bytes = resources
            .payload_bytes
            .checked_add(size_of::<Retained<Draft>>())
            .and_then(|bytes| {
                data.fields
                    .bindings
                    .capacity()
                    .checked_mul(size_of::<fields::Binding>())
                    .and_then(|bindings| bytes.checked_add(bindings))
            })
            .ok_or("Upstream draft ownership size overflowed.")?;
        resources.shared_roots = resources
            .shared_roots
            .checked_add(DRAFT_SHARED_ROOTS)
            .ok_or("Upstream draft root count overflowed.")?;
        let reservation = self
            .application
            .budget()
            .reserve_resources(resources)
            .map_err(|error| format!("{error:?}"))?;
        self.draft = Some(Arc::new(reservation.retain(data)));
        self.draft_outcome = Outcome::Editing;
        self.error = Default::default();
        Ok(())
    }

    /// Queues a changed-only edit for its exact original draft/base.
    /// # Arguments
    /// * `section`, `token` - Original captured identifiers; never retargeted.
    /// * `changes` - Bounded JSON object of native field keys to exact strings/arrays.
    /// # Returns
    /// Unit means queued only; Poll reports accepted after genuine final adoption.
    /// # Errors
    /// Wrong/stale identity, Busy, malformed changes, resource or spawn failure.
    /// Existing configuration, PNM lineage and results survive every rejection.
    pub(crate) fn apply_draft(
        &mut self,
        section: &str,
        token: &str,
        changes: &str,
    ) -> Result<(), String> {
        self.submit_draft(section, token, changes, EditIntent::Apply)
    }

    /// Validates a channel candidate through the same worker as Apply.
    /// The candidate is released before the accepted generation can change.
    pub(crate) fn preview_channel(&mut self, token: &str, changes: &str) -> Result<(), String> {
        self.submit_draft("channel", token, changes, EditIntent::Preview)
    }

    fn submit_draft(
        &mut self,
        section: &str,
        token: &str,
        changes: &str,
        intent: EditIntent,
    ) -> Result<(), String> {
        let matches = self.draft.as_ref().is_some_and(|draft| {
            draft.value().section == section && draft.value().token() == token
        });
        if !matches {
            return Err("This upstream configuration draft is no longer current.".into());
        }
        let result = self.queue_draft(changes, intent);
        if let Err(error) = &result {
            self.draft_outcome = if self.draft.as_ref().unwrap().value().base
                != self.application.snapshot(Direction::Upstream).key
            {
                Outcome::Stale
            } else {
                Outcome::Rejected
            };
            self.error = self.admit_error(error.clone());
        }
        result
    }

    /// Records a transport refusal only for the exact currently submitted draft.
    /// # Arguments
    /// * `section`, `token` - Bounded original identifiers checked before copying input.
    /// * `message` - Static adapter diagnostic; no unadmitted request text is retained.
    /// # Returns
    /// Unit without changing a foreign draft, accepted source or pending operation.
    pub(crate) fn reject_draft_request(
        &mut self,
        section: &str,
        token: &str,
        message: &'static str,
    ) {
        if self
            .draft
            .as_ref()
            .is_some_and(|draft| draft.value().section == section && draft.value().token() == token)
            && !matches!(
                self.draft_outcome,
                Outcome::Pending | Outcome::Accepted | Outcome::Cancelled
            )
        {
            self.draft_outcome = Outcome::Rejected;
            self.error = crate::shared::worker_failure::WorkerFailure::Static(message);
        }
    }

    fn queue_draft(&mut self, changes: &str, intent: EditIntent) -> Result<(), String> {
        self.ensure_configuration_idle()?;
        let draft = self
            .draft
            .as_ref()
            .ok_or("Open a configuration draft first.")?;
        if !draft.value().has_source || !self.current() {
            return Err("Load a supported upstream source configuration first.".into());
        }
        if draft.value().read_only() {
            return Err(MEASURED_READ_ONLY_MESSAGE.into());
        }
        if draft.value().base != self.application.snapshot(Direction::Upstream).key {
            return Err("Upstream configuration changed. Close and reopen this draft.".into());
        }
        if !matches!(
            self.draft_outcome,
            Outcome::Editing | Outcome::Previewed | Outcome::Rejected
        ) {
            return Err("This upstream draft has already ended.".into());
        }
        if changes.len() > MAX_DRAFT_CHANGE_BYTES {
            return Err("Upstream draft changes exceed the input byte limit.".into());
        }
        let changes: Value = serde_json::from_str(changes).map_err(|error| error.to_string())?;
        if changes.as_object().is_none_or(|values| values.is_empty()) {
            return Err("Supply at least one changed upstream field.".into());
        }
        let mut resources = crate::downstream::inputs::retention::json_children(&changes)?;
        resources.payload_bytes = resources
            .payload_bytes
            .checked_add(size_of::<Retained<Value>>())
            .ok_or("Upstream draft change ownership size overflowed.")?;
        let changes = Box::new(
            self.application
                .budget()
                .reserve_resources(resources)
                .map_err(|error| format!("{error:?}"))?
                .retain(changes),
        );
        let draft = Arc::clone(draft);
        let controller = self
            .controller
            .take()
            .ok_or("Upstream source is unavailable.")?;
        match Pending::edit(
            self.drop_originals.clone(),
            controller,
            self.application.budget().clone(),
            draft,
            intent,
            changes,
        ) {
            Ok(pending) => self.pending = Some(pending),
            Err((controller, error)) => {
                self.controller = Some(controller);
                return Err(error);
            }
        }
        self.preparation_cancelled = false;
        self.draft_outcome = Outcome::Pending;
        self.error = Default::default();
        Ok(())
    }

    /// Cancels only a matching configuration draft, never a simulation or import.
    /// # Arguments
    /// * `token` - Exact original draft token, independent of selected tab.
    /// # Returns
    /// Unit after discarding local edits or suppressing their queued adoption.
    /// # Errors
    /// Foreign tokens are ignored with an error and cannot change a newer draft.
    pub(crate) fn cancel_draft(&mut self, token: &str) -> Result<(), String> {
        let draft = self
            .draft
            .as_ref()
            .ok_or("No upstream configuration draft is open.")?;
        if draft.value().token() != token {
            return Err("This upstream configuration draft is no longer current.".into());
        }
        if self.draft_outcome == Outcome::Accepted {
            return Ok(());
        }
        if self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.is_edit(draft))
        {
            self.preparation_cancelled = true;
        }
        self.draft_outcome = Outcome::Cancelled;
        Ok(())
    }

    /// Projects one admitted native draft without mutating the accepted source.
    /// # Returns
    /// A finite transient DTO; QML admits its own persistent copy independently.
    pub(super) fn draft_state(&self) -> Value {
        let Some(draft) = self.draft.as_ref().map(|draft| draft.value()) else {
            return Value::Null;
        };
        let mut state = draft.fields.presentation.clone();
        let outcome = if matches!(
            self.draft_outcome,
            Outcome::Editing | Outcome::Previewed | Outcome::Rejected
        ) && draft.base != self.application.snapshot(Direction::Upstream).key
        {
            Outcome::Stale
        } else {
            self.draft_outcome
        };
        let pending = self
            .pending
            .as_ref()
            .is_some_and(|pending| pending.is_edit(self.draft.as_ref().unwrap()));
        let object = state
            .as_object_mut()
            .expect("Native fields supply an object");
        object.extend(json!({"section":draft.section,"token":draft.token(),
            "baseSession":draft.base.session.to_string(),"baseGeneration":draft.base.generation.to_string(),
            "can_apply":draft.has_source && !draft.read_only() && matches!(outcome, Outcome::Editing | Outcome::Previewed | Outcome::Rejected)
                && !pending && self.application.active().is_none(),
            "pending":pending,"outcome":outcome.name(),
            "error":if draft.read_only() { MEASURED_READ_ONLY_MESSAGE } else if draft.has_source { self.error.message() } else { "Load a supported upstream configuration document to supply these fields." }
        }).as_object().unwrap().clone());
        state
    }
}

fn section_tag(section: &str) -> Option<&'static str> {
    [
        "basic",
        "ucd",
        "profiles",
        "grants",
        "source",
        "receiver",
        "channel",
        "preEqualization",
        "rxmerDesigner",
    ]
    .into_iter()
    .find(|candidate| *candidate == section)
}

#[cfg(test)]
mod tests;
