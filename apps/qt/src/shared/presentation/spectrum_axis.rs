/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Display coordinates for the same RMS voltage density on both Workbenches.
use super::constants::{
    SPECTRUM_DISPLAY_SPAN_DB, SPECTRUM_HEADROOM_DB, SPECTRUM_POWER_TICK_INTERVALS,
    SPECTRUM_TOP_GRID_DB,
};
use serde_json::{json, Value};

/// One normalized RMS amplitude unit represents one millivolt in simulator-reference mode.
pub(crate) const SIMULATED_MV_PER_UNIT: f64 = 1.0;
const POWER_DB_PER_DECADE: f64 = 10.0;
const DECIMAL_BASE: f64 = 10.0;

/// Convert positive RMS millivolts squared per hertz to dBmV/Hz.
///
/// # Arguments
/// * `power_mv2_hz` - Nonnegative density from the retained observation.
/// # Returns
/// The logarithmic density, or no finite value for zero power.
pub(crate) fn density_dbmv(power_mv2_hz: f64) -> Option<f64> {
    (power_mv2_hz > 0.0).then(|| POWER_DB_PER_DECADE * power_mv2_hz.log10())
}

/// Recover a calibrated linear density from a published logarithmic spectrum bucket.
/// # Arguments
/// * `dbmv_hz` - Logarithmic RMS density or the backend's exact zero marker.
/// # Returns
/// Millivolts squared per hertz, including exact zero for an empty logarithm.
pub(crate) fn linear_density(dbmv_hz: Option<f64>) -> f64 {
    dbmv_hz.map_or(0.0, |db| DECIMAL_BASE.powf(db / POWER_DB_PER_DECADE))
}

/// Full-span peak fixes both axes throughout zoom and pan.
pub(crate) struct Axes {
    top_db: f64,
    top_linear: f64,
}

impl Axes {
    /// Set the full-observation grid bounds for both selectable scales.
    /// # Arguments
    /// * `peak_db`, `peak_linear` - Maximum density in dBmV/Hz and mV²/Hz.
    /// # Returns
    /// Reusable drawing bounds, including a nonzero display span for silence.
    pub(crate) fn new(peak_db: Option<f64>, peak_linear: f64) -> Self {
        let top_db = peak_db.map_or(0.0, |db| {
            (db / SPECTRUM_TOP_GRID_DB).ceil() * SPECTRUM_TOP_GRID_DB + SPECTRUM_HEADROOM_DB
        });
        Self {
            top_db,
            top_linear: if peak_linear > 0.0 { peak_linear } else { 1.0 },
        }
    }

    /// Map a logarithmic bin into the visible decibel span, preserving silence as a gap.
    /// # Arguments
    /// * `db` - Finite source level, or no level for zero power.
    /// # Returns
    /// Screen Y fraction or no finite point.
    pub(crate) fn db_y(&self, db: Option<f64>) -> Option<f64> {
        db.map(|value| ((self.top_db - value) / SPECTRUM_DISPLAY_SPAN_DB).clamp(0.0, 1.0))
    }

    /// Map a linear density to the unit-height plot.
    /// # Arguments
    /// * `density` - Nonnegative mV²/Hz.
    /// # Returns
    /// Screen Y fraction, with zero power at the bottom.
    pub(crate) fn linear_y(&self, density: f64) -> f64 {
        1.0 - (density / self.top_linear).clamp(0.0, 1.0)
    }

    /// Attach shared axis units, voltage reference and tick labels to a bounded viewport.
    /// # Arguments
    /// * `view` - Owned presentation object that receives both axis descriptions.
    /// * `reference_mv_squared` - Backend scale in mV² per unit of power, when configured.
    pub(crate) fn annotate(&self, view: &mut Value, reference_mv_squared: Option<f64>) {
        let reference = reference_mv_squared.map_or_else(
            || format!("Simulator reference · {SIMULATED_MV_PER_UNIT} mV RMS per unit"),
            |scale| {
                format!(
                    "Configured TX reference · {:.5} mV RMS per unit",
                    scale.sqrt()
                )
            },
        );
        view["axis_label"] = "PSD (dBmV/Hz)".into();
        view["linear_axis_label"] = "PSD (mV²/Hz)".into();
        view["voltage_reference"] = reference.into();
        let mut db = Vec::new();
        let mut linear = Vec::new();
        for tick in 0..=SPECTRUM_POWER_TICK_INTERVALS {
            let y = f64::from(tick) / f64::from(SPECTRUM_POWER_TICK_INTERVALS);
            db.push(
                json!({"y":y,"label":format!("{:.0}",self.top_db - y*SPECTRUM_DISPLAY_SPAN_DB)}),
            );
            linear.push(json!({"y":y,"label":format!("{:.4e}",self.top_linear*(1.0-y))}));
        }
        view["y_ticks"] = db.into();
        view["linear_y_ticks"] = linear.into();
    }
}

/// Builds the display catalog from the same enum and limits used in saved projects.
pub(crate) fn window_catalog() -> Value {
    use merlin::downstream::{SpectrumWindow, DEFAULT_KAISER_BETA, MAX_KAISER_BETA};
    let choices: Vec<_> = SpectrumWindow::ALL
        .into_iter()
        .map(|value| {
            let label = match value {
                SpectrumWindow::Rectangular => "Rectangular (None)",
                SpectrumWindow::BlackmanHarris => "Blackman-Harris (4-term)",
                SpectrumWindow::FlatTop => "Flat Top (5-term)",
                SpectrumWindow::Nuttall => "Nuttall (4-term)",
                _ => value.name(),
            };
            json!({"value":value,"label":label})
        })
        .collect();
    json!({"choices":choices,"default_beta":DEFAULT_KAISER_BETA,"maximum_beta":MAX_KAISER_BETA})
}

/// Decodes the public, bounded spectrum configuration received from Qt.
pub(crate) fn parse_settings(
    document: &str,
) -> Result<merlin::downstream::SpectrumSettings, String> {
    const MAX_ANALYZER_SETTINGS_BYTES: usize = 512;
    if document.len() > MAX_ANALYZER_SETTINGS_BYTES {
        return Err("Spectrum settings exceed the transport limit.".into());
    }
    serde_json::from_str(document).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rms_reference_decades_and_silence_have_consistent_coordinates() {
        assert_eq!(density_dbmv(SIMULATED_MV_PER_UNIT.powi(2)), Some(0.0));
        assert_eq!(density_dbmv(0.01), Some(-20.0));
        assert_eq!(linear_density(Some(20.0)), 100.0);
        assert_eq!(linear_density(None), 0.0);
        let axes = Axes::new(Some(0.0), 1.0);
        assert_eq!(axes.db_y(None), None);
        assert_eq!(axes.linear_y(0.0), 1.0);
        assert_eq!(axes.db_y(Some(-20.0)), Some(0.3));
        assert_eq!(axes.linear_y(0.01), 0.99);
        let mut view = json!({});
        axes.annotate(&mut view, Some(4.0));
        assert!(view["voltage_reference"]
            .as_str()
            .unwrap()
            .contains("2.00000 mV"));
        axes.annotate(&mut view, None);
        assert!(view["voltage_reference"].as_str().unwrap().contains("1 mV"));
    }
}
