/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 */
//! Units, coordinates and owned scientific buffers shared by stages.
mod bits;
mod iq;
mod samples;

pub use bits::{BitRange, Identity, SourceChunk};
pub use iq::Iq;
pub use samples::SampleBlock;

/// Interval usage code advertised by the CMTS to identify the purpose or burst profile of a grant.
pub type IntervalUsageCode = u8;
/// Simulator identity of an upstream burst profile, independent of its interval usage code.
pub type BurstProfileId = u16;
/// Configured OFDMA pilot pattern encoded in a minislot assignment.
pub type PilotPatternId = u8;
/// Identity of a configured MAP allocation before synthetic repetition or playback.
pub type BaseGrantId = u64;
/// Initial 23 register bits used to generate the upstream grant's PHY scrambling mask.
pub type ScramblerSeed = u32;

/// Meaningful source bits transmitted per second of scheduled complex-baseband waveform.
pub type PayloadBitsPerSecond = f64;

/// Aggregate coded bit positions per second of scheduled transmission, including grant padding.
pub type CodedBitsPerSecond = f64;
