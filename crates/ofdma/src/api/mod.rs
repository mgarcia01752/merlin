/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Typed idle upstream simulation sessions over the independent Rust engine.
mod error;
mod measured;
mod reports;
mod resources;
mod session;
pub use crate::channel::ChannelConfig;
pub use crate::configuration::*;
pub use crate::instruments::iuc_performance::history::{
    IucComparison, IucCompatibility, IucHistoryEntry, IucHistoryRecord, IucPerformanceHistory,
    MAX_IUC_HISTORY_BYTES, MAX_IUC_HISTORY_RUNS,
};
pub use crate::instruments::{
    ConfiguredResponsePoint, ConfiguredResponseRequest, ConfiguredResponseSnapshot,
    ConfiguredResponseSource, FecSummary, FecWordPage, FecWordRequest, FecWordSnapshot,
    IucAllocation, IucCarrierPerformance, IucFecStatistics, IucMerState, IucPerformanceSnapshot,
    IucRxmerReference, PeriodicImpulse, PeriodicImpulsePoint, QamSnapshot,
    ReceiverEstimateIdentity, ReceiverEstimatePoint, ReceiverEstimateRequest,
    ReceiverEstimateSnapshot, ReceiverObservationPolicy, ReceiverObservationPolicyInfo,
    ReceiverObservationSummary, SoftCellPage, SoftCellRequest, SoftCellSnapshot,
    SoftObservationPolicy, SoftObservationPolicyInfo, SoftObservationSummary, SoftWordIdentity,
    SoftWordRequest, SoftWordSnapshot, SpectrumSnapshot, Tap, VerificationSnapshot,
    MAX_CONFIGURED_IMPULSE_SAMPLES, MAX_CONFIGURED_RESPONSE_POINTS, MAX_FEC_PAGE_DECISION_BITS,
    MAX_FEC_PAGE_WORDS, MAX_RECEIVER_ESTIMATE_FRAMES, MAX_RECEIVER_ESTIMATE_POINTS,
    MAX_RECEIVER_OBSERVATION_SCALARS, MAX_RECEIVER_SOFT_CELLS, MAX_RECEIVER_SOFT_WORDS,
    MAX_RECEIVER_SOFT_WORD_LLRS, MAX_SOFT_CELL_PAGE_CELLS, MAX_SOFT_CELL_PAGE_LLRS,
    MAX_SOFT_WORD_QUERY_LLRS,
};
pub use crate::instruments::{
    MatchedMer, MerValue, QamConstellationRequest, QamConstellationSnapshot, QamMerReading,
    QamNormalization, QamPair, QamPairRequest, QamPairSnapshot, QamPoint, QamReferencePoint,
    QamReferenceSample, MAX_QAM_CONSTELLATION_REFERENCES, MAX_QAM_PAIR_POINTS,
    MAX_QAM_QUERY_POINTS,
};
pub use crate::measurements::{
    ConfiguredRxmerSnapshot, PowerSnapshot, PreEqEvent, PreEqOperation, PreEqPlayback,
    ProbeReference, RxmerPlayback, RxmerPolicy, SyntheticRxmer,
};
pub use crate::resources::CellRole;
pub use crate::signal_processing::{
    qam_decision_boundaries, qam_display_segments, transmit_window, PreEqBank,
};
pub use crate::simulation::{
    BatchReport, ExperimentConfig, ExperimentOptions, ExperimentPreview, GrantReport,
    ProgressSnapshot, RunControl, RunStatus, StreamedGrantSummary,
};
pub use crate::types::{
    BaseGrantId, BurstProfileId, IntervalUsageCode, PilotPatternId, ScramblerSeed,
};
pub use crate::types::{CodedBitsPerSecond, Iq, PayloadBitsPerSecond};
pub use crate::PhyError;
pub use error::{ApiError, ApiResult, CaptureFailure};
pub use measured::MeasuredConfiguration;
pub use merlin_api::ErrorCode;
pub use merlin_dsp::prbs15::PrbsSeed;
pub use merlin_dsp::qam::DecisionBoundary;
pub use merlin_dsp::spectrum::{
    SpectralLevels, SpectrumSettings, SpectrumWindow, WindowCalibration, WindowParameters,
    DEFAULT_KAISER_BETA, MAX_KAISER_BETA,
};
pub use merlin_dsp::spectrum::{DEFAULT_RBW_HZ, RBW_PRESETS_HZ};
pub use merlin_dsp::types::rf;
pub(crate) use reports::bounded_json;
pub use reports::ReportJson;
pub use resources::*;
pub use session::Simulation;
