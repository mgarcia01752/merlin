/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Symbol-at-a-time reference orchestration; component modules own every algorithm.
use super::{
    config::{
        MAX_ACQUISITION_SYMBOLS, MAX_CHANNEL_DECODER_ITERATIONS, MAX_COMPLETION_SYMBOLS,
        QUEUED_PAYLOAD_TARGET,
    },
    link::WaveformLink,
    ChannelPhase, ChannelRunSettings, ChannelStep, ChannelSummary, ChannelWordResult,
};
use crate::{
    error::invalid,
    simulation::{
        payload::{observation, PayloadChannelSymbol, PayloadReceiver, PayloadTransmitter},
        source::{PayloadSource, PayloadVerifier, PrbsComparison},
        test_points::{CellProbeGrid, ProbeObserver, RunPhase, TestPointProbe},
    },
    types::PLC_FRAME_SYMBOLS,
    SimulationError,
};
use fec_codec::parameters::BCH_INPUT_BITS;

/// Frozen single-channel session, advanced explicitly by the caller without reseeding.
/// Owns independent TX/RX, PLC, source and truth state; never stores a whole waveform.
/// Calls are sequential through exclusive borrowing; stopping calls pauses host work.
pub struct ChannelRun {
    constellation: Option<super::constellation::ConstellationCollector>,
    settings: ChannelRunSettings,
    link: WaveformLink,
    transmitter: Option<PayloadTransmitter>,
    receiver: Option<PayloadReceiver>,
    grid: Option<CellProbeGrid>,
    source: PayloadSource,
    target: Option<u64>,
    transmitted: super::execution::TransmittedWords,
    verifier: PayloadVerifier,
    next_symbol: u64,
    next_impairment_epoch: usize,
    playback: Option<super::measurement_playback::MeasurementPlayback>,
    summary: ChannelSummary,
}
impl ChannelRun {
    /// Copies bounded observation MER power sums indexed by physical FFT bin.
    /// # Returns
    /// At most one FFT of entries; unmeasured bins retain zero samples.
    pub fn carrier_mer(&self) -> Vec<super::performance::CarrierMer> {
        self.link.stats.carrier_mer.clone()
    }
    /// Creates a fresh validated session; actual PLC acquisition happens during stepping.
    ///
    /// # Arguments
    /// * `settings` - Borrowed scientific settings, cloned and frozen for this session.
    /// # Returns
    /// Unstarted acquisition state with a finite duration plan and empty comparisons.
    /// # Errors
    /// Rejects invalid geometry, work limits, duration, source or codec setup.
    pub fn new(settings: &ChannelRunSettings) -> Result<Self, SimulationError> {
        Self::from_timing(settings, settings.validate()?)
    }

