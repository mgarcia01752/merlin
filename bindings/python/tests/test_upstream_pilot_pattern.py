# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed native pilot viewer contracts for baseline and mixed upstream profiles."""
import inspect
import json
import os
from pathlib import Path
import unittest

import merlin.upstream as u

from test_upstream_resource_grid import (
    DATA_IUC, GRANT_ID, FRAME_SYMBOLS, FIRST_FRAME_ID, PROFILE_MINISLOT_COUNT,
    SELECTED_FRAME_INDEX, VIEWPORT_BORDER_CARRIERS, configured,
)

ROOT = Path(__file__).resolve().parents[3]
ASSIGNED_IUC = 5
IDLE_IUC = 13
OVERVIEW_BUDGET = 256
MODES = ("configured", "scheduled")


def mixed_simulation(spacing):
    """Load the maintained real Basic example into its native upstream session."""
    path = ROOT / f"examples/cli/upstream/basic-mixed-{spacing}khz.json"
    sim = u.Simulation()
    sim.configure_basic(u.BasicOfdmaConfiguration.from_json(path.read_bytes()))
    return sim


def read(simulation, iuc, mode="configured", **window):
    """Decode the owned Rust snapshot without interpreting any resource geometry."""
    return json.loads(simulation.pilot_pattern(iuc, mode, **window).to_json())


class UpstreamPilotPatternTests(unittest.TestCase):
    def test_advertised_unscheduled_iuc_is_passive_and_payload_plan_is_unchanged(self):
        for spacing in (25, 50):
            with self.subTest(spacing=spacing):
                sim = mixed_simulation(spacing)
                before = sim.resource_grid(max_cells=1, carrier_count=1).to_json()
                snapshot = sim.pilot_pattern(IDLE_IUC, symbol_count=0, max_cells=OVERVIEW_BUDGET)
                configured_view = json.loads(snapshot.to_json())
                self.assertEqual((configured_view["mode"], configured_view["iuc"]), ("configured", IDLE_IUC))
                self.assertIsNone(configured_view["absolute_frame"])
                self.assertIsNone(configured_view["grant_id"])
                self.assertIsNone(configured_view["grant_frames"])
                self.assertLessEqual(len(configured_view["cells"]), OVERVIEW_BUDGET)
                self.assertGreater(configured_view["bin_width"], 1)
                for cell in configured_view["cells"]:
                    self.assertEqual(sum(cell["counts"].values()), cell["carrier_count"])
                    if cell["carrier_count"] > 1:
                        self.assertIsNone(cell["detail"])
                with self.assertRaises(u.ApiError) as unscheduled:
                    sim.pilot_pattern(IDLE_IUC, "scheduled")
                self.assertEqual(unscheduled.exception.field, "pilot_pattern.unscheduled_iuc")
                self.assertEqual(sim.resource_grid(max_cells=1, carrier_count=1).to_json(), before)
                del sim
                self.assertEqual(json.loads(snapshot.to_json()), configured_view)

    def test_physical_location_matches_profile_frequency_and_group_for_both_modes(self):
        for spacing in (25, 50):
            sim = mixed_simulation(spacing)
            profile = json.loads(sim.inspect_profile(ASSIGNED_IUC).to_json())
            for group_index, group in enumerate(profile["groups"]):
                first = group["physical_spans"][0]["first"]
                for mode in MODES:
                    with self.subTest(spacing=spacing, group=group_index, mode=mode):
                        data = read(sim, ASSIGNED_IUC, mode, first_carrier=first, carrier_count=1)
                        cell = data["cells"][0]
                        self.assertEqual(cell["physical_carrier"], first)
                        self.assertEqual(cell["detail"]["frequency_hz"], profile["carrier_centers_hz"][first])
                        self.assertEqual(cell["detail"]["modulation_group"], group_index)
                        self.assertEqual(cell["detail"]["minislot_index"], group["first_minislot"])
                        self.assertEqual(cell["detail"]["pilot_pattern"], group["pilot_pattern"])
                        self.assertEqual(cell["detail"]["configured_data_loading"], group["modulation_index"])

    def test_typed_baseband_and_request_errors(self):
        sim, first, _ = configured()
        self.assertEqual(u.PilotPatternSnapshot.__module__, "merlin.upstream")
        self.assertEqual(inspect.signature(u.Simulation.pilot_pattern).parameters["mode"].default, "configured")
        one = read(sim, DATA_IUC, "scheduled", first_carrier=first, carrier_count=1)
        detail = one["cells"][0]["detail"]
        self.assertEqual(detail["role"], "known_pilot")
        self.assertIsNone(detail["frequency_hz"])
        self.assertEqual(detail["grant_id"], GRANT_ID)
        self.assertTrue(detail["edge"])
        self.assertEqual(one["absolute_frame"], FIRST_FRAME_ID)
        for args in ({"mode": "wrong"}, {"frame_index": 1}, {"symbol_count": FRAME_SYMBOLS, "max_cells": 1},
                     {"first_symbol": FRAME_SYMBOLS}):
            with self.subTest(args=args), self.assertRaises(u.ApiError):
                sim.pilot_pattern(DATA_IUC, **args)
        with self.assertRaises(u.ApiError):
            u.Simulation().pilot_pattern(DATA_IUC)

    @unittest.skipUnless(os.environ.get("MERLIN_UPSTREAM_RUST_RESOURCE_GRID_JSON"),
                         "Direct Rust grid reference required")
    def test_scheduled_pilots_match_separate_rust_resource_plan_for_each_coordinate(self):
        reference_path = Path(os.environ["MERLIN_UPSTREAM_RUST_RESOURCE_GRID_JSON"])
        refs = json.loads(reference_path.read_bytes())
        for spacing, reference in zip((50, 25), refs, strict=True):
            with self.subTest(spacing=spacing):
                sim, first, width = configured(spacing)
                view = read(sim, DATA_IUC, "scheduled", frame_index=SELECTED_FRAME_INDEX,
                            first_carrier=first - VIEWPORT_BORDER_CARRIERS, symbol_count=0,
                            carrier_count=width * PROFILE_MINISLOT_COUNT + 2 * VIEWPORT_BORDER_CARRIERS)
                legacy = reference["grid"]
                self.assertEqual(view["absolute_frame"], legacy["absolute_frame"])
                self.assertEqual(view["iuc"], legacy["iuc"])
                for actual, expected in zip(view["cells"], legacy["cells"], strict=True):
                    detail = actual["detail"]
                    for name in ("frame_symbol", "physical_carrier"):
                        self.assertEqual(actual[name], expected[name])
                    for name in ("role", "minislot_index", "pilot_pattern", "configured_data_loading"):
                        self.assertEqual(detail[name], expected[name])
                    self.assertEqual(detail["grant_id"], legacy["grant_id"] if expected["grant_selected"] else None)
