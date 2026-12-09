/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Downstream manual configuration, with one exact coordinate system for all consumers.
use super::{error::invalid, *};
use crate::{
    transmission::{
        layout::{
            continuous::{generate_continuous_pilots, ContinuousPilotSettings},
            physical::{PLC_GRID_HZ, PLC_NEIGHBORHOOD_HZ},
            CarrierLayoutSettings,
        },
        plc::mac_packets::{validate_source_address, GROUP_ADDRESS_BIT, LOCAL_ADDRESS_BIT},
        settings::*,
    },
    types::{ChannelId, FrequencyHz, MacAddress, SubcarrierIdx},
};
use serde::{Deserialize, Serialize};
mod bands;
mod planning;
pub use planning::{ProfileBandwidth, ProfileLoadingBandwidth};

/// One MHz expressed in the integer-Hz admission domain.
pub const HZ_PER_MHZ: FrequencyHz = 1_000_000;
const NOMINAL_TAPER_PER_EDGE_HZ: FrequencyHz = HZ_PER_MHZ;
const DEFAULT_BIN_ZERO_HZ: FrequencyHz = 400 * HZ_PER_MHZ;
/// Maximum independently editable downstream modulation profiles on one wizard channel.
pub const MAX_CMTS_PROFILES: usize = 8;
const MAX_PROFILE_SPANS: usize = 128;
const MAX_SPAN_LABEL_BYTES: usize = 128;

/// Interpretation of a PLC frequency entered by the engineer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlcReference {
    #[default]
    FirstCarrier,
    GroupCenter,
}

/// Half-open interval of physical carrier centers, in exact integer Hz.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CarrierBand {
    pub start_hz: FrequencyHz,
    pub end_hz: FrequencyHz,
}

/// User-selected payload loading and optional label within a frequency interval.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModulationSpan {
    pub band: CarrierBand,
    /// MainModulation for eligible carriers, starting at the first physical position.
    pub modulation: DataModulation,
    /// SkipModulation for the second and subsequent alternate physical carriers of this span.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skip_modulation: Option<DataModulation>,
    pub label: String,
}

/// Editable settings whose provenance survives a Workbench save and reopen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CmtsSetting {
    ZeroHz,
    ChannelId,
    MacAddress,
    Epoch,
    ProfileId,
    PlcReference,
    PlcHz,
    Coverage,
    Exclusions,
    ExcludedCentersHz,
    Base,
    Spans,
    PilotDensity,
    OccupiedBandwidthHz,
    SubcarrierSpacing,
    CyclicPrefixSamples,
    RollOffSamples,
    TimeInterleaverDepth,
}

/// Alternate modulation loading on the same CMTS channel, with per-profile field provenance.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CmtsProfile {
    pub profile_id: EncodedProfileId,
    pub base: DataModulation,
    pub spans: Vec<ModulationSpan>,
    #[serde(default)]
    pub origins: std::collections::BTreeMap<CmtsSetting, SettingOrigin>,
}

/// Editable downstream channel and its selected and alternate modulation profiles.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CmtsDesign {
    pub zero_hz: FrequencyHz,
    pub channel_id: ChannelId,
    pub mac_address: MacAddress,
    pub epoch: crate::types::CaptureTime,
    pub profile_id: EncodedProfileId,
    pub plc_reference: PlcReference,
    /// Absent selects the displayed deterministic placement suggestion.
    pub plc_hz: Option<FrequencyHz>,
    /// Optional existing measurement coverage; physical coordinates stay exact.
    pub coverage: Option<FrequencyGrid>,
    pub exclusions: Vec<CarrierBand>,
    pub excluded_centers_hz: Vec<FrequencyHz>,
    pub base: DataModulation,
    pub spans: Vec<ModulationSpan>,
    /// Other editable profiles sharing the channel geometry; older designs contain just the selected profile.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub other_profiles: Vec<CmtsProfile>,
    /// Omitted selects the standard generator's default density.
    #[serde(default)]
    pub pilot_density: Option<u8>,
    /// Fields without a recorded origin use the application default.
    #[serde(default)]
    pub origins: std::collections::BTreeMap<CmtsSetting, SettingOrigin>,
}
impl Default for CmtsDesign {
    fn default() -> Self {
        Self {
            zero_hz: DEFAULT_BIN_ZERO_HZ,
            channel_id: 1,
            mac_address: [LOCAL_ADDRESS_BIT, 0, 0, 0, 0, 1],
            epoch: 0,
            profile_id: 0,
            plc_reference: Default::default(),
            plc_hz: None,
            coverage: None,
            exclusions: vec![],
            excluded_centers_hz: vec![],
            base: DataModulation::Qam256,
            spans: vec![],
            other_profiles: vec![],
            pilot_density: None,
            origins: Default::default(),
        }
    }
}

