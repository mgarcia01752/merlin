# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise pre-run configured RxMER inspection through the installed native wheel."""
import json
from pathlib import Path
import unittest

from merlin import common, upstream


ROOT = Path(__file__).resolve().parents[3] / "examples"
WORKBENCHES = ROOT / "workbench/upstream"
REFERENCES = ROOT / "measurements/upstream/rxmer/full-width-iuc-performance"


class ConfiguredRxmerTests(unittest.TestCase):
    """Inspect the configured upstream measurement before starting the receiver."""
    def test_accepted_reference_matches_each_original_during_idle_inspection(self) -> None:
        """Match each idle inspection to its accepted RxMER source."""
        for spacing in ("25khz", "50khz"):
            with self.subTest(spacing=spacing):
                workbench = WORKBENCHES / "full-width-iuc-performance" / spacing / "iuc-09.merlin.json"
                simulation = common.Project.from_file(str(workbench)).upstream_simulation()
                reference = json.loads((REFERENCES / spacing / "provenance.json").read_bytes())
                header = reference["header"]
                first = header["first_active_subcarrier"]
                readings = reference["readings_db"]
                original = simulation.configured_rxmer(source_index=0)
                assert original is not None, "Expected the original measurement in the saved project"
                self.assertEqual(original["source_index"], 0)
                self.assertEqual(original["readings_db"][first:first + len(readings)], readings)
                expected_frequency = header["subcarrier_zero_hz"] + first * header["subcarrier_spacing_khz"] * 1000
                assert original["frequencies_hz"] is not None, "The fixture has an absolute frequency origin"
                self.assertEqual(original["frequencies_hz"][first], expected_frequency)
                effective = simulation.configured_rxmer()
                assert effective is not None, "Expected the admitted measurement for this channel"
                self.assertIsNone(effective["source_index"])
                self.assertEqual(effective["configuration_generation"], original["configuration_generation"])
                self.assertEqual(effective["source_ids"], original["source_ids"])
                self.assertIsNone(effective["readings_db"][first - 1])
                for actual, expected in zip(effective["readings_db"][first:first + len(readings)], readings):
                    assert actual is not None
                    self.assertAlmostEqual(actual, expected)
                with self.assertRaises(upstream.ApiError):
                    simulation.configured_rxmer(source_index=len(original["source_ids"]))
                with self.assertRaises(upstream.ApiError):
                    simulation.configured_rxmer(symbol=effective["symbol_count"])
                self.assertEqual(effective, simulation.configured_rxmer())

    def test_ideal_project_has_no_configured_input(self) -> None:
        """Report the absence of measurement input on an ideal project."""
        path = WORKBENCHES / "ideal-50khz/workbench.merlin.json"
        simulation = common.Project.from_file(str(path)).upstream_simulation()
        self.assertIsNone(simulation.configured_rxmer())
