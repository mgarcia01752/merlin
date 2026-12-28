# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Run paired release binaries or explore a bounded degradation matrix."""
from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path
from typing import NamedTuple

from checkpoints import digest

HERE = Path(__file__).resolve().parent
LOCAL = HERE.parents[2] / "docs/development/local/cpu-fec"
LIMITS = (5, 10, 20, 30, 50)
COARSE = (*range(50, 40, -2), *range(40, 20, -1), *range(20, 9, -2))
# Brackets from the v1 summary tables, widened around the last observed uFEC.
REGIONS = {"downstream": {256: 23.5, 1024: 29, 4096: 34.5},
           "upstream": {64: 18, 256: 32, 1024: 38.5, 4096: 44.5}}


class Case(NamedTuple):
    """One fixed native request, including its independent source-bit budget."""
    direction: str
    spacing: int
    order: int
    db: float
    seed: int = 41
    bits: int = 14232
    limit: int = 50


def matrix(args: argparse.Namespace) -> list[Case]:
    """Expand explicitly selected controls, matched stress cases or extended survey."""
    if args.case:
        return [Case(s, int(k), int(q), float(db), int(seed), int(size), int(limit))
                for s, k, q, db, seed, size, limit in args.case]
    cases = []
    for side, orders in REGIONS.items():
        if args.level in ("smoke", "fast"):
            cases.append(Case(side, 50, 256, 45))
            if args.level == "fast":
                cases.append(Case(side, 50, 256, 22))
                if side == "downstream":
                    cases.extend((Case(side, 50, 256, 24), Case(side, 25, 64, 18, 197, 28464)))
                else:
                    cases.append(Case(side, 50, 64, 19))
            continue
        for spacing in (25, 50):
            for order, center in orders.items():
                levels = args.db or sorted(set(COARSE) | {center + i / 2 for i in range(-3, 4)}, reverse=True)
                for db in levels:
                    for limit in args.limits:
                        cases.append(Case(side, spacing, order, db, args.seed, args.bits, limit))
    return cases


def run_case(engine: str, case: Case) -> dict[str, object]:
    """Measure a fresh process with no shared decoder, PRBS, memory or RNG history."""
    if not engine.isidentifier():
        raise ValueError("Invalid engine name")
    root = LOCAL / engine
    environment = dict(os.environ, PYTHONPATH=str(root))
    command = [sys.executable, str(HERE / "cpu_point.py"), *map(str, case)]
    output = subprocess.check_output(command, env=environment, timeout=3600)
    result = json.loads(output)
    if result["engine"] != digest(root / "merlin/_native.so") or result["point"] != list(case):
        raise ValueError("Engine or request mismatch")
    return result


def collect(args: argparse.Namespace) -> None:
    """Retain every sample, including warm-up, with paired trial identifiers."""
    cases = matrix(args)
    if not 1 <= len(cases) * args.repeat * len(args.engines) <= 50000:
        raise ValueError("Choose 1 through 50000 measured trials")
    with args.output.open("x", encoding="utf-8") as stream:
        for case in cases:
            expected = None
            for repeat in range(-int(args.warm), args.repeat):
                for engine in (args.engines[::-1] if repeat % 2 else args.engines):
                    result = run_case(engine, case)
                    observation = result["probe"]
                    signature = (result["result_id"], observation and observation["decision_id"])
                    result.update(engine_name=engine, trial=repeat)
                    print(json.dumps(result, allow_nan=False), file=stream, flush=True)
                    if expected is not None and expected != signature:
                        raise ValueError(f"Scientific mismatch in {case} for {engine}")
                    expected = signature


def main() -> None:
    """Parse study settings. Explicit cases override the level selection."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("engines", nargs="+")
    parser.add_argument("--level", choices=["smoke", "fast", "extended"], default="smoke")
    parser.add_argument("--case", nargs=7, action="append", metavar=("DIR","KHZ","QAM","DB","SEED","BITS","LIMIT"))
    parser.add_argument("--db", type=float, nargs="+")
    parser.add_argument("--limits", type=int, nargs="+", default=LIMITS)
    parser.add_argument("--bits", type=int, default=14232)
    parser.add_argument("--seed", type=int, default=41)
    parser.add_argument("--repeat", type=int, default=1)
    parser.add_argument("--warm", action="store_true")
    collect(parser.parse_args())


if __name__ == "__main__":
    main()
