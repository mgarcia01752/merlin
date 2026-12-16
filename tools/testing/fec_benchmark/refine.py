# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Spend independent seeds around the observed correction and decoding boundaries."""
from __future__ import annotations

import argparse
import json
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

from checkpoints import load_checkpoint
from native_points import Direction
from sweep import DOWNSTREAM_ORDERS, UPSTREAM_ORDERS

# The coarse inventory spans both spacings, two seeds and fourteen levels per order.
EXPECTED_TRIALS = 28
HALF_STEP_DB = 0.5
REPLICATES = (107, 137, 167, 197, 227, 257, 287, 317)
FINE_PAYLOAD_BITS = 28_464


def regions(paths: Path, direction: Direction, selection: list[int]) -> dict[tuple[int, int], list[float]]:
    """Bracket measured UFEC onset and the last correction with a half-dB refinement."""
    groups = defaultdict(list)
    for path in sorted(paths.glob("*.json")):
        load_checkpoint(path, path.stem)
        record = json.loads(path.read_bytes())
        point = record["inputs"]["point"]
        result = record["result"]
        if point["direction"] != direction:
            raise ValueError(f"Unexpected direction in {path}")
        groups[point["order"], point["spacing_khz"]].append((point["rxmer_db"], result["ufec"], result["ccw"]))
    orders = DOWNSTREAM_ORDERS if direction == Direction.DOWNSTREAM else UPSTREAM_ORDERS
    selected = {}
    if not set(selection).issubset(orders):
        raise ValueError("Selected loading is outside the sweep inventory")
    for order in selection or orders:
        for spacing in (25, 50):
            selected[order, spacing] = levels_for(groups[order, spacing], order, spacing)
    return selected


def levels_for(rows: list[tuple[float, int, int]], order: int, spacing: int) -> list[float]:
    """Select additional observations using actual decoder outcomes for one physical grid."""
    if len(rows) != EXPECTED_TRIALS:
        raise ValueError(f"Missing coarse points at {order}-QAM {spacing} kHz")
    failure = [level for level, ufec, _ in rows if ufec]
    corrected = [level for level, _, ccw in rows if ccw]
    if not failure or not any(level > max(failure) and not ufec for level, ufec, _ in rows):
        raise ValueError(f"Failure region remains unbounded at {order}-QAM {spacing} kHz")
    edge = max(failure)
    targets = {edge - HALF_STEP_DB, edge, edge + HALF_STEP_DB, edge + 2 * HALF_STEP_DB}
    if corrected:
        targets.add(max(corrected) + HALF_STEP_DB)
    return sorted(targets)


def main() -> None:
    """Execute the refinement over an independently checkpointed coarse inventory."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--direction", type=Direction, choices=list(Direction), required=True)
    parser.add_argument("--coarse", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--order", type=int, nargs="+", default=[])
    args = parser.parse_args()
    for (order, spacing), levels in regions(args.coarse, args.direction, args.order).items():
        subprocess.run([sys.executable, str(Path(__file__).with_name("run.py")), "run",
                        "--direction", args.direction, "--order", str(order), "--spacing", str(spacing),
                        "--bits", str(FINE_PAYLOAD_BITS), "--seed", *map(str, REPLICATES), "--db", *map(str, levels),
                        "--output", str(args.output)], check=True)


if __name__ == "__main__":
    main()
