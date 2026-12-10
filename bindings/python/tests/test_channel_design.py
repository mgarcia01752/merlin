# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Independent installed-wheel anchors for the downstream physical transfer designer."""
import json
from pathlib import Path
import unittest

from merlin import downstream as ds
from merlin.types import CarrierFrequencyHz, CarrierSpacingHz, PhysicalCarrierIndex


def unity() -> ds.ChannelEstimateDesign:
    """Use the physical 4K grid from the standalone Rust example."""
    return ds.ChannelEstimateDesign.unity(
        CarrierFrequencyHz(200_000_000), PhysicalCarrierIndex(0), CarrierSpacingHz(50_000), 4096)


class ChannelDesignTests(unittest.TestCase):
    """Compare native recipe, scientific, captured-source and execution contracts."""

    def test_presets_projection_and_rejection(self) -> None:
        """Verify literal echo anchors at DC and transactionally reject duplicate delays."""
        original = unity()
        self.assertEqual(original.preview()["coefficients"], [[1, 0]])
        presets = original.presets()
        self.assertEqual(len(presets), 9)
        recipe = original.recipe
        recipe["preset"] = presets[1]["id"]
        recipe["echoes"] = presets[1]["echoes"]
        design = ds.ChannelEstimateDesign.from_json(json.dumps(recipe).encode())
        report = design.preview()
        self.assertEqual(len(report["coefficients"]), 103)
        self.assertAlmostEqual(report["coefficients"][102][0], 0.1)
        dc = report["realized"][2048]
        assert dc is not None
        self.assertAlmostEqual(dc[0], 1.1)
        self.assertFalse(report["modified_from_preset"])
        self.assertEqual(design.build().settings["filter"], {"mode": "designed", "recipe": recipe})
        recipe["echoes"].extend(presets[2]["echoes"])
        self.assertTrue(ds.ChannelEstimateDesign.from_json(json.dumps(recipe).encode()).preview()["modified_from_preset"])
        recipe["echoes"].append(recipe["echoes"][0])
        with self.assertRaises(ds.ApiError):
            ds.ChannelEstimateDesign.from_json(json.dumps(recipe).encode())
        self.assertEqual(original.preview()["coefficients"], [[1, 0]])

    def test_cavity_and_group_delay(self) -> None:
        """Check the signed independent voltage vector and 5 µs round-trip spacing."""
        recipe = json.loads(unity().to_json())
        recipe["tunnel"] = {
            "line_ohms": 75, "near": {"kind": "resistance", "ohms": 50},
            "far": {"kind": "resistance", "ohms": 112.5}, "separation_metres": 599.584916,
            "velocity_factor": 0.8, "one_way_loss_db": 0,
            "maximum_round_trips": 2, "minimum_level_dbc": -100,
        }
        report = ds.ChannelEstimateDesign.from_json(json.dumps(recipe).encode()).preview()
        self.assertAlmostEqual(report["path_plan"]["paths"][1]["requested_delay_us"], 5.0)
        for index, voltage in [(0, 1.44), (1024, -0.0576), (2048, 0.002304)]:
            self.assertAlmostEqual(report["coefficients"][index][0], voltage)
        recipe.update(grid=dict(recipe["grid"], first_subcarrier_index=2047, sample_count=3),
                      tunnel=None, echoes=[{"enabled": True, "delay_us": 16 / 204.8,
                                           "phase_degrees": 0, "level_dbc": 0}])
        slope = ds.ChannelEstimateDesign.from_json(json.dumps(recipe).encode()).preview()
        delay = slope["group_delay_us"][1]
        assert delay is not None
        self.assertAlmostEqual(delay, 8 / 204.8)

    def test_captured_identity_and_round_trip(self) -> None:
        """Restore a measured recipe without losing original grid gaps or provenance."""
        folder = Path(__file__).resolve().parents[3] / "examples/measurements/downstream/single-channel"
        capture = ds.ChannelEstimate.from_file(folder / "channel_estimation.json")
        original = ds.ChannelEstimateDesign.from_capture(capture, 2048, 1024, 0.25, 1.0)
        restored = ds.ChannelEstimateDesign.from_json(original.to_json().encode())
        self.assertEqual(original.preview(capture), restored.preview(capture))
        with self.assertRaises(ds.ApiError):
            restored.preview()
