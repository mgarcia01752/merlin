# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Physical bandwidth and loading measurements for a downstream CMTS profile."""
from typing import NewType, TypedDict

from .types import BitsPerCell, ChannelBandwidthHz

#: Mean frequency width occupied by cells of a given role over one complete pilot cycle.
MeanCellBandwidthHz = NewType("MeanCellBandwidthHz", float)

#: Gross modulation capacity in bits per second including the cyclic-prefix time.
GrossModulationRateBps = NewType("GrossModulationRateBps", float)


class ProfileLoadingBandwidth(TypedDict):
    """Pilot-adjusted bandwidth and gross rate for one modulation order."""
    bits_per_cell: BitsPerCell
    data_hz: MeanCellBandwidthHz
    gross_bps: GrossModulationRateBps


class ProfileBandwidth(TypedDict):
    """Occupied bandwidth and physical data loading before NCP scheduling and FEC."""
    occupied_hz: ChannelBandwidthHz
    data_hz: MeanCellBandwidthHz
    pilot_hz: MeanCellBandwidthHz
    gross_bps: GrossModulationRateBps
    loadings: list[ProfileLoadingBandwidth]
