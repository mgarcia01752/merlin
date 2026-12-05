# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed wheel admission of independently executable, exact Workbench documents."""
from __future__ import annotations
from merlin.types import JsonValue
import hashlib
import json
import tempfile
import unittest
from pathlib import Path

from merlin.common import CombinedProject, Project, SpectrumWindow
from merlin import downstream, upstream

ROOT = Path(__file__).resolve().parents[3] / "examples/workbench"
PAIR = ROOT / "combined/ds-us-full-workbench.merlin.json"
DS = ROOT / "downstream/single/payload-1500-bytes.merlin.json"
US = ROOT / "upstream/full-width-iuc-performance/50khz/master.merlin.json"


class CombinedProjectTests(unittest.TestCase):
    """Check independent project ownership and execution through the combined envelope."""
    def test_originals_identity_and_directional_ownership(self) -> None:
        """Preserve each direction's original project bytes in the combined envelope."""
        pair = CombinedProject.from_file(str(PAIR))
        original_ds, original_us = DS.read_bytes(), US.read_bytes()
        self.assertEqual(pair.downstream.original_document, original_ds)
        self.assertEqual(pair.upstream.original_document, original_us)
        self.assertEqual(pair.identity, hashlib.sha256(hashlib.sha256(original_ds).digest()
                         + hashlib.sha256(original_us).digest()).hexdigest())
        cloned = CombinedProject.from_bytes(pair.to_json().encode())
        self.assertEqual(cloned.info, Project.collection_info([pair.downstream, pair.upstream]))
        self.assertEqual(cloned.identity, CombinedProject(pair.downstream, pair.upstream).identity)
        with self.assertRaises(downstream.ApiError):
            CombinedProject(pair.upstream, pair.downstream)
        with self.assertRaises(downstream.ApiError):
            Project.from_bytes(PAIR.read_bytes())
        with self.assertRaises(downstream.ApiError):
            CombinedProject.from_bytes(b"{}")

    def test_spectrum_settings_roundtrip_independently(self) -> None:
        """Restore the independent spectrum settings after serializing both directions."""
        pair = CombinedProject.from_file(str(PAIR))
        self.assertEqual(pair.downstream.spectrum_analyzer, {"window": "hann"})
        self.assertEqual(pair.upstream.spectrum_analyzer, {"window": "hann"})
        ds = pair.downstream.with_spectrum_analyzer(SpectrumWindow.BLACKMAN_HARRIS)
        us = pair.upstream.with_spectrum_analyzer(SpectrumWindow.KAISER, rbw_hz=60_000, beta=12.5)
        saved = CombinedProject.from_bytes(CombinedProject(ds, us).to_json().encode())
        self.assertEqual(saved.downstream.spectrum_analyzer, {"window": "blackman_harris"})
        self.assertEqual(saved.upstream.spectrum_analyzer, {
            "window": "kaiser", "rbw_hz": 60_000, "window_parameters": {"beta": 12.5}})
        with self.assertRaises(ValueError):
            us.with_spectrum_analyzer("hann", beta=12.5)
        self.assertEqual(pair.upstream.original_document, US.read_bytes())

    def test_independent_receiver_results(self) -> None:
        """Run each restored direction and verify its own receiver outcome."""
        pair = CombinedProject.from_file(str(PAIR))
        plan = pair.downstream.downstream_plan()
        us = pair.upstream.upstream_simulation()
        del pair
        report = plan.request(0).run().report()
        self.assertEqual(report["summary"]["comparison"]["bits_tested"], 1500 * 8)
        performance = us.run().iuc_performance(0, 1)
        self.assertEqual(performance["iuc"], 9)
        self.assertEqual(performance["verification"]["compared_source_bits"], 1024 * 1024 * 8)
        self.assertEqual(performance["verification"]["bit_errors"], 185777)
        self.assertEqual(performance["fec"]["ufec"], 648)

    def test_corrupted_downstream_capture_and_invalid_upstream_input(self) -> None:
        """Reject damage to either direction's embedded project."""
        for name in ("downstream", "upstream"):
            wire = json.loads(PAIR.read_bytes())
            member = json.loads(wire["projects"][name])
            if name == "upstream":
                member["contents"]["input"]["document"] = "{}"
            else:
                source = member["contents"]["workbench"] if "contents" in member else wire["projects"][name]
                editor = json.loads(source)
                def damage(node: JsonValue) -> bool:
                    """Corrupt one embedded digest while leaving the surrounding project structure intact."""
                    if isinstance(node, dict):
                        if "sha256" in node:
                            node["sha256"] = "0" * 64
                            return True
                        return any(damage(value) for value in node.values())
                    return isinstance(node, list) and any(damage(value) for value in node)
                self.assertTrue(damage(editor))
                if "contents" in member:
                    member["contents"]["workbench"] = json.dumps(editor)
                else:
                    member = editor
            wire["projects"][name] = json.dumps(member)
            with self.assertRaises((downstream.ApiError, upstream.ApiError)) as caught:
                CombinedProject.from_bytes(json.dumps(wire).encode())
            self.assertTrue(hasattr(caught.exception, "code"))

    def test_sparse_combined_file_overflow(self) -> None:
        """Reject an oversized sparse project before loading its contents."""
        maximum_bytes = 288 * 1024 * 1024
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "oversized.merlin.json"
            with path.open("wb") as handle:
                handle.truncate(maximum_bytes + 1)
            with self.assertRaises(downstream.ApiError) as caught:
                CombinedProject.from_file(str(path))
            self.assertTrue(caught.exception.code)
