# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed native comparison API against unmodified independent receiver reports."""
import inspect
import unittest

from merlin.types import (
    HistoryByteLimit, HistoryRunLimit, RunToken, SessionId,
    ExecutionProgress, IucCarrierPerformance, IucFecStatistics, IucHistoryComparison,
    IucHistoryEntry, IucPerformanceSnapshot, VerificationSnapshot,
)

from merlin import upstream
from test_upstream_iuc_performance import ideal_simulation
from test_upstream_recovery_views import configured


class HistoricalReceiverResults(unittest.TestCase):
    """Verify that typed snapshots preserve native values, ownership and error behavior."""

    def test_installed_public_help_and_native_shapes(self) -> None:
        """Compare declared keys with real records and check help at their runtime owner."""
        history = upstream.IucPerformanceHistory()
        report = ideal_simulation(25).run()
        history.add(7, 9, report)  # type: ignore[arg-type]  # Legacy untyped callers pass ordinary integers.
        comparison = history.compare(history.entries())
        entry = history.entry(*history.entries()[0])
        view = entry["performance"]
        for record, expected in (
            (comparison, IucHistoryComparison), (entry, IucHistoryEntry),
            (view, IucPerformanceSnapshot), (entry["execution"], ExecutionProgress),
            (view["carriers"][0], IucCarrierPerformance), (view["fec"], IucFecStatistics),
            (view["verification"], VerificationSnapshot),
        ):
            self.assertEqual(set(record), expected.__required_keys__)
        self.assertIsInstance(entry["configuration_digest"], list)
        self.assertEqual(len(entry["configuration_digest"]), 32)
        self.assertTrue(all(type(octet) is int and 0 <= octet < 256 for octet in entry["configuration_digest"]))
        for member in ("add", "entry", "entries", "compare", "remove", "clear", "retained_bytes"):
            self.assertTrue(getattr(type(history), member).__doc__.strip())
        self.assertIn("max_bytes", inspect.getdoc(type(history)) or "")
        help_text = inspect.getdoc(history.entry) or ""
        for term in ("session_id", "run_token", "owned", "ApiError"):
            self.assertIn(term, help_text)
        self.assertIn("reserved entry slots", inspect.getdoc(type(history).retained_bytes) or "")
        with self.assertRaises(upstream.ApiError):
            upstream.IucPerformanceHistory(max_bytes=HistoryByteLimit(1))

    def test_native_rows_are_immutable_and_mismatched_grids_cannot_overlay(self) -> None:
        """Mutating a returned copy preserves native measurements across compatible and mixed grids."""
        session = ideal_simulation(50)
        collection = upstream.IucPerformanceHistory(max_runs=HistoryRunLimit(3))
        empty_size = collection.retained_bytes
        first = session.run()
        original = first.iuc_performance()
        collection.add(SessionId(1), RunToken(1), first)
        del first
        collection.add(SessionId(1), RunToken(2), session.run())
        keys = collection.entries()
        self.assertEqual(keys, [(1, 1), (1, 2)])
        same = collection.compare(keys)
        self.assertEqual(same["classification"], "compatible")
        self.assertEqual(same["runs"][0]["performance"], original)
        same["runs"][0]["performance"]["carriers"].clear()
        self.assertEqual(collection.compare([keys[0]])["runs"][0]["performance"], original)
        other = ideal_simulation(25).run()
        collection.add(SessionId(2), RunToken(1), other)
        mixed = collection.compare(collection.entries())
        self.assertEqual(mixed["classification"], "incompatible")
        self.assertEqual(mixed["runs"], [])
        self.assertTrue(mixed["reasons"])
        with self.assertRaises(upstream.ApiError):
            collection.add(SessionId(2), RunToken(2), other)
        self.assertTrue(collection.remove(SessionId(2), RunToken(1)))
        self.assertFalse(collection.remove(SessionId(2), RunToken(1)))
        self.assertGreater(collection.retained_bytes, empty_size)
        collection.clear()
        self.assertEqual(collection.entries(), [])
        self.assertEqual(collection.retained_bytes, empty_size)
        with self.assertRaises(upstream.ApiError):
            collection.compare(keys)

    def test_baseband_result_can_be_inspected_without_creating_an_rf_overlay(self) -> None:
        """Inspect a baseband result by key and preserve the original unknown-run exception."""
        report = configured().run()
        original = report.iuc_performance()
        self.assertTrue(all(row["frequency_hz"] is None for row in original["carriers"]))
        history = upstream.IucPerformanceHistory()
        history.add(SessionId(7), RunToken(1), report)
        del report
        self.assertEqual(history.entry(SessionId(7), RunToken(1))["performance"], original)
        self.assertEqual(history.compare(history.entries())["classification"], "incompatible")
        history.clear()
        with self.assertRaises(upstream.ApiError) as missing:
            history.entry(SessionId(7), RunToken(1))
        self.assertEqual(missing.exception.field, "iuc_history.unknown_run")