    /// Constructs the original scientific stages from their already-admitted source clock.
    /// # Arguments
    /// * `settings` - Frozen settings used to admit this exact schedule.
    /// * `timing` - Result of physical admission for those settings.
    /// # Returns
    /// A fresh acquisition session with untouched source, independent verifier and counters.
    /// # Errors
    /// Preserves scientific/link/codec construction failures before the first transmitted step.
    pub(super) fn from_timing(
        settings: &ChannelRunSettings,
        timing: crate::transmission::DurationTiming,
    ) -> Result<Self, SimulationError> {
        let mut link = WaveformLink::new(
            &settings.transmission,
            &settings.layout,
            settings.ncp_modulation,
            settings.receive_block_samples,
            &settings.impairments,
            settings.llr_variance,
            super::link::LinkSetup {
                data_loading: settings.data_bit_loading.as_deref(),
                mode: settings.receiver_mode,
                filter: &settings.channel_filter,
            },
        )?;
        let playback = settings
            .playback
            .as_ref()
            .map(|config| config.prepare(&settings.transmission))
            .transpose()?;
        if let Some(plan) = &playback {
            link.residual_transition(&plan.at(0), &plan.frames()[0].key.grid)?;
        }
        if settings.receiver_mode
            == crate::signal_processing::receiver::channel_estimation::ReceiverMode::MerlinChannelEstimated
        {
            link.use_mce(settings.mce.clone())?;
        }
        if settings.constellation.is_some() {
            link.reference_bins = Some(Vec::new());
        }
        link.protected_constellation = settings
            .protected_constellation
            .as_ref()
            .map(|selection| {
                super::protected_constellation::ProtectedConstellation::new(
                    selection.clone(),
                    settings.receiver_mode,
                )
            })
            .transpose()?;
        log::info!(
            "channel-created observation-samples={} source-symbols={}",
            timing.observation_samples,
            timing.complete_symbols
        );
        let (source, verifier) = settings
            .source
            .stages(settings.prbs_seed, settings.meaningful_target()?)?;
        let file_source = verifier.file_summary(&source);
        Ok(Self {
            constellation: settings.constellation.as_ref().map(|selection| {
                super::constellation::ConstellationCollector::new(selection, settings.receiver_mode)
            }),
            settings: settings.clone(),
            link,
            transmitter: None,
            receiver: None,
            grid: None,
            source,
            target: settings.meaningful_target()?,
            transmitted: Default::default(),
            verifier,
            next_symbol: 0,
            next_impairment_epoch: 0,
            playback,
            summary: ChannelSummary {
                execution: merlin_api::ExecutionProgress {
                    requested_bits: settings.execution_policy.requested_bits(),
                    untransmitted_bits: settings.execution_policy.requested_bits(),
                    generated_bits: Some(0),
                    transmitted_bits: Some(0),
                    recovered_bits: Some(0),
                    compared_bits: Some(0),
                    error_bits: Some(0),
                    coding_padding_bits: Some(0),
                    other_overhead_bits: Some(0),
                    symbols: Some(0),
                    codewords: Some(0),
                    ..Default::default()
                },
                fec: Default::default(),
                file_source,
                measured_mer_db: None,
                compared_data_carriers: 0,
                window: None,
                phase: ChannelPhase::Acquisition,
                timing,
                prbs_seed: settings.prbs_seed,
                payload_origin_symbol: None,
                acquisition_symbols: 0,
                observation_symbols: 0,
                completion_symbols: 0,
                interleaver_drain_symbols: 0,
                waveform_tail_samples: 0,
                channel_filter_tail_samples: 0,
                total_transmitted_samples: 0,
                rx_warmup_symbols: 0,
                generated_payloads: 0,
                recovered_payloads: 0,
                pending_payload_bits: 0,
                comparison: PrbsComparison {
                    first_bit: 0,
                    bits_tested: 0,
                    bit_errors: 0,
                    first_error_bit: None,
                },
                payload_ber: None,
                payload_codeword_errors: 0,
                payload_ldpc_failures: 0,
                payload_bch_failures: 0,
                payload_mean_ldpc_iterations: None,
                payload_ldpc_iteration_sum: 0,
                payload_ldpc_iterations: vec![0; MAX_CHANNEL_DECODER_ITERATIONS + 1],
                bch_corrected_bits: 0,
                accepted_ncp_fields: 0,
                ncp_ldpc_iterations: 0,
                plc_frames: 0,
                plc_bit_errors: 0,
                plc_ldpc_iterations: 0,
                maximum_bin_error: 0.0,
            },
        })
    }

    /// Borrows current constant-size scientific accounting without advancing any stage.
    ///
    /// # Returns
    /// Completed results so far. A non-Finished phase is not a completed duration run.
    pub fn summary(&self) -> &ChannelSummary {
        &self.summary
    }

    /// Copies bounded recovered original-file bytes without changing run state.
    /// # Returns
    /// None for continuous PRBS; file bytes and completion metadata otherwise.
    pub fn recovered_file(&self) -> Option<crate::simulation::source::file::RecoveredFile> {
        self.verifier.recovered_file()
    }

    /// Borrows finite paired receive observations without advancing any scientific state.
    /// # Returns
    /// None when disabled; otherwise committed pairs, including partial/unavailable status.
    pub fn constellation(&self) -> Option<&super::constellation::ConstellationResult> {
        self.constellation
            .as_ref()
            .map(|collector| collector.result())
    }

