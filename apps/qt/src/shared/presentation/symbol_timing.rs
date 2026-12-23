/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded time-axis projections of the actual core transmit-window coefficients.
use super::constants::MICROSECONDS_PER_SECOND;
use serde_json::{json, Value};

/// Uniform drawing intervals for the overview and overlap detail.
const TIMING_DRAWING_INTERVALS: usize = 256;
/// Extra drawing intervals along each taper to keep its shape visible.
const TIMING_TAPER_DRAWING_INTERVALS: usize = 64;
/// Horizontal tick intervals on each window chart.
const TIMING_TICK_INTERVALS: usize = 4;
/// Round the full-view time axis upward in this many microseconds.
const TIMING_OVERVIEW_QUANTUM_MICROSECONDS: f64 = 10.0;

/// Borrowed PHY window and fixed per-mode axis limits in samples.
pub(crate) struct Window<'a> {
    pub(crate) sample_rate_hz: merlin::common::rf::SampleRateHz,
    pub(crate) fft_samples: usize,
    pub(crate) prefix_samples: usize,
    pub(crate) roll_off_samples: usize,
    pub(crate) stride_samples: usize,
    pub(crate) coefficients: &'a [f64],
    pub(crate) prefix_limit: usize,
    pub(crate) roll_limit: usize,
}

/// Projects two adjacent windows and their shared tail on real time axes.
/// # Arguments
/// * `window` - Borrowed PHY geometry and unchanged backend weights.
/// # Returns
/// Bounded overview/detail graphs, each with at most 550 actual sample positions.
/// Zero outside a window is explicit; no waveform or extra symbol is synthesized.
pub(crate) fn project(window: &Window<'_>) -> Value {
    let microseconds = |samples| microseconds(samples, window.sample_rate_hz);
    let stride = window.stride_samples;
    let roll = window.roll_off_samples;
    let prefix = window.prefix_samples;
    let maximum_span = 2 * (window.fft_samples + window.prefix_limit) + window.roll_limit;
    let full_us = (microseconds(maximum_span) / TIMING_OVERVIEW_QUANTUM_MICROSECONDS).ceil()
        * TIMING_OVERVIEW_QUANTUM_MICROSECONDS;
    let full_end =
        (full_us * f64::from(window.sample_rate_hz) / MICROSECONDS_PER_SECOND).round() as usize;
    let maximum_roll = window.roll_limit;
    let margin = maximum_roll / 2;
    let detail_start = stride.saturating_sub(margin);
    let detail_end = stride + window.prefix_limit + margin;
    json!({
        "prefix_us":microseconds(prefix),"roll_us":microseconds(roll),
        "fft_us":microseconds(window.fft_samples),"symbol_us":microseconds(stride),
        "overview":plot(window, 0, full_end),
        "detail":plot(window, detail_start, detail_end),
        "overlap_label":format!("Overlap {:.3} µs · Usable guard {:.3} µs · CP end / FFT start {:.3} µs",microseconds(roll),microseconds(prefix-roll),microseconds(stride+prefix)),
        "origin_note":"Window weights, not RF signal amplitude."
    })
}

/// Convert a sample count using the directional sample clock.
pub(crate) fn microseconds(
    samples: usize,
    sample_rate_hz: merlin::common::rf::SampleRateHz,
) -> f64 {
    samples as f64 * MICROSECONDS_PER_SECOND / f64::from(sample_rate_hz)
}

fn plot(window: &Window<'_>, start: usize, end: usize) -> Value {
    let microseconds = |samples| microseconds(samples, window.sample_rate_hz);
    let stride = window.stride_samples;
    let roll = window.roll_off_samples;
    let prefix = window.prefix_samples;
    let mut indices = (0..=TIMING_DRAWING_INTERVALS)
        .map(|index| start + (end - start) * index / TIMING_DRAWING_INTERVALS)
        .collect::<Vec<_>>();
    // Keep both taper shapes visible even on the full two-symbol timeline.
    for origin in [0, stride] {
        for taper_start in [origin, origin + stride] {
            for index in 0..=TIMING_TAPER_DRAWING_INTERVALS {
                indices.push(taper_start + roll * index / TIMING_TAPER_DRAWING_INTERVALS);
            }
        }
        for boundary in [
            origin,
            origin + prefix,
            origin + stride,
            origin + stride + roll,
        ] {
            indices.push(boundary);
            indices.push(boundary.saturating_sub(1));
        }
    }
    indices.retain(|index| *index >= start && *index <= end);
    indices.sort_unstable();
    indices.dedup();
    let weight = |index: usize, origin: usize| {
        index
            .checked_sub(origin)
            .and_then(|local| window.coefficients.get(local))
            .copied()
            .unwrap_or(0.0)
    };
    let coordinate = |index: usize| (index as f64 - start as f64) / (end - start) as f64;
    let points=indices.into_iter().map(|index|{
        let first=weight(index,0);
        let second=weight(index,stride);
        json!({"x":coordinate(index),"first":first,"second":second,
            "sum":if index>=stride && index<stride+roll {
                Some(first+second)
            } else {
                None
            },
            "readout":format!("{:.3} µs · Symbol 1 {first:.4} · Symbol 2 {second:.4}",microseconds(index))})
    }).collect::<Vec<_>>();
    let ticks = (0..=TIMING_TICK_INTERVALS)
        .map(|index| {
            let sample = start + (end - start) * index / TIMING_TICK_INTERVALS;
            json!({"x":coordinate(sample),"label":format!("{:.3}",microseconds(sample))})
        })
        .collect::<Vec<_>>();
    let bands = [0, stride]
        .into_iter()
        .flat_map(|origin| {
            [
                (origin, origin + roll, "overlap", "Overlap"),
                (origin + roll, origin + prefix, "guard", "Usable guard"),
            ]
            .into_iter()
            .filter_map(move |(left, right, kind, label)| {
                let left = left.max(start);
                let right = right.min(end);
                (right > left).then(|| {
                    json!({"x":coordinate(left),"end_x":coordinate(right),
                        "kind":kind,"label":label})
                })
            })
        })
        .collect::<Vec<_>>();
    let markers = [0, stride]
        .into_iter()
        .flat_map(|origin| {
            [
                (origin, "CP start"),
                (origin + roll, "Overlap end"),
                (origin + prefix, "CP end / FFT start"),
            ]
            .into_iter()
            .filter(|(index, _)| *index >= start && *index <= end)
            .map(|(index, label)| {
                json!({"x":coordinate(index),"label":label,
                    "time_label":format!("{:.3} µs",microseconds(index))})
            })
        })
        .collect::<Vec<_>>();
    let fft_labels = [0,stride].into_iter().filter_map(|origin| {
        let left = origin+prefix;
        let right = origin+stride;
        (left>=start && right<=end).then(||json!({"x":coordinate(left+(right-left)/2),"text":format!("FFT · {:.3} µs",microseconds(window.fft_samples))}))
    }).collect::<Vec<_>>();
    json!({"points":points,"ticks":ticks,"bands":bands,"markers":markers,"fft_labels":fft_labels,
        "start_us":microseconds(start),"end_us":microseconds(end)})
}
