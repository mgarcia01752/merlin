# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Collect or replay selected frequency-dependent and physical receiver experiments."""
from __future__ import annotations

import argparse
import gzip
import json
import time
from dataclasses import asdict
from pathlib import Path

import merlin._native as native

from checkpoints import canonical, digest, identity, publish, terminal, verify_counts
from impairments import EXAMPLES, Observation, downstream, references, upstream
from native_points import Direction
from scenarios import Case, PAYLOAD_BITS, scenarios

# Representative cases cover all Designer effects, mixed and single-echo paths.
FAST = ("tilt-12", "tilt+12", "ripple16", "notch15", "protected", "random5-41",
        "regions-notch", "echo16_-20_compensated")
# Carry physical samples and targets for figure regeneration without a simulation build.
PUBLISHED = ("flat", "tilt-12", "tilt+12", "ripple16", "notch15", "protected", "random5-41",
             "regions-notch", "alternate", "zero-slot")


def inputs(direction: Direction, case: Case) -> dict[str, object]:
    """Identify the scenario and installed implementation independently of timing."""
    return {"point": asdict(case.point(direction)), "case": asdict(case), "recipe": case.recipe(direction),
            "engine": digest(Path(native.__file__)), "drivers": {
                name: digest(Path(__file__).with_name(name + ".py"))
                for name in ("native_points", "impairments", "scenarios")},
            "template": digest(EXAMPLES / "basic-uniform-50khz.json") if direction == Direction.UPSTREAM else None}


def measured(direction: Direction, case: Case) -> Observation:
    """Reject incomplete runs and mismatched native source counters."""
    observation = downstream(case) if direction == Direction.DOWNSTREAM else upstream(case)
    result = observation.result
    verify_counts(result, PAYLOAD_BITS)
    if not terminal(result):
        raise ValueError(f"{direction} {case}: incomplete {result['status']}")
    return observation


def collect(output: Path, direction: Direction, case: Case) -> None:
    """Publish compact observations and a separate, lossless input grid for selected plots."""
    source = inputs(direction, case)
    destination = output / f"{direction}-{case.name}.json"
    grid = destination.with_suffix(".json.gz")
    if destination.exists():
        saved = json.loads(destination.read_bytes())
        if (saved["inputs"] != source or identity(saved["result"]) != saved["digest"]
                or (saved["grid"] and digest(grid) != saved["grid"])):
            raise ValueError(f"Incompatible or altered case {destination}")
        return
    started = time.monotonic()
    result, carriers, response = measured(direction, case)
    elapsed = time.monotonic() - started
    checksum = None
    if case.name in PUBLISHED:
        with grid.open("xb") as stream:
            stream.write(gzip.compress(canonical(carriers), mtime=0))
        checksum = digest(grid)
    data = {"counts": result, "response": response, "gross_shannon_db": references(carriers),
            "input_grid": identity(carriers)}
    publish(destination, {"inputs": source, "result": data, "digest": identity(data),
                          "grid": checksum, "seconds": elapsed})
    print(direction, case.name, result["status"], result["bit_errors"], result["ufec"], round(elapsed, 3), flush=True)


def archive(source: Path, output: Path) -> None:
    """Require the complete scenario inventory and verify every stored result before export."""
    records = {}
    output.mkdir(exist_ok=True, parents=True)
    for direction in Direction:
        for case in scenarios(direction):
            key = f"{direction}-{case.name}"
            record = json.loads((source / f"{key}.json").read_bytes())
            if record["inputs"] != inputs(direction, case) or record["digest"] != identity(record["result"]):
                raise ValueError(f"Incompatible record {key}")
            if case.name in PUBLISHED:
                grid = source / f"{key}.json.gz"
                if (digest(grid) != record["grid"]
                        or identity(json.loads(gzip.decompress(grid.read_bytes()))) != record["result"]["input_grid"]):
                    raise ValueError(f"Grid mismatch {key}")
                with (output / grid.name).open("xb") as stream:
                    stream.write(grid.read_bytes())
            records[key] = record
    with (output / "cases.json").open("x", encoding="utf-8") as stream:
        json.dump(records, stream, sort_keys=True, indent=2, allow_nan=False)
        stream.write("\n")


def main() -> None:
    """Select bounded native experiments or prepare a fresh publication directory."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("list", "run", "archive"))
    parser.add_argument("--direction", type=Direction, choices=list(Direction), nargs="+", default=list(Direction))
    parser.add_argument("--case", choices=sorted({case.name for d in Direction for case in scenarios(d)}), nargs="+")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--source", type=Path)
    args = parser.parse_args()
    if args.mode != "list" and args.output is None:
        parser.error("Choose an output directory")
    if args.mode == "archive":
        if args.source is None:
            parser.error("Select a complete input collection")
        archive(args.source, args.output)
        return
    selected = [(d, case) for d in args.direction for case in scenarios(d) if not args.case or case.name in args.case]
    if not selected:
        parser.error("No applicable scenarios")
    for direction, case in selected:
        if args.mode == "list":
            print(direction, case)
        else:
            args.output.mkdir(exist_ok=True, parents=True)
            collect(args.output, direction, case)


if __name__ == "__main__":
    main()
