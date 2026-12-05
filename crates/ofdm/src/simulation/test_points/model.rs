/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Borrowed typed stage observations; registered IDs describe implemented producers.
use crate::transmission::{
    plc::{PlcFrameGeometry, PlcNibble},
    SubcarrierSpacing,
};
use crate::{
    error::invalid,
    signal_processing::pilots::{PilotPower, PilotValue},
    types::{IqPair, ProfileId, PLC_FRAME_SYMBOLS},
    SimulationError,
};
use merlin_api::{retention_support::RetainedPayload, RetainedFootprint};
use serde::Serialize;
const MAX_PROBE_ID_BYTES: usize = 128;
/// Registered observation stage; additional stages can be added without a closed API.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum TestPointId {
    #[serde(rename = "source.payload")]
    SourcePayload,
    #[serde(rename = "legacy.noise.output")]
    LegacyNoiseOutput,
    #[serde(rename = "tx.pilots.sequence")]
    PilotSequence,
    #[serde(rename = "tx.pilots.continuous")]
    ContinuousPilots,
    #[serde(rename = "tx.pilots.scattered")]
    ScatteredPilots,
    #[serde(rename = "tx.pilots.power")]
    PilotPower,
    #[serde(rename = "tx.plc.coded_nibbles")]
    PlcCodedNibbles,
    #[serde(rename = "tx.plc.interleaved")]
    PlcInterleaved,
    #[serde(rename = "tx.plc.message")]
    PlcMessage,
    #[serde(rename = "tx.plc.coded")]
    PlcCodedBits,
    #[serde(rename = "tx.plc.randomized")]
    PlcRandomized,
    #[serde(rename = "tx.plc.preamble")]
    PlcPreamble,
    #[serde(rename = "tx.plc.iq")]
    PlcIq,
    #[serde(rename = "tx.frame.bins")]
    PhysicalBins,
    #[serde(rename = "tx.ifft.samples")]
    TxIfft,
    #[serde(rename = "tx.cp.samples")]
    TxPrefix,
    #[serde(rename = "tx.window.samples")]
    TxWindow,
    #[serde(rename = "tx.overlap_add.samples")]
    TxOverlap,
    #[serde(rename = "channel.input")]
    ChannelInput,
    #[serde(rename = "channel.output")]
    ChannelOutput,
    #[serde(rename = "rx.framed.samples")]
    RxFramed,
    #[serde(rename = "rx.cp.samples")]
    RxUseful,
    #[serde(rename = "rx.fft.bins")]
    RxFft,
    #[serde(rename = "rx.channel_estimation.response")]
    RxChannelEstimate,
    #[serde(rename = "rx.equalized.iq")]
    RxEqualized,
    #[serde(rename = "rx.plc.iq")]
    RxPlc,
    #[serde(rename = "rx.pilots.iq")]
    RxPilots,
    #[serde(rename = "rx.reduced.iq")]
    RxReduced,
    #[serde(rename = "tx.payload.ldpc")]
    PayloadCoded,
    #[serde(rename = "tx.payload.interleaved_bits")]
    PayloadInterleavedBits,
    #[serde(rename = "tx.payload.labels")]
    PayloadLabels,
    #[serde(rename = "tx.cells.mapped")]
    PayloadMapped,
    #[serde(rename = "tx.cells.interleaved")]
    PayloadInterleaved,
    #[serde(rename = "rx.cells.restored")]
    PayloadRestored,
    #[serde(rename = "rx.ncp.llrs")]
    NcpSoft,
    #[serde(rename = "rx.ncp.accepted")]
    NcpAccepted,
    #[serde(rename = "rx.data.llrs")]
    DataSoft,
    #[serde(rename = "rx.bits.inverse")]
    PayloadLdpcInput,
    #[serde(rename = "rx.payload.bits")]
    PayloadDecoded,
}
impl TestPointId {
    /// Returns the direction registered for this stage.
    /// # Returns
    /// Transmit or receive according to the registered producer; channel output is RX input.
    pub(super) fn direction(self) -> SignalDirection {
        match self {
            Self::SourcePayload
            | Self::PilotSequence
            | Self::ContinuousPilots
            | Self::ScatteredPilots
            | Self::PilotPower
            | Self::PlcCodedNibbles
            | Self::PlcInterleaved
            | Self::PlcMessage
            | Self::PlcCodedBits
            | Self::PlcRandomized
            | Self::PlcPreamble
            | Self::PlcIq
            | Self::PhysicalBins
            | Self::TxIfft
            | Self::TxPrefix
            | Self::TxWindow
            | Self::TxOverlap
            | Self::ChannelInput
            | Self::PayloadInterleavedBits
            | Self::PayloadCoded
            | Self::PayloadLabels
            | Self::PayloadMapped
            | Self::PayloadInterleaved => SignalDirection::Transmit,
            Self::LegacyNoiseOutput
            | Self::ChannelOutput
            | Self::RxFramed
            | Self::RxUseful
            | Self::RxChannelEstimate
            | Self::RxFft
            | Self::RxEqualized
            | Self::RxPlc
            | Self::RxPilots
            | Self::RxReduced
            | Self::PayloadRestored
            | Self::NcpSoft
            | Self::NcpAccepted
            | Self::DataSoft
            | Self::PayloadLdpcInput
            | Self::PayloadDecoded => SignalDirection::Receive,
        }
    }
}
/// Transmission direction, distinct from source/channel time identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalDirection {
    Transmit,
    Receive,
}
/// Run interval; startup/drain observations are never automatically payload truth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunPhase {
    Warmup,
    Observation,
    Drain,
}
/// Index domain of observed values; sparse pilot records retain their own bin IDs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalDomain {
    PhysicalFftBin,
    ReducedCarrier,
    CodewordBit,
    MessageByte,
    ControlMessage,
    CodewordCell,
    PlcCell,
    TimeSample,
    Parameter,
    CellBit,
}
/// Explicit amplitude reference, never an inferred absolute RF power level.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SignalReference {
    NotApplicable,
    OtherSubcarrierRms { rms: f64 },
}
/// Units of the payload; typed records carry separately named amplitude/power fields.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeUnits {
    Binary,
    Octet,
    NormalizedIq,
    DimensionlessGain,
    TypedRecord,
    QamLabel,
    LogLikelihood,
}
/// Full PLC block geometry; event element_start/shape identify a selected flat window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PlcProbeGrid {
    spacing: SubcarrierSpacing,
    symbols: usize,
    subcarriers_per_symbol: usize,
}
impl PlcProbeGrid {
    /// Constructs metadata for an explicit PLC symbol window.
    /// # Arguments
    /// * `spacing` - Fixed local carrier geometry.
    /// * `symbols` - Complete source grid height,1..128, before element selection.
    /// # Returns
    /// Immutable full-grid coordinates for preamble, codeword or frame observations.
    /// # Errors
    /// Rejects empty or greater-than-frame grids.
    pub fn for_symbols(
        spacing: SubcarrierSpacing,
        symbols: usize,
    ) -> Result<Self, SimulationError> {
        if !(1..=PLC_FRAME_SYMBOLS as usize).contains(&symbols) {
            return Err(invalid("PLC observation grid requires1..128 symbols."));
        }
        Ok(Self {
            spacing,
            symbols,
            subcarriers_per_symbol: PlcFrameGeometry::new(spacing).plc_subcarriers,
        })
    }
    /// Derives unambiguous PLC grid dimensions from known fixed numerology.
    /// # Arguments
    /// * `spacing` -25/50kHz spacing, never inferred from selected window length.
    /// # Returns
    /// Full6x16 or12x8 grid metadata, even when only a few labels are observed.
    pub fn new(spacing: SubcarrierSpacing) -> Self {
        let geometry = PlcFrameGeometry::new(spacing);
        Self {
            spacing,
            symbols: geometry.data_symbols_per_codeword,
            subcarriers_per_symbol: geometry.plc_subcarriers,
        }
    }
}
/// Full physical frequency coordinates retained on selected observation windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct PhysicalProbeGrid {
    pub spacing: SubcarrierSpacing,
    pub zero_frequency_hz: merlin_dsp::types::rf::FrequencyHz,
}
/// Full waveform numerology retained even when only a few samples/bins are selected.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct WaveformProbeGrid {
    pub geometry: crate::signal_processing::waveform::WaveformGeometry,
    pub sample_rate_hz: merlin_dsp::types::rf::SampleRateHz,
}
/// Complete cell-domain geometry and explicit synchronized-session origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub struct CellProbeGrid {
    pub settings: crate::signal_processing::interleaving::InterleaverSettings,
    pub origin_symbol: u64,
    pub ncp_modulation: crate::transmission::packing::NcpModulation,
}
/// Diagnostic source-cell role from the actual TX packing plan; never an RX input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TransmitCellRole {
    /// Encoded payload cell, including coded padding.
    Data,
    /// Encoded next-codeword-pointer control cell.
    Ncp,
    /// Explicit zero-loaded or idle BPSK filler.
    Filler,
    /// Scattered-pilot placeholder; no payload I/Q is present here.
    Pilot,
}
/// Caller-assigned run/config identities and optional stage-specific time metadata.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProbeContext {
    pub run_id: String,
    /// Identifier supplied by the runner, not a computed/authenticated config hash.
    pub configuration_id: String,
    pub phase: RunPhase,
    pub source_symbol_index: Option<u64>,
    pub channel_symbol_index: Option<u64>,
    pub sample_start_index: Option<u64>,
    pub codeword_index: Option<u64>,
    pub profile_id: Option<ProfileId>,
    pub plc_phase: Option<u8>,
    pub reference: SignalReference,
    pub plc_grid: Option<PlcProbeGrid>,
    pub physical_grid: Option<PhysicalProbeGrid>,
    pub waveform_grid: Option<WaveformProbeGrid>,
    pub cell_grid: Option<CellProbeGrid>,
    /// Optional full source-rank roles, at most8192 entries, only for TX mapped cells.
    /// Element selection applies through event.element_start, not a role-vector offset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transmit_cell_roles: Option<Vec<TransmitCellRole>>,
}
impl ProbeContext {
    /// Creates run metadata with explicitly unknown time/profile fields.
    /// # Arguments
    /// * `run_id` - Nonempty caller identity, at most128 UTF-8 bytes.
    /// * `configuration_id` - Nonempty configuration identity, at most128 bytes.
    /// * `phase` - Warm-up, observation or drain interval.
    /// # Returns
    /// Owned metadata, initially without an I/Q normalization reference.
    /// # Errors
    /// Rejects empty or oversized identifiers.
    pub fn new(
        run_id: &str,
        configuration_id: &str,
        phase: RunPhase,
    ) -> Result<Self, SimulationError> {
        if run_id.is_empty()
            || run_id.len() > MAX_PROBE_ID_BYTES
            || configuration_id.is_empty()
            || configuration_id.len() > MAX_PROBE_ID_BYTES
        {
            return Err(invalid("Probe identities require1..128 bytes."));
        }
        let result = Self {
            run_id: run_id.into(),
            configuration_id: configuration_id.into(),
            phase,
            source_symbol_index: None,
            channel_symbol_index: None,
            sample_start_index: None,
            codeword_index: None,
            profile_id: None,
            plc_phase: None,
            reference: SignalReference::NotApplicable,
            plc_grid: None,
            physical_grid: None,
            waveform_grid: None,
            cell_grid: None,
            transmit_cell_roles: None,
        };
        result.validate()?;
        Ok(result)
    }
    /// Validates metadata after caller field edits, before an enabled observation.
    /// # Returns
    /// Unit for bounded identifiers, valid PLC phase and finite RMS reference.
    /// # Errors
    /// Rejects invalid identifiers, phase or amplitude reference.
    pub(in crate::simulation) fn validate(&self) -> Result<(), SimulationError> {
        if self.run_id.is_empty()
            || self.run_id.len() > MAX_PROBE_ID_BYTES
            || self.configuration_id.is_empty()
            || self.configuration_id.len() > MAX_PROBE_ID_BYTES
            || self
                .plc_phase
                .is_some_and(|phase| u64::from(phase) >= PLC_FRAME_SYMBOLS)
        {
            return Err(invalid("Invalid probe identities or PLC phase."));
        }
        if let SignalReference::OtherSubcarrierRms { rms } = self.reference {
            if !rms.is_finite() || rms <= 0.0 {
                return Err(invalid("Probe RMS reference must be positive and finite."));
            }
        }
        if self.waveform_grid.as_ref().is_some_and(|grid| {
            grid.sample_rate_hz != crate::transmission::settings::SAMPLE_RATE_HZ
        }) {
            return Err(invalid("Waveform probes require the fixed sample clock."));
        }
        if self
            .cell_grid
            .as_ref()
            .is_some_and(|grid| grid.origin_symbol % PLC_FRAME_SYMBOLS != 0)
        {
            return Err(invalid(
                "Cell probe session origin must align with PLC phase0.",
            ));
        }
        if let Some(roles) = &self.transmit_cell_roles {
            if roles.len() > 8192
                || self
                    .cell_grid
                    .is_none_or(|grid| roles.len() != grid.settings.cells())
            {
                return Err(invalid(
                    "TX role metadata must match the bounded source grid.",
                ));
            }
        }
        Ok(())
    }
}
/// Borrowed1-D data, available only for the duration of the observer call.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(tag = "kind", content = "values", rename_all = "snake_case")]
pub enum ProbeData<'event> {
    Bits(&'event [u8]),
    Pilots(&'event [PilotValue]),
    Power(&'event PilotPower),
    Labels(&'event [PlcNibble]),
    Bytes(&'event [u8]),
    Iq(&'event [IqPair]),
    OptionalIq(&'event [Option<IqPair>]),
    ReceivedPilots(&'event [crate::signal_processing::receiver::extraction::ReceivedPilot]),
    QamLabels(&'event [crate::signal_processing::modulation::SymbolLabel]),
    TransportCells(&'event [Option<crate::transmission::symbols::TransportCell>]),
    NcpSoft(&'event [crate::signal_processing::receiver::payload::SoftNcpCell]),
    DataSoft(&'event [crate::signal_processing::receiver::payload::SoftDataCell]),
    NcpMessages(&'event [crate::transmission::ncp::NcpMessage]),
    Llrs(&'event [f64]),
}
impl ProbeData<'_> {
    /// Returns the number of selectable values, counting a power record as one.
    /// # Returns
    /// Slice length or1; no payload is copied.
    pub fn len(self) -> usize {
        match self {
            Self::Bits(data) => data.len(),
            Self::Llrs(data) => data.len(),
            Self::NcpMessages(data) => data.len(),
            Self::DataSoft(data) => data.len(),
            Self::NcpSoft(data) => data.len(),
            Self::TransportCells(data) => data.len(),
            Self::QamLabels(data) => data.len(),
            Self::Pilots(data) => data.len(),
            Self::ReceivedPilots(data) => data.len(),
            Self::Power(_) => 1,
            Self::Labels(data) => data.len(),
            Self::Bytes(data) => data.len(),
            Self::Iq(data) => data.len(),
            Self::OptionalIq(data) => data.len(),
        }
    }
    /// Reports whether this event contains no selectable values.
    /// # Returns
    /// True for an empty slice; a power record is never empty.
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
    /// Returns the data representation's explicit unit tag.
    /// # Returns
    /// Binary values, QAM labels, normalized I/Q records or a typed power record.
    pub(super) fn units(self) -> ProbeUnits {
        match self {
            Self::Bits(_) => ProbeUnits::Binary,
            Self::QamLabels(_) => ProbeUnits::QamLabel,
            Self::TransportCells(_) => ProbeUnits::NormalizedIq,
            Self::NcpSoft(_) | Self::DataSoft(_) | Self::NcpMessages(_) => ProbeUnits::TypedRecord,
            Self::Llrs(_) => ProbeUnits::LogLikelihood,
            Self::Pilots(_) | Self::ReceivedPilots(_) => ProbeUnits::NormalizedIq,
            Self::Power(_) => ProbeUnits::TypedRecord,
            Self::Labels(_) => ProbeUnits::QamLabel,
            Self::Bytes(_) => ProbeUnits::Octet,
            Self::Iq(_) | Self::OptionalIq(_) => ProbeUnits::NormalizedIq,
        }
    }
    /// Borrows the selected subrange after the dispatcher has intersected bounds.
    /// # Arguments
    /// * `start` - Inclusive validated element offset.
    /// * `end` - Exclusive validated element offset.
    /// # Returns
    /// Borrowed window; the scalar power record occupies one element.
    pub(super) fn window(self, start: usize, end: usize) -> Self {
        match self {
            Self::Bits(data) => Self::Bits(&data[start..end]),
            Self::Llrs(data) => Self::Llrs(&data[start..end]),
            Self::NcpMessages(data) => Self::NcpMessages(&data[start..end]),
            Self::DataSoft(data) => Self::DataSoft(&data[start..end]),
            Self::NcpSoft(data) => Self::NcpSoft(&data[start..end]),
            Self::TransportCells(data) => Self::TransportCells(&data[start..end]),
            Self::QamLabels(data) => Self::QamLabels(&data[start..end]),
            Self::Pilots(data) => Self::Pilots(&data[start..end]),
            Self::ReceivedPilots(data) => Self::ReceivedPilots(&data[start..end]),
            Self::Power(data) => Self::Power(data),
            Self::Labels(data) => Self::Labels(&data[start..end]),
            Self::Bytes(data) => Self::Bytes(&data[start..end]),
            Self::Iq(data) => Self::Iq(&data[start..end]),
            Self::OptionalIq(data) => Self::OptionalIq(&data[start..end]),
        }
    }
}
/// Read-only stage event; cloning this structure does not make its buffers owned.
#[derive(Debug, Serialize)]
pub struct ProbeEvent<'event> {
    pub stage: TestPointId,
    pub direction: SignalDirection,
    pub context: &'event ProbeContext,
    pub domain: SignalDomain,
    pub units: ProbeUnits,
    pub element_start: usize,
    pub total_elements: usize,
    /// One-dimensional record shape; pilot records each contain their own I/Q pair.
    pub shape: [usize; 1],
    pub data: ProbeData<'event>,
}

impl RetainedPayload for PlcProbeGrid {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            spacing,
            symbols,
            subcarriers_per_symbol,
        } = self;
        merlin_api::retention_support::sum([
            spacing.retained_children(),
            symbols.retained_children(),
            subcarriers_per_symbol.retained_children(),
        ])
    }
}

impl RetainedPayload for PhysicalProbeGrid {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            spacing,
            zero_frequency_hz,
        } = self;
        merlin_api::retention_support::sum([
            spacing.retained_children(),
            zero_frequency_hz.retained_children(),
        ])
    }
}

impl RetainedPayload for WaveformProbeGrid {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            geometry,
            sample_rate_hz,
        } = self;
        merlin_api::retention_support::sum([
            geometry.retained_children(),
            sample_rate_hz.retained_children(),
        ])
    }
}

impl RetainedPayload for CellProbeGrid {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            settings,
            origin_symbol,
            ncp_modulation,
        } = self;
        merlin_api::retention_support::sum([
            settings.retained_children(),
            origin_symbol.retained_children(),
            ncp_modulation.retained_children(),
        ])
    }
}

impl RetainedPayload for ProbeContext {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        let Self {
            run_id,
            configuration_id,
            phase,
            source_symbol_index,
            channel_symbol_index,
            sample_start_index,
            codeword_index,
            profile_id,
            plc_phase,
            reference,
            plc_grid,
            physical_grid,
            waveform_grid,
            cell_grid,
            transmit_cell_roles,
        } = self;
        merlin_api::retention_support::sum([
            run_id.retained_children(),
            configuration_id.retained_children(),
            phase.retained_children(),
            source_symbol_index.retained_children(),
            channel_symbol_index.retained_children(),
            sample_start_index.retained_children(),
            codeword_index.retained_children(),
            profile_id.retained_children(),
            plc_phase.retained_children(),
            reference.retained_children(),
            plc_grid.retained_children(),
            physical_grid.retained_children(),
            waveform_grid.retained_children(),
            cell_grid.retained_children(),
            transmit_cell_roles.retained_children(),
        ])
    }
}

impl RetainedPayload for TestPointId {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::SourcePayload => Some(RetainedFootprint::default()),
            Self::LegacyNoiseOutput => Some(RetainedFootprint::default()),
            Self::PilotSequence => Some(RetainedFootprint::default()),
            Self::ContinuousPilots => Some(RetainedFootprint::default()),
            Self::ScatteredPilots => Some(RetainedFootprint::default()),
            Self::PilotPower => Some(RetainedFootprint::default()),
            Self::PlcCodedNibbles => Some(RetainedFootprint::default()),
            Self::PlcInterleaved => Some(RetainedFootprint::default()),
            Self::PlcMessage => Some(RetainedFootprint::default()),
            Self::PlcCodedBits => Some(RetainedFootprint::default()),
            Self::PlcRandomized => Some(RetainedFootprint::default()),
            Self::PlcPreamble => Some(RetainedFootprint::default()),
            Self::PlcIq => Some(RetainedFootprint::default()),
            Self::PhysicalBins => Some(RetainedFootprint::default()),
            Self::TxIfft => Some(RetainedFootprint::default()),
            Self::TxPrefix => Some(RetainedFootprint::default()),
            Self::TxWindow => Some(RetainedFootprint::default()),
            Self::TxOverlap => Some(RetainedFootprint::default()),
            Self::ChannelInput => Some(RetainedFootprint::default()),
            Self::ChannelOutput => Some(RetainedFootprint::default()),
            Self::RxFramed => Some(RetainedFootprint::default()),
            Self::RxUseful => Some(RetainedFootprint::default()),
            Self::RxFft => Some(RetainedFootprint::default()),
            Self::RxChannelEstimate => Some(RetainedFootprint::default()),
            Self::RxEqualized => Some(RetainedFootprint::default()),
            Self::RxPlc => Some(RetainedFootprint::default()),
            Self::RxPilots => Some(RetainedFootprint::default()),
            Self::RxReduced => Some(RetainedFootprint::default()),
            Self::PayloadCoded => Some(RetainedFootprint::default()),
            Self::PayloadInterleavedBits => Some(RetainedFootprint::default()),
            Self::PayloadLabels => Some(RetainedFootprint::default()),
            Self::PayloadMapped => Some(RetainedFootprint::default()),
            Self::PayloadInterleaved => Some(RetainedFootprint::default()),
            Self::PayloadRestored => Some(RetainedFootprint::default()),
            Self::NcpSoft => Some(RetainedFootprint::default()),
            Self::NcpAccepted => Some(RetainedFootprint::default()),
            Self::DataSoft => Some(RetainedFootprint::default()),
            Self::PayloadLdpcInput => Some(RetainedFootprint::default()),
            Self::PayloadDecoded => Some(RetainedFootprint::default()),
        }
    }
}

