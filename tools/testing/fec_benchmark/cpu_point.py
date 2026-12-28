# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Measure one native operating point in a fresh Linux process."""
from __future__ import annotations

import argparse
import json
import os
import math
import statistics
import resource
import tempfile
import time
from collections import Counter
from pathlib import Path

import merlin._native as native
import native_points
from checkpoints import Counts, digest, identity, terminal, verify_counts
from native_points import Direction, NoiseSeed, Point, QamOrder, RxmerDb
from run import execute


def trace_metrics(path: Path, result: Counts) -> dict[str, object]:
    """Check the receiver trace against native decisions before reducing observations."""
    times: Counter[str] = Counter()
    events: Counter[str] = Counter()
    decisions: list[str] = []
    families: Counter[str] = Counter()
    iterations: Counter[int] = Counter()
    bits = pre = post = encoded = 0
    for line in path.read_text().splitlines():
        event, *fields = line.split()
        if event == "time":
            times[fields[0]] += int(fields[1])
            events[fields[0]] += 1
            continue
        decisions.append(line)
        if event == "rx":
            bits += int(fields[0])
            pre += int(fields[1])
            post += int(fields[2])
            iterations[int(fields[3])] += 1
        elif event == "tx":
            encoded += int(fields[0])
        elif event == "code":
            families["/".join(fields[:2])] += 1
        elif event == "bch":
            families["downstream/14232"] += 1
        else:
            raise ValueError(f"Unexpected observer output {event}")
    if (bits != result["compared_bits"] or sum(iterations.values()) != result["total_cw"]
            or any(iterations[i] != count for i, count in enumerate(result["iterations_histogram"]))):
        raise ValueError("Probe and receiver disagree")
    fec = sum(times[key] for key in ("init", "encode", "decode", "bch_encode", "bch_decode"))
    return {"ns": dict(times), "calls": dict(events), "fec_ns": fec, "decision_id": identity(decisions),
            "distribution": dict(families), "encoded_bits": encoded, "pre_errors": pre, "ldpc_errors": post,
            "pre_ber": pre / bits if bits else None, "ldpc_ber": post / bits if bits else None}


def iteration_stats(result: Counts, limit: int, work: int) -> dict[str, int | float | None]:
    """Separate successful last-iteration convergence from budget exhaustion."""
    words = result["total_cw"]
    bins = result["iterations_histogram"]
    distribution = [index for index, count in enumerate(bins) for _ in range(count)]
    failures = result.get("ldpc_failures", 0)
    limited = bins[limit] if len(bins) > limit else 0
    return {"mean_iterations": work / words if words else None,
            "median_iterations": statistics.median(distribution) if words else None,
            "p95_iterations": distribution[math.ceil(.95 * words)-1] if words else None,
            "max_iterations": max(distribution, default=None), "zero": bins[0] if words else 0,
            "converged": words-failures, "at_limit": limited, "last_success": limited-failures}


def measure(point: Point, limit: int, trace: Path) -> dict[str, object]:
    """Collect process counters around production execution, excluding analysis and imports."""
    native_points.LDPC_ITERATION_LIMIT = limit
    # Use the admitted five-minute ceiling only for large research requests.
    if point.requested_bits >= 8 * 1024 * 1024:
        native_points.NATIVE_TIMEOUT_MS = 300_000
    os.environ["MERLIN_TRACE"] = str(trace)
    started = time.perf_counter_ns()
    cpu = time.process_time_ns()
    result = execute(point, Path("examples/cli/upstream"))
    cpu = time.process_time_ns() - cpu
    elapsed = time.perf_counter_ns() - started
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss
    if not terminal(result):
        raise RuntimeError(f"Incomplete PHY run: {result['status']}")
    verify_counts(result, point.requested_bits)
    details = trace_metrics(trace, result) if trace.stat().st_size else None
    words = result["total_cw"]
    work = sum(index * count for index, count in enumerate(result["iterations_histogram"]))
    scale = 1e9 / elapsed
    if details:
        decode = details["ns"].get("decode")
        details.update(encoded_bit_s=details["encoded_bits"] * scale, residual_ns=elapsed-details["fec_ns"],
                       iterations_s=work * 1e9 / decode if decode else None,
                       ns_iteration=decode / work if work else None)
    observed = dict(result)
    observed["configuration"] = identity(result.get("configuration"))
    return {"schema": 1, "point": [point.direction, point.spacing_khz, point.order, point.rxmer_db,
                                   point.seed, point.requested_bits, limit],
            "engine": digest(Path(native.__file__)), "result_id": identity(result), "observed": observed,
            "wall_ns": elapsed, "cpu_ns": cpu, "cpu_pct": 100 * cpu / elapsed, "peak_kib": peak,
            "workers": 1, "word_s": words * scale, "bit_s": result["compared_bits"] * scale,
            **iteration_stats(result, limit, work),
            "ns_word": elapsed / words if words else None, "iterations": work, "probe": details}


def main() -> None:
    """Validate finite experiment limits and emit one JSON object."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("direction", choices=list(Direction))
    parser.add_argument("spacing", type=int, choices=[25, 50])
    parser.add_argument("order", type=int)
    parser.add_argument("db", type=float)
    parser.add_argument("seed", type=int)
    parser.add_argument("bits", type=int)
    parser.add_argument("limit", type=int, choices=range(1, 101))
    args = parser.parse_args()
    if not 0 < args.bits <= 100 * 8 * 1024 * 1024 or not 0 <= args.seed < 2**64 or not 0 <= args.db <= 100:
        parser.error("Invalid bit, seed or RxMER budget")
    point = Point(Direction(args.direction), args.spacing, QamOrder(args.order),
                  RxmerDb(args.db), NoiseSeed(args.seed), args.bits)
    with tempfile.NamedTemporaryFile(dir=Path(native.__file__).parent.parent) as trace:
        print(json.dumps(measure(point, args.limit, Path(trace.name)), allow_nan=False))


if __name__ == "__main__":
    main()