    /// Stops diagnostic collection and returns confirmed paired samples in receive order.
    /// # Returns
    /// Optional owned bounded result, flushing classified pending pairs on partial jobs.
    /// Scientific stepping remains usable and does not depend on this operation.
    pub fn take_constellation(&mut self) -> Option<super::constellation::ConstellationResult> {
        self.constellation
            .take()
            .map(|collector| collector.finish())
    }

    /// Borrows the latest bounded receiver-derived channel estimate.
    /// # Returns
    /// None in supplied-H mode or before reception; otherwise the latest physical grid.
    pub fn channel_estimate(
        &self,
    ) -> Option<&crate::signal_processing::receiver::channel_estimation::ChannelEstimate> {
        self.link.channel_estimate.as_ref()
    }
    /// Borrows MCE's received-only reliability without advancing the channel.
    /// # Returns
    /// None when disabled or before the first received symbol.
    pub fn receiver_reliability(
        &self,
    ) -> Option<&crate::signal_processing::receiver::channel_estimation::ReceiverReliability> {
        self.link.reliability()
    }
    /// Borrows the applied channel filter fit without exposing truth to reception.
    /// # Returns
    /// None for the default frequency-diagonal model.
    pub fn filter_diagnostics(
        &self,
    ) -> Option<&crate::signal_processing::channel::filter::FilterDiagnostics> {
        self.link.filter_diagnostics()
    }
    /// Borrows acquisition-safe bounded pilot and PLC receive observations.
    /// # Returns
    /// Optional shared result, including partial streams and failed-frame samples.
    pub fn protected_constellation(
        &self,
    ) -> Option<&super::protected_constellation::ProtectedConstellation> {
        self.link.protected_constellation.as_ref()
    }
    /// Stops protected diagnostic retention while leaving scientific state usable.
    /// # Returns
    /// Owned bounded capture, or None when disabled/already removed.
    pub fn take_protected_constellation(
        &mut self,
    ) -> Option<super::protected_constellation::ProtectedConstellation> {
        self.link.protected_constellation.take()
    }
    /// Processes at most one complete OFDM period, or the final window-tail operation.
    ///
    /// # Arguments
    /// * `probe` - Optional finite stage/range selector; owns its shared event budget.
    /// * `observer` - Read-only sink for existing waveform and payload stage producers.
    /// # Returns
    /// One bounded completed step, including any actual recovered words. Returns None
    /// after Finished; repeated calls then do no work. Source state persists across calls.
    /// # Errors
    /// Stage/control/observer failures mark the session Failed and preserve completed
    /// summary totals; subsequent calls reject. Use run_channel for the cooperative
    /// cancellation/job facade; a failed transaction is not restartable.
    pub fn advance(
        &mut self,
        probe: &mut TestPointProbe,
        observer: &mut impl ProbeObserver,
    ) -> Result<Option<ChannelStep>, SimulationError> {
        if self.summary.phase == ChannelPhase::Failed {
            return Err(SimulationError::new(
                "ChannelSessionClosed",
                "Start a new session after channel failure.",
            ));
        }
        let outcome = self.advance_inner(probe, observer);
        let generated = self.source.position();
        let transmitted = self.transmitted.bits();
        let progress = &mut self.summary.execution;
        progress.generated_bits = Some(generated);
        progress.transmitted_bits = Some(transmitted);
        progress.untransmitted_bits = progress
            .requested_bits
            .map(|requested| requested - transmitted);
        progress.compared_bits = Some(self.verifier.totals().bits_tested);
        progress.error_bits = Some(self.verifier.totals().bit_errors);
        progress.coding_padding_bits = Some(self.transmitted.coding_padding());
        progress.other_overhead_bits = Some(self.transmitted.other());
        progress.symbols = Some(self.summary.observation_symbols + self.summary.completion_symbols);
        progress.codewords = Some(self.transmitted.words());
        self.summary.file_source = self.verifier.file_summary(&self.source);
        // Each frame's small iteration list is consumed immediately, never retained per run.
        self.summary.plc_ldpc_iterations += self
            .link
            .stats
            .plc_ldpc_iterations
            .drain(..)
            .map(|iterations| iterations as u64)
            .sum::<u64>();
        self.summary.plc_frames = self.link.stats.plc_frames;
        self.summary.plc_bit_errors = self.link.stats.plc_bit_errors;
        self.summary.maximum_bin_error = self.link.stats.maximum_bin_error;
        self.summary.compared_data_carriers = self.link.stats.compared_data_carriers;
        if self.link.stats.data_signal_power > 0.0 && self.link.stats.data_error_power > 0.0 {
            self.summary.measured_mer_db = Some(
                10.0 * (self.link.stats.data_signal_power / self.link.stats.data_error_power)
                    .log10(),
            );
        }
        if let Err(error) = &outcome {
            self.summary.phase = ChannelPhase::Failed;
            log::debug!(
                "channel-failed code={} completed-source-symbols={}",
                error.code,
                self.summary.observation_symbols
            );
        }
        outcome
    }

