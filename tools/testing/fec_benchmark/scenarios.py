# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Bounded, paired Designer and single-echo scenarios for the native receivers."""
from __future__ import annotations

from dataclasses import dataclass
from enum import StrEnum

from native_points import Direction, NoiseSeed, Point, QamOrder, RxmerDb


class Loading(StrEnum):
    """Frequency assignment policy within a single profile."""
    UNIFORM = "uniform"
    CENTER = "center"
    REGIONS = "regions"
    SKIP = "skip"
    ZERO = "zero"


class Mode(StrEnum):
    """Single controlled change from the reference noise or physical path."""
    FLAT = "flat"
    TILT = "tilt"
    RIPPLE = "ripple"
    NOTCH = "notch"
    RANDOM = "random"
    PHYSICAL = "physical"


# Frequency coordinates are integer Hz at the native Designer boundary.
MHZ = 1_000_000
# The DS and US notch centers align with their robust assignment regions.
CENTERS = {Direction.DOWNSTREAM: 500 * MHZ, Direction.UPSTREAM: 70 * MHZ}
# Half-width in Hz, aligned to whole upstream minislots.
WIDTHS = {Direction.DOWNSTREAM: 16 * MHZ, Direction.UPSTREAM: 2 * MHZ}
# Four full downstream source words, held fixed for the modulation comparison.
PAYLOAD_BITS = 56_928
NOISE_SEED = 41


@dataclass(frozen=True)
class Case:
    """One paired native trial with an explicit loading plan and impairment parameters."""
    name: str
    mode: Mode
    loading: Loading = Loading.UNIFORM
    strength: float = 0
    shift: int = 0
    variation_seed: int = NOISE_SEED
    compensate: bool = False

    def point(self, direction: Direction) -> Point:
        """Use a high-quality starting target on each grid and preserve signed tilt endpoints."""
        level = 35 if direction == Direction.DOWNSTREAM else 41
        if self.mode == Mode.TILT and self.strength > 0:
            level -= self.strength
        spacing = 25 if direction == Direction.DOWNSTREAM else 50
        return Point(direction, spacing, QamOrder(1024), RxmerDb(float(level)), NoiseSeed(NOISE_SEED), PAYLOAD_BITS)

    def recipe(self, direction: Direction) -> dict[str, object]:
        """Specify Designer controls. All carrier synthesis and quantization remain native."""
        scope = {"mode": "all"}
        width = WIDTHS[direction]
        if self.mode == Mode.TILT:
            return {"tilt": {"scope": scope, "tilt_db": self.strength}}
        if self.mode == Mode.RIPPLE:
            return {"ripple": {"scope": scope, "peak_to_peak_db": self.strength,
                               "spacing": {"mode": "frequency", "spacing_hz": width * self.shift}}}
        if self.mode == Mode.RANDOM:
            return {"random_variation": {"standard_deviation_db": self.strength, "seed": self.variation_seed}}
        if self.mode == Mode.NOTCH:
            center = CENTERS[direction] + width * self.shift
            return {"notch": {"scope": scope, "center_hz": center, "bandwidth_hz": width if self.shift else width * 2,
                              "depth_db": self.strength, "edge_hz": width // (8 if self.shift else 4)}}
        return {}


def scenarios(direction: Direction) -> list[Case]:
    """Compare paired controls on each actual receiver, reserving direction-specific assignments."""
    cases = [Case("flat", Mode.FLAT)]
    for sign in (-1, 1):
        for depth in (6, 12):
            cases.append(Case(f"tilt{sign * depth:+}", Mode.TILT, strength=sign * depth))
    for strength, spacing in ((6, 1), (16, 2)):
        cases.append(Case(f"ripple{strength}", Mode.RIPPLE, strength=strength, shift=spacing))
    for depth in (8, 15):
        cases.append(Case(f"notch{depth}", Mode.NOTCH, strength=depth))
    cases.append(Case("edge", Mode.NOTCH, strength=12, shift=5))
    for seed in (41, 73):
        for deviation in (2, 5):
            cases.append(Case(f"random{deviation}-{seed}", Mode.RANDOM, strength=deviation, variation_seed=seed))
    cases.extend([Case("protected", Mode.NOTCH, Loading.CENTER, 15),
                  Case("boundary", Mode.NOTCH, Loading.CENTER, 15, 1),
                  Case("regions", Mode.FLAT, Loading.REGIONS),
                  Case("regions-tilt", Mode.TILT, Loading.REGIONS, -12),
                  Case("regions-notch", Mode.NOTCH, Loading.REGIONS, 15)])
    if direction == Direction.DOWNSTREAM:
        cases.append(Case("alternate", Mode.NOTCH, Loading.SKIP, 15))
    else:
        cases.append(Case("zero-slot", Mode.NOTCH, Loading.ZERO, 15))
    long_echo = 512 if direction == Direction.DOWNSTREAM else 192
    for delay, level in ((0, 0), (16, -20), (128, -20), (128, -12), (long_echo, -20)):
        for compensation in (False, True):
            suffix = "compensated" if compensation else "reference"
            cases.append(Case(f"echo{delay}_{level}_{suffix}", Mode.PHYSICAL,
                              strength=level, shift=delay, compensate=compensation))
    return cases
