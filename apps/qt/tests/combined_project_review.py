# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Drive separate native processes through paired Open, simulations, Save and restart."""
from __future__ import annotations
import argparse
import json
from pathlib import Path

from native_review_session import ROOT, session

WORKBENCH = ROOT / "examples/workbench"
EXAMPLE = WORKBENCH / "combined/ds-us-full-workbench.merlin.json"
BINARY = ROOT / "apps/qt/target/release/merlin-qt"
SESSION_SECONDS = 35 * 60


def run(output: Path, case: str, project: Path, destination: Path) -> None:
    """Exercise a combined project in the native workbench and retain the selected review evidence."""
    directory = output / case
    directory.mkdir()
    command = [BINARY, "--iuc-performance-review", case, directory / (case + ".png")]
    complete = False
    with session(command, directory, SESSION_SECONDS) as (process, picker, events):
        for marker, data in events:
            if marker == "COMBINED_PICKER":
                if data == "open":
                    picker.select("Open MERLIN Workbench", project)
                elif data == "save":
                    picker.select("Save Combined MERLIN Workbench", destination)
                else:
                    raise RuntimeError(data)
            elif marker == "COMBINED_COMPLETE":
                complete = data == case
        if process.wait() or not complete:
            raise RuntimeError(f"{case} failed; inspect {directory / 'native.log'}")


def main() -> None:
    """Run the requested combined-project review cases from the command line."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    output = parser.parse_args().output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    destination = output / "saved.merlin.json"
    run(output, "combined-initial", EXAMPLE, destination)
    original = json.loads(EXAMPLE.read_bytes())
    saved = json.loads(destination.read_bytes())
    assert saved["projects"]["downstream"] == original["projects"]["downstream"]
    assert saved["projects"]["upstream"] != original["projects"]["upstream"]
    run(output, "combined-reopen", destination, destination)
    original["projects"] = {
        "downstream": (WORKBENCH / "downstream/single/workbench.merlin.json").read_text(),
        "upstream": (WORKBENCH / "upstream/full-width-iuc-performance/25khz/master.merlin.json").read_text(),
    }
    alternate = output / "alternate.merlin.json"
    alternate.write_text(json.dumps(original))
    run(output, "combined-alternate", alternate, destination)


if __name__ == "__main__":
    main()
