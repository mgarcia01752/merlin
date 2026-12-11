/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 */
//! PHY I20 Table 7 p48, Tables 9/10 pp67–68 and Table 51 frame bounds.
use super::ucd::ProfileGroup;
use crate::{error::invalid, PhyResult};
use merlin_api::{
    retention_support::{sum, RetainedPayload},
    RetainedFootprint,
};
use serde::{Deserialize, Serialize};

/// Fixed upstream sample rate, in samples per second.
pub const SAMPLE_RATE_HZ: merlin_dsp::types::rf::SampleRateHz = 102_400_000;

/// Ordinary coaxial upstream numerology; RFoG requires separate admission.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Numerology {
    /// 2048 useful samples, 50 kHz spacing and 8 carriers per minislot.
    Khz50,
    /// 4096 useful samples, 25 kHz spacing and 16 carriers per minislot.
    Khz25,
}

impl Numerology {
    /// Returns the exact useful FFT size from the pinned upstream table.
    ///
    /// No timing, allocation or source state is changed.
    pub fn fft_len(self) -> usize {
        match self {
            Self::Khz50 => 2048,
            Self::Khz25 => 4096,
        }
    }
    /// Returns the number of mandatory excluded carriers at each FFT end.
    ///
    /// Source: ordinary scheduled coaxial upstream, PHY I20 §7.2.5.3.
    pub(crate) fn fixed_guard_bins(self) -> usize {
        match self {
            Self::Khz50 => 74,
            Self::Khz25 => 148,
        }
    }

    /// Projects physical holes to ascending whole-minislot start indices.
    ///
    /// Both masks cover this numerology's FFT. The error identifies the
    /// physical transition (possibly one past the FFT) ending a partial slot.
    pub(crate) fn slot_starts(
        self,
        excluded: &[bool],
        unused: &[bool],
    ) -> Result<Vec<usize>, usize> {
        let n = self.fft_len();
        let width = self.carriers_per_minislot();
        let mut starts = Vec::new();
        let mut bin = 0;
        while bin < n {
            if excluded[bin] || unused[bin] {
                bin += 1;
                continue;
            }
            for carrier in bin..bin + width {
                if carrier >= n || excluded[carrier] || unused[carrier] {
                    return Err(carrier);
                }
            }
            starts.push(bin);
            bin += width;
        }
        Ok(starts)
    }

    /// Checks the loading/pattern pair and returns its boosted-family bit.
    ///
    /// A zero-loaded slot has no pilot family. Ordinary patterns are
    /// specified by PHY I20 §§7.4.16 and 8.2.3 across the whole channel.
    pub fn pilot_family(
        self,
        loading: merlin_dsp::types::qam::BitsPerSymbol,
        pattern: u8,
    ) -> PhyResult<Option<bool>> {
        if loading == 0 {
            return if pattern == 0 {
                Ok(None)
            } else {
                Err(invalid("minislot.zero_pilot_pattern"))
            };
        }
        let (allowed, first_boosted) = match self {
            Self::Khz50 => (ProfileGroup::PILOTS_50_KHZ, 5),
            Self::Khz25 => (ProfileGroup::PILOTS_25_KHZ, 12),
        };
        if !allowed.contains(&pattern) {
            return Err(invalid("minislot.pilot_pattern"));
        }
        Ok(Some(pattern >= first_boosted))
    }

    /// Returns the encompassed-spectrum bounds for ordinary coaxial admission in hertz.
    ///
    /// Interior unused resources do not reduce the outer-edge span.
    pub fn bandwidth_limits(self) -> [merlin_dsp::types::rf::ChannelBandwidthHz; 2] {
        let minimum = match self {
            Self::Khz25 => 6_400_000,
            Self::Khz50 => 10_000_000,
        };
        [minimum, 95_000_000]
    }

    /// Returns contiguous physical carriers per ordinary data minislot.
    ///
    /// This does not enable RFoG or REQ subslot layouts.
    pub fn carriers_per_minislot(self) -> usize {
        self.fft_len() / 256
    }
    /// Returns subcarrier spacing in integer hertz.
    ///
    /// The sample clock remains 102.4 MHz for both modes.
    pub fn spacing_hz(self) -> merlin_dsp::types::rf::CarrierSpacingHz {
        SAMPLE_RATE_HZ / self.fft_len() as u32
    }
}

/// Immutable admitted scheduled-data symbol/frame geometry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Waveform {
    numerology: Numerology,
    prefix: usize,
    rolloff: usize,
    frame_symbols: usize,
    bandwidth_hz: u32,
}

impl Waveform {
    /// Ordinary upstream prefix lengths in samples, in UCD TLV 26 code order.
    pub const PREFIX_SAMPLE_COUNTS: &[usize] =
        &[96, 128, 160, 192, 224, 256, 288, 320, 384, 512, 640];

