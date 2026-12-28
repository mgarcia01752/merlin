/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 */
//! One Rust engine; source truth exists only in this independent observer branch.
use super::{
    request::preview, BatchReport, ExperimentConfig, ExperimentOptions, GrantReport,
    ProgressSnapshot, RunControl, RunFailure, RunStatus, StreamedGrantSummary,
};
use crate::{
    channel::{Channel, RxmerChannel},
    common::constants::{
        UPSTREAM_BATCH_REPORT_FORMAT, UPSTREAM_BATCH_REPORT_NOISE_GENERATOR,
        UPSTREAM_BATCH_REPORT_SCHEMA_VERSION,
    },
    error::limit,
    instruments::{
        receiver::ReceiverEstimateStore, ObservationStore, ReceiverObservationPolicy, Tap,
    },
    receiver::{DecodedWord, Receiver},
    resources::ResourcePlan,
    source::{Prbs15, PrbsVerifier},
    transmitter::Transmitter,
    types::{BitRange, Identity, SampleBlock},
    PhyResult,
};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

/// Runs a previously admissible frozen request through actual TX/channel/RX.
///
/// `run_id`/`generation` bind results; `control` is a shared cooperative handle.
/// Returns owned completed/partial science, including on cancellation/runtime
/// failure. Invalid aggregate admission or a busy control rejects before work.
pub fn run(
    config: &ExperimentConfig,
    options: &ExperimentOptions,
    run_id: u64,
    generation: u64,
    control: &RunControl,
) -> PhyResult<BatchReport> {
    run_observed(
        config,
        options,
        run_id,
        generation,
        control,
        ReceiverObservationPolicy::default(),
    )
}

