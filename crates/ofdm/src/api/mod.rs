/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! High-level, Qt-free simulation API with owned inputs and results.
//! Loading/configuration never executes jobs; only explicit run methods start simulation.
mod admission;
mod channel;
mod cmts;
mod configuration;
pub use cmts::*;
mod controller;
mod error;
mod full_loop;
mod inputs;
mod measurement;
mod physical;
mod references;
mod reports;
mod sequence;
mod simulation;
mod transmitter;
mod units;
pub use crate::scenario::{FrequencyGrid, ScenarioKey};
pub use crate::signal_processing::receiver::channel_estimation::ReceiverMode;
pub use crate::transmission::SubcarrierSpacing;
pub use crate::transmission::{DurationTiming, TransmissionSettings};
/// Downstream profile identifier in its original one-byte representation.
pub use crate::types::ProfileId as EncodedProfileId;
pub use crate::types::ProtocolScope;
pub use admission::{
    FileFillPolicy, SourceFileInfo, SourceFileLimits, SourceInput, TransmissionConfiguration,
    MAX_TRANSMISSION_DOCUMENT_BYTES,
};
pub use channel::*;
pub use configuration::*;
pub use controller::*;
pub use error::{ApiError, ApiResult, ErrorCode};
pub use full_loop::*;
pub use inputs::*;
pub use measurement::*;
pub use merlin_dsp::spectrum::{
    SpectralLevels, SpectrumSettings, SpectrumWindow, WindowCalibration, WindowParameters,
    DEFAULT_KAISER_BETA, MAX_KAISER_BETA,
};
pub use physical::*;
pub use references::*;
pub use reports::*;
pub use sequence::*;
pub use simulation::Simulation;
pub use transmitter::*;
pub use units::*;
