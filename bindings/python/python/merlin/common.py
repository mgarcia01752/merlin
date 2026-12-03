#
# Copyright 2026 DOCSIS OFDM Channel Sim contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Shared native error categories and one-way cooperative cancellation."""
from ._native import CombinedProject, ErrorCode, Project, RetainedFootprint, RunControl, __version__

from enum import Enum
from ._native import SpectrumCalibration, _spectrum_window_keys, payload_policy, validate_execution_policy

SpectrumWindow = Enum("SpectrumWindow", {key.upper(): key for key in _spectrum_window_keys},
                      type=str, module=__name__)

__all__ = ["SpectrumWindow", "SpectrumCalibration", "ErrorCode", "RunControl", "Project", "CombinedProject", "RetainedFootprint", "payload_policy", "validate_execution_policy"]
