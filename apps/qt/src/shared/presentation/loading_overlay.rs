// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Compact display projections of already-resolved assignments on the physical carrier grid.
use merlin::{
    common::qam::BitsPerSymbol,
    downstream::{ProfileCapture, ProfileCarrierRole, SourceProfileFrame},
    upstream::Simulation,
};
use serde_json::{json, Value};

/// Single-byte graphical category. Each byte indexes one original physical bin.
const EXCLUDED: u8 = b'X';
const GUARD: u8 = b'G';
const UNUSED: u8 = b'U';
const ZERO: u8 = b'Z';
const PILOT: u8 = b'P';
const PLC: u8 = b'C';
const UNKNOWN: u8 = b'?';

fn loading(bits: BitsPerSymbol) -> u8 {
    if bits == 0 {
        ZERO
    } else {
        b'a' + bits
    }
}

fn legend() -> Value {
    let mut values = json!({});
    for (mark, name) in [
        (EXCLUDED, "Excluded"),
        (UNUSED, "Unused"),
        (GUARD, "Fixed guard"),
        (ZERO, "Zero loaded"),
        (PILOT, "Continuous pilot"),
        (PLC, "PLC"),
        (UNKNOWN, "Unavailable"),
    ] {
        values[char::from(mark).to_string()] = json!({"label":name});
    }
    values
}

fn row(id: u8, marks: Vec<u8>, legend: &mut Value) -> Value {
    for mark in marks.iter().copied().filter(u8::is_ascii_lowercase) {
        let key = char::from(mark).to_string();
        if legend.get(&key).is_none() {
            let bits = mark - b'a';
            let label = if bits == 2 {
                "QPSK".into()
            } else {
                format!("{}-QAM", 1u32 << bits)
            };
            legend[key] = json!({"label":label,"bits":bits,"shannon_db":merlin::common::minimum_snr_db(bits)});
        }
    }
    json!({"id":id,"bins":String::from_utf8(marks).expect("ASCII loading categories")})
}

/// Reads every resolved downstream profile, retaining special roles and the exact RF grid.
pub(crate) fn downstream(catalog: &ProfileCapture, active: &SourceProfileFrame) -> Value {
    let mut categories = legend();
    let mut rows = Vec::new();
    for &id in catalog.profile_ids() {
        let Ok(frame) = catalog.frame(id) else {
            continue;
        };
        if frame.key != active.key {
            continue;
        }
        let marks = frame
            .assignments
            .iter()
            .map(|a| match a.carrier_type {
                ProfileCarrierRole::Data => a.bit_loading.map(loading).unwrap_or(UNKNOWN),
                ProfileCarrierRole::Exclusion => EXCLUDED,
                ProfileCarrierRole::ContinuousPilot => PILOT,
                ProfileCarrierRole::Plc => PLC,
                ProfileCarrierRole::ZeroBitLoaded => ZERO,
                ProfileCarrierRole::Unknown | ProfileCarrierRole::Reserved => UNKNOWN,
            })
            .collect();
        rows.push(row(id, marks, &mut categories));
    }
    let grid = &active.key.grid;
    json!({"profiles":rows,"selected":active.profile_id,"categories":categories,
        "first_bin":grid.first_subcarrier_index,"origin_hz":grid.zero_frequency_hz,"spacing_hz":grid.spacing_hz})
}

/// Projects the accepted upstream inventory against the original source-bound Designer grid.
pub(crate) fn upstream(simulation: &Simulation, envelope: &str) -> Value {
    let Some(config) = simulation.configuration() else {
        return Value::Null;
    };
    let us = &config.us_configuration;
    let Some((_, origin)) = us.ucd_tuning() else {
        return json!({"diagnostic":"The accepted CMTS configuration has no physical RF origin."});
    };
    let mode = us.waveform().numerology();
    let Ok(design) = serde_json::from_str::<Value>(envelope) else {
        return Value::Null;
    };
    let request = &design["request"];
    let preset = simulation
        .document()
        .and_then(|d| d.presets.iter().find(|p| p.id == d.selected_preset));
    if request["subcarrier_zero_hz"] != origin
        || request["subcarrier_spacing_khz"]
            .as_u64()
            .and_then(|khz| khz.checked_mul(super::constants::HERTZ_PER_KILOHERTZ as u64))
            != Some(u64::from(mode.spacing_hz()))
        || preset.is_some_and(|p| request["cm_mac"] != json!(p.assignment.cm_mac))
    {
        return json!({"diagnostic":"The source and CMTS have different CM identities or carrier grids. Select a matching configuration."});
    }
    // UCD guard and exclusion roles are shared by all advertised IUCs.
    let inspection = simulation
        .inspect_profile(us.selected_profile().iuc())
        .and_then(|profile| profile.to_json())
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok());
    let Some(spans) = inspection
        .as_ref()
        .and_then(|report| report["spans"].as_array())
    else {
        return json!({"diagnostic":"CMTS carrier roles are unavailable. Check the accepted configuration."});
    };
    let mut mask = vec![UNUSED; mode.fft_len()];
    for span in spans {
        let role = match span["role"].as_str() {
            Some("fixed_guard") => GUARD,
            Some("excluded") => EXCLUDED,
            _ => continue,
        };
        if let (Some(first), Some(last)) = (span["first"].as_u64(), span["last"].as_u64()) {
            mask[first as usize..=last as usize].fill(role);
        }
    }
    let mut categories = legend();
    let mut rows = Vec::new();
    for profile in us.profiles() {
        let mut marks = mask.clone();
        for slot in profile.minislots() {
            for mark in
                &mut marks[slot.first_carrier..slot.first_carrier + mode.carriers_per_minislot()]
            {
                if *mark == UNUSED {
                    *mark = loading(slot.loading);
                }
            }
        }
        rows.push(row(profile.iuc(), marks, &mut categories));
    }
    let first = request["first_active_subcarrier"].as_u64();
    let values = &request["values"];
    let count = values["count"].as_u64().or_else(|| {
        values["readings_db"]
            .as_array()
            .map(|values| values.len() as u64)
    });
    let coverage = first
        .zip(count)
        .and_then(|(first, count)| first.checked_add(count).map(|end| first..end));
    let covered = |bin: &usize| {
        coverage
            .as_ref()
            .is_some_and(|span| span.contains(&(*bin as u64)))
    };
    let mut eligible = mask
        .iter()
        .enumerate()
        .filter_map(|(bin, role)| (*role == UNUSED).then_some(bin));
    let partial = coverage.is_some() && eligible.any(|bin| !covered(&bin));
    let coverage_note = if partial {
        "Partial RxMER coverage of the configured channel."
    } else {
        ""
    };
    json!({"coverage_note":coverage_note,"profiles":rows,"selected":us.selected_profile().iuc(),"categories":categories,
        "first_bin":0,"origin_hz":origin,"spacing_hz":mode.spacing_hz()})
}

/// Ideal capacity reference for the scheduled positive loading at a retained upstream carrier.
pub(crate) fn scheduled_floor(
    bin: &merlin::upstream::IucCarrierPerformance,
) -> Option<merlin::common::ShannonSnrDb> {
    if bin.allocation == merlin::upstream::IucAllocation::Allocated {
        bin.loading.and_then(merlin::common::minimum_snr_db)
    } else {
        None
    }
}
