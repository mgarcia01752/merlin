# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Reproduce measured operating points against an immutable receiver baseline."""
from __future__ import annotations

import argparse
import json
import math
import time
from pathlib import Path

from baseline import BASE, DIRECTIONS, selected, trials, verify
from checkpoints import Counts, digest, identity, verify_counts
from comparison import difference
from native_points import Direction, NoiseSeed, Point, QamOrder, RxmerDb
from run import execute
from statistics_report import Trial
from summarize import COUNT_FIELDS, compact

EXAMPLES = Path("examples/cli/upstream")


def compare_counts(row: Trial, actual: Counts, tolerance: float) -> None:
    """Compare every discrete observation exactly, permitting only rounding of the MER."""
    verify_counts(actual, int(row["requested_bits"]))
    for name in COUNT_FIELDS:
        value = actual.get(name)
        expected = row[name]
        if name == "observed_mer_db" and expected and value is not None:
            if math.isclose(float(expected), float(value), rel_tol=0, abs_tol=tolerance):
                continue
            raise ValueError(f"{name}: {difference(float(expected), float(value), str(tolerance))}")
        if expected != ("" if value is None else str(value)):
            raise ValueError(f"{name}: expected {expected!r}, got {value!r}")
    if identity(actual["configuration"]) != row["config_id"]:
        raise ValueError(f"Native plan, modulation or receiver changed: {identity(actual['configuration'])}")
    if compact(actual) != row["iterations"]:
        raise ValueError(f"LDPC histogram: expected {row['iterations']}, got {compact(actual)}")


def replay(direction: str, row: Trial, tolerance: float, baseline: str) -> None:
    """Retain a complete reproduction command in the diagnostic of a failed trial."""
    point = Point(Direction(direction), int(row["spacing_khz"]), QamOrder(int(row["order"])),
                  RxmerDb(float(row["rxmer_db"])), NoiseSeed(int(row["seed"])), int(row["requested_bits"]))
    command = (f"python tools/testing/fec_benchmark/run.py run --direction {direction} "
               f"--spacing {point.spacing_khz} --order {point.order} --seed {point.seed} "
               f"--bits {point.requested_bits} --db {point.rxmer_db} --output docs/development/local/fec-repro")
    try:
        actual = execute(point, EXAMPLES)
    except (ValueError, RuntimeError) as error:
        raise ValueError(f"{baseline} {point}: {error}\n{command}") from error
    try:
        compare_counts(row, actual, tolerance)
    except ValueError as error:
        raise ValueError(f"{baseline} {point} plan {row['config_id']}: {error}, "
                         f"actual denominators {actual['compared_bits']} bits / {actual['total_cw']} words"
                         f"\n{command}") from error
    print(selected(direction, row), point, actual["bit_errors"], "errors", actual["ccw"], "corrected", flush=True)


def main() -> None:
    """Recheck all selected cases or just the two correction anchors on the installed wheel."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--smoke", action="store_true")
    parser.add_argument("--reference", type=Path, default=BASE)
    args = parser.parse_args()
    started = time.monotonic()
    name = verify(args.reference)
    tolerance = json.loads((args.reference / "manifest.json").read_bytes())["acceptance"]["observed_mer_absolute_db"]
    metadata = json.loads((args.reference / "upstream.json").read_bytes())
    for spacing, expected in metadata["templates"].items():
        if digest(EXAMPLES / f"basic-uniform-{spacing}khz.json") != expected:
            raise ValueError(f"{name}: upstream {spacing} kHz input template changed")
    for direction in DIRECTIONS:
        for row in trials(args.reference, direction):
            region = selected(direction, row)
            if region and (not args.smoke or (region == "Correction" and row["spacing_khz"] == "25")):
                replay(direction, row, tolerance, name)
    print(f"{name} verified in {time.monotonic() - started:.3f}s")


if __name__ == "__main__":
    main()
