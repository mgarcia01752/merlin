# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed native CMTS receiver projections, lifecycle, bounds and direct Rust parity."""
import inspect
import json
import os
from pathlib import Path
import unittest

import merlin.upstream as u

from test_upstream_recovery_views import configured

ROOT = Path(__file__).resolve().parents[3]
WORKBENCH = ROOT / "examples/workbench/upstream"
SPACINGS_KHZ = (25, 50)
RUST_REFERENCE = "MERLIN_UPSTREAM_RUST_IUC_PERFORMANCE_JSON"


def ideal_simulation(spacing_khz: int) -> u.Simulation:
    """Admit the actual ideal Qt example using its original configuration document."""
    session = u.Simulation()
    session.configure_json((WORKBENCH / f"ideal-{spacing_khz}khz/configuration.json").read_bytes())
    return session


class UpstreamIucPerformanceTests(unittest.TestCase):
    """Compare per-IUC carrier windows and full-run statistics with original receiver ledgers."""
    def test_report_identity_owned_window_and_scope_match_native_ledgers(self) -> None:
        """Reconcile carrier-window records and whole-run counters with the native ledger."""
        signature = inspect.signature(u.BatchReport.iuc_performance)
        self.assertEqual(signature.parameters["first_carrier"].default, 0)
        self.assertEqual(signature.parameters["carrier_count"].default, 0)
        for spacing in SPACINGS_KHZ:
            with self.subTest(spacing_khz=spacing):
                sim = ideal_simulation(spacing)
                report = sim.run()
                self.assertTrue(report.has_iuc_performance())
                view = report.iuc_performance()
                self.assertEqual(len(view["carriers"]), view["fft_bins"])
                self.assertEqual(view["verification"], report.verification())
                self.assertEqual(view["spacing_hz"], spacing * 1000)
                identity = json.loads(report.to_json())["grants"][0]["identity"]
                self.assertEqual(view["configuration_generation"], identity["generation"])
                self.assertEqual(view["run_id"], identity["run"])
                self.assertEqual(view["first_grant_id"], identity["grant"])
                fec = view["fec"]
                self.assertEqual(fec["total_cw"], report.fec_summary()["completed_words"])
                self.assertEqual(fec["total_cw"], sum(fec[key] for key in ("clean_cw", "ccw", "ufec")))
                self.assertIsNone(view["rxmer_reference"])
                observed = next(cell for cell in view["carriers"] if cell["data_pairs"] > 0)
                first = observed["carrier"]
                window = report.iuc_performance(first, 1)
                self.assertEqual(window["carriers"], [observed])
                self.assertEqual(window["fec"], fec)
                self.assertEqual(window["verification"], view["verification"])
                with self.assertRaises(u.ApiError):
                    report.iuc_performance(view["fft_bins"], 1)
                with self.assertRaises((TypeError, OverflowError)):
                    report.iuc_performance(-1, 1)
                self.assertNotEqual(sim.run().iuc_performance(first, 1)["run_id"], view["run_id"])
                del sim
                window["carriers"].clear()
                self.assertEqual(report.iuc_performance(first, 1)["carriers"], [observed])

    def test_unobserved_run_and_destructive_channel_have_different_availability(self) -> None:
        """Distinguish absent receiver observations from observations of a failed channel."""
        sim = configured()
        control = u.RunControl()
        control.cancel()
        empty = sim.run_with_control(control)
        self.assertFalse(empty.has_iuc_performance())
        with self.assertRaises(u.ApiError) as missing:
            empty.iuc_performance()
        self.assertEqual(missing.exception.field, "iuc_performance.no_receiver_result")
        empty_channel = u.ChannelConfig(taps=[(0.0, 0.0)])
        report = configured(channel=empty_channel).run()
        self.assertTrue(report.has_iuc_performance())
        view = report.iuc_performance()
        self.assertGreater(view["fec"]["ufec"], 0)
        self.assertGreater(view["verification"]["bit_errors"], 0)
        self.assertTrue(all(cell["mer_db"] is None for cell in view["carriers"]))

    def test_changing_reference_uses_the_first_playback_symbol_of_the_run(self) -> None:
        """Freeze time-varying measurement contributions at the original playback symbol."""
        example = ROOT / "examples/cli/upstream/us-synthetic-playback.json"
        document = json.loads(example.read_bytes())
        playback = document["simulation"]["synthetic_rxmer"]
        first, following = playback["sources"]
        carrier = next(i for i, (start, end) in enumerate(zip(first["mer_db"], following["mer_db"]))
                       if start is not None and end is not None and start != end)
        for policy in ("hold", "interpolate"):
            with self.subTest(policy=policy):
                playback["policy"] = policy
                sim = u.Simulation()
                sim.configure_json(json.dumps(document).encode())
                view = sim.run().iuc_performance(carrier, 1)
                reference = view["rxmer_reference"]
                assert reference is not None
                self.assertTrue(reference["time_varying"])
                self.assertEqual(reference["policy"], policy)
                self.assertEqual(reference["playback_symbol"], 0)
                self.assertEqual(reference["contributors"], [[first["id"], 1.0]])
                self.assertEqual(reference["source_ids"], [first["id"], following["id"]])
                self.assertAlmostEqual(view["carriers"][0]["configured_rxmer_db"], first["mer_db"][carrier])

    @unittest.skipUnless(os.getenv(RUST_REFERENCE), "Separate Rust-process reports required")
    def test_full_rust_and_installed_python_results_agree_on_each_physical_carrier(self) -> None:
        """Compare every physical carrier against independent 25 and 50 kHz Rust runs."""
        references = json.loads(Path(os.environ[RUST_REFERENCE]).read_bytes())
        self.assertEqual(len(references), len(SPACINGS_KHZ))
        for spacing, reference in zip(SPACINGS_KHZ, references):
            with self.subTest(spacing_khz=spacing):
                view = ideal_simulation(spacing).run().iuc_performance()
                # Runtime and native run identifiers belong to their individual processes.
                for snapshot in (reference, view):
                    self.assertGreater(snapshot.pop("run_id"), 0)
                    self.assertGreater(snapshot.pop("configuration_generation"), 0)
                    self.assertGreaterEqual(snapshot.pop("elapsed_ms"), 0)
                self.assertEqual(view, reference)
