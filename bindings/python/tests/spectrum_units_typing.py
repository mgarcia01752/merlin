# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Check the Python analyzer's units and enum across both directional API surfaces."""
from merlin.common import SpectrumCalibration, SpectrumWindow
from merlin.downstream import ChannelConfiguration, TransmitterPreview
from merlin.types import (
    CarrierFrequencyHz, ReceiverEstimateSnapshot, ResolutionBandwidthHz, SampleRateHz,
)
from merlin.upstream import BatchReport


def inspect_spectra(preview: TransmitterPreview, channel: ChannelConfiguration,
                    report: BatchReport, receiver: ReceiverEstimateSnapshot,
                    bandwidth: ResolutionBandwidthHz) -> SampleRateHz:
    """Pass the sample clocks and requested bandwidth between typed analyzer operations."""
    trace = preview.calibrated_spectrum(channel, rbw_hz=bandwidth, window=SpectrumWindow.HANN)
    report.windowed_spectrum("RxInput", bandwidth, SpectrumWindow.KAISER)
    SpectrumCalibration(receiver["sample_rate_hz"], rbw_hz=None)
    return trace["sample_rate_hz"]


def reject_mismatched_units(clock: SampleRateHz, bandwidth: ResolutionBandwidthHz,
                            carrier: CarrierFrequencyHz) -> None:
    """Require separate errors for swapped units, an absent clock and a free-text window."""
    SpectrumCalibration(bandwidth)  # type: ignore[arg-type]
    SpectrumCalibration(carrier)  # type: ignore[arg-type]
    SpectrumCalibration(clock, rbw_hz=clock)  # type: ignore[arg-type]
    SpectrumCalibration(None)  # type: ignore[arg-type]
    SpectrumCalibration(clock, window="Han")  # type: ignore[arg-type]
