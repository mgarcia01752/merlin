/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Background presentation of public upstream configuration and optional Basic provenance.
use crate::shared::presentation::execution::plan_display;
use merlin::upstream::Simulation;
use serde::Deserialize;
use serde_json::{json, Value};

// Presentation pages are independent of backend admission. Page boundaries never split UTF-8.
const CANONICAL_PAGE_CHARS: usize = 8192;

#[derive(Clone, Copy, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::upstream::workbench) struct Request {
    #[serde(default)]
    iuc: Option<u8>,
    #[serde(default)]
    validate: bool,
    #[serde(default)]
    canonical_page: Option<usize>,
    #[serde(default)]
    generated: bool,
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
pub(super) fn observe(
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
    Ok(json!({
        "kind":"workspace",
        "metadata":{"reference_plane":"Configured upstream allocation","input_mode":input_mode},
        "profile":profile,"selected_iuc":selected,"viewed_iuc":iuc,"validated_iuc":validated,
        "prefix":wave.prefix(),"rolloff":wave.rolloff(),"symbols":wave.frame_symbols(),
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
