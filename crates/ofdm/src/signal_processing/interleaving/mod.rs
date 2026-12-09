/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! OFDM cell interleaving, separate from codeword bit/parity interleaving.
mod frequency;
mod settings;
mod symbol;
mod time;
pub use frequency::FrequencyInterleaver;
pub(crate) use settings::paired_delay;
pub use settings::{InterleaverDirection, InterleaverSettings};
pub use symbol::SymbolInterleaver;
pub use time::TimeInterleaver;

/// Physical symbol delay of a transmit-side cell rank in the admitted convolutional interleaver.
///
/// # Arguments
/// * `rank` - Cell position before frequency interleaving.
/// * `depth` - Previously validated nonzero interleaver depth.
/// # Returns
/// Whole symbols between this source cell and its TX emission.
pub(crate) fn transmit_delay(rank: usize, depth: usize) -> usize {
    rank % depth
}
