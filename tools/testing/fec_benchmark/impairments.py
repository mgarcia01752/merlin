# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Run native Designer profiles, whole-minislot overrides and physical channel controls."""
from __future__ import annotations

import json
from pathlib import Path
from typing import NamedTuple

import merlin.downstream as ds
import merlin.upstream as us
from merlin import common
from merlin.types import BitsPerCell

from checkpoints import Counts, canonical, identity
from native_points import (ASSOCIATION_EPOCH, Direction, DownstreamChannel, downstream_counts, downstream_design,
                           downstream_request, materialize_profile, upstream_counts, upstream_session)
from scenarios import Case, Loading, MHZ, Mode, PAYLOAD_BITS

EXAMPLES = Path("examples/cli/upstream")
# The DS input clock is 204.8 samples per microsecond.
DS_SAMPLES_PER_US = 204.8
# The selected 50 kHz upstream frame has 2048 complex estimates.
US_FFT = 2048


class Carrier(NamedTuple):
    """Native carrier center in Hz, Designer target, bits per cell and resource role."""
    hz: int
    target_db: float | None
    loading: int | None
    role: str


class Observation(NamedTuple):
    """Full-run counts and bounded, native input and response observations."""
    result: Counts
    carriers: list[Carrier]
    response: dict[str, object]


def spans(loading: Loading) -> list[dict[str, object]]:
    """Assign a protected middle, three distinct regions or alternating physical assignments."""
    if loading == Loading.UNIFORM:
        return []
    if loading == Loading.REGIONS:
        return [{"band": {"start_hz": low * MHZ, "end_hz": high * MHZ}, "modulation": qam, "label": ""}
                for low, high, qam in ((408, 484, "Qam4096"), (516, 597, "Qam256"))]
    return [{"band": {"start_hz": 484 * MHZ, "end_hz": 516 * MHZ}, "modulation": "Qam256",
             "skip_modulation": "Qam1024" if loading == Loading.SKIP else None, "label": ""}]


def channel_design(case: Case, profile: ds.DPD) -> ds.ChannelConfiguration:
    """Use the actual CMTS grid to materialize the native Channel Estimation Designer filter."""
    if case.mode != Mode.PHYSICAL:
        return ds.ChannelConfiguration()
    grid = profile.grid
    design = ds.ChannelEstimateDesign.unity(grid["zero_frequency_hz"], grid["first_subcarrier_index"],
                                            grid["spacing_hz"], grid["sample_count"])
    recipe = design.recipe
    if case.shift:
        recipe["echoes"] = [{"enabled": True, "delay_us": case.shift / DS_SAMPLES_PER_US,
                             "phase_degrees": 0, "level_dbc": case.strength}]
    return ds.ChannelEstimateDesign.from_json(canonical(recipe)).build()


def response_summary(values: list[float | None]) -> dict[str, object]:
    """Retain measured gain extrema and a digest of the complete native response."""
    present = [gain for gain in values if gain is not None]
    return {"min_db": min(present, default=None), "max_db": max(present, default=None),
            "bins": len(present), "digest": identity(values)}


def downstream(case: Case) -> Observation:
    """Run the controlled downstream experiment with actual on-wire Main and Skip assignments."""
    point = case.point(Direction.DOWNSTREAM)
    tx, draft = downstream_design(point)
    draft["spans"] = spans(case.loading)
    profile = materialize_profile(tx, draft)
    capture = ds.RxMerDesign.flat(profile, ds.MerDb(point.rxmer_db), ds.CaptureTime(ASSOCIATION_EPOCH),
                                  canonical(case.recipe(point.direction))).materialize()
    receiver = "merlin_estimated" if case.compensate else "supplied_channel"
    request = downstream_request(point, tx, profile, capture, DownstreamChannel(channel_design(case, profile), receiver))
    if case.mode == Mode.PHYSICAL:
        request = request.with_observations(ds.FullLoopObservationPolicy())
    report = request.run()
    result = downstream_counts(report)
    result["configuration"].update(plan=request.execution_plan(), allocation=profile.summary(), grid=profile.grid)
    response = {}
    if case.mode == Mode.PHYSICAL:
        response["configured"] = response_summary(report.response()["diagnostics"]["gain_db"])
        if case.compensate and result["status"] == "complete":
            for source in ("receiver_estimate", "residual"):
                response[source] = response_summary(report.response(source)["diagnostics"]["gain_db"])
    grid = profile.grid
    first = grid["zero_frequency_hz"] + grid["first_subcarrier_index"] * grid["spacing_hz"]
    rows = [Carrier(first + index * grid["spacing_hz"], None if value is None else value.value,
                    item["bit_loading"] if item["carrier_type"] == "data" else None, item["carrier_type"]) for index, (value, item) in
            enumerate(zip(capture.values, profile.carriers, strict=True))]
    return Observation(result, rows, response)


