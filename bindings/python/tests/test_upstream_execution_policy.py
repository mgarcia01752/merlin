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
MAX_UNSIGNED_BITS = (1 << 64) - 1
IDEAL_50 = ROOT / "examples/workbench/upstream/ideal-50khz/workbench.merlin.json"


class UpstreamExecutionPolicyTests(unittest.TestCase):
    """Check exact upstream payload allocation, persistence and bounded execution."""
    def test_plan_execution_roundtrip_and_original_measurement_association(self) -> None:
        """Round-trip the execution plan together with its measurement association."""
        # Existing WB settings supply the exact finite options and observation shape.
        template = ROOT / "examples/workbench/upstream/ideal-50khz/workbench.merlin.json"
        for kind, original in (("configuration", CANONICAL), ("measured", MEASURED)):
            with self.subTest(kind=kind):
                wire = json.loads(template.read_bytes())
                wire["contents"]["input"] = {"kind": kind, "document": original.read_bytes().decode("utf-8")}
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

    def test_reported_million_bit_request_recovers_after_an_oversized_draft(self) -> None:
        """Recover one million requested bits after rejecting an oversized draft."""
        saved = ROOT / "examples/workbench/upstream/ideal-50khz/workbench.merlin.json"
        session = Project.from_file(str(saved)).upstream_simulation()
        with self.assertRaises(upstream.ApiError):
            session.set_execution_policy(payload_policy(MAX_UNSIGNED_BITS, "bits"))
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

    def test_extended_payload_executes_the_full_plan_and_retains_bounded_detail(self) -> None:
        """Run the complete extended payload while retaining only bounded detail."""
        session = Project.from_file(str(IDEAL_50)).upstream_simulation()
        policy = payload_policy(1, "MiB")
        session.set_execution_policy(policy)
        plan = session.execution_plan(policy)
        report = session.run()
        verified = report.verification()
        self.assertTrue(verified["reference_recovered"])
        self.assertEqual(verified["compared_source_bits"], policy["requested_bits"])
        self.assertEqual(verified["bit_errors"], 0)
        self.assertEqual(verified["completed_grants"], plan["grants"])
        self.assertEqual(report.fec_summary()["completed_words"], plan["codewords"])
        wire = json.loads(report.to_json())
        limit = wire["streamed_grants"]["retained_grant_limit"]
        self.assertEqual(len(wire["grants"]), limit)
        self.assertLess(limit, verified["completed_grants"])

    def test_hundred_mib_saved_project_and_precancel_cover_the_full_schedule(self) -> None:
        """Preserve a hundred-MiB plan through save and precancellation."""
        contents = json.loads(IDEAL_50.read_bytes())
        policy = payload_policy(100, "MiB")
        contents["contents"]["options"]["execution_policy"] = policy
        project = Project.from_bytes(json.dumps(contents).encode())
        restored = Project.from_bytes(project.to_json().encode()).upstream_simulation()
        self.assertEqual(restored.options().execution_policy, policy)
        plan = restored.execution_plan(policy)
        # The saved ideal 50 kHz grant carries 1,976 meaningful bits.
        bits_per_grant = 1976
        self.assertEqual(plan["grants"], -(-policy["requested_bits"] // bits_per_grant))
        control = upstream.RunControl()
        control.cancel()
        report = restored.run_with_control(control)
        verified = report.verification()
        self.assertEqual(verified["compared_source_bits"], 0)
        self.assertEqual(verified["not_started_grants"], plan["grants"])
        self.assertEqual(verified["planned_source_bits"], policy["requested_bits"])
        serialized = json.loads(report.to_json())
        self.assertLess(len(serialized["not_started_grants"]), plan["grants"])

    def test_basic_project_session_roundtrip_and_atomic_failed_policy(self) -> None:
        """Reject an invalid policy without replacing the restored Basic project."""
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
            restored.set_execution_policy(payload_policy(MAX_UNSIGNED_BITS, "bits"))
        with self.assertRaises(ValueError):
            restored.set_execution_policy({"mode": "payload", "requested_bits": True})
        self.assertEqual(restored.options().execution_policy, intent)
        restored.set_execution_policy(ALLOCATION)
        saved = json.loads(Project.from_upstream_basic(restored).to_json())
        self.assertNotIn("execution_policy", saved["contents"]["options"])
        self.assertEqual(restored.options().execution_policy, ALLOCATION)


if __name__ == "__main__":
    unittest.main()
