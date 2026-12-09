#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the downstream CMTS wizard, native file selectors and project round trip on X11."""
from __future__ import annotations

import argparse
import base64
import json
from pathlib import Path
import time

from full_width_review import (
    KEY_SETTLE_SECONDS, NativePicker, PICKER_DEADLINE_SECONDS, POLL_SECONDS,
    X11_CURRENT_TIME, X11_REVERT_TO_PARENT,
)
from native_review_session import session

WINDOW_TITLE = "MERLIN — DOCSIS OFDM/OFDMA Simulation Workbench"
EXPORT_TITLE = "Export synthetic modulation profile PNM"
REVIEW_TIMEOUT_SECONDS = 150
# CM-OSSI Table 80 places the four-byte capture time after the six-byte PNM prefix.
PROFILE_TIMESTAMP = slice(6, 10)
PROFILE_COUNT_OFFSET = 17
REVIEW_PROFILE_IDS = frozenset(range(8))


def press_in_window(picker: NativePicker, title: str, key: str) -> None:
    """Deliver a real keypress to a visible window owned by this review's application."""
    deadline = time.monotonic() + PICKER_DEADLINE_SECONDS
    while not (window := picker.locate(title)):
        if time.monotonic() > deadline:
            raise TimeoutError(f"Window did not open: {title}")
        time.sleep(POLL_SECONDS)
    picker.x.XSetInputFocus(picker.display, window, X11_REVERT_TO_PARENT, X11_CURRENT_TIME)
    picker.x.XFlush(picker.display)
    time.sleep(KEY_SETTLE_SECONDS)
    picker.press(key)


def verify_profile(project: Path, profile: Path, started: int) -> None:
    """Compare original profile bytes, the saved timestamp and user-selected modulation spans."""
    section = json.loads(project.read_bytes())["sections"]["profile"]
    wire = profile.read_bytes()
    epoch = section["cmts_design"]["epoch"]
    if not started <= epoch <= int(time.time()) or epoch != int.from_bytes(wire[PROFILE_TIMESTAMP], "big"):
        raise ValueError("Workbench and PNM must retain the same workstation timestamp.")
    if base64.b64decode(section["file"]["base64"], validate=True) != wire:
        raise ValueError("The exported binary differs from the saved Workbench profile.")
    design = section["cmts_design"]
    ids = {design["profile_id"], *(p["profile_id"] for p in design["other_profiles"])}
    if ids != REVIEW_PROFILE_IDS or wire[PROFILE_COUNT_OFFSET] != len(ids):
        raise ValueError("The single exported PNM and the reopened project must contain all eight profiles.")
    if len(design["spans"]) != 1:
        raise ValueError("The saved Workbench lost its modulation span.")
    span = design["spans"][0]
    if (span["modulation"], span.get("skip_modulation")) != ("Qam1024", "Qam64"):
        raise ValueError("The saved Workbench lost the MainModulation and SkipModulation pair.")


def review(binary: Path, output: Path, source_qml: bool = False) -> None:
    """Save the draft PNM, reopen its Workbench and compare both original binary payloads."""
    output.mkdir(parents=True, exist_ok=False)
    png = output / "cmts-wizard.png"
    profile = output / "synthetic.bin"
    project = output / "channel.merlin.json"
    command = [binary, "--iuc-performance-review", "cmts-wizard-dark-native", png]
    if source_qml:
        command.append("--review-source-qml")
    started = int(time.time())
    events: list[str] = []
    with session(command, output, REVIEW_TIMEOUT_SECONDS) as (process, picker, records):
        for marker, action in records:
            if marker == "CMTS_WIZARD_REVIEW":
                break
            if marker != "CMTS_PICKER":
                continue
            events.append(action)
            if action == "keyboard":
                press_in_window(picker, WINDOW_TITLE, "space")
            elif action == "cancel":
                press_in_window(picker, EXPORT_TITLE, "Escape")
            elif action == "export":
                picker.select(EXPORT_TITLE, profile)
            elif action in {"save", "open"}:
                picker.select("Save MERLIN Workbench" if action == "save" else "Open MERLIN Workbench", project)
        if process.wait(timeout=PICKER_DEADLINE_SECONDS) != 0:
            raise RuntimeError(f"Wizard failed; see {output / 'native.log'}")
    if events != ["keyboard", "cancel", "export", "save", "open"]:
        raise RuntimeError(f"Unexpected wizard events: {events}")
    if not png.is_file():
        raise ValueError("The native wizard screenshot is missing.")
    verify_profile(project, profile, started)
    print(f"Native wizard round trip passed: {output}")


def main() -> None:
    """Run the review with a caller-selected native executable and new evidence directory."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--source-qml", action="store_true", help="use checkout QML with a debug executable")
    args = parser.parse_args()
    review(args.binary.resolve(strict=True), args.output.resolve(), args.source_qml)


if __name__ == "__main__":
    main()
