# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Audit every archived trial, retaining discrete mismatches without relaxing acceptance."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import TextIO

import replay
import shaped_replay as shaped
from checkpoints import digest, identity
from native_points import Direction, NoiseSeed, Point, QamOrder, RxmerDb
from statistics_report import Trial


def flat(direction: Direction, row: Trial, tolerance: float) -> dict[str, object]:
    """Compare one full native report using the existing flat replay rules."""
    point = Point(direction, int(row["spacing_khz"]), QamOrder(int(row["order"])),
                  RxmerDb(float(row["rxmer_db"])), NoiseSeed(int(row["seed"])), int(row["requested_bits"]))
    actual = replay.execute(point, replay.EXAMPLES)
    error = ""
    try:
        replay.compare_counts(row, actual, tolerance)
    except ValueError as failure:
        error = str(failure)
    return {"key": row["input_digest"], "result": identity(actual), "error": error}


def audit(stream: TextIO, part: int, count: int) -> int:
    """Check the entire archive or one disjoint partition, preserving every completed row."""
    replay.verify(replay.BASE)
    tolerance = json.loads((replay.BASE / "manifest.json").read_bytes())["acceptance"]["observed_mer_absolute_db"]
    source = replay.BASE / "impairments/cases.json"
    if digest(source) != shaped.ARCHIVE_SHA256:
        raise ValueError("Impairment archive mismatch")
    archive = json.loads(source.read_bytes())
    for key, record in archive.items():
        if record["grid"] and digest(source.with_name(key + ".json.gz")) != record["grid"]:
            raise ValueError(f"Changed grid for {key}")
    failures = 0
    for direction in Direction:
        for row in list(replay.trials(replay.BASE, direction))[part::count]:
            item = flat(direction, row, tolerance)
            print(json.dumps(item), file=stream, flush=True)
            failures += int(bool(item["error"]))
        for case in shaped.scenarios(direction)[part::count]:
            key = f"{direction}-{case.name}"
            error = ""
            try:
                shaped.check(direction, case, archive[key], tolerance)
            except ValueError as failure:
                error = str(failure)
            print(json.dumps({"key": key, "error": error}), file=stream, flush=True)
            failures += int(bool(error))
    return failures


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--part", type=int, default=0)
    parser.add_argument("--count", type=int, default=1)
    args = parser.parse_args()
    if not 0 <= args.part < args.count <= 16:
        parser.error("Require 0 <= part < count <= 16")
    with args.output.open("x", encoding="utf-8") as output:
        DIFFERENCES = audit(output, args.part, args.count)
    print(f"{DIFFERENCES} archive discrepancies")
    raise SystemExit(int(bool(DIFFERENCES)))
