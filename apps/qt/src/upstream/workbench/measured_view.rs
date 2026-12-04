/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Read-only measured summaries from admitted public inputs and configuration.
use crate::upstream::session::MeasuredInputInfo;
use merlin::upstream::Simulation;
use serde_json::{json, Value};

/// Projects actual captured geometry without reinterpreting its generic source.
///
/// # Arguments
/// * `simulation` - Accepted public scientific owner, borrowed without mutation.
/// * `input` - Fixed source inventory from the same successful native admission.
///
/// # Returns
/// Bounded scalar rows, or None if configuration is unavailable. Source bytes,
/// association/replay schedules and observations stay with their owning APIs.
pub(super) fn presentation(simulation: &Simulation, input: MeasuredInputInfo) -> Option<Value> {
    let config = simulation.configuration()?;
    let us = &config.us_configuration;
    let waveform = us.waveform();
    let grant = us.grant();
    let profile = us.selected_profile();
    let mut details = json!({
        "ucd":detail("Effective upstream geometry admitted for this measured experiment.", &[
            ("Original UCD fragments", input.ucd_fragments.to_string()),
            ("Spacing (Hz)", waveform.numerology().spacing_hz().to_string()),
            ("CP / rolloff (samples)", format!("{} / {}", waveform.prefix(), waveform.rolloff())),
            ("Encompassed bandwidth (Hz)", waveform.bandwidth_hz().to_string())]),
        "profiles":detail("Admitted burst profiles for the measured experiment.", &[
            ("Selected data IUC", profile.iuc().to_string()),
            ("Profile inventory", us.profiles().len().to_string())]),
        "grants":detail("Explicit plan grant applied to captured geometry; this is not device scheduling.", &[
            ("Grant ID", grant.id.to_string()),
            ("First frame", grant.first_frame.to_string()),
            ("Frames / selected minislots", format!("{} / {}",grant.frames,grant.minislots.len()))]),
        "source":detail("Accepted continuous PRBS15 source; inspection never advances it.", &[
            ("Seed", config.source_seed.to_string())]),
        "transmitter":detail("CM transmitter uses admitted measured-plan configuration; waveform observations require execution.", &[
            ("Selected IUC",profile.iuc().to_string()),
            ("Source seed",config.source_seed.to_string())]),
        "channel":detail("Configured physical H is independent of transmit correction C. Measured Pre-Eq does not supply channel H.", &[
            ("Impulse taps",config.channel.taps.len().to_string()),
            ("Noise variance",config.channel.noise_variance.to_string()),
            ("Delay (samples)",config.channel.delay_samples.to_string())]),
        "receiver":detail("Accepted received-pilot receiver; no transmitter truth is supplied to normal reception.", &[
            ("Estimator",format!("{:?}",config.receiver.estimator())),
            ("Reference variance",config.receiver.variance().to_string()),
            ("LDPC iteration limit",config.receiver.iterations().to_string())]),
        "preEqualization":detail("Admitted transmit correction C precedes physical H; original coefficients and replay context remain distinct from derived effective banks.", &[
            ("Initial applied capture",input.pre_eq_initial.to_string()),
            ("Explicit capture events",input.pre_eq_events.to_string()),
            ("Effective initial generation",config.pre_eq.generation().to_string()),
            ("Effective bank coefficients",config.pre_eq.coefficients().len().to_string())]),
        "rxmer":detail("Explicitly associated upstream RxMER; the backend admits only its supported residual model and compatible C/H composition.", &[
            ("Associated source captures",input.rxmer_captures.to_string()),
            ("Residual playback admitted",config.rxmer.is_some().to_string())]),
        "verification":detail("Recovered-source verification requires an actual upstream report.",&[])
    });
    if let (Some((channel, origin)), Some(rows)) =
        (us.ucd_tuning(), details["ucd"]["rows"].as_array_mut())
    {
        rows.push(json!({"label":"Upstream channel ID", "value":channel.to_string()}));
        rows.push(json!({"label":"Carrier zero (Hz)", "value":origin.to_string()}));
        rows.push(json!({"label":"FFT bins", "value":waveform.numerology().fft_len().to_string()}));
    }
    if let Some(schedule) = &config.pre_eq_updates {
        details["preEqualization"]["activations"] = schedule.activations()
            .map(|(symbol, bank)| json!({"value":symbol, "label":format!("Bank {bank} · symbol {symbol}")}))
            .collect::<Vec<_>>().into();
        if let Some(rows) = details["preEqualization"]["rows"].as_array_mut() {
            for (symbol, bank) in schedule.activations() {
                rows.push(
                    json!({"label":format!("Symbol {symbol}"), "value":format!("Bank {bank}")}),
                );
            }
        }
    }
    if !input.pre_eq_initial && input.pre_eq_events == 0 {
        details["preEqualization"]["summary"] =
            "Native unity transmit correction C; this measured plan supplies no Pre-Eq capture."
                .into();
    }
    if input.rxmer_captures == 0 {
        details["rxmer"]["summary"] =
            "This measured plan supplies no RxMER capture; no residual target is invented.".into();
    }
    Some(json!({"input_mode":"measured","details":details}))
}

fn detail(summary: &str, rows: &[(&str, String)]) -> Value {
    json!({"summary":summary,"rows":rows.iter().map(|(label,value)|json!({"label":label,"value":value})).collect::<Vec<_>>()})
}
