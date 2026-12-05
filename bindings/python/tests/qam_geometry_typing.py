# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Check public QAM geometry types across the installed directional namespaces."""
from merlin import downstream, upstream
from merlin.types import (
    BitsPerCell, BoundaryParameter, ConstellationOrder, DecisionBoundary,
    DecisionSegment, IqAmplitude, IqCoordinates, QamDecisionBoundaries, QamDisplaySegments,
)


def inspect_geometry(order: ConstellationOrder) -> None:
    """Walk finite endpoints and parametric edges using their distinct public types."""
    segments: QamDisplaySegments | None = downstream.qam_display_segments(order)
    boundaries: QamDecisionBoundaries | None = upstream.qam_decision_boundaries(order)
    if segments and boundaries:
        segment: DecisionSegment = segments[0]
        start: IqCoordinates = segment[0]
        in_phase: IqAmplitude = start[0]
        edge: DecisionBoundary = boundaries[0]
        lower: BoundaryParameter | None = edge["minimum"]
        assert isinstance(in_phase, float) and (lower is None or isinstance(lower, float))


def reject_misuse(loading: BitsPerCell, boundary: DecisionBoundary) -> DecisionSegment:
    """Bits per cell cannot select an order, and a mathematical edge is not a finite segment."""
    upstream.qam_display_segments(loading)  # type: ignore[arg-type]
    downstream.qam_decision_boundaries(loading)  # type: ignore[arg-type]
    return boundary  # type: ignore[return-value]
