# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Replay measured Designer, loading and echo cases against the versioned receiver evidence."""
from __future__ import annotations

import gzip
import json
import math
import time

from baseline import BASE
from characterize import FAST, inputs, measured
from checkpoints import Counts, digest, identity
from comparison import compare_grid, difference
from native_points import Direction
from scenarios import Case, scenarios


# Pin the recorded inputs, expected results and all retained carrier file hashes.
ARCHIVE_SHA256 = "66f971e3dbe80dfe330c5465bb99a595fabeacbbe0c593a1fbf186776ec8d38e"


def compare_trial(expected: Counts, actual: Counts, tolerance: float) -> None:
    """Require all discrete counters, configurations and histograms to agree exactly."""
    for name in expected.keys() | actual.keys():
        old, new = expected.get(name), actual.get(name)
        if name == "observed_mer_db" and old is not None and new is not None:
            if math.isclose(old, new, abs_tol=tolerance, rel_tol=0):
                continue
            raise ValueError(f"{name}: {difference(old, new, str(tolerance))}")
        if old != new:
            raise ValueError(f"{name}: expected {old}, got {new}")


def check(direction: Direction, case: Case, record: dict[str, object], tolerance: float) -> None:
    """Verify the native input and retained whole-run measurement for one named experiment."""
    expected = record["result"]
    if identity(expected) != record["digest"]:
        raise ValueError("Stored report digest mismatch")
    actual_inputs = inputs(direction, case)
    for key in ("point", "case", "recipe", "template"):
        if actual_inputs[key] != record["inputs"][key]:
            raise ValueError(f"Changed {key}: expected {record['inputs'][key]}, got {actual_inputs[key]}")
    observation = measured(direction, case)
    result = observation.result
    candidate = identity(observation.carriers)
    if candidate != expected["input_grid"]:
        if not record["grid"]:
            raise ValueError(f"input_grid: expected {expected['input_grid']}, got {candidate}")
        key = f"{direction}-{case.name}"
        path = BASE / "impairments" / f"{key}.json.gz"
        reference = json.loads(gzip.decompress(path.read_bytes()))
        if identity(reference) != expected["input_grid"]:
            raise ValueError("Archived grid does not match the stored input identity")
        compare_grid(reference, observation.carriers, key, actual_inputs["recipe"].get("notch", {}))
        print(f"{key}: verified adjacent cosine targets, grid {expected['input_grid']} -> {candidate}")
    try:
        compare_trial(expected["counts"], result, tolerance)
    except ValueError as error:
        raise ValueError(f"{error}. Compared {result['compared_bits']} bits and {result['total_cw']} words") from error


def main() -> None:
    """Select representative impairments after the flat reference gate."""
    started = time.monotonic()
    source = BASE / "impairments/cases.json"
    if digest(source) != ARCHIVE_SHA256:
        raise ValueError("MERLIN-FEC-impairments-v1: baseline checksum mismatch")
    archive = json.loads(source.read_bytes())
    for key, record in archive.items():
        if record["grid"] and digest(source.with_name(key + ".json.gz")) != record["grid"]:
            raise ValueError(f"{key}: carrier file checksum mismatch")
    manifest = json.loads((BASE / "manifest.json").read_bytes())
    for direction in Direction:
        cases = {case.name: case for case in scenarios(direction)}
        for name in FAST:
            key = f"{direction}-{name}"
            record = archive[key]
            try:
                check(direction, cases[name], record, manifest["acceptance"]["observed_mer_absolute_db"])
            except (ValueError, RuntimeError) as error:
                raise ValueError(f"MERLIN-FEC-impairments-v1 {key} {record['inputs']['point']} {error}\n"
                                 f"python tools/testing/fec_benchmark/characterize.py run --direction {direction} "
                                 f"--case {name} --output docs/development/local/shaped-repro") from error
            print(key, "verified", flush=True)
    print(f"Impairment replay passed in {time.monotonic() - started:.3f}s")


if __name__ == "__main__":
    main()
