/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Explicit reference-plane sample channels; impairment models remain separate.
pub mod additional_loss;
#[cfg(feature = "simulation")]
pub mod awgn;
#[cfg(feature = "simulation")]
pub mod composition;
#[cfg(feature = "simulation")]
pub mod designer;
#[cfg(feature = "simulation")]
pub mod filter;
#[cfg(feature = "simulation")]
pub mod impairments;
pub mod power;
pub mod reference;
#[cfg(all(feature = "simulation", feature = "pnm-input"))]
pub(crate) mod spectrum;
/// Application bound on normalized complex sample/bin noise power, not a DOCSIS limit.
pub const MAX_NORMALIZED_NOISE_POWER: f64 = 1000.0;
