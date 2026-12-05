# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Compare public Rust and native Python results with the original Qt receiver observations."""
from __future__ import annotations
import argparse
import hashlib
import json
import math
from pathlib import Path
from typing import Literal

from audit_types import ComparedUpstreamCase, CompletedClientReport, ReceiverWindow, SavedReceiverProject, SelectionReceipt

from third_party_upstream_runs import COLLECTION, EXAMPLES, PROFILES, SPACINGS

LANGUAGE_PATHS = ("rust-saved", "rust-programmatic", "python-saved", "python-programmatic")
# Qt and PyO3 serialize the same native binary64 observations independently.
DB_ABSOLUTE_TOLERANCE = 1e-12
NATIVE_SERIALIZATION_TOLERANCE = 1e-14
RUN_LOCAL_FIELDS = ("run_id", "configuration_generation", "elapsed_ms")
SOURCE_BITS = 8 * 1024 * 1024


def sha256(path: Path) -> str:
    """Hash the original fixture bytes used for provenance verification."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def equal(actual: object, expected: object, label: str) -> None:
    """Report the named comparison field when consumer results differ."""
    if actual != expected:
        raise ValueError(f"{label} differs")


def compare_clients(actual: object, expected: object, label: str) -> None:
    """Compare native data across serialization boundaries; only real-valued observations tolerate roundoff."""
    if isinstance(expected, dict):
        if not isinstance(actual, dict):
            raise ValueError(f"{label}: expected an object")
        equal(actual.keys(), expected.keys(), label + " keys")
        for key, value in expected.items():
            compare_clients(actual[key], value, f"{label}.{key}")
    elif isinstance(expected, list):
        if not isinstance(actual, list):
            raise ValueError(f"{label}: expected an array")
        equal(len(actual), len(expected), label + " length")
        for index, (left, right) in enumerate(zip(actual, expected)):
            compare_clients(left, right, f"{label}[{index}]")
    elif isinstance(expected, float) and label.endswith((".reference_energy", ".error_energy", ".mer_db")):
        if not isinstance(actual, (float, int)) or not math.isclose(actual, expected, rel_tol=NATIVE_SERIALIZATION_TOLERANCE, abs_tol=NATIVE_SERIALIZATION_TOLERANCE):
            raise ValueError(f"{label} differs: {actual} vs {expected}")
    else:
        equal(actual, expected, label)


def stable_report(report: CompletedClientReport) -> dict[str, object]:
    """Remove process-specific fields before comparing independently executed reports."""
    return {**report, "performance": {k: v for k, v in report["performance"].items()
                                      if k not in RUN_LOCAL_FIELDS}}


def verify_case(folder: Path, qt_dir: Path, spacing: int, iuc: int) -> ComparedUpstreamCase:
    """Check the same accepted input, every physical carrier, complete FEC/BER and actual schedule."""
    case = f"{spacing}-{iuc:02}"
    fixture = EXAMPLES / "workbench/upstream" / COLLECTION / f"{spacing}khz" / f"iuc-{iuc:02}.merlin.json"
    project: SavedReceiverProject = json.loads(fixture.read_bytes())
    contents = project["contents"]
    saved_input = json.loads(contents["input"]["document"])
    qt_folder = qt_dir / f"verified-{spacing}khz"
    qt_receipt: SelectionReceipt = json.loads((qt_folder / "results.json").read_bytes())
    master = fixture.with_name("master.merlin.json")
    equal(qt_receipt["success"], True, case + " Qt completion")
    equal(qt_receipt["source_sha256"], sha256(master), case + " Qt source")
    evidence = qt_folder / f"receiver-{iuc - min(PROFILES) + 1}-iuc-{iuc}.json"
    qt: ReceiverWindow = json.loads(evidence.read_bytes())
    files = {key: folder / case / (key + ".json") for key in LANGUAGE_PATHS}
    result: CompletedClientReport = json.loads(files["rust-saved"].read_bytes())
    for key in LANGUAGE_PATHS[1:]:
        other: CompletedClientReport = json.loads(files[key].read_bytes())
        compare_clients(stable_report(other), stable_report(result), case + " " + key)
    view, actual = result["performance"], result["execution"]
    equal(result["configuration"], saved_input["configuration"], case + " effective configuration")
    provenance = result["measurement_provenance"]
    equal(provenance["plan"], saved_input, case + " association and embedded measurements")
    equal(bytes(provenance["original_plan_bytes"]), contents["input"]["document"].encode(), case + " measured source bytes")
    equal(result["options"], contents["options"], case + " run options")
    observations = dict(contents["receiver_observations"])
    observations["soft_metrics"] = observations.pop("soft")
    equal(result["receiver_observations"], observations, case + " receiver observation policy")
    equal(result["status"], "Completed", case + " terminal status")
    common_fields: tuple[Literal["iuc", "spacing_hz", "status", "mer_method", "started_grants", "completed_grants",
                                 "observed_samples", "observation_duration_ns"], ...] = (
        "iuc", "spacing_hz", "status", "mer_method", "started_grants", "completed_grants",
        "observed_samples", "observation_duration_ns",
    )
    for field in common_fields:
        equal(view[field], qt[field], case + " Qt " + field)
    equal(view["profile_id"], qt["profile"], case + " Qt profile")
    equal(view["upstream_channel_id"], qt["channel"], case + " Qt channel")
    equal(result["verification"], qt["verification"], case + " verification")
    equal(view["verification"], qt["verification"], case + " receiver verification")
    equal(view["fec"], qt["fec"], case + " FEC and iterations")
    equal(actual, {k: int(v) if v is not None else None for k, v in qt["execution"].items()}, case + " actual ledger")
    equal(actual["requested_bits"], SOURCE_BITS, case + " one MiB")
    compared, errors = actual["compared_bits"], actual["error_bits"]
    if compared is None or compared == 0 or errors is None:
        raise ValueError(f"{case}: missing positive comparison population or error count")
    equal(compared + view["verification"]["unverified_source_bits"], SOURCE_BITS, case + " accounting")
    equal(view["transmitted_source_bits"], actual["transmitted_bits"], case + " emitted bits")
    equal(view["verification"]["ber"], errors / compared,
          case + " meaningful-bit BER")
    fec = view["fec"]
    equal(fec["total_cw"], fec["clean_cw"] + fec["ccw"] + fec["ufec"], case + " decoder partition")
    equal(fec["total_cw"], sum(fec["iterations_histogram"]), case + " LDPC attempts")
    plan, qt_plan = result["execution_plan"], qt["plans"][0]
    plan_fields: tuple[Literal["capacity_bits", "symbols", "frames", "grants", "codewords", "duration_ns",
                               "coding_padding_bits", "transport_padding_bits"], ...] = ("capacity_bits", "symbols", "frames", "grants", "codewords", "duration_ns",
                  "coding_padding_bits", "transport_padding_bits")
    for plan_field in plan_fields:
        equal(plan[plan_field], int(qt_plan[plan_field]), case + " planned " + plan_field)
    equal(plan["policy"], {"mode": qt_plan["policy"]["mode"],
                           "requested_bits": int(qt_plan["policy"]["requested_bits"])}, case + " policy")
    reference: dict[str, object] = dict(qt["reference"])
    reference["source_ids"] = [int(source) for source in qt["reference"]["source_ids"]]
    reference["contributors"] = [[int(source), weight] for source, weight in qt["reference"]["contributors"]]
    equal(view["rxmer_reference"], reference, case + " configured reference identity")
    viewport = qt["viewport"]
    bins = view["carriers"]
    equal(len(bins), view["fft_bins"], case + " physical FFT")
    equal(view["fft_bins"], viewport["total"], case + " Qt FFT")
    window = bins[viewport["start"]:viewport["start"] + viewport["count"]]
    equal([c["frequency_hz"] for c in window], viewport["frequencies"], case + " RF centers")
    equal([c["configured_rxmer_db"] for c in window], viewport["reference"], case + " all configured readings")
    maximum_delta = 0.0
    for carrier, expected in zip(window, viewport["points"], strict=True):
        measured = carrier["mer_db"]
        if measured is None or expected is None:
            equal(measured, expected, case + " unavailable MER")
        else:
            if not math.isclose(measured, expected, abs_tol=DB_ABSOLUTE_TOLERANCE, rel_tol=0):
                raise ValueError(f"{case} carrier {carrier['carrier']} differs: {measured} vs {expected} dB")
            maximum_delta = max(maximum_delta, abs(measured - expected))
    expanded = [index for span in viewport["spans"] for index in range(span["first"], span["last"] + 1)]
    equal(expanded, [c["carrier"] for c in window], case + " complete Qt span coverage")
    carrier_fields: tuple[Literal["allocation", "loading", "group_index", "pilot_pattern", "data_pairs",
                                  "complementary_pairs", "role_first_symbol", "mer_state"], ...] = (
        "allocation", "loading", "group_index", "pilot_pattern", "data_pairs",
        "complementary_pairs", "role_first_symbol", "mer_state",
    )
    for span in viewport["spans"]:
        for index in range(span["first"], span["last"] + 1):
            carrier = bins[index]
            equal(carrier["carrier"], index, case + " physical carrier index")
            for attribute in carrier_fields:
                equal(carrier[attribute], span[attribute], case + " carrier " + attribute)
    return {"spacing_khz": spacing, "iuc": iuc, "project_sha256": sha256(fixture),
            "source_pnm_sha256": provenance["source_hashes"][0]["sha256"],
            "qt_receiver_sha256": sha256(evidence), "qt_executable_sha256": qt_receipt["executable_sha256"],
            "results_sha256": {k: sha256(v) for k, v in files.items()},
            "fft_bins": len(bins), "compared_carriers": len(window), "max_qt_mer_delta_db": maximum_delta,
            "execution": actual, "verification": result["verification"], "fec": view["fec"],
            "observation_duration_ns": view["observation_duration_ns"]}


def main() -> None:
    """Compare upstream Rust, Python and desktop evidence from the selected output directories."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runs", type=Path)
    parser.add_argument("qt_reference", type=Path, help="Directories from native iuc_selection_review.py")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    results = [verify_case(args.runs, args.qt_reference, spacing, iuc)
               for spacing in SPACINGS for iuc in PROFILES]
    with args.output.open("x") as dest:
        json.dump({"comparisons": results}, dest, allow_nan=False, indent=2)
        dest.write("\n")
    print(f"{len(results)} experiments matched four standalone executions and the native Qt receiver.")


if __name__ == "__main__":
    main()
