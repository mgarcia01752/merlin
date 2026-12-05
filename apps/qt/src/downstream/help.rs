/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded offline help; numerical context comes from validated core timing.
mod retention;
use crate::downstream::common::constants::{
    HELP_CATALOG_SCHEMA_VERSION, MAX_DIAGNOSTIC_CODE_BYTES, MAX_HELP_DOCUMENT_BYTES,
    MAX_HELP_ENTRIES,
};
use merlin::downstream::{ApiError, ObservationDuration, TransmissionConfiguration};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const CATALOG: &str = include_str!("../../../../resources/help/diagnostics.json");
const FAQ: &str = include_str!("../../../../docs/user/faq.md");
const PLAYBACK_CODE: &str = "PlaybackObservationTooShort";

/// Describes the versioned set of help entries shown by the workbench.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Catalog {
    schema_version: merlin::common::types::SchemaVersion,
    entries: Vec<Entry>,
}
/// Associates a diagnostic code with its explanation, suggestion and FAQ location.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    code: String,
    title: String,
    faq_heading: String,
    faq_anchor: String,
    summary: String,
    context: String,
    suggestion: String,
    over_limit_suggestion: String,
    note: String,
}
/// Transient presentation context, never part of a saved workbench.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Diagnostic {
    code: String,
    title: String,
    tooltip: String,
    faq_anchor: String,
    current_duration_ms: u64,
    final_transition_symbol: u64,
    final_transition_ms: f64,
    minimum_duration_ms: u64,
    maximum_duration_ms: u64,
}
/// Admission failure preserving original wording and optional stable-code help.
#[derive(Debug)]
pub(crate) struct AdmissionError {
    pub message: String,
    pub diagnostic: Option<Box<Diagnostic>>,
}
impl AdmissionError {
    /// Preserves a stable core code for static help without numeric context.
    /// # Arguments
    /// * `error` - Original scientific validation failure.
    /// # Returns
    /// Same message and known catalog guidance, or no help for an unknown code.
    pub(crate) fn classified(error: impl Into<ApiError>) -> Self {
        let error = error.into();
        Self {
            message: error.message().to_owned(),
            diagnostic: error
                .engine_code()
                .and_then(catalog_diagnostic)
                .map(Box::new),
        }
    }
    /// Attaches help only to a recognized core diagnostic, without revalidating captures.
    /// # Arguments
    /// * `error` - Original core failure; its stable code selects the help entry.
    /// * `transmission` - Public accepted timing configuration.
    /// * `duration_ms` - Failed observation duration, in milliseconds.
    /// * `span` - Last transition symbol/milliseconds returned by the core playback plan.
    /// # Returns
    /// Original message with optional computed help; unavailable help never alters admission.
    pub(crate) fn from_run(
        error: ApiError,
        transmission: &TransmissionConfiguration,
        duration_ms: u64,
        span: (u64, f64),
    ) -> Self {
        let diagnostic = if error.engine_code() == Some(PLAYBACK_CODE) {
            playback_help(transmission, span, duration_ms)
        } else {
            error.engine_code().and_then(catalog_diagnostic)
        };
        Self {
            message: error.message().to_owned(),
            diagnostic: diagnostic.map(Box::new),
        }
    }

