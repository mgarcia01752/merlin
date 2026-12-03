# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed native comparison API against unmodified independent receiver reports."""
import unittest

from merlin import upstream
from test_upstream_iuc_performance import ideal_simulation
from test_upstream_recovery_views import configured


class HistoricalReceiverResults(unittest.TestCase):
    def test_native_rows_are_immutable_and_mismatched_grids_cannot_overlay(self):
        session = ideal_simulation(50)
        collection = upstream.IucPerformanceHistory(max_runs=3)
        empty_size = collection.retained_bytes
        first = session.run()
        original = first.iuc_performance()
        collection.add(1, 1, first)
        del first
        collection.add(1, 2, session.run())
        keys = collection.entries()
        self.assertEqual(keys, [(1, 1), (1, 2)])
        same = collection.compare(keys)
        self.assertEqual(same["classification"], "compatible")
        self.assertEqual(same["runs"][0]["performance"], original)
        same["runs"][0]["performance"]["carriers"].clear()
        self.assertEqual(collection.compare([keys[0]])["runs"][0]["performance"], original)
        other = ideal_simulation(25).run()
        collection.add(2, 1, other)
        mixed = collection.compare(collection.entries())
        self.assertEqual(mixed["classification"], "incompatible")
        self.assertEqual(mixed["runs"], [])
        self.assertTrue(mixed["reasons"])
        with self.assertRaises(upstream.ApiError):
            collection.add(2, 2, other)
        self.assertTrue(collection.remove(2, 1))
        self.assertFalse(collection.remove(2, 1))
        self.assertGreater(collection.retained_bytes, empty_size)
        collection.clear()
        self.assertEqual(collection.entries(), [])
        self.assertEqual(collection.retained_bytes, empty_size)
        with self.assertRaises(upstream.ApiError):
            collection.compare(keys)

    def test_baseband_result_can_be_inspected_without_creating_an_rf_overlay(self):
        report = configured().run()
        original = report.iuc_performance()
        self.assertTrue(all(row["frequency_hz"] is None for row in original["carriers"]))
        history = upstream.IucPerformanceHistory()
        history.add(7, 1, report)
        del report
        self.assertEqual(history.entry(7, 1)["performance"], original)
        self.assertEqual(history.compare([(7, 1)])["classification"], "incompatible")
        history.clear()
        with self.assertRaises(upstream.ApiError) as missing:
            history.entry(7, 1)
        self.assertEqual(missing.exception.field, "iuc_history.unknown_run")