    /// Ordinary upstream rolloff lengths in samples, in UCD TLV 27 code order.
    pub const ROLLOFF_SAMPLE_COUNTS: &[usize] = &[0, 32, 64, 96, 128, 160, 192, 224];

    // PHY I20 Table 51 groups channels by their encompassed bandwidth.
    fn symbol_range(
        numerology: Numerology,
        bandwidth_hz: merlin_dsp::types::rf::ChannelBandwidthHz,
    ) -> std::ops::RangeInclusive<usize> {
        const MIDDLE_BAND_HZ: u32 = 48_000_000;
        const WIDE_BAND_HZ: u32 = 72_000_000;
        const MIN_SYMBOLS: usize = 6;
        // Each pair gives the 25 kHz and 50 kHz maxima in Table 51 order.
        let (max_25_khz, max_50_khz) = match bandwidth_hz {
            WIDE_BAND_HZ.. => (9, 18),
            MIDDLE_BAND_HZ.. => (12, 24),
            _ => (18, 36),
        };
        let maximum = match numerology {
            Numerology::Khz25 => max_25_khz,
            Numerology::Khz50 => max_50_khz,
        };
        MIN_SYMBOLS..=maximum
    }

    /// Returns the inclusive symbols-per-frame bounds for this admitted channel.
    ///
    /// The spacing and encompassed bandwidth select the PHY I20 Table 51 row.
    pub fn frame_symbol_limits(&self) -> [usize; 2] {
        let range = Self::symbol_range(self.numerology, self.bandwidth_hz);
        [*range.start(), *range.end()]
    }

    /// Validates geometry before allocating a grid or consuming source.
    ///
    /// `prefix`/`rolloff` are exact sample counts; `frame_symbols` is K and
    /// `bandwidth_hz` is encompassed bandwidth. Returns owned accepted geometry.
    /// Rejects unsupported counts, RP>=CP and bandwidth-dependent frame bounds.
    pub fn new(
        numerology: Numerology,
        prefix: usize,
        rolloff: usize,
        frame_symbols: usize,
        bandwidth_hz: u32,
    ) -> PhyResult<Self> {
        let [minimum, maximum] = numerology.bandwidth_limits();
        if !(minimum..=maximum).contains(&bandwidth_hz)
            || !Self::PREFIX_SAMPLE_COUNTS.contains(&prefix)
            || !Self::ROLLOFF_SAMPLE_COUNTS.contains(&rolloff)
            || rolloff >= prefix
        {
            return Err(invalid("waveform"));
        }
        if !Self::symbol_range(numerology, bandwidth_hz).contains(&frame_symbols) {
            return Err(invalid("waveform.frame_symbols"));
        }
        Ok(Self {
            numerology,
            prefix,
            rolloff,
            frame_symbols,
            bandwidth_hz,
        })
    }
    /// Returns the accepted upstream mode without mutation.
    ///
    /// The result determines FFT size, spacing and minislot width.
    pub fn numerology(&self) -> Numerology {
        self.numerology
    }
    /// Returns cyclic-prefix sample count C.
    ///
    /// Useful-window origins are C ticks after each prefix start.
    pub fn prefix(&self) -> usize {
        self.prefix
    }
    /// Returns roll-off overlap/tail count R.
    ///
    /// Zero selects exact rectangular cyclic extension.
    pub fn rolloff(&self) -> usize {
        self.rolloff
    }
    /// Returns useful OFDMA symbols per frame K.
    ///
    /// This is independent of how many frames a grant contains.
    pub fn frame_symbols(&self) -> usize {
        self.frame_symbols
    }
    /// Returns configured encompassed bandwidth in hertz.
    ///
    /// Exclusions and loading do not reduce this reported bandwidth.
    pub fn bandwidth_hz(&self) -> merlin_dsp::types::rf::ChannelBandwidthHz {
        self.bandwidth_hz
    }
    /// Returns nominal symbol stride N+C in sample ticks.
    ///
    /// The final burst tail R is added once at terminal drain.
    pub fn stride(&self) -> usize {
        self.numerology.fft_len() + self.prefix
    }
}

impl RetainedPayload for Waveform {
    /// Visits all owned children, including spare capacity and private caches.
    ///
    /// # Returns
    /// Checked additional payload/entry/shared-root quantities; no cloning or science.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            numerology,
            prefix,
            rolloff,
            frame_symbols,
            bandwidth_hz,
        } = self;
        sum([
            numerology.retained_children(),
            prefix.retained_children(),
            rolloff.retained_children(),
            frame_symbols.retained_children(),
            bandwidth_hz.retained_children(),
        ])
    }
}

impl RetainedPayload for Numerology {
    /// Audits every inline variant without counting borrowed or fixed data twice.
    ///
    /// # Returns
    /// Zero dynamic children; the enclosing root/container owns the fixed bytes.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::Khz50 | Self::Khz25 => Some(RetainedFootprint::default()),
        }
    }
}
