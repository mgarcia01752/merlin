/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent voltage, delay and energy anchors through the downstream API.
#![cfg(feature = "high-level-api")]
use docsis_ofdm_fec::api::*;
fn full_grid() -> FrequencyGrid {
    FrequencyGrid {
        zero_frequency_hz: 200_000_000,
        first_subcarrier_index: 0,
        spacing_hz: 50_000,
        sample_count: 4096,
    }
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} versus {b}");
}
fn cavity() -> ReflectionTunnel {
    ReflectionTunnel {
        line_ohms: 75.0,
        near: ReflectionCoefficient::Resistance { ohms: 50.0 },
        far: ReflectionCoefficient::Resistance { ohms: 112.5 },
        separation_metres: 149_896_229.0 * 0.8 * 5e-6,
        velocity_factor: 0.8,
        one_way_loss_db: 0.0,
        maximum_round_trips: 2,
        minimum_level_dbc: -100.0,
    }
}
#[test]
fn seven_source_rows_and_complex_transfer_at_dc_and_quarter_cycle() {
    let vectors = [
        (102, -20.0),
        (204, -25.0),
        (307, -30.0),
        (410, -35.0),
        (615, -40.0),
        (922, -45.0),
        (1025, -50.0),
    ];
    let presets = EchoPreset::registry();
    assert_eq!(presets.len(), 9);
    for (row, (ticks, dbc)) in presets[1..8].iter().zip(vectors) {
        let mut r = ChannelDesignRequest::unity(full_grid());
        r.preset = row.id;
        r.echoes = row.echoes.clone();
        let view = r.preview(None).unwrap();
        let gain = 10f64.powf(dbc / 20.0);
        assert!(!view.modified_from_preset);
        assert_eq!(view.coefficients.len(), ticks + 1);
        close(view.coefficients[ticks][0], gain);
        close(view.realized[2048].unwrap()[0], 1.0 + gain);
        close(view.diagnostics.maximum_complex_error, 0.0);
        let p = -std::f64::consts::FRAC_PI_2 * ticks as f64;
        close(view.realized[3072].unwrap()[0], 1.0 + gain * p.cos());
        close(view.realized[3072].unwrap()[1], gain * p.sin());
        r.echoes[0].phase_degrees = 90.0;
        assert!(r.modified_from_preset());
        close(r.preview(None).unwrap().realized[2048].unwrap()[1], gain);
    }
}
#[test]
fn cavity_transmission_round_trips_quantization_and_bounds() {
    let mut r = ChannelDesignRequest::unity(full_grid());
    let mut t = cavity();
    r.tunnel = Some(t);
    let v = r.preview(None).unwrap();
    // Inward reflections -1/5 and +1/5; first through voltage (6/5)^2.
    close(v.coefficients[0][0], 1.44);
    close(v.coefficients[1024][0], -0.0576);
    close(v.coefficients[2048][0], 0.002304);
    close(
        v.path_plan.omitted_relative_voltage_bound,
        0.04f64.powi(3) / 0.96,
    );
    close(v.path_plan.paths[1].requested_delay_us, 5.0);
    t.near = ReflectionCoefficient::Resistance { ohms: 75.0 };
    r.tunnel = Some(t);
    close(r.preview(None).unwrap().coefficients[0][0], 1.2);
    t.far = t.near;
    r.tunnel = Some(t);
    assert_eq!(r.preview(None).unwrap().coefficients, [[1.0, 0.0]]);
    t.separation_metres = 0.0;
    r.tunnel = Some(t);
    assert!(r.paths().is_err());
    r.tunnel = Some(ReflectionTunnel {
        maximum_round_trips: 3,
        ..cavity()
    });
    assert!(r.paths().is_err());
    r.tunnel = None;
    r.echoes = EchoPreset::Short.echoes();
    r.echoes[0].delay_us = 0.5;
    let view = r.preview(None).unwrap();
    close(view.path_plan.paths[1].realized_delay_us, 102.0 / 204.8);
    assert!(view.diagnostics.maximum_complex_error > 0.0);
    r.echoes.push(r.echoes[0]);
    assert!(r.paths().is_err());
}
#[test]
fn channel_fit_identity_and_derivative_respect_missing_carriers() {
    let bytes = include_bytes!(
        "../../../examples/measurements/downstream/single-channel/channel_estimation.json"
    );
    let capture =
        ChannelEstimate::from_bytes(&NamedCapture::new("estimate", bytes.to_vec()).unwrap())
            .unwrap();
    let mut r = ChannelDesignRequest::from_capture(&capture, 2048, 1024, 0.25, 1.0).unwrap();
    let result = r.preview(Some(&capture)).unwrap();
    assert!(result.diagnostics.rms_complex_error <= 0.25);
    for (i, p) in capture.frame().iq.iter().enumerate() {
        assert_eq!(result.realized[i].is_some(), p.is_some());
        if p.is_none() || i == 0 || capture.frame().iq[i - 1].is_none() {
            assert_eq!(result.group_delay_us[i], None);
        }
    }
    assert!(r.preview(None).is_err());
    let saved = serde_json::to_vec(&r).unwrap();
    let copy = ChannelDesignRequest::from_json(&saved).unwrap();
    assert_eq!(
        copy.preview(Some(&capture)).unwrap().coefficients,
        result.coefficients
    );
    assert_eq!(capture.provenance().original_bytes(), bytes);
    r.grid.zero_frequency_hz += 1;
    assert!(r.preview(Some(&capture)).is_err());
}

#[test]
fn phase_slope_and_null_are_measured_on_the_original_bins() {
    let mut request = ChannelDesignRequest::unity(full_grid());
    let clock_samples_per_us = 204.8;
    request.echoes.push(IndependentEcho {
        enabled: true,
        delay_us: 16.0 / clock_samples_per_us,
        level_dbc: 0.0,
        phase_degrees: 0.0,
    });
    // The full FFT contains active exact nulls, which the executable inverse rejects.
    assert!(request.preview(None).is_err());
    // Admit only the three original carrier centers around DC: no interpolation or extrapolation.
    request.grid.first_subcarrier_index = 2047;
    request.grid.sample_count = 3;
    let response = request.preview(None).unwrap();
    // Equal paths sum to 2*cos(ωd/2) with phase -ωd/2 around DC.
    close(
        response.group_delay_us[1].unwrap(),
        8.0 / clock_samples_per_us,
    );
    close(
        response.group_delay_us[2].unwrap(),
        8.0 / clock_samples_per_us,
    );
    request.echoes[0].level_dbc = f64::MAX;
    assert!(request.paths().is_err());
}