    fn advance_inner(
        &mut self,
        probe: &mut TestPointProbe,
        observer: &mut impl ProbeObserver,
    ) -> Result<Option<ChannelStep>, SimulationError> {
        loop {
            match self.summary.phase {
                ChannelPhase::Acquisition => return self.acquire(probe, observer).map(Some),
                ChannelPhase::Observation => {
                    let grid = self
                        .grid
                        .ok_or_else(|| invalid("Missing channel cell grid."))?;
                    let context = self.link.context(RunPhase::Observation);
                    let tx = self
                        .transmitter
                        .as_mut()
                        .ok_or_else(|| invalid("Missing channel TX."))?;
                    while tx.queued_codewords() < QUEUED_PAYLOAD_TARGET {
                        let first_source_bit = self.source.position();
                        let Some(payload) = self.source.next_payload()? else {
                            break;
                        };
                        // The source cursor advances only over meaningful bits in this BCH word.
                        let meaningful = (self.source.position() - first_source_bit) as usize;
                        let mut source_context = context.clone();
                        source_context.reference =
                            crate::simulation::test_points::SignalReference::NotApplicable;
                        source_context.codeword_index = Some(self.summary.generated_payloads);
                        crate::simulation::source::observation::source_payload(
                            &payload[..meaningful],
                            &source_context,
                            probe,
                            observer,
                        )?;
                        let encoded = tx.enqueue(&payload)?;
                        self.summary.generated_payloads += 1;
                        observation::observe_encoded(&encoded, grid, &context, probe, observer)?;
                    }
                    let transmitted = tx.transmit()?;
                    self.transmitted.placed(
                        &transmitted,
                        tx,
                        self.summary.generated_payloads - tx.queued_codewords() as u64,
                        usize::from(self.settings.transmission.time_interleaver_depth),
                        self.target,
                    );
                    observation::observe_transmit(&transmitted, grid, &context, probe, observer)?;
                    let step = self.exchange(
                        &transmitted.channel,
                        ChannelPhase::Observation,
                        probe,
                        observer,
                    )?;
                    if self.summary.observation_symbols == self.summary.timing.complete_symbols {
                        self.summary.phase = ChannelPhase::Completion;
                    }
                    return Ok(Some(step));
                }
                ChannelPhase::Completion => {
                    let tx = self
                        .transmitter
                        .as_mut()
                        .ok_or_else(|| invalid("Missing channel TX."))?;
                    if tx.queued_codewords() == 0 {
                        self.summary.phase = ChannelPhase::InterleaverDrain;
                        continue;
                    }
                    if self.summary.completion_symbols >= MAX_COMPLETION_SYMBOLS {
                        return Err(invalid(
                            "Queued payload completion exceeded the work bound.",
                        ));
                    }
                    let transmitted = tx.transmit()?;
                    self.transmitted.placed(
                        &transmitted,
                        tx,
                        self.summary.generated_payloads - tx.queued_codewords() as u64,
                        usize::from(self.settings.transmission.time_interleaver_depth),
                        self.target,
                    );
                    let grid = self
                        .grid
                        .ok_or_else(|| invalid("Missing channel cell grid."))?;
                    observation::observe_transmit(
                        &transmitted,
                        grid,
                        &self.link.context(RunPhase::Drain),
                        probe,
                        observer,
                    )?;
                    let step = self.exchange(
                        &transmitted.channel,
                        ChannelPhase::Completion,
                        probe,
                        observer,
                    )?;
                    return Ok(Some(step));
                }
                ChannelPhase::InterleaverDrain => {
                    let tx = self
                        .transmitter
                        .as_mut()
                        .ok_or_else(|| invalid("Missing channel TX."))?;
                    if let Some(transmitted) = tx.drain()? {
                        let step = self.exchange(
                            &transmitted,
                            ChannelPhase::InterleaverDrain,
                            probe,
                            observer,
                        )?;
                        return Ok(Some(step));
                    }
                    self.summary.waveform_tail_samples = self.link.finish(probe, observer)?;
                    self.summary.channel_filter_tail_samples = self.link.filter_tail_samples();
                    self.summary.total_transmitted_samples += (self.summary.waveform_tail_samples
                        + self.summary.channel_filter_tail_samples)
                        as u64;
                    if self.summary.pending_payload_bits != 0
                        || self.summary.generated_payloads != self.summary.recovered_payloads
                        || self.source.position() != self.summary.comparison.bits_tested
                    {
                        return Err(invalid(
                            "Channel ended without complete generated-payload recovery.",
                        ));
                    }
                    if let Some(window) = &mut self.summary.window {
                        window.finalize(self.summary.timing);
                    }
                    self.summary.phase = ChannelPhase::Finished;
                    log::info!(
                        "channel-finished source-symbols={} compared-bits={} payload-bit-errors={}",
                        self.summary.observation_symbols,
                        self.summary.comparison.bits_tested,
                        self.summary.comparison.bit_errors
                    );
                    return Ok(Some(ChannelStep {
                        phase: ChannelPhase::Finished,
                        channel_symbol_index: None,
                        source_symbol_index: None,
                        recovered: Vec::new(),
                    }));
                }
                ChannelPhase::Finished => return Ok(None),
                ChannelPhase::Failed => return Err(invalid("Channel session is closed.")),
            }
        }
    }

