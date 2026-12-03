/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Frozen periodic SciPy 1.15.3 vectors at N=256, sampled on a 32768-point DFT.
use super::*;
use SpectrumWindow::*;
const REFERENCE_LENGTH: usize = 256;

#[test]
fn periodic_coefficients_gains_scalloping_and_sidelobes_match_independent_vectors() {
    // w[0], w[N/4], coherent gain, power gain, half-bin loss dB, sidelobe bin, level dB.
    for (window, first, quarter, gain, power, half_bin, sidelobe, level) in [
        (
            Rectangular,
            1.,
            1.,
            1.,
            1.,
            -3.92234303722,
            1.4296875,
            -13.2610291687,
        ),
        (
            Hann,
            0.,
            0.5,
            0.5,
            0.375,
            -1.42362280597,
            2.359375,
            -31.4676268112,
        ),
        (
            Hamming,
            0.08,
            0.54,
            0.54,
            0.3974,
            -1.75144153084,
            4.5,
            -42.6609384808,
        ),
        (
            Blackman,
            0.,
            0.34,
            0.42,
            0.3046,
            -1.09887883001,
            3.546875,
            -58.1088487268,
        ),
        (
            BlackmanHarris,
            0.00006,
            0.21747,
            0.35875,
            0.25796335495,
            -0.825572243446,
            4.515625,
            -92.0109167869,
        ),
        (
            FlatTop,
            -0.000421051,
            -0.05473684,
            0.21557895,
            0.175219502954,
            -0.00977792351328,
            17.5,
            -92.7481668474,
        ),
        (
            Nuttall,
            0.0003628,
            0.2269824,
            0.3635819,
            0.261225439465,
            -0.850556584352,
            6.4765625,
            -97.6907555817,
        ),
        (
            Kaiser,
            0.0013325139979,
            0.34039362244,
            0.420799876854,
            0.304808462764,
            -1.10922799534,
            3.0859375,
            -63.2586414815,
        ),
    ] {
        // Choose a sample clock giving exactly 256 unpadded points at 30 kHz.
        let enbw = power / (gain * gain);
        let clock = (REFERENCE_LENGTH as f64 * f64::from(DEFAULT_RBW_HZ) / enbw).round() as u32;
        let plan = SpectrumPlan::new(
            clock,
            SpectrumSettings {
                window,
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(plan.window_samples(), REFERENCE_LENGTH);
        let c = plan.calibration;
        let close = |got: f64, want: f64| {
            assert!(
                (got - want).abs() < 1e-8,
                "{window:?}: {got} expected {want}"
            )
        };
        close(plan.window[0], first);
        close(plan.window[REFERENCE_LENGTH / 4], quarter);
        close(c.coherent_gain, gain);
        close(c.window_power_gain, power);
        close(c.enbw_bins, enbw);
        close(c.amplitude_correction_factor, 1. / gain);
        close(c.power_normalization_factor, 1. / power);
        for (offset, expected_db) in [(0., 0.), (0.5, half_bin), (sidelobe, level)] {
            let tone: Vec<_> = (0..REFERENCE_LENGTH)
                .map(|i| {
                    let phase = TAU * i as f64 * offset / REFERENCE_LENGTH as f64;
                    [2. * phase.cos(), 2. * phase.sin()]
                })
                .collect();
            let (spectrum, _) = plan.estimate(&tone, |s| *s).unwrap();
            let levels = c.levels(spectrum[spectrum.len() / 2]).unwrap();
            close(20. * (levels.tone_amplitude / 2.).log10(), expected_db);
            close(levels.tone_power, levels.tone_amplitude.powi(2));
        }
        // Complex broadband sequence; Parseval's reference is evaluated in time.
        let mut state = 19_u32;
        let samples: Vec<_> = (0..REFERENCE_LENGTH)
            .map(|_| {
                std::array::from_fn(|_| {
                    state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    f64::from(state) / f64::from(u32::MAX) - 0.5
                })
            })
            .collect();
        let expected = plan
            .window
            .iter()
            .zip(&samples)
            .map(|(w, [i, q])| w * w * (i * i + q * q))
            .sum::<f64>()
            / (c.window_power_gain * REFERENCE_LENGTH as f64);
        let (psd, _) = plan.estimate(&samples, |s| *s).unwrap();
        close(
            psd.iter()
                .map(|p| c.levels(*p).unwrap().integrated_bin_power)
                .sum(),
            expected,
        );
    }
}

#[test]
fn kaiser_default_and_limits_are_finite_on_both_clocks() {
    for clock in [102_400_000, 204_800_000] {
        for beta in [0., DEFAULT_KAISER_BETA, MAX_KAISER_BETA] {
            let plan = SpectrumPlan::new(
                clock,
                SpectrumSettings {
                    window: Kaiser,
                    window_parameters: Some(WindowParameters { beta }),
                    ..Default::default()
                },
            )
            .unwrap();
            assert!((plan.enbw_hz - f64::from(DEFAULT_RBW_HZ)).abs() < 10.);
            if beta == 0. {
                assert_eq!(plan.calibration.coherent_gain, 1.);
            }
        }
    }
}
