/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! RF direction and collection point, independent of filenames and MAC identity.
use super::pnm_file_type::{FileDescriptor, PnmDecoderKind, PnmFileKind};
use serde::Serialize;

/// RF direction; neutral means the supported format does not establish a direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RfDirection {
    Downstream,
    Upstream,
    Neutral,
}

/// Measurement collection point, distinct from RF direction and target identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionPoint {
    Cm,
    Cmts,
    Unspecified,
}

/// Small metadata projection; does not alter canonical measurement analysis JSON.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MeasurementIdentity {
    pub direction: RfDirection,
    pub source: CollectionPoint,
    pub tag: &'static str,
}

impl FileDescriptor {
    /// Classifies an evidenced decoder without inferring direction from collection point.
    ///
    /// # Returns
    /// Registry-owned direction/source/tag. Unsupported layouts remain neutral and
    /// unspecified; callers must still validate header version and payload.
    pub fn measurement_identity(&self) -> MeasurementIdentity {
        let (direction, source) = if self.decoder == PnmDecoderKind::Unsupported {
            (RfDirection::Neutral, CollectionPoint::Unspecified)
        } else {
            match self.kind {
                PnmFileKind::CmtsUpstreamRxMer => (RfDirection::Upstream, CollectionPoint::Cmts),
                PnmFileKind::UpstreamPreEqualization
                | PnmFileKind::UpstreamPreEqualizationLastUpdate => {
                    (RfDirection::Upstream, CollectionPoint::Cm)
                }
                PnmFileKind::ChannelEstimate
                | PnmFileKind::ConstellationDisplay
                | PnmFileKind::RxMer
                | PnmFileKind::Histogram
                | PnmFileKind::FecSummary
                | PnmFileKind::ModulationProfile => (RfDirection::Downstream, CollectionPoint::Cm),
                PnmFileKind::SpectrumAnalysis | PnmFileKind::LatencyReport => {
                    (RfDirection::Neutral, CollectionPoint::Cm)
                }
                PnmFileKind::SymbolCapture => (RfDirection::Neutral, CollectionPoint::Unspecified),
            }
        };
        MeasurementIdentity {
            direction,
            source,
            tag: self.tag,
        }
    }
}
