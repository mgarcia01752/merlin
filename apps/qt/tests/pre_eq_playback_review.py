# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Use a new private output directory inside the repository for this native review."""
from __future__ import annotations
import argparse
import json
import os
from pathlib import Path

from native_review_session import ROOT, session

UPSTREAM = ROOT / "examples/workbench/upstream"
BINARY = ROOT / "apps/qt/target/release/merlin-qt"


def run(output: Path, case: str, project: Path, mismatch: Path, saved: Path) -> None:
    """Exercise the selected Pre-Eq playback case and retain the native evidence."""
    directory = output / case
    directory.mkdir()
    command = [BINARY, "--execution-review", case, directory / "correction.png"]
    if os.environ.get("MERLIN_REVIEW_SOURCE_QML") == "1":
        command[0] = ROOT / "apps/qt/target/debug/merlin-qt"
        command.append("--review-source-qml")
    complete = False
    with session(command, directory, 120) as (process, picker, records):
        for marker, data in records:
            if marker == "PREEQ_PICKER":
                if data == "save":
                    picker.select("Save MERLIN Upstream Workbench", saved)
                else:
                    picker.select("Open MERLIN Workbench", project if data == "open" else mismatch)
            elif marker == "PREEQ_COMPLETE":
                complete = data == case
        if process.wait() or not complete:
            raise RuntimeError(f"Native review failed. See {directory / 'native.log'}")


def main() -> None:
    """Select a playback scenario and output directory from the command line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    output = parser.parse_args().output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    november = UPSTREAM / "pre-eq-packed-snapshots/workbench.merlin.json"
    july = UPSTREAM / "pre-eq-multipart-ranging/workbench.merlin.json"
    bad = json.loads(november.read_bytes())
    plan = json.loads(bad["contents"]["input"]["document"])
    plan["pre_eq_events"][0]["source"]["bytes"][16] ^= 1
    bad["contents"]["input"]["document"] = json.dumps(plan)
    mismatch = output / "wrong-alias.merlin.json"
    mismatch.write_text(json.dumps(bad))
    saved = output / "reopened.merlin.json"
    run(output, "preeq-november", november, mismatch, saved)
    assert json.loads(saved.read_bytes())["contents"]["input"] == json.loads(november.read_bytes())["contents"]["input"]
    run(output, "preeq-reopen", saved, mismatch, saved)
    run(output, "preeq-july", july, mismatch, saved)


if __name__ == "__main__":
    main()
