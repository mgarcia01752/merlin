# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Verify archived evidence or compare two independently recorded benchmark revisions."""
from __future__ import annotations

import argparse
import csv
import json
from pathlib import Path
from typing import Iterator

from checkpoints import digest, identity
from summarize import COUNT_FIELDS
from selection import REGIONS, REGRESSION_BITS, REGRESSION_SEED, SELECTIONS
from statistics_report import Trial

BASE = Path(__file__).resolve().parents[3] / "docs/development/features/fec-benchmark/data/v1"
DIRECTIONS = ("downstream", "upstream")
SUFFIXES = (".csv", "-summary.csv", ".json", ".png")
# Compare scientific outputs only. Wall-clock measurements vary with system load.
KEY = ("spacing_khz", "order", "rxmer_db", "seed", "requested_bits")


def trials(directory: Path, direction: str) -> Iterator[Trial]:
    """Read measured points without materializing waveform or original checkpoints."""
    with (directory / f"{direction}.csv").open(encoding="utf-8") as stream:
        yield from csv.DictReader(stream)


def selected(direction: str, row: Trial) -> str:
    """Name the archived regression case for this seed and payload when applicable."""
    selection = SELECTIONS[direction]
    if (int(row["requested_bits"]) == REGRESSION_BITS and int(row["seed"]) == REGRESSION_SEED
            and int(row["order"]) == selection.order and float(row["rxmer_db"]) in selection[1:]):
        return REGIONS[selection[1:].index(float(row["rxmer_db"]))]
    return ""


# Native reports reserve all downstream bins through 100 and upstream through the configured limit.
HISTOGRAM_SIZES = {"downstream": 101, "upstream": 51}


def result_digest(row: Trial, direction: str, config: object) -> str:
    """Expand the compact integer histogram and recover the exact native result identity."""
    histogram = [0] * HISTOGRAM_SIZES[direction]
    for pair in row["iterations"].split():
        index, count = map(int, pair.split("="))
        if not 0 <= index < len(histogram) or count <= 0 or histogram[index]:
            raise ValueError(f"Invalid iteration bin {pair}")
        histogram[index] = count
    result = {name: int(row[name]) for name in COUNT_FIELDS
              if name not in ("status", "diagnostic", "observed_mer_db") and row[name]}
    bits = result["compared_bits"]
    expanded = dict(result, status=row["status"], configuration=config, iterations_histogram=histogram,
                    observed_mer_db=float(row["observed_mer_db"]) if row["observed_mer_db"] else None,
                    ber=result["bit_errors"] / bits if bits else None)
    if direction == "downstream":
        expanded["diagnostic"] = row["diagnostic"]
    return identity(expanded)


def verify_inputs(directory: Path, direction: str) -> dict[str, str]:
    """Reconstruct trial identities from the archived build, template and exact point."""
    data = json.loads((directory / f"{direction}.json").read_bytes())
    [(build_id, build)] = data["builds"].items()
    if identity(build) != build_id or data["direction"] != direction:
        raise ValueError(f"{direction}: driver or direction mismatch")
    for key, config in data["configurations"].items():
        if key != identity(config):
            raise ValueError(f"{direction}: changed geometry {key}")
    inventory = {}
    seen = set()
    for row in trials(directory, direction):
        point = {k: float(row[k]) if k == "rxmer_db" else int(row[k]) for k in KEY}
        inputs = {"schema": 1, "point": dict(point, direction=direction), "build": build}
        if direction == "upstream":
            inputs["template_sha256"] = data["templates"][row["spacing_khz"]]
        code = identity(inputs)
        if code in seen or code != row["input_digest"] or row["config_id"] not in data["configurations"]:
            raise ValueError(f"{direction}: duplicate or mismatched point {point}")
        if result_digest(row, direction, data["configurations"][row["config_id"]]) != row["result_digest"]:
            raise ValueError(f"{direction}: mismatched native result {point}")
        seen.add(code)
        region = selected(direction, row)
        if region:
            inventory[f"{direction}/{row['spacing_khz']}/{region}"] = code
    if len(inventory) != len(REGIONS) * 2:
        raise ValueError(f"{direction}: incomplete selection")
    print(f"{direction}: {len(seen)} distinct inputs, {len(inventory)} regression cases")
    return inventory


def verify(directory: Path) -> str:
    """Verify the complete archive before it can be used as an acceptance reference."""
    manifest = json.loads((directory / "manifest.json").read_bytes())
    expected = {direction + ext for direction in DIRECTIONS for ext in SUFFIXES}
    if set(manifest["files"]) != expected or manifest["format"] != 1:
        raise ValueError("Incomplete file inventory or unsupported manifest version")
    for filename, expected_digest in manifest["files"].items():
        if digest(directory / filename) != expected_digest:
            raise ValueError(f"{manifest['id']}: checksum mismatch in {filename}")
    cases = {key: code for name in DIRECTIONS for key, code in verify_inputs(directory, name).items()}
    if cases != manifest["selection"]:
        raise ValueError("Selected regression inputs changed")
    return str(manifest["id"])


def compare(reference: Path, candidate: Path) -> int:
    """List changed counters, identities and measurements independently of elapsed seconds."""
    print(verify(reference), "versus", verify(candidate))
    changes = 0
    for name in DIRECTIONS:
        previous, current = ({tuple(row[k] for k in KEY): row for row in trials(folder, name)}
                             for folder in (reference, candidate))
        for point in sorted(previous.keys() | current.keys()):
            left, right = previous.get(point, {}), current.get(point, {})
            delta = {key: (left.get(key), right.get(key)) for key in sorted(left.keys() | right.keys())
                     if key != "seconds" and left.get(key) != right.get(key)}
            if delta:
                print(name, point, delta)
                changes += 1
    print(changes, "changed operating points")
    return int(bool(changes))


def main() -> int:
    """Validate or compare immutable archives. This tool has no update mode."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, default=BASE)
    parser.add_argument("--compare", type=Path)
    args = parser.parse_args()
    if args.compare:
        return compare(args.reference, args.compare)
    print("Verified", verify(args.reference))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
