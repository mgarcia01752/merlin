#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Verify native wizard Save and fresh-process Open with a real Linux Qt installation."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from native_review_session import session

# Allow slow software-rendered native desktop runs to finish on the development VM.
REVIEW_TIMEOUT_SECONDS = 180


def verify_source(project: Path, spacing: str, fm: bool = False) -> None:
    """Verify the saved upstream recipe, its source digest and selected physical settings."""
    saved = json.loads(project.read_bytes())
    contents = saved["contents"]["input"]
    source = contents["basic_document"].encode()
    recipe = json.loads(source)
    for text, digest in (("basic_document", "basic_sha256"), ("generated_document", "generated_sha256"),
                         ("document", "document_sha256")):
        if hashlib.sha256(contents[text].encode()).hexdigest() != contents[digest]:
            raise ValueError(f"Saved {text} failed its provenance check.")
    channel = recipe["channel"]
    profiles = {profile["iuc"]: profile for profile in recipe["iuc_profiles"]}
    spacing_hz = int(spacing) * 1_000
    first_center = 5_000_000 + spacing_hz
    widest_whole_slots_hz = 94_800_000
    override = profiles[5]["frequency_overrides"][0]
    if (channel["operating_region"] != "high_split"
            or channel["lower_frequency_hz"] != first_center
            or channel["upper_frequency_hz"] != first_center + widest_whole_slots_hz):
        raise ValueError("Saved project changed the operating region or carrier bounds.")
    if (len(channel["excluded_bands"]), len(channel["unused_bands"])) != (2 if fm else 1, 1):
        raise ValueError("Saved project changed the excluded or unused RF bands.")
    if fm and channel["excluded_bands"] != [
        {"lower_frequency_hz": first_center + 20_000_000, "upper_frequency_hz": first_center + 24_000_000},
        {"lower_frequency_hz": first_center + 82_800_000, "upper_frequency_hz": first_center + 94_800_000},
    ]:
        raise ValueError("Saved FM or manual interval moved.")
    if (override["modulation"] != "64qam"
            or override["pilot_pattern"] != profiles[5]["default_pilot_pattern"]
            or recipe["simulation"]["grants"] != 2):
        raise ValueError("Saved project changed the mixed pilot assignment or grant count.")
    if (contents["generated_document"] != contents["document"]
            or sorted(row["iuc"] for row in recipe["iuc_profiles"]) != [5, 13]
            or recipe["simulation"]["assigned_iucs"] != [5, 13]
            or recipe["simulation"]["selected_iuc"] != 13
            or recipe["channel"]["subcarrier_spacing_khz"] != int(spacing)):
        raise ValueError("Saved configuration differs from the checked recipe.")


def exercise(binary: Path, output: Path, spacing: str, fm: bool = False) -> None:
    """Save the wizard project, inspect its original source and execute it in a new process."""
    project = output / "channel.merlin.json"
    for phase in ("create", "reopen"):
        directory = output / phase
        directory.mkdir(parents=True, exist_ok=False)
        preset = "fm-" if fm else ""
        command = [binary, "--execution-review", f"upstream-wizard-{preset}{spacing}-{phase}", directory / "wizard.png"]
        if binary.parent.name == "debug":
            command.append("--review-source-qml")
        with session(command, directory, REVIEW_TIMEOUT_SECONDS) as (process, picker, records):
            for marker, data in records:
                if marker == "WIZARD_PICKER":
                    picker.select("Save MERLIN Upstream Workbench" if data == "save" else "Open MERLIN Workbench", project)
            if process.wait() != 0:
                raise RuntimeError(f"Review failed; see {directory / 'native.log'}")
        if phase == "create":
            verify_source(project, spacing, fm)
        elif "MERLIN_WIZARD_RESULT" not in (directory / "native.log").read_text():
            raise ValueError("Missing actual receiver report after fresh-process Open.")


def main() -> None:
    """Launch the native review using the specified binary, output directory and spacing."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("spacing", choices=("25", "50"))
    parser.add_argument("--fm", action="store_true", help="Exercise the guarded FM exclusion with the manual bands.")
    args = parser.parse_args()
    exercise(args.binary.resolve(strict=True), args.output.resolve(), args.spacing, args.fm)


if __name__ == "__main__":
    main()
