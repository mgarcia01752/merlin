# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Alternate isolated Rust release tests, enforcing identical BCH correction outcomes."""
from __future__ import annotations

import argparse
import json
import statistics
import subprocess
from collections import defaultdict
from pathlib import Path

from cpu_compare import paired

Samples = dict[str, list[int]]
Results = dict[str, dict[str, list[float]]]


def collect(binary: Path) -> tuple[Samples, list[str]]:
    """Require both benchmark tests, checking every injected pattern before pairing."""
    text = subprocess.check_output([binary.resolve(), "cpu_", "--ignored", "--nocapture",
                                    "--skip", "cpu_workers", "--test-threads=1"], text=True, timeout=600)
    samples: Samples = defaultdict(list)
    hashes = []
    for line in text.splitlines():
        fields = line.split(" ... ")[-1].split()
        if fields[:1] == ["sample"]:
            _, family, op, size, _, ns = fields
            samples[f"{family}_{op}_{size}"].append(int(ns))
        if fields[:1] == ["bch"]:
            params = dict(x.split("=") for x in fields[4:])
            hashes.append(" ".join(fields[:4] + [params[k] for k in ("hash", "success", "corrected", "errors")]))
            for op in ("decode", "syndromes", "locator", "chien", "flip", "verify"):
                if op in params:
                    samples[f"bch_{op}_{fields[2]}"].append(int(params[op]))
    if len(hashes) != 81 or "ds_encode_14400" not in samples or "short_pipeline_420" not in samples:
        raise ValueError(f"Incomplete operation coverage from {binary}")
    return samples, hashes


def measure(output: Path, engines: list[Path], repeat: int) -> Results:
    """Save every raw nanosecond observation, returning measured trial means by operation."""
    results: Results = defaultdict(lambda: defaultdict(list))
    expected = None
    with output.open("x", encoding="utf-8") as log:
        for trial in range(-1, repeat):
            for binary in (engines[::-1] if trial % 2 else engines):
                samples, hashes = collect(binary)
                if expected is not None and hashes != expected:
                    raise ValueError(f"Different BCH decisions in {binary}")
                expected = hashes
                print(json.dumps({"engine": str(binary), "trial": trial, "results": samples,
                                  "decisions": hashes}), file=log, flush=True)
                if trial >= 0:
                    for key, times in samples.items():
                        results[key][str(binary)].append(statistics.mean(times))
    return results


def main() -> None:
    """Print paired summaries when a comparison executable is supplied."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("engines", type=Path, nargs="+")
    parser.add_argument("--repeat", type=int, default=10)
    args = parser.parse_args()
    if not 10 <= args.repeat <= 1000 or len(set(args.engines)) != len(args.engines):
        parser.error("Use distinct executable paths and 10 to 1000 repeats")
    results = measure(args.output, args.engines, args.repeat)
    for key, group in sorted(results.items()):
        for engine in args.engines[:-1]:
            a, b = group[str(engine)], group[str(args.engines[-1])]
            if min(a + b) > 0:
                print(json.dumps({"metric": key, "before": str(engine), "after": str(args.engines[-1]),
                                  "ns": paired(a, b)}))


if __name__ == "__main__":
    main()
