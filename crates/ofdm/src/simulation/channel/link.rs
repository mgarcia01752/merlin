/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Shared known-reference orchestration of existing physical/waveform/PLC stages.
use crate::{
    error::invalid,
    signal_processing::waveform::{SampleBlock, WaveformGeometry},
    simulation::{
        plc::{generate_frame, PlcAcquisitionReceiver, PlcFrameSignals},
        test_points::{
            PhysicalProbeGrid, ProbeContext, ProbeObserver, RunPhase, SignalReference,
            TestPointProbe,
        },
        waveform::{
            observation, receiver::ReceiveReference, ReceivedSymbol, WaveformReceiver,
            WaveformTransmitter,
        },
    },
    transmission::{
        frame::assemble,
        layout::{CarrierLayout, CarrierLayoutSettings, PhysicalCarrierRole},
        packing::NcpModulation,
        plc::{
            descriptors::{DescriptorIdentity, FixedPlcDescriptors},
            receiver_configuration::ReceiverConfigurationState,
            scheduling::PlcMessageScheduler,
            ExtendedTimestamp, PlcMessageFrame,
        },
        TransmissionSettings,
    },
    types::{IqPair, PLC_FRAME_SYMBOLS},
    SimulationError,
};
use merlin_dsp::types::qam::{
    AccumulatedPairCount, SquaredIqTotal, SumOfSquaredIqError, SumOfSquaredReferenceIq,
};
const REFERENCE_VARIANCE: f64 = 0.01;
const REFERENCE_CHANNEL_ID: u8 = 7;
const REFERENCE_SOURCE_MAC: crate::types::MacAddress = [0, 0xca, 0, 0, 0, 1];
/// Aggregates per-carrier MER, signal and error contributions measured across a waveform link.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct LinkStats {
    pub carrier_mer: Vec<super::performance::CarrierMer>,
    pub data_signal_power: SquaredIqTotal,
    pub data_error_power: SquaredIqTotal,
    pub compared_data_carriers: AccumulatedPairCount,
    pub compared_bins: u64,
    pub maximum_bin_error: f64,
    pub plc_frames: u64,
    pub plc_information_bits: u64,
    pub plc_bit_errors: u64,
    pub plc_ldpc_iterations: Vec<usize>,
    pub preambles_match: bool,
}
/// Borrows loading, filter and receiver settings needed to initialize the link.
pub(crate) struct LinkSetup<'a> {
    pub data_loading: Option<&'a [u8]>,
    pub filter: &'a crate::signal_processing::channel::filter::ChannelFilterSettings,
    pub mode: crate::signal_processing::receiver::channel_estimation::ReceiverMode,
}
/// Carries a transmitted waveform through the channel into the downstream receiver.
pub(crate) struct WaveformLink {
    channel: super::impairment::ImpairedChannel,
    geometry: WaveformGeometry,
    layout: CarrierLayout,
    tx: WaveformTransmitter,
    rx: WaveformReceiver,
    plc_rx: PlcAcquisitionReceiver,
    scheduler: PlcMessageScheduler,
    frame: Option<PlcFrameSignals>,
    received_plc: Vec<IqPair>,
    block_samples: usize,
    calibrated_variances: Vec<f64>,
    reliability:
        Option<crate::signal_processing::receiver::channel_estimation::ReliabilityEstimator>,
    raw_plc_frame: Vec<(usize, IqPair)>,
    pub channel_estimate:
        Option<crate::signal_processing::receiver::channel_estimation::ChannelEstimate>,
    context: ProbeContext,
    pub stats: LinkStats,
    /// Bounded optional TX diagnostic grid; not supplied to any receiver stage.
    pub reference_bins: Option<Vec<Option<IqPair>>>,
    pub protected_constellation: Option<super::protected_constellation::ProtectedConstellation>,
}
impl WaveformLink {
    /// Creates reference-only stage owners without passing TX truth into any RX operation.
    /// # Arguments
    /// * `settings` - Fixed TX and explicit RX bootstrap numerology.
    /// * `raw` - Known bootstrap carrier map; payload RX later uses decoded descriptors.
    /// * `ncp` - Fixed positive control constellation advertised through actual DPD.
    /// * `block_samples` - Validated positive bounded transfer chunk length.
    /// * `impairments` - Explicit residual source and optional relative response H.
    /// * `variance` - Noiseless fallback LLR variance, overridden by noise calibration.
    /// # Returns
    /// Fresh waveform/PLC streams with no sample history or configured payload receiver.
    /// # Errors
    /// Propagates configuration and stage initialization failures.
    pub(crate) fn new(
        settings: &TransmissionSettings,
        raw: &CarrierLayoutSettings,
        ncp: NcpModulation,
        block_samples: usize,
        impairments: &crate::signal_processing::channel::impairments::ChannelImpairments,
        variance: f64,
        receiver: LinkSetup<'_>,
    ) -> Result<Self, SimulationError> {
        let geometry = WaveformGeometry::new(settings)?;
        let layout = CarrierLayout::new(settings, raw)?;
        let identity = match &impairments.noise {
            crate::signal_processing::channel::impairments::NoiseModel::Rxmer { frame } => {
                Some(&frame.key)
            }
            _ => impairments.response.as_ref().map(|response| &response.key),
        };
        let descriptors = FixedPlcDescriptors::with_data_loading(
            settings,
            &layout,
            DescriptorIdentity {
                channel_id: identity.map_or(REFERENCE_CHANNEL_ID, |key| key.channel_id),
                change_count: 0,
                source_mac: identity.map_or(REFERENCE_SOURCE_MAC, |key| key.mac_address),
                primary_capable: true,
                ncp_bits: ncp.order().ilog2() as u8,
            },
            receiver.data_loading,
        )?;
        let scheduler = PlcMessageScheduler::new(settings, &descriptors)?;
        let tx = WaveformTransmitter::new(&geometry, 0, 0);
        let channel = super::impairment::ImpairedChannel::new(
            &geometry,
            &layout,
            impairments,
            variance,
            receiver.filter,
        )?;
        let rx = if receiver.mode
            == crate::signal_processing::receiver::channel_estimation::ReceiverMode::CmChannelEstimated
        {
            WaveformReceiver::new(
                &geometry,
                raw,
                ReceiveReference {
                    first_input_sample: 0,
                    first_symbol_sample: 0,
                    first_symbol_index: 0,
                    reference_rms: 1.0,
                    channel_response: channel
                        .plan
                        .response
                        .iter()
                        .zip(layout.static_roles())
                        .map(|(gain, role)| {
                            if *role == PhysicalCarrierRole::Excluded {
                                [1.0, 0.0]
                            } else {
                                *gain
                            }
                        })
                        .collect(),
                },
            )?
        } else {
            WaveformReceiver::from_pilots(&geometry, raw, 0, 0, 0, 1.0)?
        };
        let mut context = ProbeContext::new(
            "payload-waveform",
            "fixed-payload-reference",
            RunPhase::Warmup,
        )?;
        context.physical_grid = Some(PhysicalProbeGrid {
            spacing: settings.subcarrier_spacing,
            zero_frequency_hz: raw.zero_frequency_hz,
        });
        context.reference = SignalReference::OtherSubcarrierRms { rms: 1.0 };
        let calibrated_variances = channel.plan.llr_variance.clone();
        let carrier_mer = vec![Default::default(); geometry.fft_samples()];
        Ok(Self {
            protected_constellation: None,
            reference_bins: None,
            calibrated_variances,
            reliability: None,
            raw_plc_frame: Vec::new(),
            channel_estimate: None,
            channel,
            geometry,
            layout,
            tx,
            rx,
            plc_rx: PlcAcquisitionReceiver::new(settings.subcarrier_spacing)?,
            scheduler,
            frame: None,
            received_plc: Vec::new(),
            block_samples,
            context,
            stats: LinkStats {
                carrier_mer,
                data_signal_power: 0.0,
                data_error_power: 0.0,
                compared_data_carriers: 0,
                compared_bins: 0,
                maximum_bin_error: 0.0,
                plc_frames: 0,
                plc_information_bits: 0,
                plc_bit_errors: 0,
                plc_ldpc_iterations: Vec::new(),
                preambles_match: true,
            },
        })
    }
    /// Enables received-only reliability after installing the independent pilot RX.
    /// # Arguments
    /// * `settings` - Receiver numerical policy, with no channel truth.
    /// # Returns
    /// Unit after installing bounded reliability state.
    /// # Errors
    /// Rejects invalid settings before any received samples are consumed.
    pub(crate) fn use_mce(
        &mut self,
        settings: crate::signal_processing::receiver::channel_estimation::MceSettings,
    ) -> Result<(), SimulationError> {
        self.reliability = Some(
            crate::signal_processing::receiver::channel_estimation::ReliabilityEstimator::new(
                self.geometry.fft_samples(),
                settings,
            )?,
        );
        self.calibrated_variances.fill(1e-8);
        Ok(())
    }
    /// Borrows receiver-only reliability without advancing samples.
    /// # Returns
    /// None when MCE is disabled or before its first accepted observation.
    pub(crate) fn reliability(
        &self,
    ) -> Option<&crate::signal_processing::receiver::channel_estimation::ReceiverReliability> {
        self.reliability.as_ref().and_then(|state| state.status())
    }
    /// Borrows the applied filter fit; diagnostic truth is never an RX input.
    /// # Returns
    /// None in the default diagonal model.
    pub(crate) fn filter_diagnostics(
        &self,
    ) -> Option<&crate::signal_processing::channel::filter::FilterDiagnostics> {
        self.channel.filter_diagnostics.as_ref()
    }
    /// Reports channel-memory tail separately from transmitter overlap/interleaver drain.
    /// # Returns
    /// Extra filter output samples, zero before finish or without a filter.
    pub(crate) fn filter_tail_samples(&self) -> usize {
        self.channel.filter_tail_samples
    }
    /// Changes one physical measurement epoch without resetting waveform or RNG state.
    /// # Arguments
    /// * `impairments` - Validated same-grid measurement response/residual.
    /// * `variance` - Positive noiseless demapper reference fallback.
    /// * `mode` - Correction source; supplied H is never sent to estimated RX.
    /// # Returns
    /// Unit after replacing the channel plan and calibrated residuals.
    /// # Errors
    /// Rejects malformed measurement coverage or reference gains.
    pub(crate) fn transition(
        &mut self,
        impairments: &crate::signal_processing::channel::impairments::ChannelImpairments,
        variance: f64,
        mode: crate::signal_processing::receiver::channel_estimation::ReceiverMode,
    ) -> Result<(), SimulationError> {
        let plan = impairments.plan(self.geometry.settings(), &self.layout, variance)?;
        if mode
            == crate::signal_processing::receiver::channel_estimation::ReceiverMode::CmChannelEstimated
        {
            self.rx.set_reference_response(&plan.response)?;
        }
        if self.reliability.is_none() {
            self.calibrated_variances = plan.llr_variance.clone();
        }
        self.channel.transition(plan);
        Ok(())
    }
    /// Replaces residual variances without resetting source, receiver or RNG state.
    /// # Arguments
    /// * `snapshot` - Rust playback powers at the current observation symbol.
    /// * `grid` - Original exact measurement coordinates.
    /// # Returns
    /// Unit after atomically updating channel powers and calibrated LLR variances.
    /// # Errors
    /// Rejects missing/invalid active powers or incompatible physical coverage.
    pub(crate) fn residual_transition(
        &mut self,
        snapshot: &super::measurement_playback::ResidualSnapshot,
        grid: &crate::scenario::FrequencyGrid,
    ) -> Result<(), SimulationError> {
        let mut powers = self.channel.plan.residual_power.clone();
        let mut variances = self.calibrated_variances.clone();
        for (bin, role) in self.layout.static_roles().iter().enumerate() {
            if *role == PhysicalCarrierRole::Excluded {
                continue;
            }
            let frequency = self
                .layout
                .frequency_hz(bin as u16)
                .ok_or_else(|| invalid("Missing playback frequency."))?;
            let offset = crate::signal_processing::channel::impairments::offset(
                grid,
                frequency,
                self.geometry.settings().subcarrier_spacing.frequency_hz(),
            )?;
            let power = snapshot
                .power
                .get(offset)
                .copied()
                .flatten()
                .ok_or_else(|| invalid("Missing playback residual."))?;
            if !power.is_finite()
                || power <= 0.0
                || power > crate::signal_processing::channel::MAX_NORMALIZED_NOISE_POWER
            {
                return Err(invalid("Invalid playback residual power."));
            }
            powers[bin] = power;
            let h = self.channel.plan.response[bin];
            let h2 = h[0] * h[0] + h[1] * h[1];
            variances[bin] = power + self.channel.plan.receiver_noise_power / h2;
        }
        self.channel.plan.residual_power = powers;
        self.channel.plan.llr_variance = variances.clone();
        if self.reliability.is_none() {
            self.calibrated_variances = variances;
        }
        Ok(())
    }
    /// Borrows the actual PLC acquisition gate after received frame processing.
    /// # Returns
    /// Immutable live state; ready snapshots originate only in decoded management packets.
    pub(crate) fn state(&self) -> &ReceiverConfigurationState {
        self.plc_rx.configuration()
    }
    /// Copies run metadata for post-computation observations.
    /// # Arguments
    /// * `phase` - Explicit acquisition/warm-up, observation or drain interval.
    /// # Returns
    /// Caller-owned context without stage-specific source/word identities.
    pub(crate) fn context(&self, phase: RunPhase) -> ProbeContext {
        let mut context = self.context.clone();
        context.phase = phase;
        context
    }
    /// Builds an explicit reference filler plane while payload acquisition is closed.
    /// # Arguments
    /// * `index` - Absolute PLC-aligned channel symbol phase.
    /// # Returns
    /// Unity BPSK data-plane filler and empty scattered positions; never payload truth.
    pub(crate) fn acquisition_cells(&self, index: u64) -> Vec<Option<IqPair>> {
        self.layout
            .symbol_roles(index)
            .iter()
            .filter_map(|role| match role {
                PhysicalCarrierRole::Data => Some(Some([1.0, 0.0])),
                PhysicalCarrierRole::ScatteredPilot => Some(None),
                _ => None,
            })
            .collect()
    }
    /// Streams one complete physical symbol through actual waveform and independent PLC RX.
    /// # Arguments
    /// * `index` - Consecutive absolute channel symbol starting at zero.
    /// * `reduced` - Complete data/scattered input from explicit acquisition or payload TX.
    /// * `phase` - Scientific run interval for probe metadata.
    /// * `probe` - Shared finite optional observation budget.
    /// * `observer` - Read-only sink receiving completed stage data.
    /// # Returns
    /// One received symbol; PLC frame completion also updates the independent gate/statistics.
    /// # Errors
    /// Propagates stage, control transport/admission or observer failure; verifier stops on error.
    pub(crate) fn transfer(
        &mut self,
        index: u64,
        reduced: &[Option<IqPair>],
        phase: RunPhase,
        probe: &mut TestPointProbe,
        observer: &mut impl ProbeObserver,
    ) -> Result<ReceivedSymbol, SimulationError> {
        self.transfer_with_emission(index, reduced, phase, probe, observer, || {})
    }

