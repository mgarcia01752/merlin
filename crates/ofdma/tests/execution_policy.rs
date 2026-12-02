/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Meaningful PRBS prefix through scheduling, real symbols, decoding and independent comparison.
use docsis_ofdma::api::{
    ApiError, BasicOfdmaConfiguration, ExperimentOptions, PhyError, RunControl, RunStatus,
    Simulation,
};
use merlin_api::ExecutionPolicy;

const WORKBENCH_50: &[u8] =
    include_bytes!("../../../examples/workbench/upstream/ideal-50khz/configuration.json");
const CANONICAL_25: &[u8] = include_bytes!("../../../examples/cli/upstream/us-25khz.json");
const CANONICAL_50: &[u8] = include_bytes!("../../../examples/cli/upstream/us-50khz.json");
const MIXED_50: &[u8] =
    include_bytes!("../../../docs/development/features/simplified-ofdma/vectors/mixed-50khz.json");
const ACTUAL_MAP: &[u8] =
    include_bytes!("../../../examples/cli/upstream/us-controls-inspection.json");
const ONE_MIB_BITS: u64 = 8 * 1024 * 1024;
const ETHERNET_PAYLOAD_BITS: u64 = 1500 * 8;

fn synthetic(bytes: &[u8]) -> Simulation {
    let mut session = Simulation::new(ExperimentOptions::default()).unwrap();
    session.configure_json(bytes).unwrap();
    session
}

fn exact(session: &mut Simulation, bits: u64) {
    let target = ExecutionPolicy::Payload {
        requested_bits: bits,
    };
    let preview = session.execution_plan(target).unwrap();
    session.set_execution_policy(target).unwrap();
    let control = RunControl::new();
    let report = session.run_with_control(&control).unwrap();
    assert_eq!(report.status, RunStatus::Completed);
    assert_eq!(report.planned.execution, preview);
    // 102.4 MHz means a 625/64 nanosecond sample. Include only TX waveform support.
    let tx_ns = ((report.planned.scheduled_samples as u64) * 625).div_ceil(64);
    assert_eq!(preview.duration_ns, Some(tx_ns));
    assert_eq!(report.execution, control.progress().execution);
    assert_eq!(report.execution.requested_bits, Some(bits));
    assert_eq!(report.execution.generated_bits, Some(bits));
    assert_eq!(report.execution.transmitted_bits, Some(bits));
    assert_eq!(report.execution.recovered_bits, Some(bits));
    assert_eq!(report.execution.compared_bits, Some(bits));
    assert_eq!(report.execution.error_bits, Some(0));
    assert_eq!(report.execution.untransmitted_bits, Some(0));
    assert_eq!(report.execution.codewords, Some(preview.codewords));
    assert_eq!(report.execution.symbols, preview.symbols);
    assert_eq!(report.execution.frames, preview.frames);
    assert_eq!(report.execution.grants, preview.grants);
    assert_eq!(
        report.execution.coding_padding_bits,
        preview.coding_padding_bits
    );
    let grid_bits = report.grants.len() * report.planned.grant_plan.capacity_bits;
    assert_eq!(
        bits + report.execution.other_overhead_bits.unwrap() + preview.coding_padding_bits.unwrap(),
        grid_bits as u64
    );
    assert!(report.reference_recovered);
    assert_eq!(report.ber, Some(0.0));
    assert_eq!(
        report.verification().unwrap().planned_source_bits as u64,
        bits
    );
    let mut padding = 0;
    let mut recovered = 0;
    for grant in &report.grants {
        assert_eq!(
            grant.transport_padding_bits + grant.parity_bits + grant.grant_padding_bits,
            grant.other_overhead_bits
        );
        assert_eq!(
            grant.grant_padding_bits,
            report.planned.grant_plan.grant_pad_bits
        );
        assert_eq!(
            grant.parity_bits,
            report
                .planned
                .grant_plan
                .codewords
                .iter()
                .map(|word| word.transmitted_bits - word.information_bits)
                .sum::<usize>()
        );
        assert_eq!(grant.generated_source.start(), recovered);
        for word in &grant.words {
            let end = word.payload.len() + word.transport_padding_bits;
            assert!(word.decoded.information_bits[word.payload.len()..end]
                .iter()
                .all(|decision| *decision == 0));
            assert!(word.decoded.information_bits[end..]
                .iter()
                .all(|decision| *decision == 1));
            padding += word.transport_padding_bits as u64;
            recovered += word.payload.len() as u64;
        }
    }
    assert_eq!(recovered, bits);
    assert_eq!(preview.transport_padding_bits, Some(padding));
    assert_eq!(preview.capacity_bits, bits + padding);
}

