#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Render native channel-workbench checkpoints from shipped directional projects."""
from __future__ import annotations
from collections.abc import Iterable
from full_width_review import NativePicker
import argparse
import ctypes
import json
from pathlib import Path

from native_review_session import session

ROOT = Path(__file__).resolve().parents[3]
CASES = ("ideal", "ideal-light", "model", "measured", "measured-model", "no-run",
         "physical", "correction", "composite", "input-chooser", "output-chooser",
         "input-spectrum", "output-spectrum", "input-qam", "output-qam", "preview", "applied", "rejected",
         "input-qam-light", "input-qam-zoom", "input-qam-pan", "input-qam-reset", "downstream", "downstream-qam", "downstream-designer", "downstream-designer-light", "output-qam-equalized", "output-qam-iuc11",
         "output-qam-iuc12-25khz", "output-qam-iuc12-50khz")
REVIEW_TIMEOUT_SECONDS = 120
# Same short observation as the Rust full-width receiver parity test.
IUC_REVIEW_PAYLOAD_BITS = 1501


WHEEL_UP = 4
LEFT_BUTTON = 1
DRAG_PIXELS = 45
XTEST_DELAY_MS = 20


def pointer_input(picker: NativePicker, action: str, x: int, y: int) -> None:
    """Send actual X11 wheel, drag and click events to the reported Qt widget."""
    motion = picker.xtest.XTestFakeMotionEvent
    button = picker.xtest.XTestFakeButtonEvent
    motion.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_ulong]
    button.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
    motion(picker.display, -1, x, y, 0)
    code = WHEEL_UP if action == "wheel" else LEFT_BUTTON
    button(picker.display, code, True, XTEST_DELAY_MS)
    if action == "drag":
        motion(picker.display, -1, x + DRAG_PIXELS, y - DRAG_PIXELS, XTEST_DELAY_MS)
    button(picker.display, code, False, XTEST_DELAY_MS)
    picker.x.XFlush(picker.display)


def render(output: Path, cases: Iterable[str], source_qml: bool = False) -> None:
    """Use an isolated desktop profile and a new output path for every checkpoint."""
    output.mkdir(parents=True, exist_ok=True)
    for case in cases:
        source = "synthetic-rxmer-50khz" if case.startswith("measured") else "ideal-50khz" if case.startswith("output") else "ideal-25khz"
        stem = "channel-wb-" + case
        direction = "downstream" if case.startswith("downstream") else "upstream"
        if direction == "downstream":
            source = "single"
        project = ROOT / "examples/workbench" / direction / source / "workbench.merlin.json"
        case_output = output / stem
        case_output.mkdir()
        if case.startswith("output-qam-iuc"):
            iuc = 11 if case == "output-qam-iuc11" else 12
            spacing = "25khz" if case.endswith("25khz") else "50khz"
            project = ROOT / "examples/workbench/upstream/full-width-iuc-performance" / spacing / f"iuc-{iuc}.merlin.json"
            document = json.loads(project.read_text())
            document["contents"]["options"]["execution_policy"]["requested_bits"] = IUC_REVIEW_PAYLOAD_BITS
            project = case_output / f"iuc-{iuc}-visual-review.merlin.json"
            project.write_text(json.dumps(document))
        binary = "debug" if source_qml else "release"
        command = [str(ROOT / "apps/qt/target" / binary / "merlin-qt"), "--workbench",
                   str(project),
                   "--execution-review", stem, str(output / (stem + ".png"))]
        if source_qml:
            command.append("--review-source-qml")
        with session(command, case_output, REVIEW_TIMEOUT_SECONDS) as (process, picker, records):
            for marker, data in records:
                if marker == "QAM_POINTER":
                    action, x, y = data.split()
                    pointer_input(picker, action, int(x), int(y))
            if process.wait(timeout=REVIEW_TIMEOUT_SECONDS):
                raise RuntimeError(f"{stem} failed, see {case_output / 'native.log'}")
        if not (output / (stem + ".png")).is_file():
            raise RuntimeError(f"Missing {stem} capture")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--case", choices=CASES, action="append")
    parser.add_argument("--source-qml", action="store_true")
    arguments = parser.parse_args()
    render(arguments.output.resolve(), arguments.case or CASES, arguments.source_qml)
