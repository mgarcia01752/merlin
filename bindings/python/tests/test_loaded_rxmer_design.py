# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise loaded-source editing and project reopening with the installed native wheel."""
import hashlib
import json
from pathlib import Path
import unittest

from merlin import common, upstream


PROJECTS = Path(__file__).resolve().parents[3] / "examples/workbench/upstream"
FIRST_CENTER_HZ = 85_600_000
EDITED_DB = 37.25
# One small payload fits the full-width example's existing grant geometry.
RUN_PAYLOAD_BYTES = 1_500


class LoadedRxmerDesignTests(unittest.TestCase):
    """Edit a loaded upstream RxMER source while preserving its original grid."""
    def test_synthetic_source_edit_preserves_other_input_missing_bins_and_playback(self) -> None:
        """Edit one synthetic capture while preserving siblings, holes and playback order."""
        fixture = PROJECTS.parents[1] / "cli/upstream/us-synthetic-playback.json"
        original = fixture.read_bytes()
        document = upstream.ConfigurationDocument.from_json(original)
        expected = json.loads(document.to_json())
        first, selected = expected["simulation"]["synthetic_rxmer"]["sources"]
        readings = selected["mer_db"]
        carrier = next(index for index, db in enumerate(readings) if db is not None)
        self.assertIn(None, readings)
        api = upstream.SyntheticRxmerCapture
        draft = json.loads(api.configuration_source_design(document, selected["id"]))
        self.assertEqual(draft["request"]["values"]["readings_db"], readings)
        # A native synthetic input retains precision beyond the quarter-dB wire format.
        edited_db = 36.12345
        draft["request"]["values"]["readings_db"][carrier] = edited_db
        encoded = json.dumps(draft)
        preview = api.source_design_readings(encoded)
        edited = api.apply_to_configuration_source(document, selected["id"], encoded)
        self.assertEqual(json.loads(document.to_json()), expected)
        readings[carrier] = edited_db
        self.assertEqual(preview, readings)
        self.assertEqual(json.loads(edited.to_json()), expected)
        self.assertEqual(edited.original_bytes(), original)
        with self.assertRaises(upstream.ApiError):
            api.apply_to_configuration_source(edited, selected["id"], encoded)
        with self.assertRaises(upstream.ApiError):
            api.apply_to_configuration_source(document, first["id"], encoded)

    def test_edit_preview_apply_and_restore(self) -> None:
        """Restore the accepted designer changes from the saved project."""
        for spacing in ("25khz", "50khz"):
            with self.subTest(spacing=spacing):
                path = PROJECTS / "full-width-iuc-performance" / spacing / "iuc-09.merlin.json"
                workbench = json.loads(path.read_bytes())
                original = workbench["contents"]["input"]["document"]
                wire = json.loads(original)["rxmer"][0]
                source_id = wire["id"]
                measured = upstream.MeasuredExperiment.from_json(original.encode())
                design = json.loads(measured.rxmer_source_design(source_id))
                readings = design["request"]["values"]["readings_db"]
                self.assertEqual(design["source"]["baseline_sha256"],
                                 hashlib.sha256(bytes(wire["bytes"])).hexdigest())
                design["recipe"]["edits"] = [{"scope": {"mode": "all"}, "first_hz": FIRST_CENTER_HZ,
                                              "last_hz": FIRST_CENTER_HZ, "value_db": EDITED_DB}]
                encoded = json.dumps(design)
                expected = [EDITED_DB, *readings[1:]]
                self.assertEqual(upstream.SyntheticRxmerCapture.source_design_readings(encoded), expected)
                derived = measured.with_rxmer_source_design(source_id, encoded)
                persisted = derived.to_json()
                self.assertEqual(json.loads(persisted)["original_document"], original)
                self.assertEqual(json.loads(measured.rxmer_source_design(source_id))["request"]["values"]["readings_db"], readings)
                with self.assertRaises(upstream.ApiError):
                    derived.with_rxmer_source_design(source_id, encoded)
                workbench["contents"]["input"]["document"] = persisted
                simulation = common.Project.from_bytes(json.dumps(workbench).encode()).upstream_simulation()
                current = simulation.configured_rxmer(source_index=0)
                first = design["request"]["first_active_subcarrier"]
                self.assertEqual(current["readings_db"][first:first + len(readings)], expected)
                policy = common.payload_policy(RUN_PAYLOAD_BYTES, "bytes")
                simulation.set_execution_policy(policy)
                report = simulation.run()
                self.assertEqual(report.status, "Completed")
                self.assertEqual(report.compared_source_bits, policy["requested_bits"])
                observation = report.iuc_performance(first, 1)["carriers"][0]
                self.assertEqual(observation["frequency_hz"], FIRST_CENTER_HZ)
                self.assertEqual(observation["configured_rxmer_db"], EDITED_DB)
                restored = upstream.MeasuredExperiment.from_json(persisted.encode())
                next_edit = json.loads(restored.rxmer_source_design(source_id))
                self.assertEqual(next_edit["request"]["values"]["readings_db"], expected)
                self.assertFalse(next_edit["recipe"].get("edits"))
