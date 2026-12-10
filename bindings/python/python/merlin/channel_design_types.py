# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Units and serialized contracts for the downstream channel response designer."""
from __future__ import annotations
from enum import StrEnum
from typing import TYPE_CHECKING, Literal, NewType, NotRequired, TypedDict
from .symbol_timing_types import SignalTimeUs

if TYPE_CHECKING:
    from . import types


class EchoPresetId(StrEnum):
    """Stable serialized identity of the downstream source-table row or engineer-defined design."""

    NO_ECHO = "no_echo"
    SHORT = "short"
    MEDIUM = "medium"
    LONG = "long"
    EXTENDED = "extended"
    BEYOND_THREE_US = "beyond_three_us"
    BEYOND_FOUR_POINT_FIVE_US = "beyond_four_point_five_us"
    BEYOND_FIVE_US = "beyond_five_us"
    CUSTOM = "custom"


#: Excess propagation time in microseconds relative to the direct arrival.
EchoDelayUs = SignalTimeUs
#: Relative echo voltage expressed as 20 times the base-ten logarithm of its magnitude.
EchoLevelDbc = NewType("EchoLevelDbc", float)
#: Argument of the complex voltage at the baseband phase reference in degrees.
PhaseDegrees = NewType("PhaseDegrees", float)
#: Absolute complex-voltage fitting-error magnitude in the capture normalization.
ResponseError = NewType("ResponseError", float)
#: Number of ticks of the downstream waveform clock.
DelaySamples = NewType("DelaySamples", int)


class IndependentEcho(TypedDict):
    """Individually enabled arrival relative to the direct voltage."""

    enabled: bool
    delay_us: EchoDelayUs
    level_dbc: EchoLevelDbc
    phase_degrees: PhaseDegrees


class EchoPresetDescription(TypedDict):
    """Source, applicability and editable representative paths of a registered echo."""

    id: EchoPresetId
    name: str
    source: str
    condition: str
    echoes: list[IndependentEcho]


class ResistiveReflection(TypedDict):
    """Real load impedance in ohms as seen from inside the cavity."""

    kind: Literal["resistance"]
    ohms: float


class PhasedReflection(TypedDict):
    """Positive voltage return loss and explicit reflection phase."""

    kind: Literal["return_loss"]
    db: float
    phase_degrees: PhaseDegrees


class ReflectionTunnel(TypedDict):
    """Two interfaces on a uniform passive line, relative to the direct arrival."""

    line_ohms: float
    near: ResistiveReflection | PhasedReflection
    far: ResistiveReflection | PhasedReflection
    separation_metres: float
    velocity_factor: float
    one_way_loss_db: float
    maximum_round_trips: int
    minimum_level_dbc: EchoLevelDbc


class UnityDesignBaseline(TypedDict):
    """Flat normalized original voltage transfer."""

    kind: Literal["unity"]


class CapturedDesignBaseline(TypedDict):
    """Original decoded identity plus the maximum accepted causal reconstruction errors."""

    kind: Literal["capture"]
    decoded_sha256: str
    max_delay_samples: DelaySamples
    causal_shift_samples: DelaySamples
    maximum_rms_error: ResponseError
    maximum_bin_error: ResponseError


class ChannelDesignRecipe(TypedDict):
    """Complete restorable inputs to the Rust downstream response design."""

    version: int
    grid: types.FrequencyGrid
    baseline: UnityDesignBaseline | CapturedDesignBaseline
    preset: EchoPresetId
    echoes: list[IndependentEcho]
    tunnel: ReflectionTunnel | None


class DesignedArrival(TypedDict):
    """Requested and realized delay of a single complex arrival."""

    requested_delay_us: EchoDelayUs
    realized_delay_samples: DelaySamples
    realized_delay_us: EchoDelayUs
    gain: types.IqCoordinates


class ChannelPathPlan(TypedDict):
    """Finite causal path expansion and omitted recursive relative voltage bound."""

    paths: list[DesignedArrival]
    omitted_relative_voltage_bound: float


class ChannelDesignPreview(TypedDict):
    """Original-grid complex response, phase slopes, causal taps and fit diagnostics."""

    grid: types.FrequencyGrid
    intended: list[types.IqCoordinates | None]
    realized: list[types.IqCoordinates | None]
    magnitude_db: list[float | None]
    wrapped_degrees: list[PhaseDegrees | None]
    unwrapped_degrees: list[PhaseDegrees | None]
    group_delay_us: list[EchoDelayUs | None]
    coefficients: list[types.IqCoordinates]
    diagnostics: types.FilterDiagnostics
    path_plan: ChannelPathPlan
    modified_from_preset: bool


class ChannelFilterSettingsDesigned(TypedDict):
    """Execute a grid-bound derived response through the continuous waveform filter."""

    mode: Literal["designed"]
    recipe: ChannelDesignRecipe


class ResidualResponseSource(TypedDict):
    """Compare applied transfer with the selected retained receiver estimate."""

    kind: Literal["residual"]
    snapshot: int


class CompensationMetrics(TypedDict):
    """Diagonal estimation error and valid physical carrier coverage for one receiver observation."""

    active_bins: int
    valid_bins: int
    deep_null_bins: list[types.PhysicalCarrierIndex]
    rms_complex_estimation_error: ResponseError | None
    rms_residual_magnitude_error: ResponseError | None
    rms_residual_phase_degrees: PhaseDegrees | None
    group_delay_peak_to_peak_us: EchoDelayUs | None


class ResponseExtras(TypedDict):
    """Original-grid group delay and diagnostics when the selected comparison permits them."""

    group_delay_us: list[EchoDelayUs | None]
    compensation: NotRequired[CompensationMetrics]
    filter_fit: NotRequired[types.FilterDiagnostics]
