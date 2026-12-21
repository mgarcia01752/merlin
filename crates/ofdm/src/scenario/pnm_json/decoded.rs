/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Minimal current-decoder shapes; unrelated derived presentation fields are ignored.
use crate::{
    error::invalid,
    scenario::{FrequencyGrid, ScenarioKey},
    types::{modulation::CarrierType, IqPair},
    SimulationError,
};
use serde::Deserialize;

/// Reads the format identity, revision and capture timestamp of a decoded PNM file.
#[derive(Deserialize)]
pub(super) struct Header {
    pub file_type: String,
    pub file_type_version: u8,
    pub major_version: u8,
    pub minor_version: u8,
    pub capture_time: merlin_api::types::CaptureTime,
}
impl Header {
    /// Checks the supported current decoded capture identity.
    /// # Arguments
    /// * `kind` - Expected PNM type suffix.
    /// # Returns
    /// Unit for supported prefix, type and1.0 file format.
    /// # Errors
    /// Rejects unsupported identities or revisions without guessing fields.
    pub(super) fn check(&self, kind: u8) -> Result<(), SimulationError> {
        if !["PNN", "PNM"].contains(&self.file_type.as_str())
            || self.file_type_version != kind
            || self.major_version != 1
            || self.minor_version != 0
        {
            return Err(invalid("Unsupported decoded PNM capture type or format."));
        }
        Ok(())
    }
}
/// Identifies the device, channel and physical frequency grid of a capture.
#[derive(Deserialize)]
pub(super) struct Grid {
    #[serde(default, deserialize_with = "present")]
    producer_version: Option<String>,
    #[serde(default, deserialize_with = "present")]
    decoder_contract: Option<super::DecoderContract>,
    mac_address: String,
    channel_id: u8,
    subcarrier_zero_frequency: merlin_dsp::types::rf::FrequencyHz,
    first_active_subcarrier_index: u16,
    subcarrier_spacing: merlin_dsp::types::rf::CarrierSpacingHz,
}
// Omission is valid for unstamped analysis JSON. A present field must be well formed.
fn present<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    T::deserialize(deserializer).map(Some)
}

impl Grid {
    /// Converts decoded header coordinates without modifying them.
    /// # Arguments
    /// * `count` - Independently decoded sample or expanded-assignment count.
    /// # Returns
    /// Owned exact device/channel/grid identity.
    /// # Errors
    /// Rejects malformed MAC octets, count, spacing or frequency overflow.
    pub(super) fn key(&self, count: usize) -> Result<ScenarioKey, SimulationError> {
        if let Some(version) = &self.producer_version {
            super::contract::validate_version(version)?;
        }
        if let Some(contract) = &self.decoder_contract {
            contract.validate()?;
        }
        let octets = self
            .mac_address
            .split(':')
            .map(|octet| {
                if octet.len() != 2 {
                    return Err(invalid("MAC must have six two-digit octets."));
                }
                u8::from_str_radix(octet, 16).map_err(|_| invalid("Invalid MAC octet."))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mac_address = octets
            .try_into()
            .map_err(|_| invalid("Invalid MAC length."))?;
        let grid = FrequencyGrid {
            zero_frequency_hz: self.subcarrier_zero_frequency,
            first_subcarrier_index: self.first_active_subcarrier_index,
            spacing_hz: self.subcarrier_spacing,
            sample_count: count,
        };
        grid.validate()?;
        Ok(ScenarioKey {
            mac_address,
            channel_id: self.channel_id,
            grid,
        })
    }
}
/// Reads nullable downstream MER values and their declared units and count.
#[derive(Deserialize)]
pub(super) struct Rxmer {
    #[serde(rename = "pnm_header")]
    pub header: Header,
    #[serde(flatten)]
    pub grid: Grid,
    pub data_length: usize,
    pub value_units: String,
    pub values: Vec<Option<f64>>,
}
/// Reads nullable complex channel coefficients and their declared count.
#[derive(Deserialize)]
pub(super) struct Channel {
    #[serde(rename = "pnm_header")]
    pub header: Header,
    #[serde(flatten)]
    pub grid: Grid,
    pub data_length: usize,
    pub iq: Vec<Option<IqPair>>,
}
/// Reads the captured modulation profiles and their common measurement header.
#[derive(Deserialize)]
pub(super) struct ProfileDocument {
    #[serde(rename = "pnm_header")]
    pub header: Header,
    #[serde(flatten)]
    pub grid: Grid,
    pub num_profiles: usize,
    pub profiles: Vec<Profile>,
}
/// Identifies one captured profile and its carrier assignments.
#[derive(Deserialize)]
pub(super) struct Profile {
    pub profile_id: crate::types::ProfileId,
    pub schemes: Vec<Scheme>,
}
/// Describes a decoded modulation assignment from the captured profile.
#[derive(Deserialize)]
pub(super) struct Scheme {
    pub schema_type: String,
    pub num_subcarriers: usize,
    pub modulation_order_code: u8,
    pub modulation_order: String,
    pub bit_loading: Option<merlin_dsp::types::qam::BitsPerSymbol>,
    pub carrier_type: CarrierType,
}
