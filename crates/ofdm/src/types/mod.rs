/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Domain representations for decoded measurements; no PNM parser dependency.
/// Capture timestamp encoded as unsigned epoch seconds; no calendar validation.
pub use merlin_api::types::CaptureTime;
/// Six octets of a MAC address in encoded order.
/// This alias names the representation; it does not validate address semantics.
pub use merlin_api::types::MacAddress;
/// Encoded channel identifier; range semantics belong to the measurement format.
pub type ChannelId = u8;
/// Frequency in Hz; arithmetic must be checked against the u32 range.
pub use merlin_dsp::types::rf::FrequencyHz;

/// Encoded subcarrier index, matching the RxMER header's 16-bit field.
pub type SubcarrierIdx = u16;
/// Decoded [I, Q] pair: in-phase (real), then quadrature (imaginary).
pub use merlin_dsp::types::qam::IqPair;
/// Profile identifier encoded in one byte.
pub type ProfileId = u8;
/// Number of data bits carried by one modulation symbol.
pub use merlin_dsp::types::qam::BitsPerSymbol;
/// Encoded modulation assignment; unknown values remain representable.
pub type ModulationOrder = u8;
/// Ideal gross transmission rate in bits per second, before overhead.
pub type BitRateBps = u64;
/// Frequency width in Hz weighted by cell occupancy over one full pilot cycle.
pub type MeanCellBandwidthHz = f64;
/// QAM loading in bits per second over the OFDM symbol clock, before codeword packing.
pub type GrossModulationRateBps = f64;
/// Whole OFDM symbol periods between source-cell placement and matched receiver output.
pub type InterleaverDelaySymbols = usize;
/// Elapsed simulated signal time in microseconds on the downstream sample clock.
pub type SignalTimeUs = f64;
/// Total coded data bits carried by one useful OFDM symbol.
pub type BitCount = u64;
/// Carrier count used by compressed-profile analysis, independent of CPU width.
pub type CarrierCount = u64;
/// Downstream PLC-frame length; also synchronizes scattered pilots and randomization.
/// PHY I20 sections7.5.5.3,7.5.13.2 and7.5.15.1.
pub const PLC_FRAME_SYMBOLS: u64 = 128;
pub mod channel_response;
pub mod modulation;
pub mod units {
    /// Quarter-dB encoded steps per decibel.
    pub const QUARTER_DB_PER_DB: f64 = 4.0;
}

pub mod ofdm_modulation;

/// Supported interpretation defaults to DOCSIS 3.1; file versions cannot infer it.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolScope {
    #[default]
    Docsis31,
    Docsis40Fdd,
}
