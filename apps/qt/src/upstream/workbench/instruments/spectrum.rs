/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Plot retained public FFT results with the shared simulator voltage reference.
use super::{common, SpectrumRequest};
use crate::shared::presentation::constants::{
    HERTZ_PER_MEGAHERTZ, NORMALIZED_AXIS_CENTER, SPECTRUM_FREQUENCY_TICK_INTERVALS,
};
use crate::shared::presentation::spectrum_axis::{density_dbmv, Axes, SIMULATED_MV_PER_UNIT};
use merlin::upstream::{BatchReport, IucPerformanceSnapshot, SpectrumSnapshot, Tap};
use serde_json::{json, Value};

/// Queries the actual public PSD using the report's configured numerology.
/// # Arguments
/// * `report`, `request` - Immutable retained science and original bin viewport.
/// # Returns
/// An unadmitted linear-PSD envelope preserving original sample/FFT metadata.
/// # Errors
/// Public request failure or inconsistent/nonfinite source/viewport metadata.
pub(super) fn project(report: &BatchReport, request: SpectrumRequest) -> Result<Value, String> {
    let settings = request.spectrum_analyzer;
    let mode = report
        .configuration
        .us_configuration
        .waveform()
        .numerology();
    let mut selected = None;
    let mut choices = Vec::new();
    for tap in report
        .options
        .retained_taps
        .iter()
        .copied()
        .filter(|tap| common::time_tap(*tap))
    {
        let result = report.windowed_spectrum(tap, settings);
        // A declared retained tap may still lack a complete contiguous window in
        // a partial report. Query actual availability instead of promising a PSD.
        if let Err(error) = &result {
            if !matches!(error, merlin::upstream::PhyError::Unsupported { .. }) {
                return Err(error.to_string());
            }
        }
        choices.push(json!({"value":tap,"label":format!("{tap:?}"),"available":result.is_ok()}));
        if tap == request.tap {
            selected = Some(result);
        }
    }
    let mut display = common::envelope(
        "spectrum",
        json!({"taps":choices,"window_catalog":crate::shared::presentation::spectrum_axis::window_catalog()}),
        json!({"tap":request.tap,"spectrum_analyzer":settings,"first":request.first,"count":request.count}),
    );
    let source = match selected.unwrap_or_else(|| report.windowed_spectrum(request.tap, settings)) {
        Ok(source) => source,
        Err(error @ merlin::upstream::PhyError::Unsupported { field })
            if request.tap == Tap::RxInput
                && matches!(field, "spectrum.unretained_tap" | "spectrum.unavailable") =>
        {
            let mut unavailable = common::unavailable(display, error)?;
            unavailable["metadata"]["reason"] = field.into();
            unavailable["message"] = if field == "spectrum.unretained_tap" {
                "This run did not retain RX input samples. Enable the RxInput tap and run again."
                    .into()
            } else {
                format!(
                    "Too few consecutive RX samples for {} kHz RBW. Select a wider bandwidth or retain more RX samples and run again.",
                    settings.rbw_hz / 1000
                )
                .into()
            };
            return Ok(unavailable);
        }
        Err(error) => return common::unavailable(display, error),
    };
    display["metadata"] = common::report_metadata(report);
    let acquisition = source
        .acquisition
        .as_ref()
        .ok_or("Missing spectrum acquisition metadata.")?;
    display["metadata"]["requested_rbw_hz"] = settings.rbw_hz.into();
    display["metadata"]["achieved_rbw_hz"] = acquisition.achieved_rbw_hz.into();
    display["metadata"]["window_samples"] = acquisition.window_samples.into();
    display["metadata"]["averages"] = acquisition.averages.into();
    display["metadata"]["bin_spacing_hz"] =
        (f64::from(source.sample_rate_hz) / source.fft_len as f64).into();
    display["metadata"]["tap"] = json!(source.tap);
    display["metadata"]["identity"] = json!({"run":source.identity.run.to_string(),
        "generation":source.identity.generation.to_string(),"grant":source.identity.grant.to_string()});
    display["metadata"]["first_sample"] = source.first_sample.to_string().into();
    display["metadata"]["sample_rate_hz"] = source.sample_rate_hz.into();
    display["metadata"]["fft_len"] = source.fft_len.into();
    display["metadata"]["analysis_window"] = source.analysis_window.into();
    display["metadata"]["units"] = source.units.into();
    display["metadata"]["reference_plane"] =
        "Actual retained contiguous time samples at the selected tap; centered complex baseband."
            .into();
    let context = if source.tap == Tap::RxInput {
        super::receiver::carrier_context(report, 0, mode.fft_len())?
    } else {
        None
    };
    display["viewport"] = viewport(&source, context.as_ref(), request.first, request.count)?;
    display["viewport"]["window_calibration"] = json!(acquisition.calibration);
    display["viewport"]["rbw_hz"] = acquisition.achieved_rbw_hz.into();
    Ok(display)
}

