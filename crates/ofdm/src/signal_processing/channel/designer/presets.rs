/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Representative downstream channel assumptions from PHY I20 §5.2.2.1 Table 3.
use super::{IndependentEcho, DOWNSTREAM_SAMPLES_PER_MICROSECOND};
use serde::{Deserialize, Serialize};
/// Stable recipe origin, including simulator-authored custom configurations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EchoPreset {
    NoEcho,
    Short,
    Medium,
    Long,
    Extended,
    BeyondThreeUs,
    BeyondFourPointFiveUs,
    BeyondFiveUs,
    Custom,
}
/// Source classification, exact representative sample and applicability for one preset.
#[derive(Debug, Serialize)]
pub struct EchoPresetDescription {
    pub id: EchoPreset,
    pub name: &'static str,
    pub source: &'static str,
    pub condition: &'static str,
    pub echoes: Vec<IndependentEcho>,
}
impl EchoPreset {
    /// Lists all selectable origins with editable zero-phase representative paths and source bounds.
    pub fn registry() -> Vec<EchoPresetDescription> {
        use EchoPreset::*;
        const DOWNSTREAM_SOURCE: &str = "CableLabs CM-SP-PHYv3.1-I20-230419 §5.2.2.1 Table 3, typical downstream RF assumption; representative delay and phase chosen by MERLIN";
        [
            NoEcho,
            Short,
            Medium,
            Long,
            Extended,
            BeyondThreeUs,
            BeyondFourPointFiveUs,
            BeyondFiveUs,
            Custom,
        ]
        .into_iter()
        .map(|id| {
            let (name, condition, _) = id.row();
            let source = match id {
                NoEcho | Custom => "MERLIN simulation",
                _ => DOWNSTREAM_SOURCE,
            };
            EchoPresetDescription {
                id,
                name,
                condition,
                source,
                echoes: id.echoes(),
            }
        })
        .collect()
    }
    fn row(self) -> (&'static str, &'static str, Option<(usize, f64)>) {
        match self {
            Self::NoEcho => ("No echo", "Unity", None),
            Self::Short => ("CableLabs short-delay echo", "≤0.5 µs", Some((102, -20.0))),
            Self::Medium => ("CableLabs medium-delay echo", "≤1.0 µs", Some((204, -25.0))),
            Self::Long => ("CableLabs long-delay echo", "≤1.5 µs", Some((307, -30.0))),
            Self::Extended => (
                "CableLabs extended-delay echo",
                ">2.0 µs",
                Some((410, -35.0)),
            ),
            Self::BeyondThreeUs => ("CableLabs echo beyond 3 µs", ">3.0 µs", Some((615, -40.0))),
            Self::BeyondFourPointFiveUs => (
                "CableLabs echo beyond 4.5 µs",
                ">4.5 µs",
                Some((922, -45.0)),
            ),
            Self::BeyondFiveUs => ("CableLabs echo beyond 5 µs", ">5.0 µs", Some((1025, -50.0))),
            Self::Custom => ("Custom", "Engineer-specified paths", None),
        }
    }
    /// Returns independent editable paths in microseconds, dBc and degrees.
    pub fn echoes(self) -> Vec<IndependentEcho> {
        self.row()
            .2
            .into_iter()
            .map(|(samples, level_dbc)| IndependentEcho {
                enabled: true,
                delay_us: samples as f64 / DOWNSTREAM_SAMPLES_PER_MICROSECOND,
                level_dbc,
                phase_degrees: 0.0,
            })
            .collect()
    }
}
