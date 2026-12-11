#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Open one native master, run each transmitting IUC and independently rerun the saved IUC."""
from __future__ import annotations
from collections.abc import Sequence
from review_types import ReviewRecord
import argparse
import hashlib
import json
import math
import time
from pathlib import Path

from full_width_review import PICKER_TITLES, ROOT, summarize, write_json
from native_review_session import session

COLLECTION = "full-width-iuc-performance"
PROJECTS = ROOT / "examples/workbench/upstream" / COLLECTION
MEASUREMENTS = ROOT / "examples/measurements/upstream/rxmer" / COLLECTION
FIXTURE_RESULTS = ROOT / "docs/development/features/profile-performance/full-width-results.json"
IUC_SERIES = (9, 10, 11, 12, 13, 13)
RUN_SEQUENCE_TIMEOUT_SECONDS = 90 * 60
FLOAT_COMPARISON_TOLERANCE = 1e-10
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def require(condition: bool, message: str) -> None:
    """Fail the review with the supplied explanation when an invariant is violated."""
    if not condition:
        raise ValueError(message)


def read(path: Path) -> ReviewRecord:
    """Decode the JSON review record at the supplied path."""
    return json.loads(path.read_bytes())


def digest(path: Path) -> str:
    """Fingerprint the file bytes for comparison with the captured measurement."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def decoded_project(path: Path) -> ReviewRecord:
    """Decode the embedded upstream project for provenance checks."""
    document = read(path)
    input_record = document["contents"]["input"]
    input_record["document"] = json.loads(input_record["document"])
    return document


def expected_selection(path: Path, iuc: int) -> ReviewRecord:
    """Add the explicitly checked profile to the independently configured reference project."""
    project = decoded_project(path)
    project["contents"]["iuc_run_selection"] = {
        "checked_mask": 1 << iuc, "payload_scope": "per_iuc",
        "policy": project["contents"]["options"]["execution_policy"],
    }
    return project


def verify_run(report: ReviewRecord, identity: ReviewRecord, original: ReviewRecord, reference: list[float | None]) -> ReviewRecord:
    """Compare native planning and measured receiver observations with the original standalone IUC fixture."""
    actual = {key: int(value) for key, value in report["execution"].items()}
    require(actual == original["actual"], f"changed execution counter(s) for IUC {report['iuc']}: {actual}")
    require(report["fec"] == original["fec"] and report["verification"] == original["verification"],
            f"FEC, LDPC histogram or independent PRBS verification changed for IUC {report['iuc']}")
    require(report["viewport"]["reference"] == reference, "reference differs from the decoded input")
    require(report["status"] == original["execution_status"] and report["profile"] == report["iuc"],
            "wrong completion or transmitted profile")
    require(report["observation_duration_ns"] == original["observation_duration_ns"]
            and report["observed_samples"] == original["observed_samples"], "physical timing changed")
    require(report["mer_method"] == original["receiver_mer_method"], "receiver MER method changed")
    loading = {entry["loading"] for entry in identity["modulation"] if entry["allocation"] == "allocated"}
    require(loading == {original["bits_per_ordinary_cell"]}, f"incorrect actual modulation: {loading}")
    require(identity["run"] == report["run"] and identity["generation"] == report["generation"]
            and identity["session"] == report["session"], "instrument points to a different run")
    if not identity["reopened"]:
        plan, = report["plans"]
        for field in ("grants", "symbols", "frames", "codewords"):
            require(int(plan[field]) == actual[field], f"unexpected preview {field}: {plan[field]}")
        require(int(plan["capacity_bits"]) >= actual["requested_bits"]
                and int(plan["duration_ns"]) > 0, "incomplete scientific allocation preview")
    row = summarize(dict(report))
    expected = original["receiver_mer_db"]
    for field in ("mean", "minimum", "maximum"):
        require(math.isclose(row["receiver_mer_db"][field], expected[field],
                             abs_tol=FLOAT_COMPARISON_TOLERANCE, rel_tol=FLOAT_COMPARISON_TOLERANCE),
                f"receiver MER differs from fixture, IUC {report['iuc']} {field}")
    require(row["receiver_mer_db"]["finite_carriers"] == expected["finite_carriers"], "MER coverage changed")
    return {**row, "native_identity": identity, "reference_db": original["configured_reference_db"]}


def verify_history(output: Path, spacing: int, rows: Sequence[ReviewRecord]) -> None:
    """Cross-check chart RF points, source counts and decoder rows against each original run."""
    require(len(rows) == len(IUC_SERIES) - 1, "Missing retained history entries")
    for index, row in enumerate(rows):
        original = read(output / f"receiver-{index + 1}-iuc-{IUC_SERIES[index]}.json")
        require(row["iuc"] == original["iuc"] and row["spacing_hz"] == spacing * 1000, "History IUC or numerology mismatch")
        require(str(row["session_id"]) == str(original["session"]) and str(row["run_id"]) == str(original["run"]),
                "History session or scientific run identity mismatch")
        require(row["run_status"] == original["status"] and row["fec"] == original["fec"], "History status or FEC mismatch")
        verify = original["verification"]
        for key, expected in (("bit_errors",verify["bit_errors"]), ("compared_bits",verify["compared_source_bits"]),
                              ("unverified_bits",verify["unverified_source_bits"]), ("grants",original["completed_grants"]),
                              ("frames",original["execution"]["frames"]), ("symbols",original["execution"]["symbols"]),
                              ("requested_bits",original["execution"]["requested_bits"]), ("duration_ns",original["observation_duration_ns"])):
            require(int(row[key]) == int(expected), f"IUC {row['iuc']} history {key} differs")
        require(row["ber"] == verify["ber"], "History BER mismatch")
        viewport = original["viewport"]
        plotted = dict(zip(row["frequency_hz"], zip(row["mer_db"], row["reference_db"]), strict=True))
        for frequency, actual, reference in zip(viewport["frequencies"], viewport["points"], viewport["reference"], strict=True):
            require(plotted.get(frequency) == (actual, reference), f"IUC {row['iuc']} historical observation differs at {frequency} Hz")
        write_json(output / f"history-iuc-{row['iuc']}.json", row)


def run(spacing: int, output: Path, binary: Path, history: bool = False) -> None:
    """Exercise the actual Qt desktop and preserve per-run receiver reports and screenshot receipts."""
    profiles = {row["iuc"]: row for row in read(FIXTURE_RESULTS) if row["spacing_khz"] == spacing}
    reference = read(MEASUREMENTS / f"{spacing}khz/provenance.json")["readings_db"]
    project = PROJECTS / f"{spacing}khz/master.merlin.json"
    source_digest = digest(project)
    binary = binary.resolve()
    output = output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    saved = output / "iuc-13-saved.merlin.json"
    command = [str(binary), "--iuc-performance-review", f"iuc-selection-{'history-' if history else ''}{spacing}", str(output / "selector.png")]
    targets = {"original": project, "save-as": saved, "reopen": saved}
    receipt = {"project": str(project.relative_to(ROOT)), "source_sha256": source_digest,
               "executable_sha256": digest(binary), "pickers": [], "starts": [], "runs": [], "images": []}
    started = time.monotonic()
    log_path = output / "native.log"
    process = None
    try:
        with session(command, output, RUN_SEQUENCE_TIMEOUT_SECONDS) as (process, picker, records):
            identity = None
            retained = []
            complete = False
            for marker, data in records:
                if marker == "FULL_WIDTH_PICKER":
                    tag = data.strip()
                    require(tag == list(targets)[len(receipt["pickers"])], "unexpected picker sequence")
                    window = picker.select(PICKER_TITLES[tag], targets[tag])
                    receipt["pickers"].append({"operation": tag, "window": window, "path": str(targets[tag])})
                elif marker == "IUC_SELECTION_START":
                    receipt["starts"].append(json.loads(data))
                elif marker == "IUC_SELECTION_IDENTITY":
                    identity = json.loads(data)
                elif marker == "FULL_WIDTH_REPORT":
                    report = json.loads(data)
                    position = len(receipt["runs"])
                    require(report["iuc"] == IUC_SERIES[position] and identity is not None, "unexpected run")
                    require(identity["reopened"] == (position == len(IUC_SERIES) - 1), "wrong replay")
                    filename = f"receiver-{position + 1}-iuc-{report['iuc']}.json"
                    write_json(output / filename, report)
                    row = verify_run(report, identity, profiles[report["iuc"]], reference)
                    receipt["runs"].append(row)
                    identity = None
                    print(f"{spacing} kHz IUC {report['iuc']} verified, native result {filename}", flush=True)
                elif marker == "IUC_HISTORY_ROW":
                    retained.append(json.loads(data))
                elif marker == "IUC_HISTORY_SCOPE":
                    receipt["comparison"] = json.loads(data)
                elif marker == "IUC_HISTORY_INCOMPATIBLE":
                    receipt["incompatible"] = json.loads(data)
                elif marker == "IUC_SELECTION_IMAGE":
                    image = json.loads(data)
                    path = Path(image["path"])
                    require(path.parent == output and path.read_bytes().startswith(PNG_SIGNATURE),
                            f"invalid native PNG {path}")
                    receipt["images"].append(image)
                elif marker == "IUC_SELECTION_COMPLETE":
                    complete = Path(data.strip()) == saved
            require(complete and process.poll() == 0, f"native review incomplete; inspect {log_path}")
            runs = receipt["runs"]
            require(len(runs) == len(IUC_SERIES) == len(receipt["starts"]), "incomplete IUC series")
            require(len({(r["session"], r["generation"], r["native_identity"]["application_run"]) for r in runs}) == len(runs),
                    "reused run identity")
            require(len({r["session"] for r in runs[:-1]}) == 1
                    and runs[-1]["session"] != runs[0]["session"], "unexpected project reload")
            require(len({r["generation"] for r in runs[:-1]}) == len(runs) - 1, "stale configuration generation")
            if history:
                verify_history(output, spacing, retained)
                require(receipt["comparison"]["classification"] in ("compatible", "qualified"), "missing comparison")
                require(receipt["incompatible"]["classification"] == "incompatible", "missing negative control")
                expected_images = {"selector-comparison-dark.png": (True,1600,900),
                                   "selector-comparison-light-compact.png": (False,960,640)}
                for name, settings in expected_images.items():
                    image, = (item for item in receipt["images"] if Path(item["path"]).name == name)
                    require((image["dark"],image["width"],image["height"]) == settings, f"Unexpected theme or size for {name}")
            require(len(receipt["images"]) == len(runs) + (5 if history else 2), "missing native screenshot")
            require(len(receipt["pickers"]) == len(targets), "missing native file action")
            require(digest(project) == source_digest, "original project changed")
            # The original IUC 13 fixture independently specifies the entire selected, measured project.
            expected = expected_selection(PROJECTS / f"{spacing}khz/iuc-13.merlin.json", IUC_SERIES[-1])
            require(decoded_project(saved) == expected, "Save As changed project data beyond selection and assignment")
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
    parser.add_argument("output", type=Path, help="New directory for native images and evidence")
    parser.add_argument("--binary", type=Path, default=ROOT / "apps/qt/target/release/merlin-qt")
    parser.add_argument("--history", action="store_true", help="Verify immutable comparison rows and capture the native history overlay")
    args = parser.parse_args()
    run(args.spacing, args.output, args.binary, args.history)