    /// Transfers one physical symbol and notifies the runner at the channel boundary.
    ///
    /// # Arguments
    /// * `index`, `reduced`, `phase` - The absolute symbol and admitted TX cells and interval.
    /// * `probe`, `observer` - The existing bounded stage selectors and read-only sink.
    /// * `transferred` - Called once after the channel accepts the full symbol waveform,
    ///   before channel-output observations, waveform RX, PLC or payload decoding.
    /// # Returns
    /// The independent receiver result for the transferred symbol.
    /// # Errors
    /// Propagates stage and observer failures. An error after the callback preserves TX credit.
    pub(super) fn transfer_with_emission(
        &mut self,
        index: u64,
        reduced: &[Option<IqPair>],
        phase: RunPhase,
        probe: &mut TestPointProbe,
        observer: &mut impl ProbeObserver,
        transferred: impl FnOnce(),
    ) -> Result<ReceivedSymbol, SimulationError> {
        if index.is_multiple_of(PLC_FRAME_SYMBOLS) {
            self.raw_plc_frame.clear();
            let timestamp = ExtendedTimestamp::from_sample_ticks(
                index
                    .checked_mul(self.geometry.stride_samples() as u64)
                    .ok_or_else(|| invalid("PLC sample timestamp overflow."))?,
                0,
            )?;
            self.frame = Some(generate_frame(
                PlcMessageFrame::new(
                    self.geometry.settings().subcarrier_spacing,
                    timestamp,
                    self.scheduler.next_block()?.block,
                )?,
                index / PLC_FRAME_SYMBOLS,
            )?);
        }
        let frame = self
            .frame
            .as_ref()
            .ok_or_else(|| invalid("Missing reference PLC frame."))?;
        let plc = frame
            .symbol_iq(index)
            .ok_or_else(|| invalid("Missing reference PLC column."))?;
        let physical = if probe.may_request(
            crate::simulation::test_points::TestPointId::ContinuousPilots,
            phase,
        ) || probe.may_request(
            crate::simulation::test_points::TestPointId::ScatteredPilots,
            phase,
        ) {
            let mut pilot_context = self.context(phase);
            pilot_context.channel_symbol_index = Some(index);
            pilot_context.plc_phase = Some((index % PLC_FRAME_SYMBOLS) as u8);
            pilot_context.physical_grid = Some(crate::simulation::test_points::PhysicalProbeGrid {
                spacing: self.layout.subcarrier_spacing(),
                zero_frequency_hz: self
                    .layout
                    .frequency_hz(0)
                    .ok_or_else(|| invalid("Missing physical FFT origin"))?,
            });
            crate::transmission::frame::assembly::assemble_with_pilots(
                &self.layout,
                index,
                reduced,
                plc,
                1.0,
                |continuous, scattered| {
                    crate::simulation::pilots::observe_values(
                        continuous,
                        scattered,
                        1.0,
                        &pilot_context,
                        probe,
                        observer,
                    )?;
                    Ok(())
                },
            )?
        } else {
            assemble(&self.layout, index, reduced, plc, 1.0)?
        };
        if let Some(reference) = &mut self.reference_bins {
            reference.clone_from(&physical.bins);
        }
        let transmitted = self.tx.transmit(&physical)?;
        let mut context = self.context(phase);
        context.channel_symbol_index = Some(index);
        context.plc_phase = Some((index % PLC_FRAME_SYMBOLS) as u8);
        if index.is_multiple_of(PLC_FRAME_SYMBOLS) {
            frame.observe(&context, probe, observer)?;
        }
        crate::simulation::plc::observation::observe_frequency_symbol(
            &physical, &context, probe, observer,
        )?;
        observation::observe_transmit(&transmitted, &self.geometry, &context, probe, observer)?;
        observation::observe_channel(
            &transmitted.output,
            false,
            &self.geometry,
            &context,
            probe,
            observer,
        )?;
        let mut completed = Vec::new();
        let channel_output = self.channel.transfer(&physical, &transmitted.output)?;
        transferred();
        for (offset, chunk) in channel_output
            .samples()
            .chunks(self.block_samples)
            .enumerate()
        {
            let input = SampleBlock::new(
                transmitted.output.start_index() + (offset * self.block_samples) as u64,
                chunk.to_vec(),
            )?;
            let received = input;
            observation::observe_channel(
                &received,
                true,
                &self.geometry,
                &context,
                probe,
                observer,
            )?;
            completed.extend(self.rx.receive(&received).map_err(|error| {
                if self.reliability.is_some() {
                    SimulationError::new("MceEstimationFailed", error.message)
                } else {
                    error
                }
            })?);
        }
        if completed.len() != 1 {
            return Err(invalid(
                "Reference transfer did not produce exactly one received symbol.",
            ));
        }
        let received = completed
            .pop()
            .ok_or_else(|| invalid("Missing completed RX symbol."))?;
        self.channel_estimate = received.channel_estimate.clone();
        if let Some(reliability) = &mut self.reliability {
            let estimate = received.channel_estimate.as_ref().ok_or_else(|| {
                SimulationError::new("MceEstimationFailed", "MCE has no received pilot estimate.")
            })?;
            let raw = reliability.observe(estimate)?;
            for (variance, inverse) in self
                .calibrated_variances
                .iter_mut()
                .zip(&received.inverse_gain_power)
            {
                *variance = (raw * inverse).max(1e-12);
                if !variance.is_finite() || *variance > 1e12 {
                    return Err(SimulationError::new(
                        "MceEstimationFailed",
                        "MCE correction exceeds the receiver reliability bound.",
                    ));
                }
            }
        }
        if received.channel_estimate.is_some() {
            for (bin, role) in self.layout.static_roles().iter().enumerate() {
                if *role == PhysicalCarrierRole::Plc {
                    self.raw_plc_frame.push((bin, received.bins[bin]));
                }
            }
            for (bin, calibrated) in self
                .calibrated_variances
                .iter_mut()
                .enumerate()
                .filter(|_| self.reliability.is_none())
            {
                if self.layout.static_roles()[bin] == PhysicalCarrierRole::Excluded {
                    *calibrated = REFERENCE_VARIANCE;
                    continue;
                }
                let gain = self.channel.plan.response[bin];
                // Raw variance is a simulation calibration, not an H input to RX.
                let raw =
                    self.channel.plan.llr_variance[bin] * (gain[0] * gain[0] + gain[1] * gain[1]);
                let effective = raw * received.inverse_gain_power[bin];
                if !effective.is_finite() || effective <= 0.0 {
                    return Err(invalid(
                        "Estimated receiver noise calibration is not finite positive power.",
                    ));
                }
                *calibrated = effective;
            }
        }
        if let Some(capture) = &mut self.protected_constellation {
            capture.observe(&received, &self.layout)?;
            for stream in [
                &mut capture.plc_data,
                &mut capture.plc_preamble,
                &mut capture.continuous_pilots,
                &mut capture.scattered_pilots,
            ] {
                for pair in stream
                    .pairs
                    .iter_mut()
                    .rev()
                    .take_while(|pair| pair.channel_symbol_index == received.symbol_index)
                {
                    pair.reference_iq = physical.bins[usize::from(pair.physical_bin)];
                }
            }
        }
        observation::observe_receive(&received, &self.geometry, &context, probe, observer)?;
        for (bin, (sample, expected)) in received.equalized.iter().zip(&physical.bins).enumerate() {
            let expected = expected
                .as_ref()
                .ok_or_else(|| invalid("Incomplete TX grid in payload reference."))?;
            self.stats.maximum_bin_error = self
                .stats
                .maximum_bin_error
                .max((sample[0] - expected[0]).hypot(sample[1] - expected[1]));
            self.stats.compared_bins += 1;
            if phase == RunPhase::Observation && physical.roles[bin] == PhysicalCarrierRole::Data {
                self.stats.carrier_mer[bin].observe(*expected, *sample);
                self.stats.data_signal_power =
                    SumOfSquaredReferenceIq::from_total(self.stats.data_signal_power)
                        .including(*expected)
                        .total();
                self.stats.data_error_power =
                    SumOfSquaredIqError::from_total(self.stats.data_error_power)
                        .including(*sample, *expected)
                        .total();
                self.stats.compared_data_carriers += 1;
            }
        }
        self.received_plc.extend_from_slice(&received.signals.plc);
        if index % PLC_FRAME_SYMBOLS == PLC_FRAME_SYMBOLS - 1 {
            if let Some(estimate) = &received.channel_estimate {
                if !estimate.ready {
                    self.received_plc.clear();
                    return Ok(received);
                }
                // Bounded block acquisition: use the completed pilot pattern to
                // correct this frame's retained raw PLC samples, without TX truth.
                self.received_plc = self
                    .raw_plc_frame
                    .iter()
                    .map(|(bin, point)| {
                        let gain = estimate.response[*bin];
                        let power = gain[0] * gain[0] + gain[1] * gain[1];
                        [
                            (point[0] * gain[0] + point[1] * gain[1]) / power,
                            (point[1] * gain[0] - point[0] * gain[1]) / power,
                        ]
                    })
                    .collect();
            }
            let decision =
                self.plc_rx
                    .receive_frame(&self.received_plc, self.plc_variance(), 50)?;
            self.received_plc.clear();
            if decision.transport_error.is_some()
                || decision
                    .admissions
                    .iter()
                    .any(|admission| admission.error.is_some())
            {
                return Err(invalid(
                    "PLC transport/configuration failed in payload reference.",
                ));
            }
            let message = decision
                .frame
                .message
                .as_ref()
                .ok_or_else(|| invalid("PLC decode failed in payload reference."))?;
            let truth = self
                .frame
                .as_ref()
                .ok_or_else(|| invalid("Missing independent PLC truth."))?
                .message
                .to_bytes();
            let decoded = message.to_bytes();
            if truth.len() != decoded.len() {
                return Err(invalid("PLC truth comparison length mismatch."));
            }
            self.stats.plc_information_bits += truth.len() as u64 * 8;
            self.stats.plc_bit_errors += truth
                .iter()
                .zip(decoded)
                .map(|(left, right)| (left ^ right).count_ones() as u64)
                .sum::<u64>();
            self.stats.plc_frames += 1;
            self.stats.preambles_match &= decision.frame.preamble_signs_match;
            self.stats
                .plc_ldpc_iterations
                .extend(decision.frame.blocks.iter().map(|block| block.iterations));
        }
        Ok(received)
    }
    /// Transfers the final TX window tail without fabricating another complete symbol.
    /// # Arguments
    /// * `probe` - Shared optional bounded selector.
    /// * `observer` - Read-only channel-plane observation sink.
    /// # Returns
    /// Explicit incomplete RX sample remainder, normally the selected roll-off length.
    /// # Errors
    /// Propagates stage/callback failure or an unexpected extra recovered period.
    pub(crate) fn finish(
        &mut self,
        probe: &mut TestPointProbe,
        observer: &mut impl ProbeObserver,
    ) -> Result<usize, SimulationError> {
        let tail = self.tx.finish()?;
        let context = self.context(RunPhase::Drain);
        observation::observe_channel(&tail, false, &self.geometry, &context, probe, observer)?;
        let received = self.channel.finish(&tail)?;
        observation::observe_channel(&received, true, &self.geometry, &context, probe, observer)?;
        if !self
            .rx
            .receive(&received)
            .map_err(|error| {
                if self.reliability.is_some() {
                    SimulationError::new("MceEstimationFailed", error.message)
                } else {
                    error
                }
            })?
            .is_empty()
        {
            return Err(invalid(
                "Waveform tail completed an unexpected payload period.",
            ));
        }
        self.rx
            .pending_samples()
            .checked_sub(self.channel.filter_tail_samples)
            .ok_or_else(|| invalid("Channel tail accounting underflow."))
    }

    /// Borrows frozen per-physical-bin post-equalization LLR calibration.
    /// # Returns
    /// Positive finite variances; receiver transports them with the received cells.
    pub(crate) fn variances(&self) -> &[f64] {
        &self.calibrated_variances
    }
    fn plc_variance(&self) -> f64 {
        let mut sum = 0.0;
        let mut count = 0;
        for (role, variance) in self.layout.static_roles().iter().zip(self.variances()) {
            if *role == PhysicalCarrierRole::Plc {
                sum += variance;
                count += 1;
            }
        }
        if count == 0 {
            REFERENCE_VARIANCE
        } else {
            sum / f64::from(count)
        }
    }
}
