/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Display coordinates and lossless identity for the frozen CMTS receiver report.
use merlin::upstream::BatchReport;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Select original physical bins, or fit the actually scheduled channel extent.
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::upstream::workbench) struct Request {
    first: usize,
    count: usize,
    full_fft: bool,
}

/// Groups allocation, modulation, pilot and measurement state for one carrier style.
#[derive(Serialize, PartialEq)]
struct CarrierStyle {
    allocation: Value,
    group_index: Option<usize>,
    pilot_pattern: Option<merlin::upstream::PilotPatternId>,
    loading: Option<merlin::common::qam::BitsPerSymbol>,
    shannon_db: Option<merlin::common::ShannonSnrDb>,
    mer_state: Value,
    role_first_symbol: Value,
    data_pairs: usize,
    complementary_pairs: usize,
}

/// Describes consecutive carrier indices sharing the same performance display attributes.
#[derive(Serialize)]
struct Span {
    first: usize,
    last: usize,
    #[serde(flatten)]
    style: CarrierStyle,
}

/// Project native values without reducing, interpolating or recomputing MER.
/// # Arguments
/// * `report` - The immutable completed or partial upstream run.
/// * `request` - Physical viewport or initial fit-to-allocation selection.
/// # Returns
/// An exact per-bin series and run-length encoded inspection metadata.
/// # Errors
/// Returns the public observation or viewport error without replaying the run.
pub(super) fn project(report: &BatchReport, request: Request) -> Result<Value, String> {
    let snapshot = report
        .iuc_performance(request.first, request.count)
        .map_err(|error| error.to_string())?;
    let rows = &snapshot.carriers;
    let fit = request.first == 0 && request.count == 0 && !request.full_fft;
    let rows = if fit {
        let allocated = |index: usize| rows[index].group_index.is_some();
        let first = (0..rows.len()).find(|&index| allocated(index));
        let last = (0..rows.len()).rfind(|&index| allocated(index));
        match (first, last) {
            (Some(first), Some(last)) => &rows[first..=last],
            _ => rows.as_slice(),
        }
    } else {
        rows.as_slice()
    };
    let first = rows.first().ok_or("Empty physical carrier viewport.")?;
    let last = rows.last().ok_or("Empty physical carrier viewport.")?;
    let mut spans: Vec<Span> = Vec::new();
    let mut legend = Vec::new();
    let mut frequencies = Vec::with_capacity(rows.len());
    let mut actual = Vec::with_capacity(rows.len());
    let mut reference = Vec::new();
    let has_reference = rows.iter().any(|row| row.configured_rxmer_db.is_some());
    for row in rows {
        let allocation = json!(row.allocation);
        let entry = json!({"allocation":allocation,"loading":row.loading});
        if !legend.contains(&entry) {
            legend.push(entry);
        }
        let style = CarrierStyle {
            allocation,
            group_index: row.group_index,
            pilot_pattern: row.pilot_pattern,
            loading: row.loading,
            shannon_db: crate::shared::presentation::loading_overlay::scheduled_floor(row),
            mer_state: json!(row.mer_state),
            role_first_symbol: json!(row.role_first_symbol),
            data_pairs: row.data_pairs,
            complementary_pairs: row.complementary_pairs,
        };
        let index = row.carrier;
        match spans.last_mut() {
            Some(previous) if previous.style == style => previous.last = index,
            _ => spans.push(Span {
                first: index,
                last: index,
                style,
            }),
        }
        frequencies.push(row.frequency_hz);
        actual.push(row.mer_db);
        if has_reference {
            reference.push(row.configured_rxmer_db);
        }
    }
    // QML numbers cannot represent every upstream u64 source identity exactly.
    let reference_source = snapshot.rxmer_reference.as_ref().map(|reference| {
        let source_ids = reference.source_ids.iter().map(u64::to_string).collect::<Vec<_>>();
        let contributors = reference.contributors.iter().map(|(id, weight)| (id.to_string(), weight)).collect::<Vec<_>>();
        json!({"policy":reference.policy, "provenance":reference.provenance, "time_varying":reference.time_varying,
            "playback_symbol":reference.playback_symbol, "source_ids":source_ids, "contributors":contributors})
    });
    let histogram = &snapshot.fec.iterations_histogram;
    let peak = histogram.iter().copied().max().unwrap_or(0);
    let observed_iterations = histogram
        .iter()
        .rposition(|count| *count != 0)
        .map_or(0, |last| last + 1);
    let bars = histogram[..observed_iterations]
        .iter()
        .enumerate()
        .map(|(iterations, count)| {
            json!({"label":iterations.to_string(), "count":count.to_string(),
            "fraction":if peak == 0 { 0.0 } else { *count as f64 / peak as f64 },
            "attention":iterations == snapshot.fec.iteration_limit})
        })
        .collect::<Vec<_>>();
    Ok(json!({
        "kind":"iuc_performance", "status":"ready", "metadata_rows":[],
        "metadata":{"reference_plane":"CMTS receiver, post-equalization",
            "configuration_generation":snapshot.configuration_generation.to_string()},
        "run_id":snapshot.run_id.to_string(), "iuc":snapshot.iuc, "profile_id":snapshot.profile_id,
        "first_grant_id":snapshot.first_grant_id.to_string(), "started_grants":snapshot.started_grants,
        "completed_grants":snapshot.completed_grants,"run_status":snapshot.status,
        "upstream_channel_id":snapshot.upstream_channel_id,"spacing_hz":snapshot.spacing_hz,"elapsed_ms":snapshot.elapsed_ms,
        "observed_samples":snapshot.observed_samples,"observation_duration_ns":snapshot.observation_duration_ns,
        "mer_method":snapshot.mer_method,"rxmer_reference":reference_source,
        "transmitted_source_bits":snapshot.transmitted_source_bits.map(|bits|bits.to_string()),
        "iteration_chart":{"points":bars,"maximum":peak.to_string()},
        "fec":snapshot.fec,"verification":snapshot.verification,"legend":legend,
        "viewport":{"start":first.carrier,"count":rows.len(),"total":snapshot.fft_bins,
            "first_hz":first.frequency_hz,"last_hz":last.frequency_hz,
            "frequencies":frequencies,"points":actual,"reference":reference,"spans":spans}
    }))
}
