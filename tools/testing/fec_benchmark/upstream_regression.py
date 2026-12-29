# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Replay immutable upstream expectations or verify a named investigation fingerprint."""

from __future__ import annotations

import argparse
import csv
import json
import os
from pathlib import Path

import replay
from checkpoints import digest, identity, verify_counts
from native_points import Direction, NoiseSeed, Point, QamOrder, RxmerDb
from statistics_report import Trial

DATA = replay.BASE.parents[2] / "upstream-audit/data"
FAST = (920, 10, 0, 784, 868, 922, 38)


def records(name: str) -> list[dict[str, str]]:
    """Load a checked-in observation table."""
    with (DATA / name).open(encoding="utf-8") as stream:
        return list(csv.DictReader(stream))


def selection(extended: bool) -> list[int]:
    """Select every historical discrepancy and its unique level-only controls."""
    affected = {int(row["index"]) for row in records("inventory.csv")}
    controls = {int(row["control"]) for row in records("controls.csv")}
    if len(affected) != 53 or len(controls) != 12 or affected & controls:
        raise ValueError("Changed investigation cohort")
    return sorted(affected | controls) if extended else list(FAST)


def point(row: Trial) -> Point:
    """Keep original spacing, constellation, configured level, noise seed and budget."""
    return Point(
        Direction.UPSTREAM,
        int(row["spacing_khz"]),
        QamOrder(int(row["order"])),
        RxmerDb(float(row["rxmer_db"])),
        NoiseSeed(int(row["seed"])),
        int(row["requested_bits"]),
    )


def fingerprints(runtime: str) -> dict[int, str]:
    """Use an explicit observed environment for diagnostic replay only."""
    column = "original_result" if runtime == "22" else "expected_result"
    observed = {int(row["index"]): row[column] for row in records("inventory.csv")}
    observed.update(
        {
            int(row["index"]): row["observed"]
            for row in records("detail.csv")
            if row["direction"] == "upstream" and row["version"] == runtime
        }
    )
    return observed


def check_trace(folder: Path, index: int, runtime: str) -> None:
    """Validate deterministic noise, FP64 input and final codeword fixtures."""
    (soft,) = (
        r
        for r in records("soft.csv")
        if r["index"] == str(index) and r["version"] == runtime
    )
    for name, key in (
        ("normal.fp", "normal"),
        ("wire.fp", "wire_sha"),
        ("restored.fp", "restored"),
    ):
        if digest(folder / name) != soft[key]:
            raise ValueError(f"{index}: changed {name}")
    for row in records("discrete.csv"):
        if row["index"] == str(index):
            key = "host" if runtime == "22" else "archive"
            if digest(folder / row["stage"]) != row[key]:
                raise ValueError(f"{index}: changed {row['stage']}")


def main() -> int:
    """Always report archive failures separately from diagnostic fingerprint checks."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--extended", action="store_true")
    parser.add_argument("--diagnostic", choices=("22", "24"))
    parser.add_argument(
        "--capture", type=Path, help="Fresh directory for one instrumented point"
    )
    parser.add_argument("--index", type=int)
    args = parser.parse_args()
    if args.capture and (args.index is None or not args.diagnostic):
        parser.error("Capture requires --index and --diagnostic")
    replay.verify(replay.BASE)
    tolerance = json.loads((replay.BASE / "manifest.json").read_bytes())["acceptance"][
        "observed_mer_absolute_db"
    ]
    rows = list(replay.trials(replay.BASE, Direction.UPSTREAM))
    indices = selection(args.extended) if args.index is None else [args.index]
    expected = fingerprints(args.diagnostic)
    failed = mismatches = 0
    for index in indices:
        if index < 0 or index >= len(rows):
            parser.error("Unknown upstream row")
        row = rows[index]
        if args.capture:
            args.capture.mkdir(parents=True, exist_ok=False)
            os.environ["MERLIN_TRACE"] = str(args.capture.resolve())
        result = replay.execute(point(row), replay.EXAMPLES)
        verify_counts(result, int(row["requested_bits"]))
        observed = identity(result)
        try:
            replay.compare_counts(row, result, tolerance)
        except ValueError as error:
            failed += 1
            print(index, "archive mismatch", error)
        if args.diagnostic and observed != expected.get(index, row["result_digest"]):
            mismatches += 1
            print(index, "different diagnostic result", observed)
        if args.capture:
            (args.capture / "result.json").write_text(
                json.dumps(result), encoding="utf-8"
            )
            check_trace(args.capture, index, args.diagnostic)
    print(f"{len(indices)} trials, {failed} historical failures")
    if args.diagnostic:
        print(
            f"Diagnostic only, {mismatches} unexpected fingerprints, no acceptance granted"
        )
        return int(bool(mismatches))
    return int(bool(failed))


if __name__ == "__main__":
    raise SystemExit(main())
