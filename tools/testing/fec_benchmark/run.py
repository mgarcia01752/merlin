#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Execute reproducible, independently checkpointed MERLIN receiver operating points."""
from __future__ import annotations

import argparse
import math
import sys
import time
from collections.abc import Iterator
from concurrent.futures import ThreadPoolExecutor
from dataclasses import asdict
from importlib.metadata import version
from pathlib import Path

import merlin._native as native
import merlin.downstream as ds
import merlin.upstream as us

from checkpoints import Counts, digest, identity, load_checkpoint, publish, terminal, verify_counts
from native_points import Direction, NoiseSeed, Point, QamOrder, RxmerDb, run_downstream, run_upstream


def points(arguments: argparse.Namespace) -> Iterator[Point]:
    """Enumerate the bounded user-selected grid in reproducible order."""
    for direction in arguments.direction:
        for spacing in arguments.spacing:
            for order in arguments.order:
                for level in arguments.db:
                    for seed in arguments.seed:
                        yield Point(Direction(direction), spacing, QamOrder(order), RxmerDb(level), NoiseSeed(seed), arguments.bits)


MAX_POINTS = 4096
MAX_SEED = (1 << 64) - 1
SCHEMA_VERSION = 1


def execute(point: Point, examples: Path) -> Counts:
    """Allow an interrupt to cancel native work and persist its terminal report."""
    with ThreadPoolExecutor(max_workers=1) as executor:
        if point.direction == Direction.DOWNSTREAM:
            control = ds.FullLoopControl()
            future = executor.submit(run_downstream, point, control)
        else:
            control = us.RunControl()
            future = executor.submit(run_upstream, point, examples, control)
        try:
            return future.result()
        except KeyboardInterrupt:
            control.cancel()
            return future.result()


def main() -> int:
    """Run selected native experiments, or list their input identities without simulation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("list", "run"))
    parser.add_argument("--direction", nargs="+", choices=list(Direction), required=True)
    parser.add_argument("--spacing", nargs="+", choices=(25, 50), type=int, required=True)
    parser.add_argument("--order", nargs="+", type=int, required=True)
    parser.add_argument("--db", nargs="+", type=float, required=True)
    parser.add_argument("--seed", nargs="+", type=int, required=True)
    parser.add_argument("--bits", type=int, required=True, help="Meaningful source bits per realization")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--examples", type=Path, default=Path("examples/cli/upstream"))
    args = parser.parse_args()
    if args.mode == "run" and args.output is None:
        parser.error("run requires an explicit output directory")
    count = len(args.direction) * len(args.spacing) * len(args.order) * len(args.db) * len(args.seed)
    if count > MAX_POINTS or any(seed < 0 or seed > MAX_SEED for seed in args.seed):
        parser.error("Point count or seed exceeds the supported bounds")
    if args.bits <= 0 or not all(math.isfinite(db) for db in args.db):
        parser.error("Provide a positive payload and finite RxMER levels")
    code = Path(__file__).resolve()
    build = {"engine_sha256": digest(Path(native.__file__)), "distribution": version("merlin-ofdm"),
             "driver_sha256": digest(code), "adapters_sha256": digest(code.with_name("native_points.py")),
             "checks_sha256": digest(code.with_name("checkpoints.py"))}
    if args.output is not None and args.mode == "run":
        args.output.mkdir(parents=True, exist_ok=True)
    for index, point in enumerate(points(args), 1):
        inputs = {"schema": SCHEMA_VERSION, "point": asdict(point), "build": build}
        if point.direction == Direction.UPSTREAM:
            inputs["template_sha256"] = digest(args.examples / f"basic-uniform-{point.spacing_khz}khz.json")
        key = identity(inputs)
        if args.mode == "list":
            print(key, point)
            continue
        destination = args.output / f"{key}.json"
        if load_checkpoint(destination, key):
            print(f"{index}/{count} verified {key}", flush=True)
            continue
        started = time.monotonic()
        try:
            result = execute(point, args.examples)
            verify_counts(result, point.requested_bits)
        except (ValueError, RuntimeError) as error:
            failure = {"status": "failed", "diagnostic": str(error)}
            publish(destination, {"inputs": inputs, "key": key, "result": failure,
                                  "result_digest": identity(failure), "elapsed_seconds": time.monotonic() - started})
            raise
        elapsed = time.monotonic() - started
        publish(destination, {"inputs": inputs, "key": key, "result": result,
                              "result_digest": identity(result), "elapsed_seconds": elapsed})
        print(f"{index}/{count} {point} {result['status']} {elapsed:.3f}s", flush=True)
        if not terminal(result):
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
