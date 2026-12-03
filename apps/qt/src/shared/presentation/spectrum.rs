/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Spectrum drawing coordinates and labels over authoritative public API observations.
use super::{
    constants::*,
    spectrum_axis::{linear_density, Axes},
};
use merlin::downstream::{ChannelSpectrum, PhysicalLayoutView};
use serde_json::{json, Value};

/// Formats an admitted spectrum viewport without generating or calibrating scientific data.
///
/// # Arguments
/// * `spectrum` - Backend-calibrated bounded buckets and original full-band power.
/// * `full` - Same observation at full span, used only to preserve the display scale on zoom.
/// * `layout` - Authoritative configured physical PLC bounds on the same FFT grid.
/// * `start`, `count` - Already admitted original-bin viewport, with at least two bins.
/// * `capture_axis` - Select physical frequency labels instead of centered baseband labels.
/// * `detail` - Actual sample/reference-plane presentation text.
///
/// # Returns
/// Existing bounded SA shape, PLC shading, units and full-band power readout. All
/// PSD, integration and electrical calibration come from the backend. The shared axis formatter also prepares equivalent linear display coordinates.
pub(crate) fn viewport(
    spectrum: &ChannelSpectrum,
    full: &ChannelSpectrum,
    layout: &PhysicalLayoutView,
    start: usize,
    count: usize,
    capture_axis: bool,
    detail: &str,
) -> Value {
    let highest = full
        .buckets
        .iter()
        .filter_map(|bucket| bucket.maximum_db)
        .reduce(f64::max);
    let axes = Axes::new(highest, linear_density(highest));
    let frequency = |bin: f64| {
        if capture_axis {
            f64::from(spectrum.zero_frequency_hz) + bin * f64::from(spectrum.spacing_hz)
        } else {
            (bin - spectrum.fft_samples as f64 / 2.0) * f64::from(spectrum.spacing_hz)
        }
    };
    let display = |db: Option<f64>| {
        db.map(|value| format!("{value:.2}"))
            .unwrap_or_else(|| "−∞ (zero)".into())
    };
    let points: Vec<_> = spectrum
        .buckets
        .iter()
        .map(|bucket| {
            let min = linear_density(bucket.minimum_db);
            let max = linear_density(bucket.maximum_db);
            let span = format!("{:.3}–{:.3} MHz", frequency(bucket.first_bin as f64)/HERTZ_PER_MEGAHERTZ,
                    frequency(bucket.last_bin as f64)/HERTZ_PER_MEGAHERTZ);
            json!({
                "x":((bucket.first_bin+bucket.last_bin) as f64/2.0-start as f64)/(count-1) as f64,
                "y":axes.db_y(bucket.maximum_db),"minimum_y":axes.db_y(bucket.minimum_db),
                "linear_y":axes.linear_y(max),"linear_minimum_y":axes.linear_y(min),
                "readout":format!("{span} · peak {} · min {} dBmV/Hz",display(bucket.maximum_db),display(bucket.minimum_db)),
                "linear_readout":format!("{span} · peak {max:.4e} · min {min:.4e} mV²/Hz")
            })
        })
        .collect();
    let intervals = (count - 1).min(SPECTRUM_FREQUENCY_TICK_INTERVALS);
    let x_ticks: Vec<_> = (0..=intervals)
        .map(|tick| {
            let bin = if tick == intervals {
                start + count - 1
            } else {
                start + count * tick / intervals
            };
            json!({"x":(bin-start) as f64/(count-1) as f64,
            "label":format!("{:.3}",frequency(bin as f64)/HERTZ_PER_MEGAHERTZ)})
        })
        .collect();
    let reading = &spectrum.channel_power;
    let power_text = reading
        .dbmv
        .map(|value| format!("Channel Power: {value:.2} dBmV"))
        .unwrap_or_else(|| {
            let relative = spectrum
                .normalized_power_db
                .map(|value| format!("{value:.2}"))
                .unwrap_or_else(|| "-inf".into());
            format!("Channel Power: {relative} dB re unit²")
        });
    let equivalent = reading
        .equivalent_dbmv_per_6mhz
        .map(|value| format!(" · {value:.2} dBmV / 6 MHz avg"))
        .unwrap_or_else(|| {
            " · Relative channel power · set TX reference for calibrated channel power".into()
        });
    let window_name = spectrum.acquisition.as_ref().map_or("Hann", |a| a.window);
    let window_samples = spectrum
        .acquisition
        .as_ref()
        .map_or(spectrum.fft_samples, |a| a.window_samples);
    let sample_rate_millions = f64::from(spectrum.sample_rate_hz) / SAMPLES_PER_MEGASAMPLE;
    let mut view = json!({"points":points,"x_ticks":x_ticks,
        "rbw_hz":spectrum.equivalent_noise_bandwidth_hz,"start":start,"count":count,"total":spectrum.fft_samples,
        "frequency_label":if capture_axis {
            "Capture frequency mapping (MHz) · no RF upconversion"
        } else {
            "Baseband frequency offset (MHz)"
        },
        "summary":format!("{sample_rate_millions} MS/s · FFT {} · {window_name} · {window_samples} window samples · {} averages · bin {:.1} kHz · ENBW {:.1} kHz",
            spectrum.fft_samples,spectrum.averages,f64::from(spectrum.spacing_hz)/HERTZ_PER_KILOHERTZ,
            spectrum.equivalent_noise_bandwidth_hz/HERTZ_PER_KILOHERTZ),
        "detail":detail,"trace_label":"Peak trace and min/max envelope within each displayed bin group",
        "channel_power":reading,"channel_power_text":format!("{power_text}{equivalent} · {:.3} MHz band",reading.bandwidth_hz/HERTZ_PER_MEGAHERTZ),
        "bands":[],"plc_summary":""});
    if let Some(acquisition) = &spectrum.acquisition {
        view["window_calibration"] = json!(acquisition.calibration);
    }
    axes.annotate(&mut view, spectrum.millivolts_squared_per_unit);
    let first = usize::from(layout.plc_first_bin);
    let last = usize::from(layout.plc_end_exclusive) - 1;
    let ratio = f64::from(layout.spacing_hz) / f64::from(spectrum.spacing_hz);
    let first_analysis = first as f64 * ratio;
    let last_analysis = last as f64 * ratio;
    if last_analysis >= start as f64 && first_analysis < (start + count) as f64 {
        let denominator = (count - 1) as f64;
        view["bands"] = json!([{"first":((first_analysis-start as f64)/denominator).clamp(0.0,1.0),
            "last":((last_analysis-start as f64)/denominator).clamp(0.0,1.0),"label":"PLC"}]);
        view["plc_summary"] = json!(format!("PLC shaded · first–last bins {first}–{last}"));
    }
    view
}
