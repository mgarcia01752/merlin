/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Integer RF coordinates shared by the PHYs and their measurement adapters.

/// Physical frequency of a carrier or channel boundary in whole hertz.
pub type FrequencyHz = u32;
/// Width of a physical RF channel or band in whole hertz.
pub type ChannelBandwidthHz = u32;
/// Separation between adjacent physical carrier centers in hertz.
pub type CarrierSpacingHz = u32;
/// Number of complex time-domain samples acquired per second.
pub type SampleRateHz = u32;
/// Requested spectrum analyzer resolution bandwidth in hertz, before FFT calibration.
pub type ResolutionBandwidthHz = u32;
/// Frequency interval in whole hertz between neighboring bins of an analysis FFT.
pub type FftBinSpacingHz = u32;
