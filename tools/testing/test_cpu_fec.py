# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Guard paired timings, scientific matching and measurement uncertainty."""
import json
from pathlib import Path
import tempfile
import unittest

from fec_benchmark.cpu_compare import compare, paired


class ComparisonTests(unittest.TestCase):
    """Check exact pairing including the negative warm-up ordinal."""

    def test_pairing(self) -> None:
        """Detect a changed failed hard decision even when aggregate counters match."""
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "cases"
            rows = [{"engine_name": engine, "engine": engine, "point": [50], "trial": i,
                     "wall_ns": 200 if engine == "original" else 160, "result_id": "same",
                     "probe": {"decision_id": "same"}} for engine in ["original", "new"] for i in range(-1, 10)]
            path.write_text("\n".join(map(json.dumps, rows)))
            self.assertEqual(compare(path, path, "original", "new")["[50]"]["speedup"], 1.25)
            rows[-1]["probe"] = {"decision_id": "changed"}
            path.write_text("\n".join(map(json.dumps, rows)))
            with self.assertRaisesRegex(ValueError, "Scientific"):
                compare(path, path, "original", "new")

    def test_survey(self) -> None:
        """Single observations can establish equality without establishing speedup."""
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "survey"
            rows = [{"engine_name": name, "engine": name, "point": [10], "trial": 0,
                     "wall_ns": 80, "result_id": "same", "probe": None} for name in ("a", "b")]
            path.write_text("\n".join(map(json.dumps, rows)))
            result = compare(path, path, "a", "b", survey=True)
            self.assertEqual(result["[10]"], {"matched": True, "n": 1, "baseline_ns": [80], "candidate_ns": [80]})
            with self.assertRaisesRegex(ValueError, "warm-up"):
                compare(path, path, "a", "b")

    def test_pair_count(self) -> None:
        """Reject exploratory counts and preserve unfavorable times."""
        with self.assertRaises(ValueError):
            paired([1.0]*9, [1.0]*9)
        stats = paired([100.0]*10, [110.0]*10)
        self.assertEqual(stats["ci95"], [-10, -10])
