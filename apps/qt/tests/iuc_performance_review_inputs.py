#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Create fresh native review inputs from the shipped admitted 50 kHz workbench."""

import argparse
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
EXAMPLE = ROOT / "examples/workbench/upstream/ideal-50khz/workbench.merlin.json"
# Allow the native UI to request Stop after at least one fully compared grant.
PARTIAL_REVIEW_GRANTS = 128
# The receiver regression uses the same zero channel and finite iteration setting.
FAULT_ITERATION_LIMIT = 2
NOISE_SEED_BYTES = 32


def write_fixture(directory: Path, scenario: str) -> None:
    """Write only input configuration; MERLIN executes and derives every result."""
    project = json.loads(EXAMPLE.read_text(encoding="utf-8"))
    contents = project["contents"]
    document = json.loads(contents["input"]["document"])
    simulation = document["simulation"]
    if scenario == "dynamic-reference":
        # This repository example contains two real configured target grids and an interpolation policy.
        document = json.loads((ROOT / "examples/cli/upstream/us-synthetic-playback.json").read_text(encoding="utf-8"))
    elif scenario == "alternate-iuc":
        simulation["selected_iuc"] = 13  # Second advertised scheduled-data profile in this example.
    elif scenario == "partial":
        for settings in (simulation, contents["options"]):
            settings["grants"] = PARTIAL_REVIEW_GRANTS
    elif scenario == "fec-only":
        for settings in (simulation, contents["options"]):
            settings["retained_taps"].remove("RxEqualized")
    elif scenario == "failure":
        simulation["channel"] = {
            "taps": [{"re": 0.0, "im": 0.0}],
            "noise_variance": 0.0, "noise_seed": [1] * NOISE_SEED_BYTES,
            "delay_samples": 0, "phase_radians": 0.0, "frequency_offset_hz": 0.0,
        }
        simulation["ldpc_iterations"] = FAULT_ITERATION_LIMIT
    contents["input"]["document"] = json.dumps(document)
    with (directory / f"{scenario}.merlin.json").open("x", encoding="utf-8") as output:
        json.dump(project, output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="existing directory for new workbenches")
    args = parser.parse_args()
    for case in ("partial", "fec-only", "failure", "alternate-iuc", "dynamic-reference"):
        write_fixture(args.directory, case)