    /// Measures this actual worker failure without changing its message or guidance.
    ///
    /// # Returns
    /// AdmissionError fixed layout once, message capacity, and every owned child
    /// of its optional boxed Diagnostic. No serialization or admission is performed.
    ///
    /// # Errors
    /// Checked payload arithmetic overflow; existing diagnostic values stay unchanged.
    pub(crate) fn retained_resources(&self) -> Result<crate::shell::RetainedResources, String> {
        retention::resources(self)
    }
}
impl From<String> for AdmissionError {
    /// Preserves an unclassified message without guessing a help entry.
    /// # Arguments
    /// * `message` - Original admission failure.
    /// # Returns
    /// Failure without contextual help.
    fn from(message: String) -> Self {
        Self {
            message,
            diagnostic: None,
        }
    }
}
impl From<&str> for AdmissionError {
    /// Copies an unclassified admission failure.
    /// # Arguments
    /// * `message` - Original failure text.
    /// # Returns
    /// Owned failure without contextual help.
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}
impl std::fmt::Display for AdmissionError {
    /// Writes the preserved admission message.
    /// # Arguments
    /// * `formatter` - Destination formatter.
    /// # Returns
    /// Result of writing the original message.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}
fn catalog() -> Option<Catalog> {
    catalog_from_source(CATALOG)
}

// Parsing is bounded temporary execution work; no parsed heap survives a query.
fn catalog_from_source(source: &str) -> Option<Catalog> {
    if source.len() > MAX_HELP_DOCUMENT_BYTES {
        return None;
    }
    let parsed: Catalog = serde_json::from_str(source).ok()?;
    (parsed.schema_version == HELP_CATALOG_SCHEMA_VERSION
        && parsed.entries.len() <= MAX_HELP_ENTRIES)
        .then_some(parsed)
}

fn entry(code: &str) -> Option<Entry> {
    if code.len() > MAX_DIAGNOSTIC_CODE_BYTES {
        return None;
    }
    catalog()?
        .entries
        .into_iter()
        .find(|entry| entry.code == code)
}
fn playback_help(
    transmission: &TransmissionConfiguration,
    span: (u64, f64),
    current_ms: u64,
) -> Option<Diagnostic> {
    let timing = transmission
        .timing(ObservationDuration::from_milliseconds(current_ms).ok()?)
        .ok()?;
    let entry = entry(PLAYBACK_CODE)?;
    if span.0 == 0 || !span.1.is_finite() || span.0 < timing.complete_symbols {
        return None;
    }
    // The public timing owner retains the strict complete_symbols > last_transition rule.
    let minimum_ms = transmission
        .minimum_observation_milliseconds_after(span.0)
        .ok()?;
    let maximum_ms = crate::downstream::simulation::closed_loop::MAX_DURATION_MS;
    let values = [
        ("{final_transition_ms}", format!("{:.3}", span.1)),
        ("{final_transition_symbol}", span.0.to_string()),
        ("{current_duration_ms}", current_ms.to_string()),
        ("{minimum_duration_ms}", minimum_ms.to_string()),
        ("{maximum_duration_ms}", maximum_ms.to_string()),
    ];
    let render = |template: &str| {
        values
            .iter()
            .fold(template.to_owned(), |text, (key, value)| {
                text.replace(key, value)
            })
    };
    let suggestion = if minimum_ms <= maximum_ms {
        &entry.suggestion
    } else {
        &entry.over_limit_suggestion
    };
    Some(Diagnostic {
        code: entry.code.clone(),
        title: entry.title.clone(),
        faq_anchor: entry.faq_anchor.clone(),
        tooltip: format!(
            "{}\n{}\n{}\n{}",
            entry.summary,
            render(&entry.context),
            render(suggestion),
            entry.note
        ),
        current_duration_ms: current_ms,
        final_transition_symbol: span.0,
        final_transition_ms: span.1,
        minimum_duration_ms: minimum_ms,
        maximum_duration_ms: maximum_ms,
    })
}
/// Returns a whitelisted bundled FAQ section or the complete offline index.
/// # Arguments
/// * `code` - Empty for the index, or a recognized diagnostic code; never a file path.
/// # Returns
/// Supplies static catalog help for a known state without inventing numeric context.
/// # Arguments
/// * `code` - Exact registered diagnostic code.
/// # Returns
/// Bounded tooltip/link metadata, or null for an unknown state.
pub(crate) fn static_diagnostic(code: &str) -> Value {
    match entry(code) {
        Some(entry) => json!({"code":entry.code,"title":entry.title,"faq_anchor":entry.faq_anchor,
            "tooltip":format!("{}\n{}\n{}",entry.summary,entry.suggestion,entry.note)}),
        None => Value::Null,
    }
}
/// Builds static known-error guidance without inventing measurement context.
pub(crate) fn catalog_diagnostic(code: &str) -> Option<Diagnostic> {
    let entry = entry(code)?;
    Some(Diagnostic {
        code: entry.code.clone(),
        title: entry.title.clone(),
        faq_anchor: entry.faq_anchor.clone(),
        tooltip: format!("{}\n{}\n{}", entry.summary, entry.suggestion, entry.note),
        current_duration_ms: 0,
        final_transition_symbol: 0,
        final_transition_ms: 0.0,
        minimum_duration_ms: 0,
        maximum_duration_ms: 0,
    })
}
/// Returns bounded offline FAQ content with portable Markdown line endings.
///
/// # Arguments
/// * `code` - Registered diagnostic code, or empty for the complete FAQ index.
///
/// # Returns
/// Title and section Markdown as JSON, or an unavailable-help diagnostic for
/// unknown codes, missing sections or an oversized embedded FAQ. No I/O occurs.
pub(crate) fn faq_document(code: &str) -> Value {
    faq_document_from_source(code, FAQ)
}

// Bound the embedded source before allocating and normalize checkout line endings.
// Match sections identically on Windows and Unix without changing catalog keys.
fn faq_document_from_source(code: &str, source: &str) -> Value {
    if source.len() <= MAX_HELP_DOCUMENT_BYTES {
        let faq = source.replace("\r\n", "\n");
        if code.is_empty() {
            return json!({"title":"MERLIN FAQ", "text":faq});
        }
        if let Some(entry) = entry(code) {
            let heading = format!("## {}\n", entry.faq_heading);
            if let Some((_, tail)) = faq.split_once(&heading) {
                let section = tail.split_once("\n## ").map_or(tail, |(body, _)| body);
                return json!({"title":entry.title,"text":section.trim(),"anchor":entry.faq_anchor});
            }
        }
    }
    json!({"title":"FAQ Unavailable", "text":"No bundled FAQ entry is available for this message.", "error":true})
}

#[cfg(test)]
#[path = "help/retention_tests.rs"]
mod retention_tests;

#[cfg(test)]
#[path = "help/catalog_tests.rs"]
mod catalog_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use merlin::downstream::{SubcarrierSpacing, TransmissionSettings};
    use std::time::Duration;

