# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Independent source, constellation and normalization controls on the installed production wheel."""
from __future__ import annotations

import math
from pathlib import Path

from merlin import common, downstream, upstream
from merlin.types import BitsPerCell, ConstellationOrder

from checkpoints import verify_counts
from native_points import Direction, NoiseSeed, Point, QamOrder, RxmerDb, SOURCE_SEED, run_downstream, run_upstream

# Full downstream BCH input in meaningful bits, chosen to span multiple upstream code families.
CONTROL_BITS = 14_232
# One finite realization has thousands of matched cells. Allow a 12% relative power difference.
POWER_TOLERANCE = 0.12
EXAMPLES = Path("examples/cli/upstream")


def verify_mapping() -> None:
    """Cross-check 16-QAM labels against Annex A and square-constellation unit energy."""
    reference = downstream.Simulation.constellation_reference(ConstellationOrder(16), count=16)
    points = [complex(*entry["iq"]) for entry in reference["points"]]
    for label, expected in ((0, 3 + 3j), (7, 1 - 1j), (10, -1 + 3j)):
        if abs(points[label] * math.sqrt(10) - expected) > 1e-12:
            raise ValueError(f"16-QAM label {label} does not match its reference")
    if not math.isclose(sum(abs(point)**2 for point in points), len(points)):
        raise ValueError("16-QAM mean symbol energy differs from unity")
    if not math.isclose(common.minimum_snr_db(BitsPerCell(2)), 4.771212547196624):
        raise ValueError("Gross QPSK reference changed")


def verify_receiver(point: Point) -> None:
    """Check full recovery and measured complex error power relative to the ideal unit reference."""
    if point.direction == Direction.DOWNSTREAM:
        result = run_downstream(point, downstream.FullLoopControl())
    else:
        result = run_upstream(point, EXAMPLES, upstream.RunControl())
    verify_counts(result, CONTROL_BITS)
    if result["compared_bits"] != CONTROL_BITS or result["bit_errors"] or result["ufec"]:
        raise ValueError(f"High-quality reference did not recover the requested payload: {point}")
    if result["configuration"]["loading"] != [point.order.bit_length() - 1]:
        raise ValueError(f"Wrong actual loading: {point}")
    observed = result["observed_mer_db"]
    expected_power = 10 ** (-point.rxmer_db / 10)
    if observed is None or not math.isclose(10 ** (-observed / 10), expected_power, rel_tol=POWER_TOLERANCE):
        raise ValueError(f"Unexpected noise normalization: {point}, observed {observed} dB")
    print(point, observed, result["total_cw"], "words verified")


def main() -> None:
    """Validate both native consumers, two loadings and cancellation before acquisition."""
    verify_mapping()
    for direction in Direction:
        for spacing in (25, 50):
            for order in (16, 1024):
                point = Point(direction, spacing, QamOrder(order), RxmerDb(42.0), NoiseSeed(41), CONTROL_BITS)
                verify_receiver(point)
        if direction == Direction.DOWNSTREAM:
            control = downstream.FullLoopControl()
            control.cancel()
            result = run_downstream(point, control)
        else:
            control = upstream.RunControl()
            control.cancel()
            result = run_upstream(point, EXAMPLES, control)
        if result["status"].lower() != "cancelled" or result["compared_bits"] or result["ber"] is not None:
            raise ValueError(f"Invalid pre-cancellation outcome in {direction}")
    print(f"PRBS15 seed {SOURCE_SEED}, mapping, power, recovery and cancellation verified")


if __name__ == "__main__":
    main()
