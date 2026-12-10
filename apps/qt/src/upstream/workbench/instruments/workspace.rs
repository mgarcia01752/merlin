/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Background presentation of public upstream configuration and optional Basic provenance.
use crate::shared::presentation::execution::plan_display;
use merlin::upstream::{
    PilotPatternMode, PilotPatternSnapshot, ResourceGridRequest, Simulation, UsConfiguration,
};
use serde::Deserialize;
use serde_json::{json, Value};

// Presentation pages are independent of backend admission. Page boundaries never split UTF-8.
const CANONICAL_PAGE_CHARS: usize = 8192;
// The interactive chart draws one bounded batch. Rust still accounts for all physical cells.
const PILOT_DISPLAY_BINS: usize = 256;
// A separate exact-cell panel admits one entire minislot, including the widest
// 25 kHz width and longest 50 kHz frame as independent bounds (16 × 36).
const PILOT_DETAIL_DISPLAY_BINS: usize = 576;

/// Selects an overview or detail window in the upstream pilot allocation.
#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
struct PilotViewport {
    mode: PilotPatternMode,
    frame_index: usize,
    first_symbol: usize,
    symbol_count: usize,
    first_carrier: usize,
    carrier_count: usize,
    detail_carrier: Option<usize>,
    detail_minislot: Option<usize>,
}

/// Groups overview and detail displays with their selected minislot.
struct PilotViews {
    overview: Value,
    detail: Value,
    minislots: usize,
    selected: Option<usize>,
}

fn pilot_display(snapshot: PilotPatternSnapshot) -> Result<Value, String> {
    let mut value = serde_json::to_value(snapshot).map_err(|error| error.to_string())?;
    // The JavaScript adapter transports wide identities as exact decimal strings.
    for key in ["absolute_frame", "grant_id", "configuration_generation"] {
        if let Some(id) = value[key].as_u64() {
            value[key] = id.to_string().into();
        }
    }
    if let Some(bins) = value["cells"].as_array_mut() {
        for bin in bins {
            if let Some(id) = bin["detail"]["grant_id"].as_u64() {
                bin["detail"]["grant_id"] = id.to_string().into();
            }
        }
    }
    Ok(value)
}

impl PilotViewport {
    fn observe(
        self,
        source: &Simulation,
        us: &UsConfiguration,
        iuc: merlin::upstream::IntervalUsageCode,
    ) -> Result<PilotViews, String> {
        if self.detail_carrier.is_some() && self.detail_minislot.is_some() {
            return Err("Select one physical carrier or one logical minislot.".into());
        }
        let view = |request| {
            source
                .pilot_pattern(iuc, self.mode, request)
                .map_err(|error| error.to_string())
                .and_then(pilot_display)
        };
        let overview = view(ResourceGridRequest {
            frame_index: self.frame_index,
            first_symbol: self.first_symbol,
            symbol_count: self.symbol_count,
            first_carrier: self.first_carrier,
            carrier_count: self.carrier_count,
            max_cells: PILOT_DISPLAY_BINS,
        })?;
        let profile = us
            .profiles()
            .iter()
            .find(|profile| profile.iuc() == iuc)
            .ok_or("The inspected IUC is not advertised.")?;
        let slots = profile.minislots();
        let geometry = us.waveform().numerology();
        let slot_width = geometry.carriers_per_minislot();
        let selected = if let Some(index) = self.detail_minislot {
            if index >= slots.len() {
                return Err("The selected minislot is outside this IUC.".into());
            }
            Some(index)
        } else if let Some(carrier) = self.detail_carrier {
            if carrier >= geometry.fft_len() {
                return Err("The selected physical carrier is outside the channel.".into());
            }
            // These are the accepted profile's original physical slot starts.
            slots.iter().position(|slot| {
                (slot.first_carrier..slot.first_carrier + slot_width).contains(&carrier)
            })
        } else {
            match self.mode {
                PilotPatternMode::Configured => slots
                    .iter()
                    .position(|slot| slot.loading > 0)
                    .or_else(|| (!slots.is_empty()).then_some(0)),
                PilotPatternMode::Scheduled => us
                    .grant()
                    .minislots
                    .iter()
                    .copied()
                    .find(|&index| slots.get(index).is_some_and(|slot| slot.loading > 0))
                    .or_else(|| us.grant().minislots.first().copied()),
            }
        };
        let (detail_first, detail_width) = match (selected, self.detail_carrier) {
            (Some(index), _) => (
                slots
                    .get(index)
                    .ok_or("The selected minislot is outside this IUC.")?
                    .first_carrier,
                slot_width,
            ),
            (None, Some(carrier)) => (carrier, 1),
            (None, None) => return Err("There is no minislot available for inspection.".into()),
        };
        let detail_request = ResourceGridRequest {
            frame_index: self.frame_index,
            first_symbol: 0,
            symbol_count: us.waveform().frame_symbols(),
            first_carrier: detail_first,
            carrier_count: detail_width,
            max_cells: PILOT_DETAIL_DISPLAY_BINS,
        };
        Ok(PilotViews {
            overview,
            detail: view(detail_request)?,
            minislots: slots.len(),
            selected,
        })
    }
}

