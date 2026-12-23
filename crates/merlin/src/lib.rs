/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Unified public namespaces re-exporting independent scientific owners.
#![forbid(unsafe_code)]

/// Existing downstream API, with unchanged nominal types and behavior.
#[cfg(feature = "downstream")]
pub mod downstream {
    pub use docsis_ofdm_fec::api::*;

    /// Optional native admission and saved-project operations over existing owners.
    #[cfg(feature = "native-input")]
    pub mod inputs {
        pub use pnm_input::{
            profile_export, read_capture, rxmer_export, save_json, CaptureLoader, CaptureScope,
            Notch, RandomVariation, Ripple, RippleSpacing, RxMerDesign, RxMerDesignLimits,
            RxMerDesignPosition, RxmerRecipe, Tilt, ValueEdit, Workbench, MAX_RXMER_RECIPE_BYTES,
        };
    }
}

/// Upstream OFDMA API over the independent received-only simulation engine.
#[cfg(feature = "upstream")]
pub mod upstream {
    pub use docsis_ofdma::api::*;

    /// Optional provenance-preserving UCD, RxMER, Pre-Eq and association admission.
    #[cfg(feature = "native-input")]
    pub mod inputs {
        pub use pnm_input::upstream::{
            analyze_pre_eq, reassemble_ucd, CaptureAssociation, CaptureEvent, CaptureProbe,
            CaptureSource, ConfiguredRxmerExport, CorrectionActivation, CorrectionOperation,
            CorrectionPlane, MeasuredExperiment, PreEqCapture, PreEqCaptureKind, PreEqHeader,
            PreEqMetric, PreEqOrigin, PreEqResponse, RxmerCapture, RxmerHeader,
            SyntheticRxmerCapture, UcdBurst, UcdCapture, UcdHeader, UcdTlv,
            MAX_SYNTHETIC_RXMER_REQUEST_BYTES,
        };
        pub use pnm_input::{
            CaptureScope, Notch, RandomVariation, Ripple, RippleSpacing, RxmerRecipe, Tilt,
            ValueEdit,
        };
    }
}

/// Genuinely shared contracts, without universal configurations or reports.
pub mod common {
    pub use merlin_api::types;
    pub use merlin_api::{
        Cancellation, ErrorCode, ExecutionPlan, ExecutionPolicy, ExecutionProgress, PayloadAmount,
        PayloadUnit, RetainedFootprint, RunControl,
    };
    pub use merlin_dsp::common::constants::{METRES_PER_FOOT, SPEED_OF_LIGHT_METRES_PER_SECOND};
    pub use merlin_dsp::prbs15::PrbsSeed;
    pub use merlin_dsp::shannon::{minimum_snr_db, ShannonSnrDb};
    pub use merlin_dsp::spectrum::{
        SpectralLevels, SpectrumSettings, SpectrumWindow, WindowCalibration, WindowParameters,
    };
    pub use merlin_dsp::types::{qam, rf};
    #[cfg(feature = "native-input")]
    pub use pnm_input::admission;
    #[cfg(feature = "native-input")]
    pub use pnm_input::common::constants::{
        MAX_PROJECT_COLLECTION_BYTES, MAX_PROJECT_COLLECTION_COUNT,
    };
    #[cfg(feature = "native-input")]
    pub use pnm_input::project::{
        CombinedProject, IucPayloadScope, IucRunSelection, Project, ProjectCollectionInfo,
        ProjectDirection, ProjectError, COMBINED_PROJECT_SCHEMA_VERSION,
    };
}
