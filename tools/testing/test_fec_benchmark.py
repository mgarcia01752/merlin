# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise benchmark resume integrity and decoder counter checks without a simulation build."""
import json
import tempfile
import unittest
from pathlib import Path

from fec_benchmark.checkpoints import Counts, identity, load_checkpoint, publish, verify_counts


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