fn viewport(
    source: &SpectrumSnapshot,
    context: Option<&IucPerformanceSnapshot>,
    first: usize,
    count: usize,
) -> Result<Value, String> {
    let total = source.power_per_hz.len();
    if total == 0 || source.frequency_hz.len() != total || total != source.fft_len {
        return Err("Inconsistent upstream spectrum coordinates.".into());
    }
    let remaining = total
        .checked_sub(first)
        .filter(|remaining| *remaining > 0)
        .ok_or("Invalid upstream spectrum viewport start.")?;
    let count = if count == 0 { remaining } else { count };
    if count > remaining {
        return Err("Invalid upstream spectrum viewport extent.".into());
    }
    let mut top = 0.0_f64;
    for (&frequency, &power) in source.frequency_hz.iter().zip(&source.power_per_hz) {
        if !frequency.is_finite() || !power.is_finite() || power < 0.0 {
            return Err("Nonfinite or negative upstream spectrum value.".into());
        }
        top = top.max(power);
    }
    let voltage_scale = SIMULATED_MV_PER_UNIT.powi(2);
    let peak = top * voltage_scale;
    let axes = Axes::new(density_dbmv(peak), peak);
    let x = |index: usize| {
        if count == 1 {
            NORMALIZED_AXIS_CENTER
        } else {
            (index - first) as f64 / (count - 1) as f64
        }
    };
    // Anchor the independent analyzer grid to a known physical carrier.
    let origin = context.and_then(|snapshot| {
        let spacing = f64::from(source.sample_rate_hz) / snapshot.carriers.len() as f64;
        snapshot
            .carriers
            .iter()
            .enumerate()
            .find_map(|(bin, carrier)| {
                carrier
                    .frequency_hz
                    .map(|hz| hz as f64 - bin as f64 * spacing)
            })
    });
    let frequency = |index: usize| {
        origin.map_or(source.frequency_hz[index], |first_hz| {
            first_hz + source.frequency_hz[index] - source.frequency_hz[0]
        })
    };
    let physical = origin.is_some();
    // Keep full-span views within the same bounded presentation budget as a 2K trace.
    const MAX_PLOT_POINTS: usize = 2048;
    let width = count.div_ceil(MAX_PLOT_POINTS);
    let points: Vec<_> = source.power_per_hz[first..first+count].chunks(width).enumerate()
        .map(|(column, bins)| {
            let offset = bins.iter().enumerate().max_by(|left,right| left.1.total_cmp(right.1)).unwrap().0;
            let index = first + column * width + offset;
            let minimum = bins.iter().copied().fold(f64::INFINITY, f64::min) * voltage_scale;
            let power = source.power_per_hz[index];
            let density = power * voltage_scale;
            let db = density_dbmv(density);
            let y = axes.db_y(db);
            let linear_y = axes.linear_y(density);
            let level = db.map_or_else(|| "−∞ (zero)".to_owned(), |v| format!("{v:.2}"));
            json!({"x":x(index),"y":y,"minimum_y":axes.db_y(density_dbmv(minimum)),"linear_y":linear_y,"linear_minimum_y":axes.linear_y(minimum),"gap":false,"bin":index,
            "frequency_hz":frequency(index),"baseband_frequency_hz":source.frequency_hz[index],"power_per_hz":power,
            "readout":format!("{} Hz · {level} dBmV/Hz",frequency(index)),
            "linear_readout":format!("{} Hz · {density:.4e} mV²/Hz",frequency(index))})
        })
        .collect();
    let intervals = (count - 1).min(SPECTRUM_FREQUENCY_TICK_INTERVALS);
    let x_ticks: Vec<_> = (0..=intervals)
        .map(|tick| {
            let index = first + ((count - 1) * tick).checked_div(intervals).unwrap_or(0);
            json!({"x":x(index),"label":format!("{:.6}",frequency(index)/HERTZ_PER_MEGAHERTZ)})
        })
        .collect();
    let mut view = json!({"points":points,"x_ticks":x_ticks,"bands":[],
        "acquisition":format!("{} window · {} FFT bins",source.analysis_window,source.fft_len),
        "frequency_label":if physical {"Physical frequency (MHz)"} else {"Centered baseband frequency (MHz)"},"start":first,"count":count,"total":total});
    axes.annotate(&mut view, None);
    Ok(view)
}

// Bound the number of columns independently of the public FFT length.
const SPECTRUM_PREVIEW_COLUMNS: usize = 96;
/// Retains the peak original linear PSD per card column with its original position.
/// # Arguments
/// * `source` - Public PSD snapshot at the caller's explicit sample plane.
/// # Returns
/// Bounded normalized screen coordinates. Full bin values remain in the instrument.
/// # Errors
/// Invalid shape or nonfinite or negative power rejects the presentation.
pub(super) fn thumbnail(source: &SpectrumSnapshot) -> Result<Value, String> {
    let powers = &source.power_per_hz;
    if powers.len() != source.fft_len
        || powers.is_empty()
        || powers
            .iter()
            .any(|power| !power.is_finite() || *power < 0.0)
    {
        return Err("Invalid retained spectrum for the stage card.".into());
    }
    let peak = powers.iter().copied().fold(0.0_f64, f64::max);
    let bins_per_column = powers.len().div_ceil(SPECTRUM_PREVIEW_COLUMNS);
    let points: Vec<_> = powers
        .chunks(bins_per_column)
        .enumerate()
        .map(|(column, bins)| {
            let (offset, power) = bins
                .iter()
                .enumerate()
                .max_by(|left, right| left.1.total_cmp(right.1))
                .expect("Spectrum chunks are nonempty");
            let bin = column * bins_per_column + offset;
            let x = bin as f64 / (powers.len() - 1).max(1) as f64;
            let y = if peak > 0.0 { 1.0 - power / peak } else { 1.0 };
            json!({"x": x, "y": y})
        })
        .collect();
    Ok(json!({"points":points}))
}
