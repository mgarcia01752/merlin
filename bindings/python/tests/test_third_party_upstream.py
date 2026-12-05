# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise the external client with an installed native MERLIN wheel."""
from __future__ import annotations
import json
from pathlib import Path
import runpy
import unittest

from merlin import common, upstream


ROOT = Path(__file__).resolve().parents[3]
BASIC = ROOT / "examples/api/upstream-full-width"
MEASUREMENTS = ROOT / "examples/measurements/upstream/rxmer/full-width-iuc-performance"
WORKBENCH = ROOT / "examples/workbench/upstream/full-width-iuc-performance"
EXAMPLE = runpy.run_path(str(ROOT / "examples/api/python/run_third_party_upstream.py"))
SPACINGS_KHZ = (25, 50)
ADVERTISED_IUCS = (9, 10, 11, 12, 13)
STRESS_IUC = 9
ROBUST_IUC = 13
UNADVERTISED_IUC = 14
NON_BYTE_ALIGNED_BITS = 81
PROCESS_FIELDS = {"run_id", "configuration_generation", "elapsed_ms"}


def build(spacing: int, iuc: int) -> upstream.Simulation:
    """Admit the standalone Basic/measurement inputs independently of saved UI files."""
    raster = f"{spacing}khz"
    return EXAMPLE["programmatic_session"](BASIC / raster / "basic.json", MEASUREMENTS / raster, iuc)


class ThirdPartyUpstreamTests(unittest.TestCase):
    """Exercise saved-project and programmatic upstream consumers against the same measured inputs."""
    def test_every_individual_project_and_master_admit_equivalent_programmatic_input(self) -> None:
        """Admit equivalent inputs through the saved and programmatic workflows."""
        for spacing in SPACINGS_KHZ:
            folder = WORKBENCH / f"{spacing}khz"
            for iuc in ADVERTISED_IUCS:
                with self.subTest(spacing=spacing, iuc=iuc):
                    programmed = build(spacing, iuc)
                    project = common.Project.from_file(str(folder / f"iuc-{iuc:02}.merlin.json"))
                    restored = project.upstream_simulation()
                    expected_policy = common.payload_policy(1, "MiB")
                    self.assertEqual(restored.options().execution_policy, expected_policy)
                    self.assertEqual(programmed.execution_plan(expected_policy), restored.execution_plan(expected_policy))
                    self.assertEqual(programmed.document().to_json(), restored.document().to_json())
                    self.assertEqual(programmed.receiver_observation_policy().info(),
                                     restored.receiver_observation_policy().info())
                    self.assertEqual(programmed.configured_rxmer()["readings_db"],
                                     restored.configured_rxmer()["readings_db"])
                    if iuc == STRESS_IUC:
                        master = common.Project.from_bytes((folder / "master.merlin.json").read_bytes())
                        self.assertEqual(master.upstream_simulation().document().to_json(),
                                         restored.document().to_json())

    def test_reproduced_receiver_metrics_and_original_provenance_for_both_workflows(self) -> None:
        """Compare receiver metrics and capture provenance between the two workflows."""
        for spacing, iuc in ((25, STRESS_IUC), (50, ROBUST_IUC)):
            with self.subTest(spacing=spacing, iuc=iuc):
                programmed = build(spacing, iuc)
                project_path = WORKBENCH / f"{spacing}khz" / f"iuc-{iuc:02}.merlin.json"
                restored = common.Project.from_bytes(project_path.read_bytes()).upstream_simulation()
                policy = common.payload_policy(NON_BYTE_ALIGNED_BITS, "bits")
                independent = []
                for session in (programmed, restored):
                    session.set_execution_policy(policy)
                    result = EXAMPLE["execute"](session)
                    self.assertEqual(result["execution"]["compared_bits"], NON_BYTE_ALIGNED_BITS)
                    self.assertEqual(result["performance"]["iuc"], iuc)
                    self.assertEqual(result["status"], "Completed")
                    self.assertEqual(result["performance"]["verification"], result["verification"])
                    result["performance"] = {
                        field: value for field, value in result["performance"].items()
                        if field not in PROCESS_FIELDS
                    }
                    independent.append(result)
                self.assertEqual(independent[0], independent[1])

    def test_rejection_and_precancelled_report_preserve_separate_loaded_sessions(self) -> None:
        """Keep loaded sessions independent through validation failure and precancellation."""
        path = WORKBENCH / "50khz/master.merlin.json"
        project = common.Project.from_file(str(path))
        original = project.upstream_simulation()
        second = project.upstream_simulation()
        plan = original.execution_plan(original.options().execution_policy)
        with self.assertRaises(upstream.BasicOfdmaError):
            build(50, UNADVERTISED_IUC)
        with self.assertRaises(upstream.ApiError):
            original.configure_measured_json(b"{}")
        self.assertEqual(original.execution_plan(original.options().execution_policy), plan)
        second.set_execution_policy(common.payload_policy(NON_BYTE_ALIGNED_BITS, "bits"))
        control = upstream.RunControl()
        control.cancel()
        cancelled = EXAMPLE["execute"](original, control)
        self.assertEqual(cancelled["status"], "Cancelled")
        self.assertEqual(cancelled["execution_plan"], plan)
        self.assertIsNone(cancelled["performance"])
        self.assertEqual(cancelled["verification"]["compared_source_bits"], 0)
        self.assertIsNone(cancelled["verification"]["ber"])
        self.assertFalse(cancelled["verification"]["reference_recovered"])
        self.assertEqual(second.run().compared_source_bits, NON_BYTE_ALIGNED_BITS)
        del original, second, project
        self.assertEqual(cancelled["verification"]["not_started_grants"], plan["grants"])


if __name__ == "__main__":
    unittest.main()
