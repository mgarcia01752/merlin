# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise benchmark resume integrity and decoder counter checks without a simulation build."""
import json
import math
import tempfile
import unittest
from pathlib import Path

from fec_benchmark.checkpoints import Counts, identity, load_checkpoint, publish, verify_counts
from fec_benchmark.comparison import compare_grid
from fec_benchmark.statistics_report import aggregate


class CheckpointTests(unittest.TestCase):
    """Distinguish completed simulation evidence from invalid, incomplete or unrelated results."""

    def test_immutable_and_verified_resume(self) -> None:
        """Reject changed seeds, altered observations and attempts to overwrite completed evidence."""
        inputs = {"seed": 41}
        key = identity(inputs)
        result = {"status": "Completed", "errors": 0}
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "point.json"
            self.assertFalse(load_checkpoint(path, key))
            publish(path, {"inputs": inputs, "key": key, "result": result, "result_digest": identity(result)})
            self.assertTrue(load_checkpoint(path, key))
            with self.assertRaises(FileExistsError):
                publish(path, {})
            with self.assertRaises(ValueError):
                load_checkpoint(path, identity({"seed": 42}))
            altered = json.loads(path.read_bytes())
            altered["result"]["errors"] = 1
            path.write_text(json.dumps(altered), encoding="utf-8")
            with self.assertRaises(ValueError):
                load_checkpoint(path, key)

    def test_partial_never_resumes_as_complete(self) -> None:
        """Retain failure, timeout and cancellation evidence while refusing to treat it as complete."""
        inputs = {"seed": 1}
        key = identity(inputs)
        with tempfile.TemporaryDirectory() as directory:
            for status in ("Cancelled", "TimeLimit", "Failed"):
                path = Path(directory) / status
                result = {"status": status}
                publish(path, {"inputs": inputs, "key": key, "result": result, "result_digest": identity(result)})
                with self.assertRaisesRegex(ValueError, "Incomplete"):
                    load_checkpoint(path, key)

    def test_independent_denominators(self) -> None:
        """Detect fabricated BER, broken codeword categories and zero-denominator claims."""
        counts = Counts(status="complete", compared_bits=4, bit_errors=1, ber=0.25, total_cw=1,
                        clean_cw=0, ccw=0, ufec=1, iterations_histogram=[0, 1], observed_mer_db=None,
                        transmitted_bits=4, coding_padding_bits=4, other_overhead_bits=4)
        verify_counts(counts, 4)
        counts["ber"] = 0.125
        with self.assertRaises(ValueError):
            verify_counts(counts, 4)
        counts.update(compared_bits=0, bit_errors=0, ber=None)
        verify_counts(counts, 4)
        counts["ber"] = 0.0
        with self.assertRaises(ValueError):
            verify_counts(counts, 4)
        counts["total_cw"] = 2
        with self.assertRaisesRegex(ValueError, "categories"):
            verify_counts(counts, 4)


class SamplingTests(unittest.TestCase):
    """Keep correlated bits, codewords and independent run outcomes distinct."""

    def test_zero_bounds_and_missing_acquisition(self) -> None:
        """Zero observations cannot imply impossible failure, and missing BER is not zero."""
        good = {"seed": "1", "requested_bits": "7", "compared_bits": "7", "bit_errors": "0",
                "clean_cw": "1", "ccw": "0", "ufec": "0", "total_cw": "1",
                "iterations": "0=1", "ldpc_failures": "0"}
        failed = dict(good, seed="2", compared_bits="0", clean_cw="0", total_cw="0", iterations="")
        self.assertAlmostEqual(aggregate([good])["zero_failure_upper"], 0.95)
        self.assertIsNone(aggregate([failed])["ber"])
        mixed = aggregate([good, failed])
        self.assertEqual((mixed["failed_runs"], mixed["no_comparison"], mixed["ber"]), (1, 1, 0.0))
        self.assertAlmostEqual(mixed["wilson_low"], 0.0945312, places=6)
        with self.assertRaisesRegex(ValueError, "Repeated"):
            aggregate([good, good])

    def test_pooled_denominators_and_iteration_quantiles(self) -> None:
        """Count words by histogram multiplicity and pool errors over actual compared bits."""
        row = {"seed": "1", "requested_bits": "15", "compared_bits": "15", "bit_errors": "0",
               "clean_cw": "9", "ccw": "1", "ufec": "0", "total_cw": "10",
               "iterations": "0=9 50=1", "ldpc_failures": "0"}
        summary = aggregate([row, dict(row, seed="2", compared_bits="5", bit_errors="1")])
        self.assertEqual(summary["ber"], 0.05)
        self.assertEqual((summary["median"], summary["p95"], summary["mean"]), (0, 50, 5))
        with self.assertRaisesRegex(ValueError, "Histogram"):
            aggregate([dict(row, iterations="0=1")])


class GridTests(unittest.TestCase):
    """Exercise the Windows ripple mismatch without loading a native extension."""

    def test_ripple_target_diagnostic(self) -> None:
        """Identify the first differing carrier even at one binary64 step."""
        expected = [[410225000, 41.80052074684983, 10, "data"]]
        actual = [(410225000, 41.800520746849834, 10, "data")]
        self.assertNotEqual(identity(expected), identity(actual))
        with self.assertRaisesRegex(ValueError, "410225000.*target_db.*absolute=.*relative=.*exact"):
            compare_grid(expected, actual, "upstream-ripple16", {})
        compare_grid(expected, actual, "downstream-ripple16", {})
        for row in ((410225000, math.nextafter(actual[0][1], math.inf), 10, "data"),
                    (410225000, math.nan, 10, "data"), (410225000, None, 10, "data"),
                    (410225001, actual[0][1], 10, "data"), (410225000, actual[0][1], 8, "data"),
                    (410225000, actual[0][1], 10, "pilot")):
            with self.assertRaises(ValueError):
                compare_grid(expected, [row], "downstream-ripple16", {})

    def test_only_tapered_notch_targets(self) -> None:
        """Reject drift outside the cosine edge or in another experiment."""
        notch = {"center_hz": 500000000, "bandwidth_hz": 32000000, "edge_hz": 4000000}
        for key in ("downstream-notch15", "downstream-protected", "downstream-regions-notch"):
            compare_grid([[486525000, 24.494383751726442, 10, "data"]], [[486525000, 24.49438375172644, 10, "data"]], key, notch)
        for frequency in (480000000, 500000000, 512000000):
            with self.assertRaises(ValueError):
                compare_grid([[frequency, 35.0, 10, "data"]], [[frequency, math.nextafter(35.0, 0), 10, "data"]],
                             "downstream-notch15", notch)
