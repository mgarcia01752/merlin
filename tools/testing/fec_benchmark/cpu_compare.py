# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Summarize matched measurements, checking scientific equivalence before timing."""
from __future__ import annotations

import argparse
import json
import math
import statistics
from pathlib import Path


def describe(values: list[float]) -> dict[str, float]:
    """Return descriptive statistics with nearest-rank P95 and sample deviation."""
    return {"min": min(values), "max": max(values), "mean": statistics.mean(values),
            "median": statistics.median(values), "sd": statistics.stdev(values),
            "p95": sorted(values)[math.ceil(.95 * len(values))-1]}


def paired(before: list[float], after: list[float]) -> dict[str, object]:
    """Estimate a paired mean difference with a conservative Student interval for n >= 10."""
    if len(before) != len(after) or len(before) < 10 or min(before + after) <= 0:
        raise ValueError("Require at least ten positive complete pairs")
    differences = [left-right for left, right in zip(before, after)]
    delta = statistics.mean(differences)
    # Two-sided t with nine degrees of freedom, rounded up. Conservative for larger samples.
    radius = 2.263 * statistics.stdev(differences) / math.sqrt(len(before))
    speed = statistics.mean(before) / statistics.mean(after)
    return {"baseline": describe(before), "candidate": describe(after), "n": len(before),
            "saved": delta, "ci95": [delta-radius, delta+radius], "speedup": speed,
            "runtime_pct": 100*(1-1/speed), "throughput_pct": 100*(speed-1)}


def samples(path: Path, name: str) -> dict[str, dict[int, dict[str, object]]]:
    """Reject duplicate trials and any change of executable within a series."""
    groups: dict[str, dict[int, dict[str, object]]] = {}
    engines = set()
    for line in path.read_text().splitlines():
        row = json.loads(line)
        if row["engine_name"] != name:
            continue
        engines.add(row["engine"])
        group = groups.setdefault(json.dumps(row["point"]), {})
        if row["trial"] in group:
            raise ValueError("Repeated trial")
        group[row["trial"]] = row
    if len(engines) != 1:
        raise ValueError("Missing or inconsistent engine")
    return groups


def compare(left: Path, right: Path, before: str, after: str, survey: bool = False) -> dict[str, object]:
    """Require identical requests, trials, result digests and observed word fingerprints."""
    reference = samples(left, before)
    candidate = samples(right, after)
    if reference.keys() != candidate.keys():
        raise ValueError("Different point sets")
    results = {}
    for case, group in reference.items():
        other = candidate[case]
        if group.keys() != other.keys() or (not survey and -1 not in group):
            raise ValueError("Missing trial or warm-up")
        traces = [(row["result_id"], row["probe"] and row["probe"]["decision_id"])
                  for rows in (group, other) for row in rows.values()]
        if len(set(traces)) != 1:
            raise ValueError(f"Scientific mismatch for {case}")
        trials = sorted(i for i in group if i >= 0)
        if not trials:
            raise ValueError("No measured trials")
        a = [group[i]["wall_ns"] for i in trials]
        b = [other[i]["wall_ns"] for i in trials]
        results[case] = ({"n": len(trials), "matched": True, "baseline_ns": a, "candidate_ns": b}
                         if survey else paired(a, b))
    return results


if __name__ == "__main__":
    from checkpoints import publish
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("left", type=Path)
    parser.add_argument("right", type=Path)
    parser.add_argument("before")
    parser.add_argument("after")
    parser.add_argument("output", type=Path)
    parser.add_argument("--survey", action="store_true", help="Check exploratory matches without inference")
    args = parser.parse_args()
    publish(args.output, compare(args.left, args.right, args.before, args.after, args.survey))