/// Frozen scientific configuration and exact PLC coordinates after manual admission.
pub struct DesignedChannel {
    pub ocd: Ocd,
    pub dpd: Dpd,
    pub plc_first_hz: FrequencyHz,
    pub plc_center_hz: FrequencyHz,
    pub protected_hz: std::ops::Range<FrequencyHz>,
}

/// Enumerated values supported by the downstream manual editor.
#[derive(Serialize)]
pub struct CmtsChoices {
    pub maximum_profiles: usize,
    pub bandwidth_hz: Vec<FrequencyHz>,
    pub spacings: [SubcarrierSpacing; 2],
    pub cyclic_prefix: Vec<u16>,
    pub roll_off: Vec<u16>,
    pub depths: Vec<u8>,
    pub modulations: Vec<DataModulation>,
    pub sample_rate_hz: u32,
    pub default_pilot_density: u8,
}
/// Maximum serialized editable recipe size, independent of capture size.
pub const MAX_CMTS_DESIGN_BYTES: usize = 128 * 1024;

impl CmtsDesign {
    /// Starts a fresh manual draft with an independently generated local unicast identity.
    pub fn synthetic_draft() -> Self {
        let mut address = rand::random::<MacAddress>();
        address[0] = (address[0] & !GROUP_ADDRESS_BIT) | LOCAL_ADDRESS_BIT;
        let mut design = Self {
            mac_address: address,
            ..Self::default()
        };
        design
            .origins
            .insert(CmtsSetting::MacAddress, SettingOrigin::Derived);
        design
    }

    /// Checks the channel grid and synthetic PLC identity without admitting later wizard pages.
    pub fn check_channel_plan(&self, settings: &TransmissionSettings) -> ApiResult<()> {
        validate_source_address(self.mac_address)?;
        crate::transmission::plc::descriptors::validate_frequency_origin(
            self.zero_hz,
            settings.subcarrier_spacing,
        )?;
        self.grid(settings)?;
        Ok(())
    }

    /// Admits all synthetic profiles through the transmitter without creating a source or running the PHY.
    pub fn check_transmitter(&self, settings: &TransmissionSettings) -> ApiResult<()> {
        let transmission = TransmissionConfiguration::new(settings.clone())?;
        for profile in self.build_profiles(settings)? {
            transmission.check_profile(&profile)?;
            crate::simulation::transmitter_preview::AdmittedTxProfile::new(
                settings,
                &profile.profile,
            )
            .map_err(|e| {
                invalid(format!(
                    "Modulation profile {}: {e}",
                    profile.profile_id().value()
                ))
            })?;
        }
        Ok(())
    }

    /// Parses bounded, strictly typed UTF-8 design input before physical admission.
    pub fn from_json(bytes: &[u8]) -> ApiResult<Self> {
        if bytes.len() > MAX_CMTS_DESIGN_BYTES {
            return Err(invalid("CMTS design exceeds the editor limit."));
        }
        serde_json::from_slice(bytes).map_err(|e| invalid(e.to_string()))
    }

    /// Builds every selected and alternate DPD in stable profile-ID order on this channel.
    pub fn build_profiles(&self, settings: &TransmissionSettings) -> ApiResult<Vec<Dpd>> {
        self.validate_profile_ids()?;
        let mut current = self.clone();
        current.other_profiles.clear();
        let mut profiles = vec![current.build(settings)?.dpd];
        for alternate in &self.other_profiles {
            current.profile_id = alternate.profile_id;
            current.base = alternate.base;
            current.spans.clone_from(&alternate.spans);
            profiles.push(current.build(settings)?.dpd);
        }
        profiles.sort_unstable_by_key(|dpd| dpd.profile_id().value());
        Ok(profiles)
    }

    /// Selects an existing profile while preserving all channel settings and per-profile origins.
    pub fn select_profile(&mut self, id: EncodedProfileId) -> ApiResult<()> {
        self.validate_profile_ids()?;
        if self.profile_id == id {
            return Ok(());
        }
        let profile = self
            .other_profiles
            .iter_mut()
            .find(|profile| profile.profile_id == id)
            .ok_or_else(|| invalid("The requested profile is absent from this CMTS design."))?;
        std::mem::swap(&mut self.profile_id, &mut profile.profile_id);
        std::mem::swap(&mut self.base, &mut profile.base);
        std::mem::swap(&mut self.spans, &mut profile.spans);
        for field in [
            CmtsSetting::ProfileId,
            CmtsSetting::Base,
            CmtsSetting::Spans,
        ] {
            let alternate = profile.origins.remove(&field);
            if let Some(origin) = self.origins.remove(&field) {
                profile.origins.insert(field, origin);
            }
            if let Some(origin) = alternate {
                self.origins.insert(field, origin);
            }
        }
        Ok(())
    }

