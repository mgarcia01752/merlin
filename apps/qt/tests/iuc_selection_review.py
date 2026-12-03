#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Open one native master, run each transmitting IUC and independently rerun the saved IUC."""
import argparse
import hashlib
import json
import math
import os
import signal
import subprocess
import time
from pathlib import Path

from full_width_review import (
    MAX_PENDING_BYTES, NativePicker, PICKER_DEADLINE_SECONDS, PICKER_TITLES,
    POLL_SECONDS, ROOT, TEXT_READ_BYTES, summarize, write_json,
)

COLLECTION = "full-width-iuc-performance"
PROJECTS = ROOT / "examples/workbench/upstream" / COLLECTION
MEASUREMENTS = ROOT / "examples/measurements/upstream" / COLLECTION
FIXTURE_RESULTS = ROOT / "docs/development/features/profile-performance/full-width-results.json"
IUC_SERIES = (9, 10, 11, 12, 13, 13)
RUN_SEQUENCE_TIMEOUT_SECONDS = 90 * 60
FLOAT_COMPARISON_TOLERANCE = 1e-10
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def read(path):
    return json.loads(path.read_bytes())


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def decoded_project(path):
    document = read(path)
    input_record = document["contents"]["input"]
    input_record["document"] = json.loads(input_record["document"])
    return document


def verify_run(report, identity, original, reference):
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


def run(spacing, output, binary):
    """Exercise the actual Qt desktop and preserve per-run receiver reports and screenshot receipts."""
    require(os.environ.get("DISPLAY"), "Use a private X display such as xvfb-run -a")
    profiles = {row["iuc"]: row for row in read(FIXTURE_RESULTS) if row["spacing_khz"] == spacing}
    reference = read(MEASUREMENTS / f"{spacing}khz/provenance.json")["readings_db"]
    project = PROJECTS / f"{spacing}khz/master.merlin.json"
    source_digest = digest(project)
    binary = binary.resolve()
    output = output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    saved = output / "iuc-13-saved.merlin.json"
    command = [str(binary), "--iuc-performance-review", f"iuc-selection-{spacing}", str(output / "selector.png")]
    sdk = Path(os.environ.get("QT_SDK_DIR", ROOT / "local/qt/6.8.3/gcc_64")).resolve()
    env = {**os.environ, "LC_ALL": "C.UTF-8", "QT_QPA_PLATFORM": "xcb", "QT_QUICK_BACKEND": "software",
           "QT_QUICK_CONTROLS_STYLE": "Fusion", "LD_LIBRARY_PATH": str(sdk / "lib"),
           "QML_IMPORT_PATH": str(sdk / "qml"), "QT_PLUGIN_PATH": str(sdk / "plugins"),
           "XDG_CONFIG_HOME": str(output / "config"), "XDG_CACHE_HOME": str(output / "cache"),
           "GSETTINGS_BACKEND": "memory"}
    targets = {"original": project, "save-as": saved, "reopen": saved}
    receipt = {"project": str(project.relative_to(ROOT)), "source_sha256": source_digest,
               "executable_sha256": digest(binary), "pickers": [], "starts": [], "runs": [], "images": []}
    started = time.monotonic()
    log_path = output / "native.log"
    with log_path.open("xb") as log, log_path.open("rb") as reader:
        process = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                                   start_new_session=True)
        picker = None
        try:
            picker = NativePicker(process.pid)
            identity = None
            complete = False
            pending = b""
            while time.monotonic() - started < RUN_SEQUENCE_TIMEOUT_SECONDS:
                chunk = reader.read(TEXT_READ_BYTES)
                if not chunk:
                    if process.poll() is not None:
                        break
                    time.sleep(POLL_SECONDS)
                    continue
                pending += chunk
                require(len(pending) <= MAX_PENDING_BYTES, "oversized native record")
                lines = pending.split(b"\n")
                pending = lines.pop()
                for line in lines:
                    record = line.decode(errors="replace").partition("MERLIN_")[2]
                    marker, _, data = record.partition(" ")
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
            require(len(receipt["images"]) == len(runs) + 2, "missing selector/receiver screenshot")
            require(len(receipt["pickers"]) == len(targets), "missing native file action")
            require(digest(project) == source_digest, "original project changed")
            # The original IUC 13 fixture independently specifies the entire selected, measured project.
            expected = decoded_project(PROJECTS / f"{spacing}khz/iuc-13.merlin.json")
            require(decoded_project(saved) == expected, "Save As changed project data beyond selection and assignment")
            receipt["saved_sha256"] = digest(saved)
            receipt["success"] = True
        except BaseException as error:
            receipt["error"] = str(error)
            raise
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGTERM)
                process.wait(timeout=PICKER_DEADLINE_SECONDS)
            if picker:
                picker.close()
            receipt["exit_code"] = process.returncode
            receipt["seconds"] = time.monotonic() - started
            write_json(output / "results.json", receipt)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("spacing", type=int, choices=(25, 50))
    parser.add_argument("output", type=Path, help="New directory for native images and evidence")
    parser.add_argument("--binary", type=Path, default=ROOT / "apps/qt/target/release/merlin-qt")
    args = parser.parse_args()
    run(args.spacing, args.output, args.binary)
