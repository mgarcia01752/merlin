# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed high-level policy planner, saved provenance and actual upstream progress."""
import json
from pathlib import Path
import unittest

from merlin import upstream
from merlin.common import Project, payload_policy


ROOT = Path(__file__).resolve().parents[3]
CANONICAL = ROOT / "examples/cli/upstream/us-50khz.json"
MEASURED = ROOT / "examples/measurements/upstream/measured/capture-driven.json"
BASIC = ROOT / "docs/development/features/simplified-ofdma/vectors/mixed-50khz.json"
ALLOCATION = {"mode": "allocation"}


class UpstreamExecutionPolicyTests(unittest.TestCase):
    def test_plan_execution_roundtrip_and_original_measurement_association(self):
        # Existing WB settings supply the exact finite options and observation shape.
        template = ROOT / "examples/workbench/upstream/ideal-50khz/workbench.merlin.json"
        for kind, original in (("configuration", CANONICAL), ("measured", MEASURED)):
            with self.subTest(kind=kind):
                wire = json.loads(template.read_bytes())
                wire["contents"]["input"] = {"kind": kind, "document": original.read_text()}
                intent = payload_policy(7, "bits")
                wire["contents"]["options"]["execution_policy"] = intent
                project = Project.from_bytes(json.dumps(wire).encode())
                saved = json.loads(project.to_json())
                self.assertEqual(saved["contents"]["input"], wire["contents"]["input"])
                self.assertEqual(saved["contents"]["options"]["execution_policy"], intent)
                session = project.upstream_simulation()
                self.assertEqual(session.options().execution_policy, intent)
                plan = session.execution_plan(intent)
                self.assertEqual(plan["policy"], intent)
                control = upstream.RunControl()
                report = json.loads(session.run_with_control(control).to_json())
                self.assertEqual(report["planned"]["execution"], plan)
                progress = json.loads(control.progress_json())["execution"]
                self.assertEqual(report["execution"], progress)
                for field in ("requested_bits", "generated_bits", "transmitted_bits",
                              "recovered_bits", "compared_bits"):
                    self.assertEqual(progress[field], 7, field)
                self.assertEqual(progress["error_bits"], 0)
                self.assertEqual(progress["untransmitted_bits"], 0)
                self.assertEqual(progress["grants"], plan["grants"])
                self.assertTrue(report["reference_recovered"])
                if kind == "measured":
                    provenance = json.loads(report["measurement_provenance_json"])
                    self.assertEqual(bytes(provenance["original_plan_bytes"]), original.read_bytes())

    def test_reported_million_bit_request_recovers_after_an_oversized_draft(self):
        saved = ROOT / "examples/workbench/upstream/ideal-50khz/workbench.merlin.json"
        session = Project.from_file(str(saved)).upstream_simulation()
        with self.assertRaises(upstream.ApiError):
            session.set_execution_policy(payload_policy(1, "MiB"))
        self.assertEqual(session.options().execution_policy, ALLOCATION)

        # The reported request is decimal bits. The saved grant carries 1,976 meaningful bits.
        requested = 1_000_000
        policy = payload_policy(requested, "bits")
        self.assertEqual(session.execution_plan(policy)["grants"], 507)
        session.set_execution_policy(policy)
        control = upstream.RunControl()
        session.run_with_control(control)
        actual = json.loads(control.progress_json())["execution"]
        self.assertEqual(actual["requested_bits"], requested)
        self.assertEqual(actual["transmitted_bits"], requested)
        self.assertEqual(actual["compared_bits"], requested)
        self.assertEqual(actual["error_bits"], 0)
        self.assertEqual(actual["untransmitted_bits"], 0)

    def test_basic_project_session_roundtrip_and_atomic_failed_policy(self):
        session = upstream.Simulation()
        session.configure_basic(upstream.BasicOfdmaConfiguration.from_json(BASIC.read_bytes()))
        intent = payload_policy(1500, "bytes")
        session.set_execution_policy(intent)
        self.assertEqual(upstream.ExperimentOptions(execution_policy=intent).execution_policy, intent)
        self.assertEqual(session.options().execution_policy, intent)
        wire = Project.from_upstream_basic(session).to_json()
        self.assertEqual(json.loads(wire)["contents"]["input"]["basic_document"].encode(), BASIC.read_bytes())
        restored = Project.from_bytes(wire.encode()).upstream_simulation()
        self.assertEqual(restored.execution_plan(intent), session.execution_plan(intent))
        self.assertEqual(json.loads(restored.run().to_json())["execution"]["compared_bits"], 12_000)
        with self.assertRaises(upstream.ApiError):
            restored.set_execution_policy(payload_policy(1, "MiB"))
        with self.assertRaises(ValueError):
            restored.set_execution_policy({"mode": "payload", "requested_bits": True})
        self.assertEqual(restored.options().execution_policy, intent)
        restored.set_execution_policy(ALLOCATION)
        saved = json.loads(Project.from_upstream_basic(restored).to_json())
        self.assertNotIn("execution_policy", saved["contents"]["options"])
        self.assertEqual(restored.options().execution_policy, ALLOCATION)


if __name__ == "__main__":
    unittest.main()
