#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Capture the CMTS Receiver from one actual shipped project on an isolated X display."""
from __future__ import annotations
import argparse
from pathlib import Path
import hashlib
import json
import os
import signal
import subprocess
import time

from full_width_review import GUI_DEADLINE_SECONDS, NativePicker, POLL_SECONDS, ROOT

RECEIVER_CASES = {
    "25k-09": "25khz/iuc-09.merlin.json",
    "50k-13": "50khz/iuc-13.merlin.json",
    "50k-13-no-history": "50khz/iuc-13.merlin.json",
    "50k-13-partial": "50khz/iuc-13.merlin.json",
}
EXPECTED_VIEWS = ("", "-light-compact", "-rx_input", "-rx_input-linear", "-rx_fft", "-rx_estimate",
                  "-rx_equalized", "-rx_soft", "-fec", "-iuc_performance")
OBSERVATION_ROOT = ROOT / "examples/workbench/upstream/full-width-iuc-performance"


def run(case: str, output: Path, binary: Path) -> None:
    """Run a single project through all views and File/Open its opposite numerology."""
    if not os.environ.get("DISPLAY"):
        raise ValueError("Run on an isolated X display, for example with xvfb-run -a.")
    output = output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    project = OBSERVATION_ROOT / RECEIVER_CASES[case]
    alternate = OBSERVATION_ROOT / RECEIVER_CASES["50k-13" if case == "25k-09" else "25k-09"]
    digest = hashlib.sha256(project.read_bytes()).digest()
    stem = "cmts-receiver-" + case
    sdk = Path(os.environ["QT_SDK_DIR"])
    env = {**os.environ, "LC_ALL": "C.UTF-8", "QT_QPA_PLATFORM": "xcb", "QT_QUICK_BACKEND": "software",
           "QT_QUICK_CONTROLS_STYLE": "Fusion", "LD_LIBRARY_PATH": str(sdk / "lib"),
           "QML_IMPORT_PATH": str(sdk / "qml"), "QT_PLUGIN_PATH": str(sdk / "plugins"),
           "XDG_CONFIG_HOME": str(output / "config"), "XDG_CACHE_HOME": str(output / "cache"),
           "GSETTINGS_BACKEND": "memory"}
    source = project
    if case.endswith("-no-history"):
        # Exercise real unavailable-history behavior. Preserve the original input and exact payload policy.
        document = json.loads(project.read_text(encoding="utf-8"))
        contents = document["contents"]
        contents["options"].update(retained_taps=[], retained_points=0)
        contents["receiver_observations"] = {"maximum_frames": 0, "maximum_scalar_slots": 0}
        source = output / "no-retained-history.merlin.json"
        source.write_text(json.dumps(document), encoding="utf-8")
    command = [str(binary.resolve()), "--workbench", str(source), "--ofcfg-review", stem, str(output / (stem + ".png"))]
    log_path = output / "native.log"
    with log_path.open("xb") as log, log_path.open("r", encoding="utf-8", errors="replace") as reader:
        process = subprocess.Popen(command, env=env, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT,
                                   start_new_session=True)
        picker = None
        try:
            picker = NativePicker(process.pid)
            end = time.monotonic() + GUI_DEADLINE_SECONDS
            complete = False
            while time.monotonic() < end:
                line = reader.readline()
                if line:
                    if "MERLIN_CMTS_RX_PICKER" in line:
                        picker.select("Open MERLIN Workbench", alternate)
                    if "MERLIN_CMTS_RX_COMPLETE" in line:
                        complete = str(alternate) in line
                elif process.poll() is not None:
                    break
                else:
                    time.sleep(POLL_SECONDS)
            if not complete or process.poll() != 0:
                raise RuntimeError(f"Native receiver review failed. See {log_path}")
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGTERM)
                process.wait()
            if picker:
                picker.close()
    views = ("-before-start",) + (EXPECTED_VIEWS[:3] if case.endswith("-no-history") else EXPECTED_VIEWS)
    for view in views:
        png = output / (stem + view + ".png")
        with png.open("rb") as image:
            if image.read(8) != b"\x89PNG\r\n\x1a\n":
                raise RuntimeError(f"Missing native PNG: {png}")
    if hashlib.sha256(project.read_bytes()).digest() != digest:
        raise RuntimeError("Source workbench changed during receiver inspection")
    print(f"{case}: {len(views)} native screenshots and project replacement verified in {output}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", choices=RECEIVER_CASES)
    parser.add_argument("output", type=Path, help="Fresh directory for native images and test evidence")
    parser.add_argument("--binary", type=Path, default=ROOT / "apps/qt/target/release/merlin-qt")
    args = parser.parse_args()
    run(args.case, args.output, args.binary)