/// Selects the IUC and information requested from the configuration workspace.
#[derive(Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::upstream::workbench) struct Request {
    #[serde(default)]
    iuc: Option<merlin::upstream::IntervalUsageCode>,
    #[serde(default)]
    validate: bool,
    #[serde(default)]
    canonical_page: Option<usize>,
    #[serde(default)]
    generated: bool,
    #[serde(default)]
    pilot: Option<PilotViewport>,
}

/// Keep only the requested page while formatting an already accepted canonical document.
struct DocumentPage {
    first: usize,
    characters: usize,
    text: String,
}

impl std::io::Write for DocumentPage {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let fragment = std::str::from_utf8(bytes).map_err(std::io::Error::other)?;
        for character in fragment.chars() {
            if (self.first..self.first.saturating_add(CANONICAL_PAGE_CHARS))
                .contains(&self.characters)
            {
                self.text.push(character);
            }
            self.characters += 1;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn canonical_page(source: &impl serde::Serialize, page: usize) -> Result<Value, String> {
    let invalid = "Canonical JSON page is outside the source.";
    let first = page.checked_mul(CANONICAL_PAGE_CHARS).ok_or(invalid)?;
    let mut output = DocumentPage {
        first,
        characters: 0,
        text: String::new(),
    };
    serde_json::to_writer_pretty(&mut output, source).map_err(|error| error.to_string())?;
    let pages = output.characters.div_ceil(CANONICAL_PAGE_CHARS).max(1);
    if page >= pages {
        return Err(invalid.into());
    }
    Ok(json!({"page":page,"pages":pages,"text":output.text}))
}

/// Resolve one passive view through a borrowed public API session on the existing worker.
/// # Arguments
/// * `source`, `request`, `measured` - Accepted owner, bounded view selection and associated input kind.
/// # Returns
/// An immutable presentation candidate with separate effective and generated settings.
/// # Errors
/// Missing source, unknown selection, malformed page or an inadmissible proposed assignment.
pub(in crate::upstream::workbench) fn observe(
    source: &Simulation,
    request: Request,
    measured: bool,
) -> Result<Value, String> {
    let config = source
        .configuration()
        .ok_or("Load an upstream configuration first.")?;
    let us = &config.us_configuration;
    let wave = us.waveform();
    let grant = us.grant();
    let selected = us.selected_profile().iuc();
    let iuc = request.iuc.unwrap_or(selected);
    let basic = source.basic_source();
    let validated = if request.validate {
        let recipe = basic.ok_or("Scheduled IUC selection requires an original Basic recipe.")?;
        recipe
            .with_selected_iuc(iuc)
            .map_err(crate::upstream::workbench::basic_diagnostic)?;
        Some(iuc)
    } else {
        None
    };
    let detail = source
        .inspect_profile(iuc)
        .map_err(|error| error.to_string())?
        .to_json()
        .map_err(|error| error.to_string())?;
    let profile: Value = serde_json::from_str(&detail).map_err(|error| error.to_string())?;
    let document = source.document();
    let canonical_changed = basic.is_some() && profile["source_kind"] != "basic";
    // Materialize long canonical text only when the Advanced view asks for a page.
    let inspected_document = if request.generated {
        Some(
            basic
                .ok_or("No original generated configuration is available.")?
                .document(),
        )
    } else {
        document
    };
    let current_page = inspected_document
        .zip(request.canonical_page)
        .map(|(doc, page)| canonical_page(doc, page))
        .transpose()?;
    let input_mode = if basic.is_some() {
        "Basic"
    } else if measured {
        "Measured"
    } else {
        "Canonical"
    };
    let settings_changed = basic.is_some_and(|recipe| {
        recipe.options() != source.options()
            || recipe.receiver_observation_policy() != source.receiver_observation_policy()
    });
    let channel = document.map(|doc| &doc.simulation);

    // Each synthetic opportunity repeats the one selected grant. Always plan the accepted
    // policy here: a preview-only amount in the execution editor belongs to its own draft.
    let plan = source
        .execution_plan(source.options().execution_policy)
        .ok();
    let planned_grants = plan.as_ref().and_then(|value| value.grants);
    let schedule_rows: Vec<_> = us
        .profiles()
        .iter()
        .map(|profile| {
            let scheduled = profile.iuc() == selected;
            let count = if scheduled {
                planned_grants
            } else {
                planned_grants.map(|_| 0)
            };
            json!({
                "iuc": profile.iuc(),
                "scheduled": scheduled,
                "grants": count.map(|n| n.to_string())
            })
        })
        .collect();
    let pilot = request
        .pilot
        .map(|viewport| viewport.observe(source, us, iuc))
        .transpose()?;
    Ok(json!({
        "kind":"workspace",
        "metadata":{"reference_plane":"Configured upstream allocation","input_mode":input_mode},
        "profile":profile,"selected_iuc":selected,"viewed_iuc":iuc,"validated_iuc":validated,
        "pilot":pilot.as_ref().map(|p| &p.overview),
        "pilot_detail":pilot.as_ref().map(|p| &p.detail),
        "pilot_minislot_count":pilot.as_ref().map(|p| p.minislots),
        "pilot_detail_minislot":pilot.as_ref().and_then(|p| p.selected),
        "bandwidth_hz":wave.bandwidth_hz(),"prefix":wave.prefix(),"rolloff":wave.rolloff(),"symbols":wave.frame_symbols(),
        "frames":grant.frames,"repetitions":source.options().grants,
        "schedule":{"plan":plan.as_ref().map(plan_display),"profiles":schedule_rows},
        "grant_id":grant.id.to_string(),"first_frame":grant.first_frame.to_string(),"epoch_sample":grant.epoch_sample.to_string(),
        "origin_sha256":basic.map(|recipe|recipe.original_sha256()).or_else(||document.and_then(|doc|doc.original_sha256())),
        "template":basic.map(|recipe|recipe.template()),
        "canonical_changed":canonical_changed,"settings_changed":settings_changed,
        "canonical":current_page,"inspecting_generated":request.generated,
        "channel_input":if measured {"Associated measured plan"} else if channel.is_some_and(|run|run.channel.is_some()) {"Synthetic channel H"} else {"Ideal channel H"},
        "correction_input":if measured {"See measured input inventory"} else if channel.is_some_and(|run|run.synthetic_pre_eq.is_some()) {"Synthetic CM pre-equalization"} else {"Unity CM pre-equalization"},
        "options":source.options(),"receiver_observations":source.receiver_observation_policy().info()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIXED_50: &[u8] =
        include_bytes!("../../../../../../examples/cli/upstream/basic-mixed-50khz.json");
    const MIXED_25: &[u8] =
        include_bytes!("../../../../../../examples/cli/upstream/basic-mixed-25khz.json");

    fn session_with_frame(input: &[u8], symbols: usize) -> Simulation {
        let mut input: Value = serde_json::from_slice(input).unwrap();
        input["channel"]["symbols_per_frame"] = json!(symbols);
        let recipe = merlin::upstream::BasicOfdmaConfiguration::from_json(
            &serde_json::to_vec(&input).unwrap(),
        )
        .unwrap();
        let mut session = Simulation::new(Default::default()).unwrap();
        session.configure_basic(recipe).unwrap();
        session
    }

    fn overview_request() -> Value {
        json!({"iuc":5,"pilot":{"mode":"configured","frame_index":0,"first_symbol":0,"symbol_count":0,
            "first_carrier":0,"carrier_count":0}})
    }

    #[test]
    fn pilot_detail_returns_each_coordinate_for_the_entire_selected_minislot_and_frame() {
        // Small-band maximum frames are 36 symbols at 50 kHz and 18 at 25 kHz.
        for (input, symbols, width) in [(MIXED_50, 36, 8), (MIXED_25, 18, 16)] {
            let session = session_with_frame(input, symbols);
            let mut request = overview_request();
            request["pilot"]["detail_minislot"] = json!(1);
            let snapshot =
                observe(&session, serde_json::from_value(request).unwrap(), false).unwrap();
            assert_eq!(snapshot["pilot_detail_minislot"], 1);
            assert!(snapshot["pilot_minislot_count"].as_u64().unwrap() > 1);
            let detail = &snapshot["pilot_detail"];
            assert_eq!(detail["carrier_count"], width);
            assert_eq!(detail["symbol_count"], symbols);
            assert_eq!(detail["bin_width"], 1);
            let cells = detail["cells"].as_array().unwrap();
            assert_eq!(cells.len(), symbols * width);
            assert!(cells
                .iter()
                .all(|cell| cell["detail"]["minislot_index"] == 1));
            assert!(snapshot["pilot"]["cells"].as_array().unwrap().len() <= PILOT_DISPLAY_BINS);
            assert!(snapshot["pilot"]["bin_width"].as_u64().unwrap() > 1);
        }
    }

    #[test]
    fn pilot_detail_resolves_carrier_in_admitted_slot_and_preserves_clicked_hole() {
        let session = session_with_frame(MIXED_50, 6);
        // The maintained mixed 50 kHz recipe starts at bin 74 and excludes bin 154.
        for (carrier, first, width, slot) in [(81, 74, 8, Some(0)), (154, 154, 1, None)] {
            let mut request = overview_request();
            request["pilot"]["detail_carrier"] = json!(carrier);
            let snapshot =
                observe(&session, serde_json::from_value(request).unwrap(), false).unwrap();
            assert_eq!(snapshot["pilot_detail_minislot"], json!(slot));
            let detail = &snapshot["pilot_detail"];
            assert_eq!(detail["first_carrier"], first);
            assert_eq!(detail["carrier_count"], width);
            if slot.is_none() {
                assert!(detail["cells"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|c| c["detail"]["role"] == "excluded"));
            }
        }
    }

    #[test]
    fn pilot_detail_rejects_conflicting_and_outside_selectors_and_preserves_schedule_identity() {
        let session = session_with_frame(MIXED_50, 6);
        let mut request = overview_request();
        request["pilot"]["mode"] = json!("scheduled");
        let snapshot = observe(
            &session,
            serde_json::from_value(request.clone()).unwrap(),
            false,
        )
        .unwrap();
        assert_eq!(snapshot["pilot_detail_minislot"], 0);
        assert!(snapshot["pilot_detail"]["cells"][0]["detail"]["grant_id"].is_string());
        assert_eq!(
            snapshot["pilot_detail"]["grant_id"],
            snapshot["pilot"]["grant_id"]
        );
        request["pilot"]["detail_carrier"] = json!(74);
        request["pilot"]["detail_minislot"] = json!(0);
        assert!(observe(
            &session,
            serde_json::from_value(request.clone()).unwrap(),
            false
        )
        .is_err());
        request["pilot"]["detail_carrier"] = Value::Null;
        request["pilot"]["detail_minislot"] = json!(usize::MAX);
        assert!(observe(&session, serde_json::from_value(request).unwrap(), false).is_err());
    }

    #[test]
    fn pilot_detail_defaults_to_first_loaded_scheduled_slot_and_retains_wide_ids() {
        const IDEAL: &[u8] = include_bytes!(
            "../../../../../../examples/workbench/upstream/ideal-25khz/configuration.json"
        );
        // The first integer beyond JavaScript's exactly representable consecutive integer range.
        const GRANT_ID: u64 = (1u64 << 53) + 1;
        let mut doc: Value = serde_json::from_slice(IDEAL).unwrap();
        doc["simulation"]["grant_id"] = json!(GRANT_ID);
        doc["simulation"]["first_frame"] = json!(GRANT_ID);
        // In this admitted profile slot 4 is zero-loaded, and slot 6 is a loaded edge.
        doc["simulation"]["minislots"] = json!([4, 6]);
        let mut session = Simulation::new(Default::default()).unwrap();
        session
            .configure_json(&serde_json::to_vec(&doc).unwrap())
            .unwrap();
        let mut request = overview_request();
        request["pilot"]["mode"] = json!("scheduled");
        let snapshot = observe(&session, serde_json::from_value(request).unwrap(), false).unwrap();
        assert_eq!(snapshot["pilot_detail_minislot"], 6);
        let detail = &snapshot["pilot_detail"];
        let expected_id = GRANT_ID.to_string();
        assert_eq!(
            detail["absolute_frame"].as_str(),
            Some(expected_id.as_str())
        );
        assert_eq!(detail["grant_id"].as_str(), Some(expected_id.as_str()));
        assert!(detail["cells"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["detail"]["minislot_index"] == 6
                && c["detail"]["grant_id"].as_str() == Some(expected_id.as_str())));
    }

    #[test]
    fn canonical_inspection_pages_preserve_unicode_and_reject_past_end() {
        let first_page = "é".repeat(CANONICAL_PAGE_CHARS - 1);
        let source = format!("{first_page}尾");
        let first = canonical_page(&source, 0).unwrap();
        assert_eq!(first["text"], format!("\"{first_page}"));
        assert_eq!(first["pages"], 2);
        let last = canonical_page(&source, 1).unwrap();
        assert_eq!(last["text"], "尾\"");
        assert!(canonical_page(&source, 2).is_err());
        assert!(canonical_page(&source, usize::MAX).is_err());
    }
}
