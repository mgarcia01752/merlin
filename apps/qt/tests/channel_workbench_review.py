#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Render native channel-workbench checkpoints from shipped directional projects."""
import argparse
import os
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[3]
CASES = ("ideal", "ideal-light", "model", "measured", "measured-model", "no-run",
         "physical", "correction", "composite", "input-chooser", "output-chooser",
         "input-spectrum", "output-spectrum", "input-qam", "output-qam", "preview", "applied", "rejected")
REVIEW_TIMEOUT_SECONDS = 120


def render(output, cases):
    """Use an isolated desktop profile and a new output path for every checkpoint."""
    output.mkdir(parents=True, exist_ok=True)
    sdk = ROOT / "local/qt/6.8.3/gcc_64"
    env = {**os.environ, "QT_QPA_PLATFORM": "xcb", "QT_QUICK_BACKEND": "software",
           "QT_QUICK_CONTROLS_STYLE": "Fusion", "QT_PLUGIN_PATH": str(sdk / "plugins"),
           "QML_IMPORT_PATH": str(sdk / "qml"), "LD_LIBRARY_PATH": str(sdk / "lib"),
           "XDG_CONFIG_HOME": str(output / "config"), "XDG_CACHE_HOME": str(output / "cache")}
    for case in cases:
        source = "synthetic-rxmer-50khz" if case.startswith("measured") else "ideal-50khz" if case.startswith("output") else "ideal-25khz"
        stem = "channel-wb-" + case
        command = [str(ROOT / "apps/qt/target/release/merlin-qt"), "--workbench",
                   str(ROOT / "examples/workbench/upstream" / source / "workbench.merlin.json"),
                   "--execution-review", stem, str(output / (stem + ".png"))]
        with (output / (stem + ".log")).open("x") as log:
            subprocess.run(command, env=env, stdout=log, stderr=subprocess.STDOUT,
                           check=True, timeout=REVIEW_TIMEOUT_SECONDS)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--case", choices=CASES, action="append")
    arguments = parser.parse_args()
    render(arguments.output.resolve(), arguments.case or CASES)
