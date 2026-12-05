#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Targeted native conversions absent from the retained upstream source tests."""
import json
from typing import get_args, get_type_hints
import unittest

from merlin.common import SpectrumCalibration, SpectrumWindow
from merlin import types as records
from merlin.types import ResolutionBandwidthHz, SampleRateHz, SpectrumWindowLabel, SpectrumWindowName
import merlin.upstream as upstream
from test_upstream_experiment import configuration, us_configuration


class OperationConversions(unittest.TestCase):
    """Verify upstream operation conversions preserve their native meaning and failure states."""
    def test_owned_configuration_preview_and_actual_report_field_projections(self) -> None:
        """Inspect native copies and exact Rust-derived field/reference-plane data."""
        simulation = upstream.Simulation(upstream.ExperimentOptions(retained_points=8192, retained_taps=["TxOutput"]))
        self.assertIsNone(simulation.configuration())
        simulation.configure(configuration())
        accepted = simulation.configuration()
        preview = simulation.preview()
        self.assertEqual(preview.source_bits, json.loads(preview.to_json())['source_bits'])
        report = simulation.run()
        native = json.loads(report.to_json())
        self.assertEqual(report.generated_source_bits, native['generated_source_bits'])
        self.assertEqual(report.generated_source_bits, preview.source_bits)
        spectrum = report.spectrum('TxOutput', 50)
        snapshot = json.loads(spectrum.to_json())
        self.assertEqual(spectrum.first_sample, snapshot['first_sample'])
        self.assertEqual(spectrum.frequency_hz, snapshot['frequency_hz'])
        self.assertEqual(spectrum.frequency_hz[0], -51_200_000.0)
        self.assertEqual(spectrum.frequency_hz[1024], 0.0)
        for rbw in (30_000, 60_000):
            acquired = json.loads(report.windowed_spectrum("TxOutput", rbw).to_json())
            self.assertEqual(acquired["first_sample"], spectrum.first_sample)
            self.assertEqual(acquired["analysis_window"], "Hann")
            self.assertAlmostEqual(acquired["acquisition"]["achieved_rbw_hz"], rbw, places=6)
        for window in ("Hamming", "Blackman", "Rectangular"):
            acquired = json.loads(report.windowed_spectrum("TxOutput", 60_000, window).to_json())
            self.assertEqual(acquired["analysis_window"], window)
            self.assertAlmostEqual(acquired["acquisition"]["achieved_rbw_hz"], 60_000, delta=30)
        bandwidth = ResolutionBandwidthHz(120_000)
        self.assertEqual({window.value for window in SpectrumWindow}, set(get_args(SpectrumWindowName)))
        reported_labels = set()
        for window in SpectrumWindow:
            beta = 12 if window is SpectrumWindow.KAISER else None
            acquired = json.loads(report.windowed_spectrum("TxOutput", bandwidth, window, beta).to_json())
            reported_labels.add(acquired["analysis_window"])
            self.assertEqual(acquired["acquisition"]["settings"]["window"], window.value)
            if beta is not None:
                self.assertEqual(acquired["acquisition"]["settings"]["window_parameters"]["beta"], beta)
            native_cal = SpectrumCalibration(SampleRateHz(acquired["sample_rate_hz"]),
                                             rbw_hz=bandwidth, window=window, beta=beta)
            self.assertEqual(native_cal.properties, acquired["acquisition"]["calibration"])
            unit = native_cal.levels(1 / native_cal.properties["effective_noise_bandwidth_hz"])
            self.assertAlmostEqual(unit["tone_amplitude"],1)
            legacy = SpectrumCalibration(acquired["sample_rate_hz"], rbw_hz=120_000,
                                         window=window.value, beta=beta)
            self.assertEqual(legacy.properties, native_cal.properties)
        self.assertEqual(reported_labels, set(get_args(SpectrumWindowLabel)))
        with self.assertRaises(ValueError):
            report.windowed_spectrum("TxOutput",30_000,"hann",8.6)
        self.assertEqual(snapshot["analysis_window"], "rectangular")
        del simulation
        another = upstream.Simulation()
        another.configure(accepted)
        self.assertEqual(another.preview().source_bits, preview.source_bits)

    def test_calibration_help_defaults_and_required_clock(self) -> None:
        """Verify installed help, native defaults and the required sample clock."""
        clock = SampleRateHz(102_400_000)
        self.assertIn("samples per second", SpectrumCalibration.__doc__ or "")
        explicit = SpectrumCalibration(clock, rbw_hz=ResolutionBandwidthHz(30_000),
                                       window=SpectrumWindow.HANN)
        self.assertEqual(SpectrumCalibration(clock, rbw_hz=None).properties, explicit.properties)
        with self.assertRaises(TypeError):
            SpectrumCalibration(None)  # type: ignore[arg-type]

    def test_installed_directional_records_share_sample_clock_type(self) -> None:
        """Preserve the sample clock's identity in every native report that publishes it."""
        for record in (records.ReceiverEstimateSnapshot, records.PeriodicImpulse,
                       records.ConfiguredResponseSnapshot, records.DurationTiming,
                       records.SymbolWindow, records.TransmitterSpectrum,
                       records.ChannelSpectrum, records.WaveformProbeGrid):
            with self.subTest(record=record.__name__):
                self.assertIs(get_type_hints(record)["sample_rate_hz"], SampleRateHz)

    def test_normalized_bank_generation_and_initialize_event_through_rust(self) -> None:
        """Retain phase-only normalization and distinguish initialization from multiplication."""
        config = us_configuration()
        raw = [(0.0, 0.0)] * 2 + [(0.0, 2.0)] * 2046
        bank = upstream.PreEqBank.normalized(config, raw, 2)
        self.assertEqual(bank.generation, 2)
        self.assertEqual(bank.coefficients()[:3], [(0.0, 0.0), (0.0, 0.0), (0.0, 1.0)])
        event = upstream.PreEqEvent.initialize(3, 6, 2, 10, [(128, (-1.0, 0.0))])
        playback = upstream.PreEqPlayback(config, 2, bank, [event], [upstream.ProbeReference(10, 2)])
        self.assertEqual(playback.coefficients(0)[128], (0.0, 1.0))
        self.assertEqual(playback.coefficients(6)[128], (-1.0, 0.0))
        self.assertEqual(playback.coefficients(6)[129], (0.0, 1.0))
        with self.assertRaises(upstream.ApiError) as invalid:
            upstream.PreEqBank.normalized(config, raw, 0)
        self.assertEqual(invalid.exception.code, upstream.ErrorCode.InvalidInput)
        self.assertEqual(bank.generation, 2)