    fn validate_profile_ids(&self) -> ApiResult<()> {
        if self.other_profiles.len() >= MAX_CMTS_PROFILES {
            return Err(invalid(
                "A channel can contain up to eight manual profiles.",
            ));
        }
        let mut ids = std::collections::BTreeSet::from([self.profile_id]);
        for profile in &self.other_profiles {
            if !ids.insert(profile.profile_id) {
                return Err(invalid(
                    "Each modulation profile needs a distinct profile ID.",
                ));
            }
        }
        Ok(())
    }

    /// Returns operational choices for the selected downstream numerology.
    pub fn choices(spacing: SubcarrierSpacing) -> CmtsChoices {
        use DataModulation::*;
        CmtsChoices {
            maximum_profiles: MAX_CMTS_PROFILES,
            bandwidth_hz: (MIN_CHANNEL_BANDWIDTH_HZ..=MAX_CHANNEL_BANDWIDTH_HZ)
                .step_by(CHANNEL_BANDWIDTH_STEP_HZ as usize)
                .collect(),
            spacings: [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50],
            cyclic_prefix: CYCLIC_PREFIX_SAMPLES.to_vec(),
            roll_off: ROLL_OFF_SAMPLES.into_iter().filter(|v| *v > 0).collect(),
            depths: (1..=spacing.max_time_interleaver_depth()).collect(),
            modulations: vec![
                Qam16, Qam64, Qam128, Qam256, Qam512, Qam1024, Qam2048, Qam4096, Qam8192, Qam16384,
            ],
            sample_rate_hz: SAMPLE_RATE_HZ,
            default_pilot_density: ContinuousPilotSettings::default().density,
        }
    }

    /// Resolves the measured or nominal envelope without interpreting absent readings.
    pub fn grid(&self, settings: &TransmissionSettings) -> ApiResult<FrequencyGrid> {
        BandwidthHz::new(settings.occupied_bandwidth_hz)?;
        let spacing = settings.subcarrier_spacing;
        let edge = spacing.mandatory_excluded_edge_bins();
        let grid = self.coverage.clone().unwrap_or_else(|| FrequencyGrid {
            zero_frequency_hz: self.zero_hz,
            spacing_hz: spacing.frequency_hz(),
            first_subcarrier_index: edge as u16,
            sample_count: ((settings.occupied_bandwidth_hz - 2 * NOMINAL_TAPER_PER_EDGE_HZ)
                / spacing.frequency_hz()) as usize,
        });
        grid.validate()?;
        if grid.zero_frequency_hz != self.zero_hz
            || grid.spacing_hz != spacing.frequency_hz()
            || usize::from(grid.first_subcarrier_index) < edge
            || usize::from(grid.first_subcarrier_index) + grid.sample_count
                > spacing.fft_samples() as usize - edge
            || grid.sample_count as u64 * u64::from(grid.spacing_hz)
                > u64::from(settings.occupied_bandwidth_hz)
        {
            return Err(invalid("Channel origin, spacing, occupied bandwidth or FFT edge disagrees with the selected coverage."));
        }
        Ok(grid)
    }

    /// Resolves first-carrier and group-center reference frequencies without rounding.
    pub fn plc_frequencies(
        &self,
        settings: &TransmissionSettings,
    ) -> ApiResult<(FrequencyHz, FrequencyHz)> {
        let grid = self.grid(settings)?;
        let spacing = grid.spacing_hz;
        let width = u32::from(settings.subcarrier_spacing.plc_carriers());
        let center_offset = (width - 1) * spacing / 2;
        let side = (PLC_NEIGHBORHOOD_HZ - width * spacing) / 2;
        let first = match (self.plc_hz, self.plc_reference) {
            (Some(hz), PlcReference::FirstCarrier) => hz,
            (Some(hz), PlcReference::GroupCenter) => hz
                .checked_sub(center_offset)
                .ok_or_else(|| invalid("PLC center is below the grid."))?,
            (None, _) => grid
                .frequency(0)?
                .div_ceil(PLC_GRID_HZ)
                .checked_mul(PLC_GRID_HZ)
                .and_then(|v| v.checked_add(side))
                .ok_or_else(|| invalid("PLC suggestion overflows the frequency grid."))?,
        };
        Ok((
            first,
            first
                .checked_add(center_offset)
                .ok_or_else(|| invalid("PLC center exceeds the frequency domain."))?,
        ))
    }

