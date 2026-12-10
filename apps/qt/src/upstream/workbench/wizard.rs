// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Detached guided editing over the public Basic recipe and accepted session.
use super::{basic_diagnostic, instruments::workspace, Model, MAX_CONFIGURATION_BYTES};
use crate::shell::Direction;
use merlin::upstream::{BasicOfdmaConfiguration, Numerology, OperatingRegion};
use serde::Deserialize;
use serde_json::{json, Value};

/// Selects a wizard action without changing the selected transmitting IUC.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Action {
    Open,
    Check,
    Apply,
    Poll,
    Close,
}

/// Carries the exact source text, originating revision and passive inspection request.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    action: Action,
    #[serde(default)]
    identity: String,
    #[serde(default)]
    recipe: String,
    #[serde(default)]
    selection: Value,
}

/// A fully admitted candidate and its independently budgeted GUI projection.
pub(super) struct Checked {
    expected: crate::shell::ProjectSnapshot,
    candidate: crate::upstream::PreparedSession,
    display: crate::shell::Retained<Value>,
}

/// At most one detached preparation or checked candidate is retained by the wizard.
#[derive(Default)]
pub(super) enum State {
    #[default]
    Closed,
    Pending(crate::shell::DeliveryReceiver<Result<Checked, super::WorkerFailure>>),
    Ready(crate::shell::Retained<Box<Checked>>),
}

fn prepare(
    expected: crate::shell::ProjectSnapshot,
    source: &str,
    selection: workspace::Request,
    originals: Option<&crate::downstream::workbench::project_load::combined::Document>,
    budget: &crate::shell::RetentionBudget,
) -> Result<Checked, String> {
    let basic = BasicOfdmaConfiguration::from_json(source.as_bytes()).map_err(basic_diagnostic)?;
    let candidate = crate::upstream::PreparedSession::from_basic(basic, budget)
        .map_err(|err| format!("{err:?}"))?;
    let candidate = super::drop_inputs::validate_edit(candidate, originals)?;
    candidate.execution_plan()?;
    let view = candidate.inspect(|sim| workspace::observe(sim, selection, false))?;
    let mut resources = crate::downstream::inputs::retention::json_children(&view)?;
    resources.payload_bytes = resources
        .payload_bytes
        .checked_add(size_of::<Value>())
        .ok_or("Wizard display size overflowed.")?;
    let display = crate::downstream::inputs::retention::admit_model(view, resources, budget)?;
    Ok(Checked {
        expected,
        candidate,
        display,
    })
}

/// Projects the PHY inventory and its channel-wide pilot family for both spacings.
fn pilot_catalog() -> [Value; 2] {
    use merlin::upstream::ucd::ProfileGroup;
    [Numerology::Khz25, Numerology::Khz50].map(|mode| {
        let inventory = match mode {
            Numerology::Khz25 => ProfileGroup::PILOTS_25_KHZ,
            Numerology::Khz50 => ProfileGroup::PILOTS_50_KHZ,
        };
        const QPSK_BITS_PER_CELL: u8 = 2;
        let values: Vec<_> = inventory.map(|pattern| {
            json!({"pattern":pattern,"boosted":mode.pilot_family(QPSK_BITS_PER_CELL,pattern).ok().flatten()})
        }).collect();
        json!({"spacing":mode.spacing_hz()/1000,"values":values})
    })
}

/// Projects the public regional defaults for the two supported channel spacings.
fn region_catalog() -> [Value; 3] {
    use Numerology::{Khz25, Khz50};
    use OperatingRegion::{HighSplit, LowSplit, MidSplit};
    [LowSplit, MidSplit, HighSplit].map(|region| {
        let channels = [Khz25, Khz50].map(|mode| {
            json!({"spacing":mode.spacing_hz()/1000,"centers":region.default_channel(mode),
                   "width_limits":mode.bandwidth_limits()})
        });
        json!({"id":region,"edges":region.edges_hz(),"channels":channels})
    })
}

impl Model {
    /// Reads exact Basic source only when opening, preserving Advanced and measured inputs.
    fn wizard_source(&self, include_bytes: bool) -> Result<Option<String>, String> {
        if !self.current() {
            return Ok(None);
        }
        let controller = self
            .controller
            .as_ref()
            .ok_or("Upstream controller unavailable.")?;
        controller.inspect(|session| {
            let basic = session.basic_source().ok_or("Open Advanced to inspect this canonical or measured input. Start a new upstream project to create a Basic recipe.")?;
            if session.document() != Some(basic.document())
                || session.options() != basic.options()
                || session.receiver_observation_policy() != basic.receiver_observation_policy() {
                return Err("Open Advanced to preserve the independent settings of this project.".into());
            }
            if include_bytes {
                let source = std::str::from_utf8(basic.original_bytes()).map_err(|err| err.to_string())?;
                Ok(Some(source.to_owned()))
            } else {
                Ok(None)
            }
        }).map_err(|err| format!("{err:?}"))?
    }

