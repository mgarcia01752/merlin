# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Verify permanent upstream fixtures in the existing lightweight test discovery."""
import csv
import hashlib
import struct
import unittest
from pathlib import Path

FEATURES = Path(__file__).resolve().parents[2] / "docs/development/features"
DATA = FEATURES / "upstream-audit/data"


def rows(path: Path) -> list[dict[str, str]]:
    """Load a small immutable reference table."""
    with path.open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream))


class InvestigationTests(unittest.TestCase):
    """Reject drift in the original cohort or sensitivity fixture."""

    def test_historical_keys(self) -> None:
        """Require all cases, their original IDs, and matched unaffected controls."""
        archive = rows(FEATURES / "fec-benchmark/data/v1/upstream.csv")
        study = rows(DATA / "inventory.csv")
        previous = rows(FEATURES / "cpu-fec/data/differences.csv")
        self.assertEqual(len(study), 53)
        self.assertEqual([r["index"] for r in previous], [r["index"] for r in study])
        affected = {int(r["index"]) for r in study}
        for case in study:
            original = archive[int(case["index"])]
            self.assertEqual(case["trial"], original["input_digest"])
            self.assertEqual(case["expected_result"], original["result_digest"])
        controls = rows(DATA / "controls.csv")
        self.assertEqual({int(r["index"]) for r in controls}, affected)
        for row in controls:
            control = int(row["control"])
            self.assertNotIn(control, affected)
            for field in ("config_id", "seed", "requested_bits"):
                self.assertEqual(archive[int(row["index"])][field], archive[control][field])

    def test_classification_input(self) -> None:
        """Preserve the exact 700 wire inputs and both isolated outcomes."""
        words = rows(DATA / "short.csv")
        self.assertEqual([int(r["word_offset"]) for r in words], list(range(700)))
        wire = b"".join(struct.pack("<Q", int(r["fp64_bits"], 16)) for r in words)
        self.assertEqual(hashlib.sha256(wire).hexdigest(),
                         "6dcb64c339f11c4b9036c09e50e0bc42d8af452b032288f623177e9a863cfa8e")
        record, = (r for r in rows(DATA / "decoder.csv")
                   if (r["index"], r["word"], r["cap"]) == ("920", "3", "50"))
        self.assertEqual((record["archive_iterations"], record["host_iterations"]), ("50", "47"))
        self.assertEqual((record["archive_parity"], record["host_parity"]), ("false", "true"))
        self.assertEqual(record["bits"], "0")