    /// Creates an operational OCD and data-only DPD without executing a simulation.
    pub fn build(&self, settings: &TransmissionSettings) -> ApiResult<DesignedChannel> {
        self.validate_profile_ids()?;
        settings.validate()?;
        let grid = self.grid(settings)?;
        if settings.roll_off_samples == 0 {
            return Err(invalid("Zero roll-off is evaluation-only."));
        }
        let (first, center) = self.plc_frequencies(settings)?;
        let end = grid.first_subcarrier_index + grid.sample_count as u16;
        let physical = CarrierLayoutSettings {
            zero_frequency_hz: self.zero_hz,
            first_active_bin: grid.first_subcarrier_index,
            active_end_exclusive: end,
            plc_first_bin: bin(&grid, first, false)?,
            excluded_bins: bands::exclusions(self, &grid)?,
            additional_continuous_pilots: vec![],
        };
        let mut pilot_settings = ContinuousPilotSettings::default();
        if let Some(density) = self.pilot_density {
            pilot_settings.density = density;
        }
        let physical = generate_continuous_pilots(settings, &physical, &pilot_settings)?;
        let protected_hz = crate::transmission::layout::CarrierLayout::new(settings, &physical)?
            .plc_neighborhood_hz()?;
        let overrides = OcdOverrides {
            bandwidth: Some(BandwidthHz::new(settings.occupied_bandwidth_hz)?),
            cyclic_prefix: Some(CyclicPrefixSamples::new(settings.cyclic_prefix_samples)?),
            roll_off: Some(RollOffSamples::new(settings.roll_off_samples)?),
            interleaver_depth: Some(InterleaverDepth::new(settings.time_interleaver_depth)?),
        };
        let key = ScenarioKey {
            mac_address: self.mac_address,
            channel_id: self.channel_id,
            grid: grid.clone(),
        };
        let ocd = Ocd::new(
            ProtocolScope::Docsis31,
            OcdConfiguration::new(key, physical, overrides)?,
        )?;
        let mut dpd = Dpd::from_ocd(&ocd, ProfileId::new(self.profile_id)?, self.base)?;
        let eligible = dpd
            .carriers()
            .iter()
            .filter(|c| c.carrier_type == ProfileCarrierRole::Data)
            .count();
        crate::signal_processing::interleaving::InterleaverSettings::new(
            settings.subcarrier_spacing,
            eligible,
            usize::from(settings.time_interleaver_depth),
        )?;
        if self.spans.len() > MAX_PROFILE_SPANS {
            return Err(invalid("Too many modulation spans."));
        }
        let mut spans = self.spans.iter().collect::<Vec<_>>();
        spans.sort_by_key(|s| s.band.start_hz);
        let mut previous_end = 0;
        for span in spans {
            if span.band.start_hz < previous_end || span.label.len() > MAX_SPAN_LABEL_BYTES {
                return Err(invalid("Overlapping modulation spans or oversized label."));
            }
            let range = bands::bins(&grid, &span.band)?;
            dpd = dpd.with_profile_loading(
                CarrierRange::new(
                    SubcarrierIndex::new(range.start)?,
                    SubcarrierIndex::new(range.end)?,
                )?,
                span.modulation,
                span.skip_modulation,
            )?;
            previous_end = span.band.end_hz;
        }
        Ok(DesignedChannel {
            ocd,
            dpd,
            plc_first_hz: first,
            plc_center_hz: center,
            protected_hz,
        })
    }
}
fn bin(grid: &FrequencyGrid, hz: FrequencyHz, allow_end: bool) -> ApiResult<SubcarrierIdx> {
    let delta = hz
        .checked_sub(grid.zero_frequency_hz)
        .ok_or_else(|| invalid("Frequency is below bin zero."))?;
    let idx = delta / grid.spacing_hz;
    let end = u32::from(grid.first_subcarrier_index) + grid.sample_count as u32;
    if !delta.is_multiple_of(grid.spacing_hz)
        || idx < u32::from(grid.first_subcarrier_index)
        || idx > end
        || (!allow_end && idx == end)
    {
        return Err(invalid(format!(
            "Frequency {hz} Hz is outside the channel or off the carrier grid."
        )));
    }
    Ok(idx as u16)
}
