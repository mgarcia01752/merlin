# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Run a uniform-loading operating point through the installed production PHYs."""
from __future__ import annotations

import json
import math
from dataclasses import dataclass
from enum import StrEnum
from pathlib import Path
from typing import Literal, NamedTuple, NewType, TypedDict

import merlin.downstream as ds
import merlin.upstream as us
from merlin.types import IucPerformanceSnapshot

from checkpoints import Counts, identity


class Direction(StrEnum):
    """Select the receiver under test."""
    DOWNSTREAM = "downstream"
    UPSTREAM = "upstream"


# Spacing of adjacent physical carrier centers in kilohertz.
Spacing = Literal[25, 50]
# Number of distinct ordinary data constellation points.
QamOrder = NewType("QamOrder", int)
# Independent realization of the additive impairment.
NoiseSeed = NewType("NoiseSeed", int)
# Target per-carrier receive modulation error ratio, in decibels.
RxmerDb = NewType("RxmerDb", float)

ASSOCIATION_EPOCH = 1
BENCHMARK_MAC = [2, 0, 0, 0, 0, 1]
PROFILE_ID = 0
SCHEDULED_IUC = 5
SOURCE_SEED = 1
NATIVE_TIMEOUT_MS = 60_000
LDPC_ITERATION_LIMIT = 50
DURATION_MS = 1
CHANNEL_SEED_BYTES = 32
# DOCSIS upstream samples per second, used to specify the physical target grid.
UPSTREAM_SAMPLE_RATE_HZ = 102_400_000
HZ_PER_KHZ = 1000


@dataclass(frozen=True)
class Point:
    """One independent native run with constant loading and flat carrier RxMER."""
    direction: Direction
    spacing_khz: Spacing
    order: QamOrder
    rxmer_db: RxmerDb
    seed: NoiseSeed
    requested_bits: int


class DownstreamChannel(NamedTuple):
    """Accepted physical channel model and its distinct receiver estimation policy."""
    model: ds.ChannelConfiguration
    receiver: str


def run_downstream(point: Point, control: ds.FullLoopControl) -> Counts:
    """Build a reproducible CMTS profile and measure its full BCH/LDPC waveform loop."""
    tx, design = downstream_design(point)
    profile = materialize_profile(tx, design)
    capture = ds.RxMerDesign.flat(profile, ds.MerDb(point.rxmer_db), ds.CaptureTime(ASSOCIATION_EPOCH)).materialize()
    request = downstream_request(point, tx, profile, capture, DownstreamChannel(ds.ChannelConfiguration(), "supplied_channel"))
    result = downstream_counts(request.run(control))
    result["configuration"].update(grid=profile.grid, allocation=profile.summary(), plan=request.execution_plan())
    return result


def downstream_design(point: Point) -> tuple[ds.TransmissionConfiguration, dict[str, object]]:
    """Select the native spacing and initialize deterministic CMTS identity and loading."""
    tx_settings = json.loads(ds.TransmissionConfiguration().to_json())
    tx_settings["subcarrier_spacing"] = str(point.spacing_khz * HZ_PER_KHZ)
    tx = ds.TransmissionConfiguration.from_json(json.dumps(tx_settings).encode())
    design = json.loads(tx.synthetic_cmts_draft())
    design.update(mac_address=BENCHMARK_MAC, epoch=ASSOCIATION_EPOCH, base=f"Qam{point.order}")
    return tx, design


def materialize_profile(tx: ds.TransmissionConfiguration, design: dict[str, object]) -> ds.DPD:
    """Admit an exported CMTS profile through the production PNM decoder."""
    generated = tx.design_cmts(json.dumps(design).encode()).dpd
    epoch = ds.CaptureTime(ASSOCIATION_EPOCH)
    # Encoding and reading the original supplies the explicit capture epoch for admission.
    return ds.DPD.from_bytes("synthetic-benchmark", generated.to_pnm_bytes(epoch), ds.ProfileId(PROFILE_ID))