    /// Checks an immutable source candidate before dispatching ordinary configuration adoption.
    pub(crate) fn wizard(&mut self, request: &str) -> Result<Value, String> {
        if request.len() > MAX_CONFIGURATION_BYTES {
            return Err("The wizard request exceeds the upstream input limit.".into());
        }
        let request: Request = serde_json::from_str(request).map_err(|err| err.to_string())?;
        if matches!(request.action, Action::Close) {
            self.wizard_state = State::Closed;
            return Ok(Value::Null);
        }
        self.ensure_configuration_idle()?;
        self.ensure_project_intent_available()?;
        let identity = format!("{:?}", self.application.snapshot(Direction::Upstream));
        let source = self.wizard_source(matches!(request.action, Action::Open));
        if matches!(request.action, Action::Open) {
            self.wizard_state = State::Closed;
            return match source {
                Ok(existing) => Ok(json!({"identity": identity, "existing": existing,
                    "template": include_str!("../../../../../examples/cli/upstream/basic-uniform-50khz.json"),
                    "template25": include_str!("../../../../../examples/cli/upstream/basic-mixed-25khz.json"),
                    "regions": region_catalog(),
                    "patterns": pilot_catalog(),
                    "catalog": serde_json::from_str::<Value>(include_str!("../../../../../schemas/ofdma-v1.schema.json"))
                        .map_err(|error| error.to_string())?["$defs"]})),
                Err(reason) => Ok(json!({"identity": identity,"read_only":reason})),
            };
        }
        source?;
        if request.identity != identity {
            return Err("The upstream project changed. Reopen the wizard.".into());
        }
        match request.action {
            Action::Check => {
                if matches!(self.wizard_state, State::Pending(_)) {
                    return Err("Finish the current wizard check first.".into());
                }
                let selection =
                    serde_json::from_value(request.selection).map_err(|err| err.to_string())?;
                let budget = self.application.budget().clone();
                let source = budget
                    .reserve_resources(crate::shell::RetainedResources {
                        payload_bytes: request.recipe.capacity(),
                        ..Default::default()
                    })
                    .map_err(|err| format!("{err:?}"))?
                    .retain(request.recipe);
                let originals = self.drop_originals.clone();
                let expected = self.application.snapshot(Direction::Upstream);
                let (sender, receiver) = crate::shell::bounded_channel(
                    &budget,
                    super::preparation::PREPARATION_COMPLETION_CAPACITY,
                )
                .map_err(|err| format!("{err:?}"))?;
                let delivery = sender.reserve().map_err(|err| format!("{err:?}"))?;
                let task_budget = budget.clone();
                let task = crate::shell::admit_task(&task_budget, move || {
                    let result = prepare(
                        expected,
                        source.value(),
                        selection,
                        originals.as_ref(),
                        &budget,
                    )
                    .map_err(|message| super::WorkerFailure::admit(message.into(), &budget));
                    let _ = delivery.send(result);
                })
                .map_err(|err| format!("{err:?}"))?;
                std::thread::Builder::new()
                    .name("merlin-wizard-check".into())
                    .spawn(move || crate::shell::run_task(task))
                    .map_err(|err| err.to_string())?;
                self.wizard_state = State::Pending(receiver);
                Ok(json!({"pending":true}))
            }
            Action::Poll => {
                let State::Pending(receiver) = &self.wizard_state else {
                    return Err("No pending wizard check.".into());
                };
                let result = match receiver.try_recv() {
                    Ok(value) => value,
                    Err(std::sync::mpsc::TryRecvError::Empty) => {
                        return Ok(json!({"pending":true}))
                    }
                    Err(_) => {
                        self.wizard_state = State::Closed;
                        return Err("Wizard worker disconnected.".into());
                    }
                };
                self.wizard_state = State::Closed;
                let (result, _guard) = result.into_parts();
                let checked = result.map_err(|err| err.message().to_owned())?;
                if checked.expected != self.application.snapshot(Direction::Upstream) {
                    return Err("Upstream configuration changed during Check.".into());
                }
                let snapshot = checked.display.value().clone();
                let owner = self
                    .application
                    .budget()
                    .reserve(crate::shell::RetainedBytes(size_of::<Checked>()))
                    .map_err(|err| format!("{err:?}"))?;
                self.wizard_state = State::Ready(owner.retain(Box::new(checked)));
                Ok(snapshot)
            }
            Action::Apply => {
                let State::Ready(checked) = &self.wizard_state else {
                    return Err("Check the current draft before Apply.".into());
                };
                let checked = checked.value();
                if checked.expected != self.application.snapshot(Direction::Upstream) {
                    return Err("Reopen the wizard after a project change.".into());
                }
                let matches = checked.candidate.inspect(|sim| {
                    Ok(sim
                        .basic_source()
                        .is_some_and(|source| source.original_bytes() == request.recipe.as_bytes()))
                })?;
                if !matches {
                    return Err("The draft changed after Check.".into());
                }
                let key = self
                    .application
                    .configure_idle_upstream_if(checked.expected.key, true)
                    .map_err(|err| format!("{err:?}"))?;
                let State::Ready(checked) = std::mem::take(&mut self.wizard_state) else {
                    unreachable!()
                };
                let (checked, _reservation) = checked.into_parts();
                self.install_edited_session(key, checked.candidate);
                if self.draft.is_some() {
                    self.draft_outcome = super::drafts::Outcome::Stale;
                }
                Ok(json!({"applied":true}))
            }
            Action::Open | Action::Close => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::ApplicationSessions;
    use std::time::{Duration, Instant};

    const MIXED: &str = include_str!("../../../../../examples/cli/upstream/basic-mixed-25khz.json");

    fn action(
        model: &mut Model,
        name: &str,
        identity: &Value,
        recipe: &str,
    ) -> Result<Value, String> {
        model.wizard(
            &json!({"action":name,"identity":identity,"recipe":recipe,"selection":{}}).to_string(),
        )
    }

    fn checked(model: &mut Model, identity: &Value, recipe: &str) -> Result<Value, String> {
        action(model, "check", identity, recipe)?;
        let deadline = Instant::now() + Duration::from_secs(30);
        loop {
            let reply = action(model, "poll", identity, "")?;
            if reply["pending"] != true {
                return Ok(reply);
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn canonical_inputs_and_running_sessions_cannot_be_replaced() {
        let application = ApplicationSessions::desktop().unwrap();
        let mut model = super::super::tests::configured(application.clone());
        let previous = application.snapshot(Direction::Upstream);
        let read_only = model.wizard(r#"{"action":"open"}"#).unwrap();
        assert!(read_only["read_only"]
            .as_str()
            .unwrap()
            .contains("Advanced"));
        assert!(action(&mut model, "check", &read_only["identity"], MIXED).is_err());
        model.start().unwrap();
        assert!(model.wizard(r#"{"action":"open"}"#).is_err());
        model.stop().unwrap();
        super::super::tests::wait_for(|| model.poll()["busy"] == false);
        assert_eq!(application.snapshot(Direction::Upstream).key, previous.key);
    }

    #[test]
    fn checked_source_is_exact_and_cancel_preserves_both_directions() {
        let host = ApplicationSessions::desktop().unwrap();
        let downstream = host.snapshot(Direction::Downstream);
        let mut model = Model::new(host.clone()).unwrap();
        let identity = model.wizard(r#"{"action":"open"}"#).unwrap()["identity"].clone();
        let view = checked(&mut model, &identity, MIXED).unwrap();
        assert_eq!(view["profile"]["spacing_hz"], 25_000);
        assert!(action(&mut model, "apply", &identity, &(MIXED.to_owned() + " ")).is_err());
        action(&mut model, "apply", &identity, MIXED).unwrap();
        let accepted = host.snapshot(Direction::Upstream);
        let reopened = model.wizard(r#"{"action":"open"}"#).unwrap();
        assert_eq!(reopened["existing"], MIXED);
        let id = &reopened["identity"];
        let mut invalid: Value = serde_json::from_str(MIXED).unwrap();
        invalid["channel"]["symbols_per_frame"] = json!(0);
        assert!(checked(&mut model, id, &invalid.to_string()).is_err());
        checked(&mut model, id, reopened["template"].as_str().unwrap()).unwrap();
        action(&mut model, "close", id, "").unwrap();
        assert!(action(&mut model, "apply", id, MIXED).is_err());
        assert_eq!(accepted, host.snapshot(Direction::Upstream));
        assert_eq!(downstream, host.snapshot(Direction::Downstream));
    }
}