#[test]
fn small_nonbyte_mtu_and_multiple_grants_exercise_both_numerologies() {
    for bytes in [CANONICAL_25, CANONICAL_50] {
        let mut session = synthetic(bytes);
        let before = session.execution_plan(ExecutionPolicy::Allocation).unwrap();
        let base = session.preview().unwrap().grant_plan.source_bits as u64;
        for bits in [1, 7, 8, ETHERNET_PAYLOAD_BITS, base, base + 1] {
            exact(&mut session, bits);
        }
        session
            .set_execution_policy(ExecutionPolicy::Allocation)
            .unwrap();
        assert_eq!(session.preview().unwrap().execution, before);
    }
}

#[test]
fn mixed_profile_word_crossing_and_oversize_or_zero_reject_without_session_changes() {
    let basic = BasicOfdmaConfiguration::from_json(MIXED_50).unwrap();
    let mut session = Simulation::new(ExperimentOptions::default()).unwrap();
    session.configure_basic(basic).unwrap();
    let grant = session.preview().unwrap().grant_plan;
    assert!(grant.codewords.len() > 1);
    exact(&mut session, grant.codewords[0].information_bits as u64 + 1);
    let before = session.options().clone();
    for bits in [0, ONE_MIB_BITS, u64::MAX] {
        let policy = ExecutionPolicy::Payload {
            requested_bits: bits,
        };
        let err = session.execution_plan(policy).unwrap_err();
        if bits == 0 {
            assert!(matches!(
                err,
                ApiError::Domain(PhyError::InvalidInput {
                    field: "experiment.requested_bits"
                })
            ));
        } else {
            assert!(matches!(
                err,
                ApiError::Domain(PhyError::ResourceLimit { .. })
            ));
        }
        assert!(session.set_execution_policy(policy).is_err());
        assert_eq!(session.options(), &before);
    }
}

#[test]
fn million_bit_workbench_payload_uses_bounded_synthetic_grants() {
    // Regression input from the desktop, an exact decimal megabit (125,000 bytes).
    const REQUESTED_BITS: u64 = 1_000_000;
    // This test measures bit recovery. Allow for unoptimized builds on shared CI workers.
    const RECOVERY_TIMEOUT_MS: u64 = 180_000;
    let mut session = synthetic(WORKBENCH_50);
    let mut options = session.options().clone();
    options.timeout_ms = RECOVERY_TIMEOUT_MS;
    session.set_options(options).unwrap();
    let one_grant = session.preview().unwrap();
    let bits_per_grant = one_grant.grant_plan.source_bits as u64;
    let required_grants = REQUESTED_BITS.div_ceil(bits_per_grant);
    let policy = ExecutionPolicy::Payload {
        requested_bits: REQUESTED_BITS,
    };
    let plan = session.execution_plan(policy).unwrap();
    assert_eq!(plan.grants, Some(required_grants));
    assert_eq!(plan.capacity_bits, required_grants * bits_per_grant);
    assert_eq!(
        session.options().execution_policy,
        ExecutionPolicy::Allocation
    );

    // The explicit allocation before this change still rejects the same manual count.
    let mut manual = session.options().clone();
    manual.grants = required_grants as usize;
    assert!(manual.validate().is_err());

    session.set_execution_policy(policy).unwrap();
    let bound = session.batch_report_retained_bound().unwrap();
    let report = session
        .run_with_control_bounded(&RunControl::new(), bound)
        .unwrap();
    let actual = report.retained_footprint().unwrap();
    assert!(actual.payload_bytes <= bound.payload_bytes);
    assert!(actual.ordered_entries <= bound.ordered_entries);
    assert!(actual.shared_roots <= bound.shared_roots);
    assert_eq!(report.status, RunStatus::Completed);
    assert_eq!(report.planned.execution, plan);
    assert_eq!(report.execution.grants, Some(required_grants));
    assert_eq!(report.execution.generated_bits, Some(REQUESTED_BITS));
    assert_eq!(report.execution.transmitted_bits, Some(REQUESTED_BITS));
    assert_eq!(report.execution.recovered_bits, Some(REQUESTED_BITS));
    assert_eq!(report.execution.compared_bits, Some(REQUESTED_BITS));
    assert_eq!(report.execution.untransmitted_bits, Some(0));
    assert_eq!(report.execution.error_bits, Some(0));
    assert!(report.reference_recovered);
    println!("million-bit schedule: {required_grants} grants, {} received samples, {} codewords, retained {actual:?} / {bound:?}", report.planned.received_samples, plan.codewords);
}