    fn acquire(
        &mut self,
        probe: &mut TestPointProbe,
        observer: &mut impl ProbeObserver,
    ) -> Result<ChannelStep, SimulationError> {
        if self.next_symbol >= MAX_ACQUISITION_SYMBOLS {
            return Err(SimulationError::new(
                "ReceiverNotReady",
                "PLC acquisition exceeded the frame budget.",
            ));
        }
        let index = self.next_symbol;
        let reduced = self.link.acquisition_cells(index);
        self.link.transfer_with_emission(
            index,
            &reduced,
            RunPhase::Warmup,
            probe,
            observer,
            || {
                Self::record_transferred_symbol(&mut self.summary, &mut self.next_symbol);
            },
        )?;
        if self.next_symbol.is_multiple_of(PLC_FRAME_SYMBOLS)
            && self.link.state().require_ready().is_ok()
        {
            let received = self.link.state().require_ready()?;
            self.grid = Some(CellProbeGrid {
                settings: received.interleaver_settings()?,
                origin_symbol: self.next_symbol,
                ncp_modulation: received.ncp_modulation(),
            });
            self.receiver = Some(PayloadReceiver::new(self.link.state(), self.next_symbol)?);
            if let Some(collector) = &mut self.constellation {
                collector.start(
                    received,
                    self.next_symbol,
                    self.summary.timing.complete_symbols,
                )?;
            }
            self.transmitter = Some(if let Some(loading) = &self.settings.data_bit_loading {
                PayloadTransmitter::with_profile(
                    &self.settings.transmission,
                    &self.settings.layout,
                    self.settings.ncp_modulation,
                    self.next_symbol,
                    loading,
                )?
            } else {
                PayloadTransmitter::new(
                    &self.settings.transmission,
                    &self.settings.layout,
                    self.settings.ncp_modulation,
                    self.next_symbol,
                )?
            });
            self.summary.window = Some(super::accounting::WindowTotals::new(
                super::accounting::ObservationWindow::new(self.next_symbol, self.summary.timing)?,
            ));
            self.summary.payload_origin_symbol = Some(self.next_symbol);
            self.summary.phase = ChannelPhase::Observation;
        }
        Ok(ChannelStep {
            phase: ChannelPhase::Acquisition,
            channel_symbol_index: Some(index),
            source_symbol_index: None,
            recovered: Vec::new(),
        })
    }

