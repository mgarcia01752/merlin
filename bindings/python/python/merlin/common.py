#
# Copyright 2026 DOCSIS OFDM Channel Sim contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Shared native error categories and one-way cooperative cancellation."""
from enum import Enum

from ._native import CombinedProject, ErrorCode, Project, RetainedFootprint, RunControl, __version__

from ._native import minimum_snr_db
from ._native import SpectrumCalibration, _spectrum_window_keys, payload_policy, validate_execution_policy

SpectrumWindow = Enum("SpectrumWindow", {key.upper(): key for key in _spectrum_window_keys},
                      type=str, module=__name__)
SpectrumWindow.__doc__ = "Periodic FFT window for spectrum acquisition. Member values are the saved JSON strings."

__all__ = [
    'minimum_snr_db',
    'SpectrumWindow', 'SpectrumCalibration',
    'ErrorCode', 'RunControl',
    'Project', 'CombinedProject',
    'RetainedFootprint', 'payload_policy',
    'validate_execution_policy',
]