impl RetainedPayload for SignalDirection {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::Transmit => Some(RetainedFootprint::default()),
            Self::Receive => Some(RetainedFootprint::default()),
        }
    }
}

impl RetainedPayload for RunPhase {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::Warmup => Some(RetainedFootprint::default()),
            Self::Observation => Some(RetainedFootprint::default()),
            Self::Drain => Some(RetainedFootprint::default()),
        }
    }
}

impl RetainedPayload for SignalDomain {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::PhysicalFftBin => Some(RetainedFootprint::default()),
            Self::ReducedCarrier => Some(RetainedFootprint::default()),
            Self::CodewordBit => Some(RetainedFootprint::default()),
            Self::MessageByte => Some(RetainedFootprint::default()),
            Self::ControlMessage => Some(RetainedFootprint::default()),
            Self::CodewordCell => Some(RetainedFootprint::default()),
            Self::PlcCell => Some(RetainedFootprint::default()),
            Self::TimeSample => Some(RetainedFootprint::default()),
            Self::Parameter => Some(RetainedFootprint::default()),
            Self::CellBit => Some(RetainedFootprint::default()),
        }
    }
}

impl RetainedPayload for SignalReference {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::NotApplicable => Some(RetainedFootprint::default()),
            Self::OtherSubcarrierRms { rms } => {
                merlin_api::retention_support::sum([rms.retained_children()])
            }
        }
    }
}

impl RetainedPayload for ProbeUnits {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::Binary => Some(RetainedFootprint::default()),
            Self::Octet => Some(RetainedFootprint::default()),
            Self::NormalizedIq => Some(RetainedFootprint::default()),
            Self::DimensionlessGain => Some(RetainedFootprint::default()),
            Self::TypedRecord => Some(RetainedFootprint::default()),
            Self::QamLabel => Some(RetainedFootprint::default()),
            Self::LogLikelihood => Some(RetainedFootprint::default()),
        }
    }
}

impl RetainedPayload for TransmitCellRole {
    /// Counts every owned child beyond the enclosing fixed value.
    ///
    /// # Returns
    /// Complete passive child metadata, or None on checked arithmetic overflow.
    fn retained_children(&self) -> Option<RetainedFootprint> {
        match self {
            Self::Data => Some(RetainedFootprint::default()),
            Self::Ncp => Some(RetainedFootprint::default()),
            Self::Filler => Some(RetainedFootprint::default()),
            Self::Pilot => Some(RetainedFootprint::default()),
        }
    }
}