def overrides(loading: Loading) -> tuple[dict[str, object], ...]:
    """Assign exact whole minislots while retaining native excluded and unused bands."""
    if loading == Loading.UNIFORM:
        return ()
    regions = [(68 * MHZ, 72 * MHZ, "256qam")]
    if loading == Loading.REGIONS:
        regions = [(58 * MHZ, 62 * MHZ, "4096qam"), (73_600_000, 82 * MHZ, "256qam")]
    if loading == Loading.ZERO:
        regions.append((72 * MHZ, 72_400_000, "zero"))
    return tuple({"lower_frequency_hz": low, "upper_frequency_hz": high,
                  "modulation": modulation, "pilot_pattern": 0 if modulation == "zero" else 1} for low, high, modulation in regions)


def physical(session: us.Simulation, case: Case) -> None:
    """Apply a native two-tap channel and optional first-reflection cancellation fixture."""
    document = json.loads(session.document().to_json())
    simulation = document["simulation"]
    simulation["synthetic_rxmer"] = None
    taps = simulation["channel"]["taps"]
    if case.shift:
        taps.extend([{"re": 0, "im": 0}] * (case.shift - 1))
        taps.append({"re": 10 ** (case.strength / 20), "im": 0})
    if case.compensate:
        # Ask the production transfer instrument for the opposite-sign echo, then let
        # the native bank normalize it. The receiver still sees only received pilots.
        if case.shift:
            taps[-1]["re"] *= -1
        session.configure_json(canonical(document))
        points = session.configured_response()["points"]
        bank = [[0, 0] if p["excluded"] else [p["value"]["re"], p["value"]["im"]] for p in points]
        if case.shift:
            taps[-1]["re"] *= -1
        simulation["synthetic_pre_eq"] = {"initial_id": 1, "initial": {"generation": 1, "coefficients": bank},
                                          "events": [], "probes": []}
    session.configure_json(canonical(document))
    session.set_receiver_observation_policy(us.ReceiverObservationPolicy(1, 2 * US_FFT))


def upstream(case: Case) -> Observation:
    """Keep physical propagation separate from native synthetic CMTS RxMER admission."""
    point = case.point(Direction.UPSTREAM)
    session = upstream_session(point, EXAMPLES, overrides(case.loading))
    if case.mode == Mode.PHYSICAL:
        physical(session, case)
    else:
        source = us.SyntheticRxmerCapture
        document = session.document()
        draft = json.loads(source.configuration_source_design(document, 1))
        draft["recipe"] = case.recipe(point.direction)
        session.configure_document(source.apply_to_configuration_source(document, 1, json.dumps(draft)))
    session.set_execution_policy({"mode": "payload", "requested_bits": PAYLOAD_BITS})
    report = session.run_with_control(us.RunControl())
    result = upstream_counts(point, report)
    response = {}
    if case.mode == Mode.PHYSICAL:
        for tap in ("physical_channel", "composite", "cm_pre_eq"):
            response[tap] = response_summary([p["amplitude_db"] for p in report.configured_response(tap)["points"]
                                              if not p["excluded"]])
        response["estimate"] = response_summary([p["amplitude_db"] for p in report.receiver_estimate()["points"]])
    rows = [Carrier(item["frequency_hz"], item["configured_rxmer_db"], item["loading"], item["allocation"])
            for item in report.iuc_performance(0, US_FFT)["carriers"]]
    return Observation(result, rows, response)


def references(rows: list[Carrier]) -> dict[str, float | None]:
    """Look up the native gross-loading reference for every actual data order."""
    return {str(bits): common.minimum_snr_db(BitsPerCell(bits)) for bits in {row.loading for row in rows} if bits}