    fn help(last: u64, spacing: SubcarrierSpacing, prefix: u16) -> Diagnostic {
        let transmission = TransmissionSettings {
            subcarrier_spacing: spacing,
            cyclic_prefix_samples: prefix,
            ..Default::default()
        };
        let timing = transmission
            .duration_timing(Duration::from_millis(3))
            .unwrap();
        let milliseconds = last as f64 * f64::from(timing.symbol_period_samples) * 1000.0
            / f64::from(timing.sample_rate_hz);
        playback_help(
            &TransmissionConfiguration::new(transmission).unwrap(),
            (last, milliseconds),
            3,
        )
        .unwrap()
    }
    #[test]
    fn unavailable_qam_help_is_registered_and_unknown_states_stay_unclassified() {
        let diagnostic = static_diagnostic("QamRunUnavailable");
        assert_eq!(diagnostic["code"], "QamRunUnavailable");
        assert!(diagnostic["tooltip"]
            .as_str()
            .unwrap()
            .contains("Configure WorkBench"));
        assert!(faq_document("QamRunUnavailable")["text"]
            .as_str()
            .unwrap()
            .contains("Run Profile"));
        assert!(static_diagnostic("UnknownQamState").is_null());
    }
    #[test]
    fn catalog_targets_are_unique_and_bundled() {
        let mut codes = std::collections::BTreeSet::new();
        let mut anchors = std::collections::BTreeSet::new();
        for entry in &catalog().unwrap().entries {
            assert!(codes.insert(&entry.code));
            assert!(anchors.insert(&entry.faq_anchor));
            assert!(FAQ
                .lines()
                .any(|line| line == format!("## {}", entry.faq_heading)));
            assert_eq!(
                entry.faq_heading.to_lowercase().replace(' ', "-"),
                entry.faq_anchor
            );
            assert!(faq_document(&entry.code)["error"].is_null());
        }
        assert!(faq_document("")["text"].as_str().unwrap().contains("## "));
        assert_eq!(faq_document("/etc/passwd")["error"], true);
    }
    #[test]
    fn faq_sections_support_windows_and_unix_line_endings() {
        let unix = FAQ.replace("\r\n", "\n");
        let windows = unix.replace('\n', "\r\n");
        for code in std::iter::once("").chain(
            catalog()
                .unwrap()
                .entries
                .iter()
                .map(|entry| entry.code.as_str()),
        ) {
            let expected = faq_document_from_source(code, &unix);
            assert!(expected["error"].is_null(), "{code}");
            assert_eq!(faq_document_from_source(code, &windows), expected, "{code}");
            if !code.is_empty() {
                assert!(!expected["text"].as_str().unwrap().contains("\n## "));
            }
        }
        assert_eq!(faq_document_from_source("unknown", &windows)["error"], true);
        assert_eq!(
            faq_document_from_source("", &"x".repeat(65537))["error"],
            true
        );
    }

    #[test]
    fn minimum_duration_obeys_whole_symbol_boundaries() {
        for (last, spacing, prefix, expected) in [
            (1000, SubcarrierSpacing::Khz25, 512, 43),
            (400, SubcarrierSpacing::Khz25, 512, 18),
            (2000, SubcarrierSpacing::Khz25, 512, 86),
            (1000, SubcarrierSpacing::Khz50, 512, 23),
            (1000, SubcarrierSpacing::Khz25, 1024, 46),
        ] {
            let diagnostic = help(last, spacing, prefix);
            assert_eq!(diagnostic.minimum_duration_ms, expected);
            assert!(!diagnostic.tooltip.contains('{'));
            let transmission = TransmissionSettings {
                subcarrier_spacing: spacing,
                cyclic_prefix_samples: prefix,
                ..Default::default()
            };
            assert!(
                transmission
                    .duration_timing(Duration::from_millis(expected))
                    .unwrap()
                    .complete_symbols
                    > last
            );
            assert!(
                transmission
                    .duration_timing(Duration::from_millis(expected - 1))
                    .unwrap()
                    .complete_symbols
                    <= last
            );
        }
    }
    #[test]
    fn over_limit_help_never_recommends_an_invalid_ui_duration() {
        let diagnostic = help(100000, SubcarrierSpacing::Khz25, 512);
        assert_eq!(diagnostic.minimum_duration_ms, 4251);
        assert!(diagnostic.tooltip.contains("above the 1000 ms"));
        assert!(!diagnostic.tooltip.contains("Set Configure"));
        assert!(help(u64::MAX, SubcarrierSpacing::Khz25, 512).minimum_duration_ms > 1000);
    }
    #[test]
    fn unknown_errors_keep_original_text_and_no_guessed_help() {
        let transmission = TransmissionSettings::default();
        let transmission = TransmissionConfiguration::new(transmission).unwrap();
        let error = AdmissionError::from_run(
            ApiError::new(
                merlin::downstream::ErrorCode::InvalidInput,
                "Playback final transition exceeds the observation window.",
            ),
            &transmission,
            3,
            (1000, 42.5),
        );
        assert_eq!(
            error.message,
            "Playback final transition exceeds the observation window."
        );
        assert!(error.diagnostic.is_none());
    }
}
