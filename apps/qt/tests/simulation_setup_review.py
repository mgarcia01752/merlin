#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Exercise the atomic Simulation Setup dialog on a full-width master using the native desktop."""
from __future__ import annotations
from review_types import ReviewRecord
import argparse
import json
import math
from pathlib import Path
from statistics import fmean
import time

from full_width_review import (
    KEY_SETTLE_SECONDS, PICKER_TITLES, ROOT, X11_CURRENT_TIME, X11_REVERT_TO_PARENT, write_json,
)
from iuc_selection_review import MEASUREMENTS, PNG_SIGNATURE, PROJECTS, decoded_project, digest, expected_selection, read, require
from native_review_session import session

SETUP_DEADLINE_SECONDS = 5 * 60
ADJUSTED_BITS = 512 * 1024 * 8
CLEAN_IUC = 13
EXPECTED_KEYS = ("space", "Tab")


def verify_receiver(report: ReviewRecord, reference: list[float | None]) -> ReviewRecord:
    """Check independently compared source bits, decoder results, physical MER and reference input."""
    actual = report.pop("actual_mer")
    configured = report.pop("reference_db")
    require(reference == configured, "rendered reference differs from the embedded measurement")
    require(len(actual) == len(reference) and all(v is not None and math.isfinite(v) for v in actual),
            "missing actual CMTS receiver MER")
    verify = report["verification"]
    fec = report["fec"]
    require(report["iuc"] == CLEAN_IUC and report["status"] == "Completed", "wrong transmitting IUC or outcome")
    require([row["loading"] for row in report["loading"] if row["allocation"] == "allocated"] == [4], "wrong actual modulation")
    require(verify["compared_source_bits"] == ADJUSTED_BITS and verify["bit_errors"] == 0 and verify["ber"] == 0
            and verify["reference_recovered"] and verify["unverified_source_bits"] == 0, "512 KiB IUC 13 independent verification")
    require(fec["total_cw"] > 0 and fec["total_cw"] == fec["clean_cw"] == sum(fec["iterations_histogram"])
            and fec["ufec"] == 0 and fec["ccw"] == 0, "unexpected full-width IUC 13 FEC")
    report["receiver_mer_db"] = {"carriers": len(actual), "mean": fmean(actual), "min": min(actual), "max": max(actual)}
    return report


def run(spacing: int, output: Path, binary: Path) -> None:
    """Inspect one native New, Open, Preview, rejection, Apply, Pause, Resume and Save/Open sequence."""
    output = output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    master = PROJECTS / f"{spacing}khz/master.merlin.json"
    saved = output / "iuc-13-512kib.merlin.json"
    paths = {"original": master, "save-as": saved, "reopen": saved}
    reference = read(MEASUREMENTS / f"{spacing}khz/provenance.json")["readings_db"]
    command = [str(binary.resolve()), "--iuc-performance-review", f"simulation-setup-{spacing}", str(output / "setup.png")]
    receipt = {"source": str(master.relative_to(ROOT)), "source_sha256": digest(master),
               "executable_sha256": digest(binary), "keys": [], "files": [], "images": [], "runs": []}
    started = time.monotonic()
    process = None
    try:
        with session(command, output, SETUP_DEADLINE_SECONDS) as (process, picker, records):
            complete = False
            for marker, data in records:
                if marker == "FULL_WIDTH_PICKER":
                    tag = data.strip()
                    require(tag == list(paths)[len(receipt["files"])], "unexpected picker")
                    window = picker.select(PICKER_TITLES[tag], paths[tag])
                    receipt["files"].append({"tag": tag, "window": window, "path": str(paths[tag])})
                elif marker == "SETUP_KEY":
                    event = json.loads(data)
                    key = event["key"]
                    require(key == EXPECTED_KEYS[len(receipt["keys"])], "unexpected keyboard operation")
                    window = picker.locate(event["title"])
                    require(window is not None, "native workbench window not found for keyboard exercise")
                    picker.x.XSetInputFocus(picker.display, window, X11_REVERT_TO_PARENT, X11_CURRENT_TIME)
                    picker.x.XFlush(picker.display)
                    time.sleep(KEY_SETTLE_SECONDS)
                    picker.press(key)
                    receipt["keys"].append(key)
                elif marker == "SETUP_IMAGE":
                    image = json.loads(data)
                    file = Path(image["path"])
                    require(file.parent == output and file.read_bytes().startswith(PNG_SIGNATURE), "missing native PNG")
                    receipt["images"].append(image)
                elif marker == "SETUP_REJECTION":
                    receipt["rejection"] = data.strip()
                elif marker == "SETUP_ACCEPTED":
                    receipt["configuration"] = json.loads(data)
                elif marker == "SETUP_LIVE":
                    receipt["live_progress"] = json.loads(data)
                elif marker == "SETUP_RECEIVER":
                    report = json.loads(data)
                    write_json(output / ("reopened-receiver.json" if report["reopened"] else "receiver.json"), report)
                    receipt["runs"].append(verify_receiver(report, reference))
                elif marker == "SETUP_COMPLETE":
                    complete = Path(data.strip()) == saved
            require(process.returncode == 0 and complete, f"native review failed; inspect {output / 'native.log'}")
        require(receipt["keys"] == list(EXPECTED_KEYS) and len(receipt["files"]) == len(paths), "missing interaction")
        require(receipt.get("rejection") and receipt.get("configuration") and receipt.get("live_progress"),
                "missing rejection, accepted plan or live counter")
        require(len(receipt["images"]) == 4 and digest(master) == receipt["source_sha256"], "missing view or original changed")
        first, replay = receipt["runs"]
        for field in ("iuc", "loading", "status", "progress", "fec", "verification", "receiver_mer_db"):
            require(first[field] == replay[field], f"reopened scientific result changed: {field}")
        require(first["app_session"] != replay["app_session"] and first["scientific_run"] != replay["scientific_run"],
                "reopen reused the original run")
        target = expected_selection(PROJECTS / f"{spacing}khz/iuc-13.merlin.json", CLEAN_IUC)
        target["contents"]["options"]["execution_policy"]["requested_bits"] = ADJUSTED_BITS
        require(decoded_project(saved) == target, "Save As changed other scientific configuration")
        receipt["saved_sha256"] = digest(saved)
        receipt["success"] = True
    except BaseException as error:
        receipt["error"] = str(error)
        raise
    finally:
        receipt["exit_code"] = process.returncode if process is not None else None
        receipt["seconds"] = time.monotonic() - started
        write_json(output / "results.json", receipt)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("spacing", type=int, choices=(25, 50))
    parser.add_argument("output", type=Path, help="Fresh directory for screenshots and native evidence")
    parser.add_argument("--binary", type=Path, default=ROOT / "apps/qt/target/release/merlin-qt")
    args = parser.parse_args()
    run(args.spacing, args.output, args.binary)
