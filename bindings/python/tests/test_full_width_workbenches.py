# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Independent admission and rejection checks for the delivered upstream receiver experiments."""
from __future__ import annotations
from merlin.types import ExecutionPlan, JsonValue
from collections.abc import Sequence
import json
from pathlib import Path
import unittest

from merlin import common, downstream, upstream


ROOT = Path(__file__).resolve().parents[3]
PROJECTS = ROOT / "examples/workbench/upstream/full-width-iuc-performance"
MEANINGFUL_BITS = 8 * 1024 * 1024
IUC_LOADING = {9: 11, 10: 10, 11: 9, 12: 8, 13: 4}
PILOT_BY_SPACING = {25: 8, 50: 1}
COMPLETE_MINISLOTS = 237
NATIVE_ERRORS = (downstream.ApiError, upstream.ApiError)


def project_path(spacing: int, iuc: int) -> Path:
    """Locate the full-width project for the selected spacing and IUC."""
    return PROJECTS / f"{spacing}khz" / f"iuc-{iuc:02}.merlin.json"


def admit(data: bytes) -> ExecutionPlan:
    """Restore the same self-contained project and preview its effective exact payload policy."""
    simulation = common.Project.from_bytes(data).upstream_simulation()
    return simulation.execution_plan(simulation.options().execution_policy)


def edited(document: dict[str, JsonValue], path: Sequence[str | int], value: JsonValue) -> None:
    """Replace one nested input and serialize a test copy while preserving the original fixture."""
    parent = document
    for key in path[:-1]:
        parent = parent[key]
    parent[path[-1]] = value


class FullWidthProjects(unittest.TestCase):
    """Restore full-width upstream projects with the chosen IUC and measurement."""
    def test_master_opens_with_same_payload_and_measurement_as_initial_iuc(self) -> None:
        """Restore the master example with the same input and payload as its initial IUC."""
        for spacing in PILOT_BY_SPACING:
            with self.subTest(spacing=spacing):
                initial = project_path(spacing, 9)
                master = initial.with_name("master.merlin.json")
                self.assertEqual(json.loads(master.read_bytes()), json.loads(initial.read_bytes()))
                project = common.Project.from_file(str(master))
                self.assertEqual(project.direction, "upstream")
                simulation = project.upstream_simulation()
                self.assertEqual(simulation.execution_plan(simulation.options().execution_policy),
                                 admit(initial.read_bytes()))

    def test_independent_restoration_of_each_selected_profile(self) -> None:
        """Restore each saved selection without inheriting another profile's state."""
        for spacing, pilot in PILOT_BY_SPACING.items():
            measurement = None
            for iuc in IUC_LOADING:
                with self.subTest(spacing=spacing, iuc=iuc):
                    source = project_path(spacing, iuc).read_bytes()
                    saved = json.loads(source)
                    contents = saved["contents"]
                    measured = json.loads(contents["input"]["document"])
                    config = measured["configuration"]
                    channel = config["presets"][0]["channel"]
                    self.assertEqual(config["simulation"]["selected_iuc"], iuc)
                    self.assertEqual(contents["options"]["execution_policy"],
                                     {"mode": "payload", "requested_bits": MEANINGFUL_BITS})
                    self.assertEqual(config["simulation"]["minislots"], list(range(COMPLETE_MINISLOTS)))
                    self.assertEqual(channel["subcarrier_spacing_khz"], spacing)
                    self.assertEqual(channel["subcarrier_zero_hz"], 81_800_000)
                    self.assertEqual({b["iuc"] for b in channel["bursts"]}, set(IUC_LOADING))
                    for burst in channel["bursts"]:
                        groups = burst["data_profile"]
                        self.assertEqual({row["pilot_pattern"] for row in groups}, {pilot})
                        self.assertEqual({row["modulation_index"] for row in groups},
                                         {IUC_LOADING[burst["iuc"]]})
                        self.assertEqual(sum(g["additional_minislots"] + 1 for g in groups),
                                         COMPLETE_MINISLOTS)
                    capture, = measured["rxmer"]
                    self.assertTrue(capture["bytes"])
                    if measurement is None:
                        measurement = capture
                    self.assertEqual(capture, measurement)
                    self.assertIsNone(measured["pre_eq_initial"])
                    self.assertFalse(measured["pre_eq_events"])
                    self.assertEqual(common.Project.from_bytes(source).direction, "upstream")
                    self.assertTrue(admit(source))

    def test_invalid_full_width_inputs_and_previous_accepted_project(self) -> None:
        """Reject an invalid full-width configuration while preserving the accepted project."""
        source = project_path(25, 9).read_bytes()
        accepted = common.Project.from_bytes(source)
        wrong_capture = json.loads(json.loads(project_path(50, 9).read_bytes())
                                   ["contents"]["input"]["document"])["rxmer"]
        configuration = ("configuration", "presets", 0, "channel")
        simulation = ("configuration", "simulation")
        data_group = configuration + ("bursts", 0, "data_profile", 0)
        cases = (
            ("unsupported schema", "project", ("schema_version",), 999),
            ("unaligned carrier zero", "measured", configuration + ("subcarrier_zero_hz",), 81_800_001),
            ("different capture spacing", "measured", ("rxmer",), wrong_capture),
            ("missing single capture", "measured", ("rxmer",), []),
            ("invalid capture signature", "measured", ("rxmer", 0, "bytes", 0), 0),
            ("unadvertised selected IUC", "measured", simulation + ("selected_iuc",), 8),
            ("unsupported modulation", "measured", data_group + ("modulation_index",), 255),
            ("wrong pilot family", "measured", data_group + ("pilot_pattern",), 1),
            ("unallocated minislot", "measured", simulation + ("minislots",), [COMPLETE_MINISLOTS]),
            ("sample budget", "project", ("contents", "options", "maximum_samples"), 1),
        )
        with self.assertRaises(NATIVE_ERRORS):
            admit(b"{")
        for case, owner, path, value in cases:
            with self.subTest(case=case):
                project = json.loads(source)
                if owner == "measured":
                    data = project["contents"]["input"]
                    measured = json.loads(data["document"])
                    edited(measured, path, value)
                    data["document"] = json.dumps(measured)
                else:
                    edited(project, path, value)
                with self.assertRaises(NATIVE_ERRORS):
                    admit(json.dumps(project).encode())
        self.assertEqual(accepted.original_document, source)
        self.assertTrue(admit(accepted.original_document))
