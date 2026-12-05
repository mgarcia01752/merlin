#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Run an upstream OFDMA experiment with the installed MERLIN native distribution."""
import argparse
import json
from pathlib import Path
from typing import TypedDict
import sys

from merlin import common, upstream
from merlin.types import (
    ExecutionPlan, ExecutionProgress, IucPerformanceSnapshot, JsonValue,
    ReceiverObservationLimits, VerificationSnapshot,
)

MEASURED_SCHEMA_VERSION = 1
UNITY_PRE_EQ_BANK_ID = 1
MAX_EXAMPLE_FILE_BYTES = 16 * 1024 * 1024


class ExampleResult(TypedDict):
    """Output of this example across saved and programmatically configured sessions."""

    configuration: JsonValue
    options: JsonValue
    receiver_observations: ReceiverObservationLimits
    execution_plan: ExecutionPlan
    execution: ExecutionProgress
    performance: IucPerformanceSnapshot | None
    measurement_provenance: JsonValue
    status: str
    verification: VerificationSnapshot


def read_input(path: Path) -> bytes:
    """Bound caller-supplied example inputs before decoding their contents."""
    with path.open("rb") as source:
        data = source.read(MAX_EXAMPLE_FILE_BYTES + 1)
    if len(data) > MAX_EXAMPLE_FILE_BYTES:
        raise ValueError(f"Example input exceeds the byte limit: {path}")
    return data


def programmatic_session(basic_path: Path, measurements: Path, selected_iuc: int) -> upstream.Simulation:
    """Admit an independent Basic profile, synthetic CMTS measurement and run policy."""
    basic = upstream.BasicOfdmaConfiguration.from_json(read_input(basic_path))
    selected = basic.with_selected_iuc(selected_iuc)
    settings = json.loads(read_input(basic_path.with_name("experiment.json")))
    configuration = json.loads(selected.document().to_json())
    configuration["presets"][0]["description"] = settings["preset_description"]
    configuration["simulation"]["timeout_ms"] = settings["timeout_ms"]

    # The fixture retains the generator request including the original unquantized values.
    # Native Rust performs the CCAP-OSSI encoding and association admission.
    provenance = json.loads(read_input(measurements / "provenance.json"))
    generated = upstream.SyntheticRxmerCapture.from_json(json.dumps(provenance["request"]))
    capture = upstream.RxmerCapture.from_pnm(generated.original_bytes())
    if capture.original_sha256() != provenance["binary_sha256"]:
        raise ValueError("Generated RxMER differs from its published fixture identity")
    if capture.original_bytes() != read_input(measurements / "synthetic-cmts-rxmer.bin"):
        raise ValueError("Generated RxMER differs from the supplied measurement")

    measured = {
        "format": "merlin.upstream.measured-experiment", "schema_version": MEASURED_SCHEMA_VERSION,
        "configuration": configuration, "association": settings["association"],
        "rxmer": [{"id": settings["source_id"], "bytes": list(capture.original_bytes())}],
        "rxmer_policy": "single", "rxmer_offsets": None, "ucd_fragments": [],
        "pre_eq_initial": None, "pre_eq_initial_id": UNITY_PRE_EQ_BANK_ID, "pre_eq_events": [], "probes": [],
    }
    session = upstream.Simulation()
    # Keep source bytes deterministic; the native association preserves their original spelling.
    encoded = json.dumps(measured, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    session.configure_measured_json(encoded.encode())
    session.set_options(upstream.ExperimentOptions(**settings["options"]))
    observation = settings["receiver_observations"]
    receiver = upstream.ReceiverObservationPolicy(
        maximum_frames=observation["maximum_frames"],
        maximum_scalar_slots=observation["maximum_scalar_slots"],
    )
    if observation.get("soft") is not None:
        receiver = receiver.with_soft_metrics(upstream.SoftObservationPolicy(**observation["soft"]))
    session.set_receiver_observation_policy(receiver)
    return session


def execute(session: upstream.Simulation, control: upstream.RunControl | None = None) -> ExampleResult:
    """Preview, execute and return native scientific fields, including honest partial outcomes."""
    execution_plan = session.execution_plan(session.options().execution_policy)
    receiver_policy = session.receiver_observation_policy().info()
    document = session.document()
    report = session.run() if control is None else session.run_with_control(control)
    # IUC Performance is available after receiver observations, including completed
    # runs with failed codewords. Cancellation before any observation yields None.
    performance = report.iuc_performance() if report.has_iuc_performance() else None
    frozen = json.loads(report.to_json())
    provenance = frozen["measurement_provenance_json"]
    return {
        "configuration": json.loads(document.to_json()) if document is not None else None,
        "options": frozen["options"],
        "receiver_observations": receiver_policy,
        "execution_plan": execution_plan,
        "execution": frozen["execution"],
        "performance": performance,
        "measurement_provenance": json.loads(provenance) if provenance is not None else None,
        "status": report.status,
        "verification": report.verification(),
    }


def main() -> None:
    """Write the owned receiver result as JSON; report admission and I/O errors on stderr."""
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_subparsers(dest="mode", required=True)
    saved = modes.add_parser("saved", help="restore the effective run policy from a saved workbench")
    saved.add_argument("project", type=Path)
    programmatic = modes.add_parser("programmatic", help="configure from independent engineering inputs")
    programmatic.add_argument("basic_recipe", type=Path)
    programmatic.add_argument("measurements", type=Path)
    programmatic.add_argument("iuc", type=int)
    args = parser.parse_args()
    try:
        if args.mode == "saved":
            session = common.Project.from_file(str(args.project)).upstream_simulation()
        else:
            session = programmatic_session(args.basic_recipe, args.measurements, args.iuc)
        result = execute(session)
        json.dump(result, sys.stdout, allow_nan=False)
        sys.stdout.write("\n")
    except upstream.ApiError as error:
        location = f" ({error.field})" if error.field else ""
        parser.exit(1, f"MERLIN {error.code}{location}: {error}\n")
    except (OSError, ValueError, KeyError) as error:
        parser.exit(1, f"Input error: {error}\n")


if __name__ == "__main__":
    main()
