# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Units and native report fields for downstream OFDM symbol timing."""
from typing import NewType, TypedDict

#: Complete OFDM periods between a source symbol and its matched deinterleaver output.
InterleaverDelaySymbols = NewType("InterleaverDelaySymbols", int)

#: Elapsed time on the downstream signal clock in microseconds.
SignalTimeUs = NewType("SignalTimeUs", float)


class WindowPoint(TypedDict):
    """One bounded window-coefficient display point; neither voltage nor measured IQ."""

    x: float
    coefficient: float


class SymbolTiming(TypedDict):
    """Symbol clock, matched interleaver delay and ideal echo budget for the configured channel."""

    prefix_samples: int
    roll_off_samples: int
    fft_samples: int
    prefix_us: float
    roll_off_us: float
    useful_us: float
    symbol_us: SignalTimeUs
    interleaver_delay_symbols: InterleaverDelaySymbols
    interleaver_delay_us: SignalTimeUs
    guard_us: float
    zoom_us: float
    prefix_fraction: float
    roll_off_fraction: float
    extra_path_feet: float | None
    reflection_spacing_feet: float | None
    points: list[WindowPoint]