#[test]
fn synthetic_payload_respects_the_callers_exact_received_sample_budget() {
    let mut session = synthetic(WORKBENCH_50);
    let single = session.preview().unwrap();
    let capacity_bits = single.grant_plan.source_bits as u64;
    let mut options = session.options().clone();
    // The user's explicit resource budget allows exactly one grant with this channel and guards.
    options.maximum_samples = single.received_samples;
    session.set_options(options).unwrap();
    let accepted = ExecutionPolicy::Payload {
        requested_bits: capacity_bits,
    };
    session.set_execution_policy(accepted).unwrap();
    let needs_next_grant = ExecutionPolicy::Payload {
        requested_bits: capacity_bits + 1,
    };
    for error in [
        session.execution_plan(needs_next_grant).unwrap_err(),
        session.set_execution_policy(needs_next_grant).unwrap_err(),
    ] {
        assert!(matches!(
            error,
            ApiError::Domain(PhyError::ResourceLimit {
                field: "experiment.samples"
            })
        ));
    }
    assert_eq!(session.options().execution_policy, accepted);
    assert_eq!(
        session.preview().unwrap().received_samples,
        single.received_samples
    );
}

#[test]
fn represented_external_map_cannot_be_repeated_by_a_payload_request() {
    let mut session = synthetic(CANONICAL_50);
    let policy = ExecutionPolicy::Payload { requested_bits: 1 };
    session.set_execution_policy(policy).unwrap();
    let before = session.execution_plan(policy).unwrap();
    let err = session.configure_json(ACTUAL_MAP).unwrap_err();
    assert_eq!(err.code(), "UnsupportedCapability");
    assert_eq!(session.execution_plan(policy).unwrap(), before);
    assert_eq!(
        session.document().unwrap().original_bytes(),
        Some(CANONICAL_50)
    );
}

#[test]
fn input_relocation_preserves_the_independent_policy_and_its_real_seed_prefix() {
    let mut session = synthetic(CANONICAL_25);
    let requested = ExecutionPolicy::Payload { requested_bits: 8 };
    session.set_execution_policy(requested).unwrap();
    session.configure_json(CANONICAL_50).unwrap();
    let actual = session.run().unwrap();
    assert_eq!(actual.options.execution_policy, requested);
    // The example seed is one, LSB first. Short, independently known recurrence prefix.
    assert_eq!(actual.grants[0].words[0].payload, [1, 0, 0, 0, 0, 0, 0, 0]);
    session
        .configure_basic(BasicOfdmaConfiguration::from_json(MIXED_50).unwrap())
        .unwrap();
    assert_eq!(session.options().execution_policy, requested);
}

#[test]
fn before_first_grant_cancel_keeps_requested_and_zero_actual_coverage() {
    let mut session = synthetic(CANONICAL_50);
    session
        .set_execution_policy(ExecutionPolicy::Payload {
            requested_bits: ETHERNET_PAYLOAD_BITS,
        })
        .unwrap();
    let control = RunControl::new();
    control.cancel();
    let report = session.run_with_control(&control).unwrap();
    assert_eq!(report.status, RunStatus::Cancelled);
    assert_eq!(report.execution.generated_bits, Some(0));
    assert_eq!(report.execution.transmitted_bits, Some(0));
    assert_eq!(report.execution.compared_bits, Some(0));
    assert_eq!(
        report.execution.untransmitted_bits,
        Some(ETHERNET_PAYLOAD_BITS)
    );
    assert_eq!(report.ber, None);
}

#[test]
fn pausing_a_fixed_target_retains_its_admitted_prefix_and_resumes_exactly() {
    use std::{
        thread,
        time::{Duration, Instant},
    };
    const ACKNOWLEDGEMENT_TIMEOUT: Duration = Duration::from_secs(10);
    let mut session = synthetic(CANONICAL_25);
    let policy = ExecutionPolicy::Payload { requested_bits: 7 };
    session.set_execution_policy(policy).unwrap();
    let control = RunControl::new();
    control.pause();
    let worker_control = control.clone();
    let worker = thread::spawn(move || session.run_with_control(&worker_control).unwrap());
    let deadline = Instant::now() + ACKNOWLEDGEMENT_TIMEOUT;
    while control.progress().status != RunStatus::Paused {
        assert!(
            Instant::now() < deadline,
            "No upstream pause acknowledgement"
        );
        thread::yield_now();
    }
    let paused = control.progress();
    assert_eq!(paused.execution.requested_bits, policy.requested_bits());
    assert_eq!(paused.execution.transmitted_bits, Some(0));
    assert_eq!(paused.execution.compared_bits, Some(0));
    control.resume();
    let report = worker.join().unwrap();
    assert_eq!(report.status, RunStatus::Completed);
    assert_eq!(report.execution.compared_bits, policy.requested_bits());
    assert_eq!(report.execution.error_bits, Some(0));
}
