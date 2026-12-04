#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Reconcile the ten native full-width workbench result records against their delivered inputs."""
import argparse
import hashlib
import json
import math
from pathlib import Path
from statistics import fmean


ROOT = Path(__file__).resolve().parents[2]
COLLECTION = "full-width-iuc-performance"
WORKBENCH = ROOT / "examples/workbench/upstream" / COLLECTION
MEASUREMENTS = ROOT / "examples/measurements/upstream/rxmer" / COLLECTION
REQUESTED_BITS = 8 * 1024 * 1024
BITS_PER_CELL = {9: 11, 10: 10, 11: 9, 12: 8, 13: 4}
SPACINGS_KHZ = (25, 50)


def read(path):
    return json.loads(path.read_bytes())


def check(condition, message):
    if not condition:
        raise ValueError(message)


def reconcile(result_path):
    """Compare independently retained original, saved, Qt state and native carrier results."""
    folder = result_path.parent
    result = read(result_path)
    report = result["report"]
    view = read(folder / "receiver.json")["viewport"]
    spacing = report["spacing_hz"] // 1000
    iuc = report["iuc"]
    project = WORKBENCH / f"{spacing}khz/iuc-{iuc:02}.merlin.json"
    verify = report["verification"]
    fec = report["fec"]
    actual = {k: int(v) for k, v in report["execution"].items()}
    geometry = read(MEASUREMENTS / f"{spacing}khz/verification.json")
    check(result["exit_code"] == 0 and result["success"], "incomplete native review")
    check([p["operation"] for p in result["pickers"]] == ["original", "save-as", "reopen"],
          "incomplete native file operations")
    check(hashlib.sha256(project.read_bytes()).hexdigest() == result["file_sha256"], "project identity")
    reopened = folder / "reopened.merlin.json"
    check(hashlib.sha256(reopened.read_bytes()).hexdigest() == result["saved_sha256"], "Save As identity")
    check(read(project) == read(reopened), "Save As changed project contents")
    measured = json.loads(read(project)["contents"]["input"]["document"])
    capture, = measured["rxmer"]
    digest = hashlib.sha256(bytes(capture["bytes"])).hexdigest()
    check(digest == geometry["sha256"], "embedded capture identity")
    check(report["status"] == verify["status"] == "Completed", "execution status")
    check(report["observed_progress_polls"] > 0, "no live progress")
    check(report["run"] == result["rendered"]["run"] and iuc == result["rendered"]["iuc"],
          "receiver window selected different run or IUC")
    check(actual["requested_bits"] == actual["transmitted_bits"] == actual["generated_bits"]
          == REQUESTED_BITS and actual["untransmitted_bits"] == 0, "payload accounting")
    check(actual["compared_bits"] == verify["compared_source_bits"] and
          actual["error_bits"] == verify["bit_errors"] and
          actual["compared_bits"] + verify["unverified_source_bits"] == REQUESTED_BITS, "verification counts")
    ber = verify["bit_errors"] / verify["compared_source_bits"] if verify["compared_source_bits"] else None
    check(verify["ber"] == ber, "independent BER denominator")
    check(fec["total_cw"] == fec["clean_cw"] + fec["ccw"] + fec["ufec"]
          == sum(fec["iterations_histogram"]) == actual["codewords"], "FEC decision counts")
    check(report["completed_grants"] == actual["grants"] == verify["planned_grants"], "scheduling counts")
    reference = read(MEASUREMENTS / f"{spacing}khz/provenance.json")["readings_db"]
    check(view["reference"] == reference, "rendered reference disagrees with decoded capture")
    grid = geometry["carrier_geometry"]
    check(view["frequencies"] == list(range(grid["first_center_hz"], grid["last_center_hz"] + 1,
                                            report["spacing_hz"])), "physical frequency selection")
    values = [v for v in view["points"] if v is not None and math.isfinite(v)]
    mer = report["receiver_mer_db"]
    check(len(values) == mer["finite_carriers"], "finite MER coverage")
    if values:
        check((min(values), fmean(values), max(values)) == (mer["minimum"], mer["mean"], mer["maximum"]),
              "actual carrier MER summary")
    bursts = measured["configuration"]["presets"][0]["channel"]["bursts"]
    selected = next(profile for profile in bursts if profile["iuc"] == iuc)
    pilot_patterns = {group["pilot_pattern"] for group in selected["data_profile"]}
    check(len(pilot_patterns) == 1, "selected profile does not use one pilot pattern")
    return {
        "project": str(project.relative_to(ROOT)), "project_sha256": result["file_sha256"],
        "native_review_case": result["case"], "desktop_sha256": result["executable_sha256"],
        "saved_sha256": result["saved_sha256"], "embedded_pnm_sha256": digest,
        "case": f"{spacing}K-{iuc:02}", "spacing_khz": spacing, "iuc": iuc,
        "bits_per_ordinary_cell": BITS_PER_CELL[iuc], "pilot_pattern": pilot_patterns.pop(),
        "geometry": grid, "source_seed": verify["source_seed"],
        "receiver_identity": {k: report[k] for k in ("session", "generation", "run", "channel", "profile")},
        "execution_status": report["status"], "actual": actual, "verification": verify,
        "observed_samples": report["observed_samples"], "observation_duration_ns": report["observation_duration_ns"],
        "observed_progress_polls": report["observed_progress_polls"], "fec": fec, "receiver_mer_db": mer,
        "configured_reference_db": geometry["after_binary_decode"], "receiver_mer_method": report["mer_method"],
        "receiver_runtime_ms": report["elapsed_ms"], "native_screen": {
            "width": result["rendered"]["width"], "height": result["rendered"]["height"],
            "screenshot": str((folder / "iuc-performance.png").resolve().relative_to(ROOT))},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runs", type=Path, help="Native review output directories under the MERLIN checkout")
    parser.add_argument("output", type=Path, help="New JSON evidence file")
    args = parser.parse_args()
    rows = {}
    for path in sorted(args.runs.glob("*/results.json")):
        if not read(path).get("success"):
            continue
        row = reconcile(path)
        check(row["case"] not in rows, f"duplicate completed case {row['case']}")
        rows[row["case"]] = row
    expected = {f"{spacing}K-{iuc:02}" for spacing in SPACINGS_KHZ for iuc in BITS_PER_CELL}
    check(expected == rows.keys(), f"case mismatch: {sorted(expected.symmetric_difference(rows))}")
    with args.output.open("x", encoding="utf-8") as output:
        json.dump([rows[key] for key in sorted(rows)], output, indent=2, allow_nan=False)
        output.write("\n")


if __name__ == "__main__":
    main()