def downstream_request(point: Point, tx: ds.TransmissionConfiguration, profile: ds.DPD,
                       capture: ds.RxMer, channel: DownstreamChannel) -> ds.FullLoopRequest:
    """Share the same duration, PRBS, iteration and payload controls across impairments."""
    sequence = ds.MeasurementSequence(profile, tx, [capture], ds.MeasurementSequenceOptions())
    options = ds.FullLoopOptions.from_json(json.dumps({
        "receiver_mode": channel.receiver, "duration_ms": DURATION_MS, "max_iterations": LDPC_ITERATION_LIMIT,
        "max_runtime_ms": NATIVE_TIMEOUT_MS, "noise_seed": point.seed,
        "constellation": None, "protected_constellation": None, "max_retained_words": 0,
    }).encode())
    request = ds.Simulation.prepare_full_loop(tx, profile, ds.SourceInput.prbs15(ds.PrbsSeed(SOURCE_SEED)),
                                              sequence, channel.model, options=options)
    return request.with_execution_policy({"mode": "payload", "requested_bits": point.requested_bits})


def downstream_counts(observation: ds.FullLoopResult) -> Counts:
    """Keep completed decoder decisions separate from original-source verification."""
    report = observation.report()
    summary = report["summary"]
    fec = summary["fec"]
    comparison = summary["comparison"]
    settings = report["settings"]
    diagnostic = (report["error"] or {}).get("message", "")
    status = report["status"]
    if status == "failed":
        for label in ("PLC", "NCP", "sync"):
            if label.lower() in diagnostic.lower():
                status = label.lower() + "_failure"
                break
    return Counts(status=status, diagnostic=diagnostic,
                  configuration={"loading": sorted(set(settings["data_bit_loading"]) - {0}),
                                 "loading_digest": identity(settings["data_bit_loading"]),
                                 "transmission": settings["transmission"], "receiver": settings["receiver_mode"]},
                  ldpc_failures=summary["payload_ldpc_failures"], bch_failures=summary["payload_bch_failures"],
                  undetected_words=fec["undetected_errors"], recovered_bits=summary["execution"]["recovered_bits"], compared_bits=comparison["bits_tested"], bit_errors=comparison["bit_errors"],
                  ber=summary["payload_ber"], total_cw=fec["total_cw"], clean_cw=fec["clean_cw"],
                  ccw=fec["ccw"], ufec=fec["ufec"], iterations_histogram=summary["payload_ldpc_iterations"],
                  observed_mer_db=summary["measured_mer_db"], transmitted_bits=summary["execution"]["transmitted_bits"],
                  coding_padding_bits=summary["execution"]["coding_padding_bits"],
                  other_overhead_bits=summary["execution"]["other_overhead_bits"])


def upstream_session(point: Point, examples: Path, overrides: tuple[dict[str, object], ...] = ()) -> us.Simulation:
    """Prepare the accepted UCD, burst allocation and physical impairment for the requested payload."""
    recipe = json.loads((examples / f"basic-uniform-{point.spacing_khz}khz.json").read_bytes())
    loading = "qpsk" if point.order == 4 else f"{point.order}qam"
    burst = next(item for item in recipe["iuc_profiles"] if item["iuc"] == SCHEDULED_IUC)
    burst["default_modulation"] = loading
    if overrides:
        burst["frequency_overrides"] = overrides
    basic = us.BasicOfdmaConfiguration.from_json(json.dumps(recipe).encode())
    document = json.loads(basic.document().to_json())
    simulation = document["simulation"]
    fft_len = UPSTREAM_SAMPLE_RATE_HZ // (point.spacing_khz * HZ_PER_KHZ)
    target: list[float | None] = [point.rxmer_db] * fft_len
    channel = document["presets"][0]["channel"]
    for band in channel["excluded_bands"] + channel["unused_bands"]:
        for carrier in range(band["first"], band["last"] + 1):
            target[carrier] = None
    simulation.update(source_seed=SOURCE_SEED, timeout_ms=NATIVE_TIMEOUT_MS, retained_taps=["RxEqualized"],
                      ldpc_iterations=LDPC_ITERATION_LIMIT, synthetic_rxmer={
                          "sources": [{"id": 1, "mer_db": target}], "policy": "single"
                      }, channel={"taps": [{"re": 1, "im": 0}], "delay_samples": 0, "noise_variance": 0,
                                  "phase_radians": 0, "frequency_offset_hz": 0,
                                  "noise_seed": list(point.seed.to_bytes(CHANNEL_SEED_BYTES, "little"))})
    session = us.Simulation()
    session.configure_json(json.dumps(document).encode())
    session.set_execution_policy({"mode": "payload", "requested_bits": point.requested_bits})
    return session


