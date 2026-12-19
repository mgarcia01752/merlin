# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Explain differences between archived and replayed scientific measurements."""
from __future__ import annotations

from collections.abc import Sequence
import math


def difference(expected: float, actual: float, limit: str) -> str:
    """Report errors relative to the reference where defined."""
    absolute = abs(expected - actual)
    relative = absolute / abs(expected) if expected else None
    return f"expected {expected}, got {actual}, absolute={absolute}, relative={relative}, limit={limit}"


def cosine_target(key: str, frequency: int, notch: dict[str, int]) -> bool:
    """Restrict the approved rounding rule to ripple and the tapered portion of each notch."""
    if key == "downstream-ripple16":
        return True
    if key not in ("downstream-notch15", "downstream-protected", "downstream-regions-notch"):
        return False
    half = notch["bandwidth_hz"] / 2
    return half - notch["edge_hz"] < abs(frequency - notch["center_hz"]) <= half


def compare_grid(expected: Sequence[Sequence[object]], actual: Sequence[Sequence[object]],
                 key: str, notch: dict[str, int]) -> None:
    """Locate the first changed physical coordinate, Designer target, loading or role."""
    if len(expected) != len(actual):
        raise ValueError(f"carrier count: expected {len(expected)}, got {len(actual)}")
    fields = ("hz", "target_db", "loading", "role")
    for index, (reference, candidate) in enumerate(zip(expected, actual, strict=True)):
        for field, old, new in zip(fields, reference, candidate, strict=True):
            if type(old) is type(new) and repr(old) == repr(new):
                continue
            detail = f"expected {old!r}, got {new!r}, limit=exact"
            if isinstance(old, float) and isinstance(new, float):
                bounded = (field == "target_db" and isinstance(reference[0], int)
                           and cosine_target(key, reference[0], notch))
                if bounded and math.isfinite(new) and math.nextafter(old, new) == new:
                    continue
                detail = difference(old, new, "one adjacent float" if bounded else "exact")
            raise ValueError(f"carrier {index} ({reference[0]} Hz) {field}: {detail}")