/// Executes the existing frozen loop with explicit passive receiver observation budgets.
/// # Arguments
/// * `config`, `options` - Original admitted science and execution budgets.
/// * `run_id`, `generation`, `control` - Original association and cooperative lifecycle handle.
/// * `receiver_policy` - Optional aggregate frame/scalar retention, disabled by the public legacy run.
/// # Returns
/// Owned completed/partial science with actual retained estimates; no estimation replay.
/// # Errors
/// Preserves existing admission/control errors and rejects insufficient receiver storage before work.
pub(crate) fn run_observed(
    config: &ExperimentConfig,
    options: &ExperimentOptions,
    run_id: u64,
    generation: u64,
    control: &RunControl,
    receiver_policy: ReceiverObservationPolicy,
) -> PhyResult<BatchReport> {
    receiver_policy.validate_mode(config.us_configuration.waveform().numerology())?;
    let planned = preview(config, options)?;
    Identity {
        run: run_id,
        generation,
        grant: config.us_configuration.grant().id,
    }
    .validate()?;
    let _lease = control.claim()?;
    let started = Instant::now();
    let timeout = Duration::from_millis(options.timeout_ms);
    let mut source = Prbs15::new(config.source_seed)?;
    let mut verifier = PrbsVerifier::new(config.source_seed)?;
    let scheduled_grants = planned.scheduled_grants()?;
    let retained_grants = planned.retained_grant_limit()?;
    let streaming = retained_grants < scheduled_grants;
    let mut totals = StreamedGrantSummary::new(retained_grants, planned.codewords);
    let mut report = BatchReport {
        execution: super::payload::initial_progress(options.execution_policy),
        format: UPSTREAM_BATCH_REPORT_FORMAT,
        schema_version: UPSTREAM_BATCH_REPORT_SCHEMA_VERSION,
        source_configuration_json: None,
        source_configuration_original: None,
        source_configuration_sha256: None,
        measurement_provenance_json: None,
        noise_generator: UPSTREAM_BATCH_REPORT_NOISE_GENERATOR,
        configuration: config.clone(),
        options: options.clone(),
        planned,
        status: RunStatus::Running,
        grants: Vec::new(),
        not_started_grants: Vec::new(),
        streamed_grants: None,
        generated_source_bits: 0,
        compared_source_bits: 0,
        unverified_source_bits: 0,
        bit_errors: 0,
        ber: None,
        reference_recovered: false,
        failure: None,
        elapsed_ms: 0,
        observations: ObservationStore::new(options.retained_points, &options.retained_taps)?,
    };
    report.observations.receiver_estimates = ReceiverEstimateStore::new(receiver_policy);
    report.observations.prepare_performance(
        config.us_configuration.waveform().numerology().fft_len(),
        config.receiver.iterations(),
    );
    publish(control, &report, &totals, None, run_id, started);
    let mut next_epoch =
        config.us_configuration.grant().epoch_sample - config.guards.leading as u64;
    let mut codecs = crate::grant::GrantCodecs::default();
    for ordinal in 0..scheduled_grants {
        // Both clocks use the same active-time origin, excluding every acknowledged pause.
        let deadline = if streaming {
            control.elapsed(started).saturating_add(timeout)
        } else {
            timeout
        };
        if let Some(status) = stop_status(control, started, deadline) {
            report.status = status;
            break;
        }
        let mut grant = config.us_configuration.grant().clone();
        grant.id += ordinal as u64;
        grant.first_frame += (ordinal * grant.frames) as u64;
        grant.epoch_sample = next_epoch + config.guards.leading as u64;
        let us = Arc::new(config.us_configuration.with_grant(grant)?);
        let identity = Identity {
            run: run_id,
            generation,
            grant: us.grant().id,
        };
        // Both ends know the admitted layout. The receiver never receives generated bits or TX decisions.
        let meaningful = report
            .planned
            .source_bits
            .saturating_sub(report.generated_source_bits)
            .min(report.planned.grant_plan.source_bits);
        let mut tx = Transmitter::with_source_limit(
            us.clone(),
            identity,
            &mut source,
            config.pre_eq.clone(),
            Some(meaningful),
            &mut codecs,
            config.receiver.iterations(),
        )?;
        tx.set_guards(config.guards)?;
        if let Some(updates) = &config.pre_eq_updates {
            tx.set_pre_eq_updates(updates.clone())?;
        }
        let source_range = tx.source_range();
        let mut outcome = GrantReport {
            transmitted_bits: 0,
            transport_padding_bits: 0,
            parity_bits: 0,
            grant_padding_bits: 0,
            recovered_bits: 0,
            coding_padding_bits: 0,
            other_overhead_bits: 0,
            transmitted_symbols: 0,
            transmitted_frames: 0,
            identity,
            generated_source: source_range,
            emitted_samples: 0,
            received_samples: 0,
            compared_bits: 0,
            unverified_source_bits: source_range.length(),
            planned_transmit_samples: if tx.plan().transmit {
                us.grant().frames * us.waveform().frame_symbols() * us.waveform().stride()
                    + us.waveform().rolloff()
                    + config.guards.leading
                    + config.guards.trailing
            } else {
                0
            },
            pending_transmit_samples: 0,
            unprocessed_codewords: tx.plan().codewords.len(),
            bit_errors: 0,
            words: Vec::new(),
            completed: false,
            missing_symbols: 0,
            matched_data_mer: Default::default(),
            matched_data_mer_value: crate::instruments::MerValue::Unavailable,
        };
        let mut channel = match &config.rxmer {
            Some(playback) if tx.plan().transmit => {
                RunChannel::Residual(Box::new(RxmerChannel::with_guards(
                    us.clone(),
                    playback.clone(),
                    identity,
                    config.channel.noise_seed,
                    config.guards,
                )?))
            }
            _ => RunChannel::Samples(Box::new(Channel::new(
                config.channel.clone(),
                identity,
                next_epoch,
            )?)),
        };
        let channel_support = if tx.plan().transmit {
            us.grant().frames * us.waveform().frame_symbols() * us.waveform().stride()
                + us.waveform().rolloff()
                + config.channel.extra_samples()?
                + config.guards.leading
                + config.guards.trailing
        } else {
            0
        };
        let mut receiver = Receiver::for_observation(
            us.clone(),
            identity,
            config.receiver.clone(),
            next_epoch,
            next_epoch + channel_support as u64,
        )?;
        receiver.set_meaningful_bits(meaningful)?;
        receiver.replace_estimate_store(report.observations.receiver_estimates.take());
        let resources = ResourcePlan::new(&us)?;
        let mut observed_frames = 0;
        report.generated_source_bits += source_range.length();
        let mut terminal = None;
        let processing = (|| -> PhyResult<()> {
            loop {
                if let Some(status) = stop_status(control, started, deadline) {
                    terminal = Some(status);
                    break;
                }
                let Some(frame) = tx.next_frame()? else {
                    break;
                };
                report.observations.record_grid(
                    Tap::TxGrid,
                    identity,
                    frame.frame,
                    &frame.grid,
                    None,
                    &resources,
                );
                report.observations.record_grid(
                    Tap::TxPreEq,
                    identity,
                    frame.frame,
                    &frame.corrected_grid,
                    Some(&frame.grid),
                    &resources,
                );
                report.observations.record_samples(
                    Tap::TxUseful,
                    &SampleBlock {
                        identity,
                        start: frame.useful_origin,
                        samples: frame.useful.clone(),
                    },
                );
                let frame_index = (frame.frame - us.grant().first_frame) as usize;
                let coverage = super::payload::symbol_coverage(
                    &resources,
                    tx.plan(),
                    meaningful,
                    frame_index,
                    us.waveform().frame_symbols(),
                );
                let quantum = options
                    .chunk_samples
                    .min(1_048_576 / config.channel.taps.len());
                for (part_index, samples) in frame.block.samples.chunks(quantum).enumerate() {
                    if let Some(status) = stop_status(control, started, deadline) {
                        terminal = Some(status);
                        break;
                    }
                    let block = SampleBlock {
                        identity,
                        start: frame.block.start + (part_index * quantum) as u64,
                        samples: samples.to_vec(),
                    };
                    let received = channel.push(&block)?;
                    outcome.received_samples += received.samples.len();
                    report.observations.record_samples(Tap::TxOutput, &block);
                    report
                        .observations
                        .record_samples(Tap::ChannelInput, &block);
                    report
                        .observations
                        .record_samples(Tap::ChannelOutput, &received);
                    report.observations.record_samples(Tap::RxInput, &received);
                    outcome.emitted_samples += samples.len();
                    super::payload::record_emission(
                        &mut outcome,
                        frame_index,
                        &coverage,
                        config.guards.leading,
                        us.waveform().stride(),
                    );
                    let batch = receiver.push_with_codecs(&received, &mut codecs, &mut || {
                        stop_status(control, started, deadline).is_some()
                    })?;
                    compare_words(
                        batch.words,
                        source_range,
                        &mut verifier,
                        &mut outcome,
                        &mut report.observations.performance,
                    )?;
                    let complete_frame = receiver.frames() > observed_frames;
                    if complete_frame || batch.interrupted {
                        // A chunk belongs to one TX frame. A cooperative stop inside decode_frame
                        // commits its equalized cell prefix without incrementing the frame count.
                        let received_index = receiver.frames() - usize::from(complete_frame);
                        let frame_id = us.grant().first_frame + received_index as u64;
                        super::frame_observation::record(
                            &mut report.observations,
                            &mut outcome.matched_data_mer,
                            &receiver,
                            &frame,
                            frame_id,
                            &resources,
                            complete_frame,
                        )?;
                        observed_frames = receiver.frames();
                    }
                    if batch.interrupted {
                        terminal = stop_status(control, started, deadline);
                    }
                    publish(control, &report, &totals, Some(&outcome), run_id, started);
                    if terminal.is_some() {
                        break;
                    }
                }
                if terminal.is_some() {
                    break;
                }
            }
            if terminal.is_none() {
                let tail = channel.finish()?;
                outcome.received_samples += tail.samples.len();
                if !tail.samples.is_empty() {
                    report
                        .observations
                        .record_samples(Tap::ChannelOutput, &tail);
                    report.observations.record_samples(Tap::RxInput, &tail);
                    let batch = receiver.push_with_codecs(&tail, &mut codecs, &mut || {
                        stop_status(control, started, deadline).is_some()
                    })?;
                    compare_words(
                        batch.words,
                        source_range,
                        &mut verifier,
                        &mut outcome,
                        &mut report.observations.performance,
                    )?;
                    if batch.interrupted {
                        terminal = stop_status(control, started, deadline);
                    }
                }
            }
            if terminal.is_none() {
                compare_words(
                    receiver.finish()?,
                    source_range,
                    &mut verifier,
                    &mut outcome,
                    &mut report.observations.performance,
                )?;
                outcome.completed = true;
            }
            Ok(())
        })();
        report.observations.receiver_estimates = receiver.replace_estimate_store(None);
        outcome.unverified_source_bits = source_range.length() - outcome.compared_bits;
        outcome.pending_transmit_samples =
            outcome.planned_transmit_samples - outcome.emitted_samples;
        outcome.unprocessed_codewords = tx.plan().codewords.len() - outcome.words.len();
        outcome.missing_symbols = receiver.missing_symbols();
        outcome.matched_data_mer_value = outcome.matched_data_mer.value();
        report.compared_source_bits += outcome.compared_bits;
        report.bit_errors += outcome.bit_errors;
        next_epoch = next_epoch
            .checked_add(outcome.received_samples as u64)
            .ok_or_else(|| limit("run.epoch"))?;
        report.execution = super::payload::with_grant(report.execution, &outcome);
        totals.record(&outcome)?;
        if ordinal < retained_grants {
            report.grants.push(outcome);
        }
        if let Err(error) = processing {
            report.status = RunStatus::Failed;
            let (category, field) = match &error {
                crate::PhyError::InvalidInput { field } => ("InvalidInput", Some(*field)),
                crate::PhyError::Unsupported { field } => ("UnsupportedCapability", Some(*field)),
                crate::PhyError::ResourceLimit { field } => ("ResourceLimit", Some(*field)),
                crate::PhyError::Association { field } => ("Association", Some(*field)),
                crate::PhyError::Codec { .. } => ("Codec", None),
            };
            report.failure = Some(RunFailure {
                diagnostic: error.to_string(),
                category,
                field,
            });
            break;
        }
        if let Some(status) = terminal {
            report.status = status;
            break;
        }
        publish(control, &report, &totals, None, run_id, started);
    }
    if report.status == RunStatus::Running {
        report.status = RunStatus::Completed;
    }
    totals.not_started_grants = scheduled_grants - totals.started_grants;
    if totals.not_started_grants > 0 {
        let first = config.us_configuration.grant().id + totals.started_grants as u64;
        totals.first_not_started_grant = Some(first);
        let retained_ids = totals.not_started_grants.min(retained_grants) as u64;
        report
            .not_started_grants
            .extend(first..first + retained_ids);
    }
    if streaming {
        report.streamed_grants = Some(totals);
    }
    report.unverified_source_bits = report.generated_source_bits - report.compared_source_bits;
    report.ber = if report.compared_source_bits == 0 {
        None
    } else {
        Some(report.bit_errors as f64 / report.compared_source_bits as f64)
    };
    report.reference_recovered = report.status == RunStatus::Completed
        && report.generated_source_bits == report.planned.source_bits
        && report.generated_source_bits > 0
        && report.compared_source_bits == report.generated_source_bits
        && report.bit_errors == 0
        && totals.completed_grants == scheduled_grants
        && totals.missing_symbols == 0
        && totals.fec.pending_words == 0
        && totals.fec.nonconverged_words == 0
        && totals.fec.parity_invalid_words == 0
        && totals.fec.shortening_invalid_words == 0
        && totals.fec.fill_invalid_words == 0;
    report.elapsed_ms = control
        .elapsed(started)
        .as_millis()
        .min(u128::from(u64::MAX)) as u64;
    publish(control, &report, &totals, None, run_id, started);
    Ok(report)
}

