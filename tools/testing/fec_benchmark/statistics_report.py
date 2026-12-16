# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Summarize payload comparisons, decoder histograms and independent-run uncertainty."""
from __future__ import annotations

import argparse
import csv
import math
from collections import Counter, defaultdict
from pathlib import Path
from statistics import NormalDist

Trial = dict[str, str]
# Normal quantile for a two-sided 95% Wilson interval for independent run failures.
CONFIDENCE = 0.95
ITERATION_LIMIT = 50
GROUP_FIELDS = ("spacing_khz", "order", "rxmer_db", "requested_bits")
COUNT_FIELDS = ("bit_errors", "compared_bits", "clean_cw", "ccw", "ufec", "total_cw", "ldpc_failures")


def interval(failed: int, trials: int) -> tuple[float, float]:
    """Bound independent run failure probability using the Wilson score interval."""
    if not 0 <= failed <= trials or not trials:
        raise ValueError("Invalid number of independent runs")
    quantile = NormalDist().inv_cdf((1 + CONFIDENCE) / 2)
    rate = failed / trials
    scale = 1 + quantile**2 / trials
    middle = (rate + quantile**2 / (2 * trials)) / scale
    radius = quantile * math.sqrt(rate * (1 - rate) / trials + quantile**2 / (4 * trials**2)) / scale
    return max(0.0, middle - radius), min(1.0, middle + radius)


def decoder_stats(rows: list[Trial]) -> dict[str, float | int]:
    """Compute exact nearest-rank quantiles over completed native decoder decisions."""
    histogram: Counter[int] = Counter()
    for row in rows:
        for pair in row["iterations"].split():
            index, count = map(int, pair.split("="))
            histogram[index] += count
    total = histogram.total()
    if total != sum(int(row["total_cw"]) for row in rows):
        raise ValueError("Histogram does not match the number of completed words")
    if not total:
        return {}
    stats: dict[str, float | int] = {
        "mean": sum(index * count for index, count in histogram.items()) / total,
        "maximum": max(histogram), "at_limit": histogram[ITERATION_LIMIT], "zero_iterations": histogram[0],
    }
    cumulative = 0
    for index in sorted(histogram):
        cumulative += histogram[index]
        if cumulative >= math.ceil(total / 2):
            stats.setdefault("median", index)
        if cumulative >= math.ceil(total * CONFIDENCE):
            stats.setdefault("p95", index)
    return stats


def aggregate(rows: list[Trial]) -> dict[str, object]:
    """Measure unconditional recovery failure separately from conditional observed BER."""
    if len({row["seed"] for row in rows}) != len(rows):
        raise ValueError("Repeated noise seeds at a single operating point")
    totals = {field: sum(int(row[field]) for row in rows) for field in COUNT_FIELDS}
    failed = sum(row["compared_bits"] != row["requested_bits"] or int(row["bit_errors"]) > 0
                 for row in rows)
    low, high = interval(failed, len(rows))
    summary: dict[str, object] = {
        **totals, "runs": len(rows), "failed_runs": failed, "wilson_low": low, "wilson_high": high,
        "no_comparison": sum(not int(row["compared_bits"]) for row in rows),
        "zero_failure_upper": 1 - (1 - CONFIDENCE)**(1 / len(rows)) if not failed else None,
        "ber": totals["bit_errors"] / totals["compared_bits"] if totals["compared_bits"] else None,
        **decoder_stats(rows),
    }
    for category in ("ccw", "ufec"):
        summary[category + "_rate"] = totals[category] / totals["total_cw"] if totals["total_cw"] else None
    return summary


def export(source: Path, output: Path) -> None:
    """Write one summary per spacing, loading, target and meaningful payload budget."""
    groups = defaultdict(list)
    with source.open(encoding="utf-8") as stream:
        for row in csv.DictReader(stream):
            groups[tuple(row[field] for field in GROUP_FIELDS)].append(row)
    summaries = [dict(zip(GROUP_FIELDS, key, strict=True), **aggregate(rows)) for key, rows in groups.items()]
    with output.open("x", encoding="utf-8", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=list(dict.fromkeys(k for row in summaries for k in row)),
                                lineterminator="\n")
        writer.writeheader()
        writer.writerows(summaries)


def main() -> None:
    """Generate a statistical companion to a verified inventory."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    export(args.source, args.output)


if __name__ == "__main__":
    main()