def run_upstream(point: Point, examples: Path, control: us.RunControl) -> Counts:
    """Collect whole-run LDPC outcomes and pair-weighted MER across the scheduled carriers."""
    session = upstream_session(point, examples)
    report = session.run_with_control(control)
    return upstream_counts(point, report)


def upstream_counts(point: Point, report: us.BatchReport) -> Counts:
    """Read the whole-run report without substituting retained sample counters."""
    fft_len = UPSTREAM_SAMPLE_RATE_HZ // (point.spacing_khz * HZ_PER_KHZ)
    native = json.loads(report.to_json())
    execution = native["execution"]
    if not report.has_iuc_performance():
        if report.status == "Completed" or execution["codewords"]:
            raise ValueError("No receiver instrument is available for the reported decoder decisions")
        return Counts(status=report.status, compared_bits=report.compared_source_bits, bit_errors=report.bit_errors,
                      ber=report.ber, total_cw=0, clean_cw=0, ccw=0, ufec=0, iterations_histogram=[],
                      observed_mer_db=None, transmitted_bits=execution["transmitted_bits"],
                      coding_padding_bits=execution["coding_padding_bits"], other_overhead_bits=execution["other_overhead_bits"])
    view = report.iuc_performance(0, fft_len)
    fec = view["fec"]
    observed = receiver_mer(view)
    if len(native["grants"]) == 1 and native.get("streamed_grants") is None:
        measured = native["grants"][0]["matched_data_mer_value"]
        observed = measured.get("FiniteDb") if isinstance(measured, dict) else None
    return Counts(status=report.status, configuration=upstream_metadata(native, view),
                  ldpc_failures=report.fec_summary()["nonconverged_words"],
                  recovered_bits=execution["recovered_bits"], undetected_words=fec["undetected_error_words"],
                  compared_bits=report.compared_source_bits, bit_errors=report.bit_errors,
                  ber=report.ber, total_cw=fec["total_cw"], clean_cw=fec["clean_cw"],
                  ccw=fec["ccw"], ufec=fec["ufec"], iterations_histogram=fec["iterations_histogram"],
                  observed_mer_db=observed, transmitted_bits=execution["transmitted_bits"],
                  coding_padding_bits=execution["coding_padding_bits"], other_overhead_bits=execution["other_overhead_bits"])


class ScheduledProfile(TypedDict):
    """Admitted IUC and its active minislot assignments."""
    iuc: int
    minislots: list[dict[str, int]]


class ScheduledGrid(TypedDict):
    """Physical waveform and profile collection used for an actual upstream run."""
    profiles: list[ScheduledProfile]
    waveform: dict[str, object]


class GrantConfiguration(TypedDict):
    """Selected modulation and waveform fields in the serialized native report."""
    us_configuration: ScheduledGrid
    receiver: dict[str, object]


class NativeReport(TypedDict):
    """Extract the accepted grant plan and configuration from the upstream report."""
    configuration: GrantConfiguration
    planned: dict[str, dict[str, object]]


def upstream_metadata(native: NativeReport, view: IucPerformanceSnapshot) -> dict[str, object]:
    """Preserve actual native loading, pilot geometry, scheduling and shortening per grant."""
    config = native["configuration"]
    grid = config["us_configuration"]
    profile = next(item for item in grid["profiles"] if item["iuc"] == view["iuc"])
    slots = profile["minislots"]
    return {"iuc": view["iuc"], "profile_id": view["profile_id"], "waveform": grid["waveform"],
            "loading": sorted({slot["loading"] for slot in slots}), "minislots": len(slots),
            "pilots": sorted({slot["pilot_pattern"] for slot in slots}),
            "loading_digest": identity(slots), "receiver": config["receiver"],
            "plan": native["planned"]["execution"], "words": native["planned"]["grant_plan"]["codewords"]}


def receiver_mer(view: IucPerformanceSnapshot) -> float | None:
    """Pool native matched energies across observed carriers and preserve unavailable measurements."""
    rows = [row for row in view["carriers"] if row["data_pairs"] or row["complementary_pairs"]]
    if any(row["mer_state"] == "energy_overflow" for row in view["carriers"]):
        return None
    reference = math.fsum(row["reference_energy"] for row in rows if row["reference_energy"] is not None)
    error = math.fsum(row["error_energy"] for row in rows if row["error_energy"] is not None)
    if reference > 0 and error > 0:
        return 10 * math.log10(reference / error)
    return None
