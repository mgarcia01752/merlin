/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Build a downstream single-echo transfer on the exact centered 4K FFT grid.
use merlin::downstream::{ChannelDesignRequest, EchoPreset, FrequencyGrid};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut design = ChannelDesignRequest::unity(FrequencyGrid {
        zero_frequency_hz: 200_000_000,
        first_subcarrier_index: 0,
        spacing_hz: 50_000,
        sample_count: 4096,
    });
    design.preset = EchoPreset::Short;
    design.echoes = design.preset.echoes();
    let view = design.preview(None)?;
    println!(
        "{} causal taps, direct voltage {}, maximum complex error {:.3e}",
        view.coefficients.len(),
        view.coefficients[0][0],
        view.diagnostics.maximum_complex_error
    );
    Ok(())
}