fn compare_words(
    words: Vec<DecodedWord>,
    range: BitRange,
    verifier: &mut PrbsVerifier,
    outcome: &mut GrantReport,
    performance: &mut crate::instruments::iuc_performance::PerformanceStore,
) -> PhyResult<()> {
    outcome.recovered_bits += words.iter().map(|word| word.payload.len()).sum::<usize>();
    for word in words {
        if word.payload_offset != outcome.compared_bits {
            return Err(crate::PhyError::Association {
                field: "source_ledger.coverage",
            });
        }
        let comparison =
            verifier.compare(range.start() + word.payload_offset as u64, &word.payload)?;
        outcome.compared_bits += word.payload.len();
        outcome.bit_errors += comparison.bit_errors;
        performance.observe_word(&word, comparison.bit_errors);
        outcome.words.push(word);
    }
    Ok(())
}

fn stop_status(control: &RunControl, started: Instant, deadline: Duration) -> Option<RunStatus> {
    control.checkpoint();
    if control.is_cancelled() {
        Some(RunStatus::Cancelled)
    } else if control.elapsed(started) >= deadline {
        Some(RunStatus::TimeLimit)
    } else {
        None
    }
}

fn publish(
    control: &RunControl,
    report: &BatchReport,
    totals: &StreamedGrantSummary,
    current: Option<&GrantReport>,
    run_id: u64,
    started: Instant,
) {
    control.publish(ProgressSnapshot {
        execution: current.map_or(report.execution, |grant| {
            super::payload::with_grant(report.execution, grant)
        }),
        status: report.status,
        run: Some(run_id),
        completed_grants: totals.completed_grants,
        emitted_samples: totals.emitted_samples + current.map_or(0, |grant| grant.emitted_samples),
        compared_bits: report.compared_source_bits + current.map_or(0, |grant| grant.compared_bits),
        elapsed_ms: control
            .elapsed(started)
            .as_millis()
            .min(u128::from(u64::MAX)) as u64,
    });
}

// Dispatch retains one scientific owner per model; RX sees only returned samples.
/// Selects sample-domain propagation or the admitted RxMER residual impairment model.
enum RunChannel {
    Samples(Box<Channel>),
    Residual(Box<RxmerChannel>),
}
impl RunChannel {
    fn push(&mut self, block: &SampleBlock) -> PhyResult<SampleBlock> {
        match self {
            Self::Samples(model) => model.push(block),
            Self::Residual(model) => model.push(block),
        }
    }
    fn finish(&mut self) -> PhyResult<SampleBlock> {
        match self {
            Self::Samples(model) => model.finish(),
            Self::Residual(model) => model.finish(),
        }
    }
}
