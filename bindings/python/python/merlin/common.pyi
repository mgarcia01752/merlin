#
# Copyright 2026 DOCSIS OFDM Channel Sim contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Public shared control, project and spectrum calibration contracts."""
from . import ErrorCode as ErrorCode
from . import RunControl as RunControl
from .types import (
    BitsPerCell,
    MerDecibels,
    ExecutionPolicy,
    PayloadPolicy,
    PayloadUnit,
    ProjectCollectionInfo,
    ResolutionBandwidthHz,
    SampleRateHz,
    SpectralLevels,
    SpectrumSettings,
    WindowCalibration,
)
from collections.abc import Sequence
from .downstream import FullLoopSweepPlan
from .upstream import Simulation as UpstreamSimulation
__version__: str

class RetainedFootprint:
    """Rust payload quantities; excludes bookkeeping and Python copies, not RSS."""
    def __init__(self, payload_bytes: int, ordered_entries: int = 0, shared_roots: int = 0) -> None: ...
    @property
    def payload_bytes(self) -> int: ...
    @property
    def ordered_entries(self) -> int: ...
    @property
    def shared_roots(self) -> int: ...

class CombinedProject:
    def __init__(self, downstream: Project, upstream: Project) -> None: ...
    @staticmethod
    def from_bytes(data: bytes) -> CombinedProject: ...
    @staticmethod
    def from_file(path: str) -> CombinedProject: ...
    @property
    def identity(self) -> str: ...
    @property
    def info(self) -> ProjectCollectionInfo: ...
    @property
    def downstream(self) -> Project: ...
    @property
    def upstream(self) -> Project: ...
    def to_json(self) -> str: ...

class Project:
    @property
    def spectrum_analyzer(self) -> SpectrumSettings: ...
    def with_spectrum_analyzer(self, window: SpectrumWindow, *, rbw_hz: ResolutionBandwidthHz | None = None, beta: float | None = None) -> Project: ...
    @staticmethod
    def from_upstream_basic(simulation: UpstreamSimulation) -> Project: ...
    @staticmethod
    def from_bytes(data: bytes) -> Project: ...
    @staticmethod
    def from_file(path: str) -> Project: ...
    @property
    def direction(self) -> str: ...
    @property
    def original_document(self) -> bytes: ...
    def to_json(self) -> str: ...
    def downstream_plan(self) -> FullLoopSweepPlan: ...
    def upstream_simulation(self) -> UpstreamSimulation: ...
    @staticmethod
    def collection_info(projects: Sequence[Project]) -> ProjectCollectionInfo: ...

def payload_policy(value: int, unit: PayloadUnit) -> PayloadPolicy: ...
def validate_execution_policy(mapping: ExecutionPolicy) -> ExecutionPolicy: ...


from enum import Enum

class SpectrumWindow(str, Enum):
    """Periodic FFT window shared by downstream and upstream spectrum acquisition."""
    HANN = "hann"
    HAMMING = "hamming"
    BLACKMAN = "blackman"
    RECTANGULAR = "rectangular"
    BLACKMAN_HARRIS = "blackman_harris"
    FLAT_TOP = "flat_top"
    NUTTALL = "nuttall"
    KAISER = "kaiser"

class SpectrumCalibration:
    """Calibrate the analyzer window for a waveform sample clock and requested bandwidth."""
    def __init__(self, sample_rate_hz: SampleRateHz, *, rbw_hz: ResolutionBandwidthHz | None = None, window: SpectrumWindow = SpectrumWindow.HANN, beta: float | None = None) -> None: ...
    @property
    def properties(self) -> WindowCalibration: ...
    def levels(self, density: float) -> SpectralLevels: ...

__all__: list[str]


def minimum_snr_db(bits_per_cell: BitsPerCell) -> MerDecibels | None:
    """Return the ideal AWGN bound in dB for gross loading, or None for zero."""
    ...
