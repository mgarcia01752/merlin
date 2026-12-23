// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
//! Passive draft timing for two adjacent scheduled CM transmit windows.
use crate::shared::presentation::symbol_timing::{microseconds, project, Window};
use merlin::common::{rf::ChannelBandwidthHz, METRES_PER_FOOT, SPEED_OF_LIGHT_METRES_PER_SECOND};
use merlin::upstream::{transmit_window, Numerology, Waveform, SAMPLE_RATE_HZ};
use serde::Deserialize;
use serde_json::{json, Value};

/// Editable timing and the last checked channel extent, independent of the active project.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    spacing_khz: u32,
    bandwidth_hz: ChannelBandwidthHz,
    prefix: usize,
    rolloff: usize,
    symbols: usize,
    velocity_factor: Option<f64>,
}

/// Project the actual CM taper and the ideal zero-margin cable delay budget.
pub(super) fn preview(selection: Value) -> Result<Value, String> {
    let request: Request = serde_json::from_value(selection)
        .map_err(|_| "Enter whole sample counts and a valid number of symbols per frame.")?;
    let mode = match request.spacing_khz {
        25 => Numerology::Khz25,
        50 => Numerology::Khz50,
        _ => return Err("Check the upstream channel spacing first.".into()),
    };
    if request.rolloff >= request.prefix {
        return Err("Roll-off must be shorter than the cyclic prefix.".into());
    }
    let wave = Waveform::new(
        mode,
        request.prefix,
        request.rolloff,
        request.symbols,
        request.bandwidth_hz,
    )
    .map_err(|_| "Check the prefix, roll-off and symbols per frame for this channel.")?;
    let weights = transmit_window(&wave);
    let window = project(&Window {
        sample_rate_hz: SAMPLE_RATE_HZ,
        fft_samples: mode.fft_len(),
        prefix_samples: wave.prefix(),
        roll_off_samples: wave.rolloff(),
        stride_samples: wave.stride(),
        coefficients: &weights,
        prefix_limit: *Waveform::PREFIX_SAMPLE_COUNTS.iter().max().unwrap(),
        roll_limit: *Waveform::ROLLOFF_SAMPLE_COUNTS.iter().max().unwrap(),
    });
    let guard = wave.prefix() - wave.rolloff();
    let extra_path = request
        .velocity_factor
        .filter(|vf| vf.is_finite() && *vf > 0.0 && *vf <= 1.0)
        .map(|vf| {
            guard as f64 / f64::from(SAMPLE_RATE_HZ) * SPEED_OF_LIGHT_METRES_PER_SECOND * vf
                / METRES_PER_FOOT
        });
    Ok(json!({
        "window":window, "fft_samples":mode.fft_len(), "symbol_samples":wave.stride(),
        "prefix_samples":wave.prefix(), "roll_samples":wave.rolloff(),
        "guard_samples":guard, "guard_us":microseconds(guard, SAMPLE_RATE_HZ),
        "extra_path_ft":extra_path, "reflector_ft":extra_path.map(|path| path/2.0)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input() -> Value {
        json!({"spacing_khz":50,"prefix":192,"rolloff":64,"symbols":6,
               "bandwidth_hz":94_800_000,"velocity_factor":0.82})
    }

    #[test]
    fn echo_budget_distinguishes_path_from_reflector_and_preserves_unknowns() {
        let mut request = input();
        let report = preview(request.clone()).unwrap();
        assert_eq!(report["guard_samples"], 128);
        assert_eq!(report["guard_us"], 1.25);
        assert_eq!(report["window"]["symbol_us"], 21.875);
        assert!((report["reflector_ft"].as_f64().unwrap() - 504.08016642).abs() < 1e-7);
        assert!((report["extra_path_ft"].as_f64().unwrap() - 1008.16033284).abs() < 1e-7);
        for factor in [Value::Null, json!(0), json!(-0.1), json!(1.01), json!(0.87)] {
            request["velocity_factor"] = factor.clone();
            let changed = preview(request.clone()).unwrap();
            assert_eq!(changed["window"], report["window"]);
            if factor == 0.87 {
                assert!((changed["reflector_ft"].as_f64().unwrap() - 534.81676193).abs() < 1e-7);
            } else {
                assert!(changed["reflector_ft"].is_null() && changed["extra_path_ft"].is_null());
            }
        }
        request["symbols"] = json!(0);
        assert!(preview(request).is_err());
    }

    #[test]
    fn both_upstream_clocks_and_all_tapers_keep_the_original_window_samples() {
        for (spacing, fft) in [(50, 2048), (25, 4096)] {
            let mut axis = None;
            let mut request = input();
            request["spacing_khz"] = json!(spacing);
            for prefix in [96, 128, 160, 192, 224, 256, 288, 320, 384, 512, 640] {
                for roll in [0, 32, 64, 96, 128, 160, 192, 224] {
                    request["prefix"] = json!(prefix);
                    request["rolloff"] = json!(roll);
                    let result = preview(request.clone());
                    if roll >= prefix {
                        assert!(result.is_err());
                        continue;
                    }
                    let report = result.unwrap();
                    let window = &report["window"];
                    let overview = &window["overview"];
                    let detail = &window["detail"];
                    let end = overview["end_us"].as_f64().unwrap();
                    assert_eq!(end, *axis.get_or_insert(end));
                    assert!(end >= f64::from(2 * (fft + prefix) + roll) / 102.4);
                    assert_eq!(report["fft_samples"], fft);
                    assert_eq!(report["symbol_samples"], fft + prefix);
                    assert!(
                        (report["guard_us"].as_f64().unwrap() - f64::from(prefix - roll) / 102.4)
                            .abs()
                            < 1e-12
                    );
                    let points = detail["points"].as_array().unwrap();
                    assert!(
                        points.len() <= 550 && overview["points"].as_array().unwrap().len() <= 550
                    );
                    let mut sums = points.iter().filter(|point| point["sum"].is_number());
                    if roll == 0 {
                        assert!(sums.next().is_none());
                        assert_eq!(overview["points"][0]["first"], 1.0);
                    } else {
                        let first = sums.next().unwrap();
                        let expected =
                            0.5 * (1.0 - (std::f64::consts::PI * 0.5 / f64::from(roll)).cos());
                        assert!((first["second"].as_f64().unwrap() - expected).abs() < 1e-14);
                        for point in std::iter::once(first).chain(sums) {
                            assert!((point["sum"].as_f64().unwrap() - 1.0).abs() < 1e-14);
                        }
                    }
                }
            }
        }
    }
}
