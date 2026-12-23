/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded time-axis projections of the actual core transmit-window coefficients.
use crate::downstream::common::constants::{
    TIMING_PREFIX_ALLOWANCE_SAMPLES, TIMING_ROLL_ALLOWANCE_SAMPLES,
};
use crate::shared::presentation::symbol_timing::{self, Window};
use merlin::downstream::{SymbolWindow, TransmissionConfiguration};
use serde_json::{json, Value};

/// Presents the public timing and echo-budget report for the identified configuration.
pub(crate) fn report(
    configuration: &TransmissionConfiguration,
    velocity: Option<f64>,
    origin: &str,
) -> Result<Value, String> {
    let report = configuration
        .symbol_timing(velocity)
        .map_err(|cause| cause.message().to_owned())?;
    let window = configuration
        .window()
        .map_err(|cause| cause.message().to_owned())?;
    let format_distance = |distance: Option<f64>| {
        distance
            .map(|value| format!("{value:.0} ft"))
            .unwrap_or_else(|| "Unknown VF".into())
    };
    let ticks = vec![
        json!({"x":0.0,"label":"0"}),
        json!({"x":report.prefix_fraction,"label":format!("{:.3}",report.prefix_us)}),
        json!({"x":1.0,"label":format!("{:.3} µs",report.zoom_us)}),
    ];
    Ok(
        json!({"source":origin,"window":project(&window),"points":report.points,"prefix_fraction":report.prefix_fraction,"roll_off_fraction":report.roll_off_fraction,
        "interleaver_delay_symbols": report.interleaver_delay_symbols,
        "interleaver_delay_us": report.interleaver_delay_us, "guard_us": report.guard_us,
        "ticks":ticks,"overview":format!("CP {} / {:.3} µs · FFT {} samples / {:.1} µs · symbol {:.3} µs",report.prefix_samples,report.prefix_us,report.fft_samples,report.useful_us,report.symbol_us),
        "roll_label":format!("δ {:.3} µs",report.roll_off_us),"guard_label":format!("Flat guard {:.3} µs",report.guard_us),
        "extra_path":format_distance(report.extra_path_feet),"reflection_spacing":format_distance(report.reflection_spacing_feet),
        "budget_label":format!("Ideal guard budget: {:.3} µs",report.guard_us)}),
    )
}

/// Preserve the downstream chart scale when settings change.
pub(crate) fn project(window: &SymbolWindow) -> Value {
    symbol_timing::project(&Window {
        sample_rate_hz: window.sample_rate_hz,
        fft_samples: window.fft_samples,
        prefix_samples: window.prefix_samples,
        roll_off_samples: window.roll_off_samples,
        stride_samples: window.stride_samples,
        coefficients: &window.coefficients,
        prefix_limit: TIMING_PREFIX_ALLOWANCE_SAMPLES,
        roll_limit: TIMING_ROLL_ALLOWANCE_SAMPLES,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::presentation::symbol_timing::microseconds;
    use merlin::downstream::{SubcarrierSpacing, TransmissionConfiguration, TransmissionSettings};
    // Independent original parameter matrix, not the production display-padding definitions.
    const PREFIX_CASES: [u16; 5] = [192, 256, 512, 768, 1024];
    const ROLL_CASES: [u16; 5] = [0, 64, 128, 192, 256];
    #[test]
    fn both_ffts_and_all_valid_prefix_tapers_preserve_core_weights_and_overlap() {
        for spacing in [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50] {
            for prefix in PREFIX_CASES {
                for roll in ROLL_CASES {
                    if roll >= prefix {
                        continue;
                    }
                    let settings = TransmissionSettings {
                        subcarrier_spacing: spacing,
                        cyclic_prefix_samples: prefix,
                        roll_off_samples: roll,
                        ..Default::default()
                    };
                    let window = TransmissionConfiguration::new(settings)
                        .unwrap()
                        .window()
                        .unwrap();
                    let microseconds = |samples| microseconds(samples, window.sample_rate_hz);
                    let report = project(&window);
                    let overview = &report["overview"];
                    let detail = &report["detail"];
                    let cp_end_us = microseconds(window.stride_samples + usize::from(prefix));
                    assert!(detail["end_us"].as_f64().unwrap() > cp_end_us);
                    let guard = detail["bands"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|band| band["kind"] == "guard")
                        .unwrap();
                    let span =
                        detail["end_us"].as_f64().unwrap() - detail["start_us"].as_f64().unwrap();
                    let guard_us =
                        (guard["end_x"].as_f64().unwrap() - guard["x"].as_f64().unwrap()) * span;
                    // Independent sample clock: 204.8 samples/us, with picosecond-scale tolerance.
                    assert!((guard_us - f64::from(prefix - roll) / 204.8).abs() < 1e-12);
                    assert!(detail["markers"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|marker| marker["label"] == "CP end / FFT start"));
                    assert!(overview["points"].as_array().unwrap().len() <= 550);
                    assert!(
                        overview["end_us"].as_f64().unwrap()
                            > microseconds(2 * window.stride_samples + usize::from(roll))
                    );
                    for point in report["detail"]["points"].as_array().unwrap() {
                        if let Some(sum) = point["sum"].as_f64() {
                            assert!((sum - 1.0).abs() < 1e-12);
                        }
                    }
                    if roll > 0 {
                        let first = overview["points"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .find(|point| point["x"] == 0.0)
                            .unwrap()["first"]
                            .as_f64()
                            .unwrap();
                        // Independent half-sample raised-cosine anchor, not backend coefficients.
                        let expected =
                            0.5 * (1.0 - (std::f64::consts::PI * 0.5 / f64::from(roll)).cos());
                        assert!((first - expected).abs() < 1e-14);
                    }
                }
            }
        }
    }
    #[test]
    fn cp_and_roll_changes_move_timing_without_self_rescaling_the_overview() {
        let settings = TransmissionSettings::default();
        let first = project(
            &TransmissionConfiguration::new(settings.clone())
                .unwrap()
                .window()
                .unwrap(),
        );
        let changed = TransmissionSettings {
            cyclic_prefix_samples: 1024,
            roll_off_samples: 256,
            ..settings
        };
        let second = project(
            &TransmissionConfiguration::new(changed)
                .unwrap()
                .window()
                .unwrap(),
        );
        assert_eq!(first["overview"]["end_us"], second["overview"]["end_us"]);
        assert_ne!(first["symbol_us"], second["symbol_us"]);
        assert_eq!(second["symbol_us"], 45.0);
        assert_eq!(second["roll_us"], 1.25);
    }
}
