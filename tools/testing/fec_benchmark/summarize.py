# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Compact verified native results while preserving each independent seed and its denominators."""
from __future__ import annotations

import argparse
import csv
import json
from pathlib import Path

from checkpoints import Counts, identity, load_checkpoint, verify_counts

# Sparse iteration populations retain exact counts for every observed decoder iteration.
COUNT_FIELDS = ("status", "bit_errors", "compared_bits", "total_cw", "clean_cw", "ccw", "ufec",
                "ldpc_failures", "bch_failures", "undetected_words", "transmitted_bits", "recovered_bits",
                "coding_padding_bits", "other_overhead_bits", "observed_mer_db", "diagnostic")
POINT_FIELDS = ("spacing_khz", "order", "rxmer_db", "seed", "requested_bits")
RUN_FIELDS = (*POINT_FIELDS, "config_id", "input_digest", "result_digest", *COUNT_FIELDS, "iterations", "seconds")


def compact(result: Counts) -> str:
    """Compress empty histogram bins without altering iteration numbers."""
    return " ".join(f"{index}={count}" for index, count in enumerate(result["iterations_histogram"]) if count)


def write_trials(path: Path, rows: dict[tuple[object, ...], dict[str, object]]) -> None:
    """Write stable row ordering and LF line endings for Git and downstream consumers."""
    with path.open("x", encoding="utf-8", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=RUN_FIELDS, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows[key] for key in sorted(rows))


def record_template(templates: dict[int, str], spacing: int, digest: str) -> None:
    """Reject a change of upstream configuration inputs within a recorded series."""
    if templates.setdefault(spacing, digest) != digest:
        raise ValueError(f"Mixed input templates at {spacing} kHz")


def summarize(inputs: list[Path], target: Path, direction: str) -> None:
    """Refuse duplicates and incomplete results before publishing CSV and shared geometry."""
    rows = {}
    configs = {}
    builds = {}
    templates = {}
    for path in sorted(file for source in inputs for file in source.glob("*.json")):
        load_checkpoint(path, path.stem)
        raw = json.loads(path.read_bytes())
        point = raw["inputs"]["point"]
        if "template_sha256" in raw["inputs"]:
            record_template(templates, point["spacing_khz"], raw["inputs"]["template_sha256"])
        result = raw["result"]
        verify_counts(result, point["requested_bits"])
        key = tuple(point[name] for name in POINT_FIELDS)
        if key in rows or point["direction"] != direction:
            raise ValueError(f"Duplicate or unrelated point: {path}")
        config = result["configuration"]
        if config["loading"] != [point["order"].bit_length() - 1]:
            raise ValueError(f"Native loading differs from requested order: {path}")
        config_id = identity(config)
        configs[config_id] = config
        builds[identity(raw["inputs"]["build"])] = raw["inputs"]["build"]
        rows[key] = dict(zip(POINT_FIELDS, key, strict=True), config_id=config_id,
                         input_digest=path.stem, result_digest=raw["result_digest"],
                         iterations=compact(result), seconds=round(raw["elapsed_seconds"], 6),
                         **{name: result.get(name) for name in COUNT_FIELDS})
    if not rows or len(builds) != 1:
        raise ValueError("Empty or mixed engine or driver inventory")
    target.mkdir(parents=True, exist_ok=True)
    write_trials(target / f"{direction}.csv", rows)
    with (target / f"{direction}.json").open("x", encoding="utf-8") as stream:
        json.dump({"direction": direction, "builds": builds, "templates": templates, "configurations": configs}, stream,
                  indent=2, sort_keys=True, allow_nan=False)
        stream.write("\n")
    print(direction, len(rows), "verified trials,", len(configs), "native plans")


def main() -> None:
    """Export an explicit candidate directory without replacing prior evidence."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--direction", choices=("downstream", "upstream"), required=True)
    parser.add_argument("--inputs", nargs="+", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    summarize(args.inputs, args.output, args.direction)


if __name__ == "__main__":
    main()