    fn exchange(
        &mut self,
        channel: &PayloadChannelSymbol,
        phase: ChannelPhase,
        probe: &mut TestPointProbe,
        observer: &mut impl ProbeObserver,
    ) -> Result<ChannelStep, SimulationError> {
        let interval = if phase == ChannelPhase::Observation {
            RunPhase::Observation
        } else {
            RunPhase::Drain
        };
        if let Some(playback) = &self.playback {
            let symbol = self.summary.observation_symbols;
            self.link
                .residual_transition(&playback.at(symbol), &playback.frames()[0].key.grid)?;
        }
        if phase == ChannelPhase::Observation {
            if let Some(epoch) = self
                .settings
                .impairment_timeline
                .get(self.next_impairment_epoch)
            {
                if epoch.first_observation_symbol == self.summary.observation_symbols {
                    self.link.transition(
                        &epoch.impairments,
                        self.settings.llr_variance,
                        self.settings.receiver_mode,
                    )?;
                    self.next_impairment_epoch += 1;
                }
            }
        }
        let received = self.link.transfer_with_emission(
            channel.channel_symbol_index,
            &channel.reduced,
            interval,
            probe,
            observer,
            || {
                self.transmitted.emitted(channel.channel_symbol_index);
                Self::record_transferred_symbol(&mut self.summary, &mut self.next_symbol);
            },
        )?;
        let rx = self
            .receiver
            .as_mut()
            .ok_or_else(|| invalid("Missing channel RX."))?;
        let decoded = rx.receive_with_variances(
            self.link.state(),
            received.symbol_index,
            &received.signals.reduced,
            self.link.variances(),
            self.settings.max_iterations,
        )?;
        let mut words = Vec::new();
        if let Some(source) = &decoded.decoded {
            if let Some(control) = &source.ncp {
                if let Some(window) = &mut self.summary.window {
                    if (window.coordinates.first_source_symbol
                        ..window.coordinates.end_source_symbol)
                        .contains(&source.source_symbol_index)
                    {
                        window.announced_starts_within += control
                            .messages
                            .iter()
                            .filter(|message| {
                                !message.zero_loaded
                                    && message.pointer
                                        != crate::transmission::ncp::message::NULL_POINTER
                            })
                            .count()
                            as u64;
                        window.incomplete_starts_within = window
                            .announced_starts_within
                            .saturating_sub(window.completed_starts_within);
                    }
                }
                self.summary.accepted_ncp_fields += 1;
                self.summary.ncp_ldpc_iterations += control
                    .block_iterations
                    .iter()
                    .map(|iterations| *iterations as u64)
                    .sum::<u64>();
            }
            for word in &source.recovered {
                let received_id = if self.target.is_some() {
                    self.transmitted
                        .recovered_identity(word.first_source_symbol, word.first_data_position)?
                } else {
                    word.receive_sequence
                };
                let length = super::execution::meaningful_bits(received_id + 1, self.target)
                    - super::execution::meaningful_bits(received_id, self.target);
                *self.summary.execution.recovered_bits.get_or_insert(0) += length;
                if received_id != self.summary.recovered_payloads {
                    return Err(invalid(
                        "Nonconsecutive source recovery; independent comparison stopped.",
                    ));
                }

                let comparison = self
                    .verifier
                    .compare(&word.decoded.bch.codeword[..BCH_INPUT_BITS])?;
                self.summary.recovered_payloads += 1;
                self.summary.payload_ldpc_failures += u64::from(!word.decoded.ldpc.success);
                self.summary.payload_bch_failures += u64::from(!word.decoded.bch.success);
                self.summary.payload_ldpc_iteration_sum += word.decoded.ldpc.iterations as u64;
                self.summary.payload_mean_ldpc_iterations = Some(
                    self.summary.payload_ldpc_iteration_sum as f64
                        / self.summary.recovered_payloads as f64,
                );
                self.summary.payload_ldpc_iterations[word.decoded.ldpc.iterations] += 1;
                self.summary.bch_corrected_bits += u64::from(word.decoded.bch.corrected_bits);
                if comparison.bit_errors > 0
                    || !word.decoded.ldpc.success
                    || !word.decoded.bch.success
                {
                    self.summary.payload_codeword_errors += 1;
                }
                let window = self
                    .summary
                    .window
                    .as_mut()
                    .ok_or_else(|| invalid("Missing observation window."))?;
                let placement = window
                    .coordinates
                    .classify(word.first_source_symbol, word.last_source_symbol)?;
                let fec_outcome = super::results::FecOutcome::from_decoder(
                    word.decoded.ldpc.success,
                    word.decoded.bch.success,
                    word.decoded.ldpc.hard_decision_changes,
                    word.decoded.bch.corrected_bits,
                );
                self.summary
                    .fec
                    .record(fec_outcome, comparison.bit_errors > 0);
                if placement == super::accounting::WordPlacement::Contained {
                    window.fec.record(fec_outcome, comparison.bit_errors > 0);
                }
                let during_drain = phase != ChannelPhase::Observation;
                window.record(
                    placement,
                    comparison.bits_tested,
                    comparison.bit_errors,
                    during_drain,
                );
                words.push(ChannelWordResult {
                    placement,
                    first_source_sample: word.first_source_symbol
                        * u64::from(self.summary.timing.symbol_period_samples),
                    end_source_sample: (word.last_source_symbol + 1)
                        * u64::from(self.summary.timing.symbol_period_samples),
                    recovered_during_drain: during_drain,
                    receive_sequence: word.receive_sequence,
                    first_source_symbol: word.first_source_symbol,
                    last_source_symbol: word.last_source_symbol,
                    comparison,
                    ldpc_success: word.decoded.ldpc.success,
                    ldpc_iterations: word.decoded.ldpc.iterations,
                    bch_success: word.decoded.bch.success,
                    bch_corrected_bits: word.decoded.bch.corrected_bits,
                    ldpc_hard_decision_changes: word.decoded.ldpc.hard_decision_changes,
                });
            }
            self.summary.comparison = self.verifier.totals().clone();
            if self.summary.comparison.bits_tested > 0 {
                self.summary.payload_ber = Some(
                    self.summary.comparison.bit_errors as f64
                        / self.summary.comparison.bits_tested as f64,
                );
            }
            self.summary.pending_payload_bits = source.pending_payload_bits;
            if let Some(error) = &source.error {
                return Err(error.clone());
            }
        } else {
            self.summary.rx_warmup_symbols += 1;
        }
        if let Some(collector) = &mut self.constellation {
            collector.observe(
                &received,
                &decoded,
                self.link.reference_bins.as_deref().unwrap_or(&[]),
            )?;
        }
        let grid = self
            .grid
            .ok_or_else(|| invalid("Missing channel cell grid."))?;
        observation::observe_receive(
            &decoded,
            grid,
            &self.link.context(interval),
            probe,
            observer,
        )?;
        Ok(ChannelStep {
            phase,
            channel_symbol_index: Some(channel.channel_symbol_index),
            source_symbol_index: decoded.source_symbol_index,
            recovered: words,
        })
    }

    fn record_transferred_symbol(summary: &mut ChannelSummary, next_symbol: &mut u64) {
        let phase_symbols = match summary.phase {
            ChannelPhase::Acquisition => &mut summary.acquisition_symbols,
            ChannelPhase::Observation => &mut summary.observation_symbols,
            ChannelPhase::Completion => &mut summary.completion_symbols,
            ChannelPhase::InterleaverDrain => &mut summary.interleaver_drain_symbols,
            ChannelPhase::Finished | ChannelPhase::Failed => return,
        };
        *phase_symbols += 1;
        *next_symbol += 1;
        summary.total_transmitted_samples += u64::from(summary.timing.symbol_period_samples);
    }
}
