/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Validated reduced-domain geometry from PHY I20 section7.5.6, PDF129–130.
use crate::{error::invalid, transmission::SubcarrierSpacing, SimulationError};
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
/// Choice of transmitter delays or complementary receiver delays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterleaverDirection {
    Transmit,
    Receive,
}
/// Immutable validated settings; no physical PLC/CP/excluded bins in this domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct InterleaverSettings {
    spacing: SubcarrierSpacing,
    cells: usize,
    depth: usize,
}
impl InterleaverSettings {
    /// Validates fixed reduced-domain size and convolutional depth.
    /// # Arguments
    /// * `spacing` -25or50kHz, selecting PHY mode-specific bounds.
    /// * `cells` - NI data/NCP plus scattered-pilot positions; excludes PLC/CP/exclusions.
    /// * `depth` - M,1..16 at25kHz or1..32 at50kHz.
    /// # Returns
    /// Owned immutable settings; small synthetic NI is allowed for algorithm tests.
    /// # Errors
    /// Rejects empty/oversized domains or unsupported depths.
    pub fn new(
        spacing: SubcarrierSpacing,
        cells: usize,
        depth: usize,
    ) -> Result<Self, SimulationError> {
        if cells == 0
            || cells > spacing.max_interleaver_cells()
            || depth == 0
            || depth > usize::from(spacing.max_time_interleaver_depth())
        {
            return Err(invalid("Invalid interleaver NI or spacing-specific depth."));
        }
        Ok(Self {
            spacing,
            cells,
            depth,
        })
    }
    /// Returns the validated fixed domain length.
    /// # Returns
    /// NI positions including pilot placeholders and NCP cells.
    pub fn cells(self) -> usize {
        self.cells
    }
    /// Returns convolutional depth in OFDM-symbol periods.
    /// # Returns
    /// M; individual TX branches delay0..M-1 symbols.
    pub fn depth(self) -> usize {
        self.depth
    }
    /// Returns numerology used to validate the settings.
    /// # Returns
    ///25or50kHz spacing, without changing the configuration.
    pub fn spacing(self) -> SubcarrierSpacing {
        self.spacing
    }
    /// Returns latency of a matched transmitter/receiver delay pair.
    /// # Returns
    /// M-1 complete symbol periods; no waveform or decoder latency is included.
    pub fn pair_delay_symbols(self) -> usize {
        paired_delay(self.depth)
    }
}

/// Returns the complementary TX/RX delay in whole symbol periods for a validated depth.
pub(crate) fn paired_delay(depth: usize) -> crate::types::InterleaverDelaySymbols {
    depth - 1
}

impl RetainedPayload for InterleaverSettings {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            spacing,
            cells,
            depth,
        } = self;
        merlin_api::retention_support::sum([
            spacing.retained_children(),
            cells.retained_children(),
            depth.retained_children(),
        ])
    }
}
