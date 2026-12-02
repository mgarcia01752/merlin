/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent checks of original physical coordinates, received observations and decoder accounting.
use docsis_ofdma::{api::*, resources::ResourcePlan, source::Prbs15, transmitter::Transmitter};
use merlin_api::ExecutionPolicy;
use std::sync::Arc;

const UNIFORM_50: &[u8] = include_bytes!("../../../examples/cli/upstream/us-50khz.json");
const MIXED_50: &[u8] = include_bytes!("../../../examples/cli/upstream/basic-mixed-50khz.json");
const MIXED_25: &[u8] = include_bytes!("../../../examples/cli/upstream/basic-mixed-25khz.json");
const FIRST_UNIFORM_CARRIER: usize = 128;
const FRACTIONAL_DB_TOLERANCE: f64 = 1e-10;
const NOISE_VARIANCE: f64 = 1e-4;

fn uniform() -> Simulation {
    let mut simulation = Simulation::new(Default::default()).unwrap();
    simulation.configure_json(UNIFORM_50).unwrap();
    simulation
}

#[test]
fn mixed_25_and_50_khz_runs_preserve_physical_holes_pilots_and_group_boundaries() {
    // Edges and loading were authored in the example's RF document, independently of Rust projection.
    for (input, spacing, first, gap, next_group, unused) in [
        (MIXED_50, 50_000, 74, 154, 170, 370),
        (MIXED_25, 25_000, 148, 308, 340, 740),
    ] {
        let basic = BasicOfdmaConfiguration::from_json(input).unwrap();
        let mut simulation = Simulation::new(basic.options().clone()).unwrap();
        simulation.configure_basic(basic).unwrap();
        let report = simulation.run().unwrap();
        let view = report.iuc_performance(0, 0).unwrap();
        assert!(report.has_iuc_performance());
        assert_eq!(view.status, RunStatus::Completed);
        assert_eq!(view.run_id, report.grants[0].identity.run);
        assert_eq!(
            view.configuration_generation,
            report.grants[0].identity.generation
        );
        assert_eq!(view.first_grant_id, report.grants[0].identity.grant);
        assert_eq!(view.iuc, 5);
        assert_eq!(view.upstream_channel_id, Some(1));
        assert_eq!(view.spacing_hz, spacing);
        assert_eq!(view.fft_bins, view.carriers.len());
        let edge = &view.carriers[first];
        assert_eq!(edge.carrier, first);
        assert_eq!(edge.frequency_hz, Some(58_000_000));
        assert_eq!(edge.role_first_symbol, PilotPatternRole::KnownPilot);
        assert_eq!(edge.group_index, Some(0));
        assert_eq!(edge.loading, Some(4));
        // Six-symbol pattern: two known pilots are excluded; two data plus two complementary remain.
        let frames = report.execution.frames.unwrap() as usize;
        assert_eq!(edge.data_pairs, 2 * frames);
        assert_eq!(edge.complementary_pairs, 2 * frames);
        assert_eq!(view.carriers[gap].allocation, IucAllocation::Excluded);
        assert_eq!(view.carriers[gap].mer_state, IucMerState::NoObservations);
        assert_eq!(view.carriers[unused].allocation, IucAllocation::Unused);
        assert_eq!(view.carriers[next_group].group_index, Some(1));
        assert_eq!(view.carriers[next_group].loading, Some(6));
        assert_eq!(view.carriers[next_group].frequency_hz, Some(62_800_000));
        assert_eq!(view.verification.bit_errors, 0);
        assert_eq!(view.verification.ber, Some(0.0));
        assert!(view.verification.reference_recovered);
        assert_eq!(view.fec.total_cw, view.fec.clean_cw);
        assert_eq!(
            view.fec.total_cw,
            report.fec_summary().unwrap().completed_words
        );
        assert!(view.rxmer_reference.is_none());
        assert!(report.iuc_performance(view.fft_bins, 1).is_err());
        assert!(report.iuc_performance(1, usize::MAX).is_err());
        let window = report.iuc_performance(next_group, 1).unwrap();
        assert_eq!(window.fec, view.fec);
        assert_eq!(window.carriers.len(), 1);
        assert_eq!(window.carriers[0].carrier, next_group);
    }
}

#[test]
fn uniform_iuc_thirteen_nonbyte_source_and_prior_run_stay_associated() {
    const MEANINGFUL_BITS: u64 = 13;
    let mut simulation = uniform();
    let old = simulation.run().unwrap();
    let mut document = ConfigurationDocument::from_json(UNIFORM_50).unwrap();
    document.simulation.selected_iuc = 13;
    simulation.configure_document(document).unwrap();
    simulation
        .set_execution_policy(ExecutionPolicy::Payload {
            requested_bits: MEANINGFUL_BITS,
        })
        .unwrap();
    let new = simulation.run().unwrap();
    let view = new.iuc_performance(FIRST_UNIFORM_CARRIER, 1).unwrap();
    assert_eq!(view.iuc, 13);
    assert_eq!(view.carriers[0].loading, Some(2));
    assert_eq!(view.transmitted_source_bits, Some(MEANINGFUL_BITS));
    assert_eq!(
        view.verification.compared_source_bits,
        MEANINGFUL_BITS as usize
    );
    assert_eq!(view.verification.bit_errors, 0);
    assert_eq!(view.status, RunStatus::Completed);
    let previous = old.iuc_performance(FIRST_UNIFORM_CARRIER, 1).unwrap();
    assert_eq!(previous.iuc, 5);
    assert_eq!(previous.carriers[0].loading, Some(4));
    assert_ne!(previous.run_id, view.run_id);
    assert_ne!(
        previous.configuration_generation,
        view.configuration_generation
    );
}

#[test]
fn awgn_and_frequency_selective_channel_match_individually_indexed_complex_pairs() {
    let mut simulation = uniform();
    let mut config = simulation.configuration().unwrap().clone();
    config.channel.noise_variance = NOISE_VARIANCE;
    // A delayed secondary impulse gives this waveform a nonconstant frequency response.
    config.channel.taps = vec![
        Iq { re: 1.0, im: 0.0 },
        Iq::default(),
        Iq { re: 0.0, im: 0.25 },
    ];
    simulation.configure(config.clone()).unwrap();
    let report = simulation.run().unwrap();
    let view = report.iuc_performance(0, 0).unwrap();
    let grant = &report.grants[0];
    let mut tx = Transmitter::new(
        Arc::new(config.us_configuration.clone()),
        grant.identity,
        &mut Prbs15::new(config.source_seed).unwrap(),
        config.pre_eq,
    )
    .unwrap();
    let mut frames = Vec::new();
    while let Some(frame) = tx.next_frame().unwrap() {
        frames.push(frame.reference_grid);
    }
    let plan = ResourcePlan::new(&config.us_configuration).unwrap();
    let points = report
        .qam(Tap::RxEqualized, None, MAX_QAM_QUERY_POINTS)
        .unwrap()
        .points;
    assert_eq!(points.len(), grant.matched_data_mer.pairs);
    let mut expected = vec![(0_usize, 0.0, 0.0); view.fft_bins];
    let first_frame = config.us_configuration.grant().first_frame;
    for point in points {
        assert_eq!(point.identity, grant.identity);
        let cell = plan
            .visits
            .iter()
            .find(|cell| cell.symbol == point.symbol && cell.carrier == point.carrier)
            .unwrap();
        let original = frames[(point.frame - first_frame) as usize]
            [point.symbol * view.fft_bins + point.carrier];
        let ideal_re = original.re / cell.gain;
        let ideal_im = original.im / cell.gain;
        let (pairs, signal, error) = &mut expected[point.carrier];
        *pairs += 1;
        *signal += ideal_re * ideal_re + ideal_im * ideal_im;
        *error += (point.value.re - ideal_re).powi(2) + (point.value.im - ideal_im).powi(2);
    }
    for (carrier, (pairs, signal, error)) in view.carriers.iter().zip(expected) {
        assert_eq!(carrier.data_pairs + carrier.complementary_pairs, pairs);
        if pairs != 0 {
            assert!(error > 0.0);
            assert!((carrier.reference_energy.unwrap() - signal).abs() < FRACTIONAL_DB_TOLERANCE);
            assert!((carrier.error_energy.unwrap() - error).abs() < FRACTIONAL_DB_TOLERANCE);
            let expected_db = 10.0 * (signal / error).log10();
            assert!((carrier.mer_db.unwrap() - expected_db).abs() < FRACTIONAL_DB_TOLERANCE);
        } else {
            assert_eq!(carrier.mer_db, None);
        }
    }
}

#[test]
fn decoder_only_failures_keep_actual_iterations_independent_source_and_no_fabricated_mer() {
    let mut simulation = uniform();
    let mut config = simulation.configuration().unwrap().clone();
    config.channel.taps = vec![Iq::default()];
    config.receiver = ReceiverConfig::new(
        Estimator::FrameFlatLs,
        config.receiver.variance(),
        config.receiver.power_floor(),
        2,
    )
    .unwrap();
    simulation.configure(config).unwrap();
    let mut options = simulation.options().clone();
    options.retained_points = 0;
    simulation.set_options(options).unwrap();
    let bound = simulation.batch_report_retained_bound().unwrap();
    let report = simulation
        .run_with_control_bounded(&RunControl::new(), bound)
        .unwrap();
    let view = report.iuc_performance(FIRST_UNIFORM_CARRIER, 1).unwrap();
    assert!(report.has_iuc_performance());
    assert_eq!(view.carriers[0].mer_state, IucMerState::TapDisabled);
    assert_eq!(view.carriers[0].mer_db, None);
    assert_eq!(view.status, RunStatus::Completed);
    assert!(view.fec.ufec > 0);
    let words = report
        .grants
        .iter()
        .flat_map(|grant| &grant.words)
        .collect::<Vec<_>>();
    assert_eq!(view.fec.total_cw, words.len());
    assert_eq!(
        view.fec.clean_cw + view.fec.ccw + view.fec.ufec,
        words.len()
    );
    for (iterations, count) in view.fec.iterations_histogram.iter().enumerate() {
        assert_eq!(
            *count,
            words
                .iter()
                .filter(|word| word.decoded.iterations == iterations)
                .count()
        );
    }
    assert_eq!(
        view.fec.at_iteration_limit,
        view.fec.iterations_histogram[view.fec.iteration_limit]
    );
    assert_eq!(
        view.fec.maximum_iterations,
        words.iter().map(|word| word.decoded.iterations).max()
    );
    assert_eq!(
        view.fec.mean_iterations,
        Some(words.iter().map(|w| w.decoded.iterations).sum::<usize>() as f64 / words.len() as f64)
    );
    assert!(view.verification.bit_errors > 0);
    assert_eq!(
        view.verification.ber,
        Some(view.verification.bit_errors as f64 / view.verification.compared_source_bits as f64)
    );
    // Seed-one first 19 chronological source bits from the independent PRBS15 vector.
    const EXPECTED_PREFIX: &[u8] = b"1000000000000001111";
    simulation
        .set_execution_policy(ExecutionPolicy::Payload {
            requested_bits: EXPECTED_PREFIX.len() as u64,
        })
        .unwrap();
    let shortened = simulation.run().unwrap();
    let comparison = shortened
        .iuc_performance(FIRST_UNIFORM_CARRIER, 1)
        .unwrap()
        .verification;
    let recovered = shortened
        .grants
        .iter()
        .flat_map(|grant| &grant.words)
        .flat_map(|word| word.payload.iter().copied())
        .collect::<Vec<_>>();
    assert_eq!(recovered.len(), EXPECTED_PREFIX.len());
    let errors = recovered
        .iter()
        .zip(EXPECTED_PREFIX)
        .filter(|(bit, ascii)| **bit != **ascii - b'0')
        .count();
    assert!(errors > 0);
    assert_eq!(comparison.bit_errors, errors);
    assert_eq!(comparison.compared_source_bits, EXPECTED_PREFIX.len());
    assert_eq!(
        comparison.ber,
        Some(errors as f64 / EXPECTED_PREFIX.len() as f64)
    );
    let control = RunControl::new();
    control.cancel();
    let empty = simulation.run_with_control(&control).unwrap();
    assert!(!empty.has_iuc_performance());
    assert!(empty.iuc_performance(0, 0).is_err());
}

#[test]
fn configured_targets_use_accepted_power_domain_and_preserve_dynamic_and_missing_scope() {
    const SYNTHETIC_PLAYBACK: &[u8] =
        include_bytes!("../../../examples/cli/upstream/us-synthetic-playback.json");
    let mut document = ConfigurationDocument::from_json(SYNTHETIC_PLAYBACK).unwrap();
    let mut session = Simulation::new(Default::default()).unwrap();
    // The shipped snapshot changes from source 1 (35 dB) to source 2 (45 dB) at physical symbol 6.
    const LATER_PHYSICAL_SYMBOL: usize = 6;
    const FIRST_REFERENCE_DB: f64 = 35.0;
    const LATER_REFERENCE_DB: f64 = 45.0;
    for policy in ["hold", "interpolate"] {
        document.simulation.synthetic_rxmer.as_mut().unwrap().policy = policy.into();
        session.configure_document(document.clone()).unwrap();
        let report = session.run().unwrap();
        let view = report.iuc_performance(0, 0).unwrap();
        let identity = view.rxmer_reference.unwrap();
        assert_eq!(identity.policy, policy);
        assert!(identity.time_varying);
        assert_eq!(identity.playback_symbol, 0);
        assert_eq!(identity.source_ids, vec![1, 2]);
        assert_eq!(identity.contributors, vec![(1, 1.0)]);
        let target = view.carriers[FIRST_UNIFORM_CARRIER]
            .configured_rxmer_db
            .unwrap();
        assert!((target - FIRST_REFERENCE_DB).abs() < FRACTIONAL_DB_TOLERANCE);
        let later = report
            .configuration
            .rxmer
            .as_ref()
            .unwrap()
            .at(LATER_PHYSICAL_SYMBOL)
            .unwrap();
        assert_eq!(later.contributors, vec![(2, 1.0)]);
        let later_db = -10.0 * later.powers[FIRST_UNIFORM_CARRIER].unwrap().log10();
        assert!((later_db - LATER_REFERENCE_DB).abs() < FRACTIONAL_DB_TOLERANCE);
        assert!(view.carriers[0].configured_rxmer_db.is_none());
    }
    let playback = document.simulation.synthetic_rxmer.as_mut().unwrap();
    playback.policy = "average".into();
    playback.offsets = None;
    let index = FIRST_UNIFORM_CARRIER;
    // Two independently selected dB levels average to -10 log10((0.01+0.0001)/2), not 30 dB.
    const WEAKER_REFERENCE_DB: f64 = 20.0;
    const STRONGER_REFERENCE_DB: f64 = 40.0;
    playback.sources[0].mer_db[index] = Some(WEAKER_REFERENCE_DB);
    playback.sources[1].mer_db[index] = Some(STRONGER_REFERENCE_DB);
    let ids: Vec<_> = playback.sources.iter().map(|source| source.id).collect();
    session.configure_document(document).unwrap();
    let result = session.run().unwrap().iuc_performance(0, 0).unwrap();
    let identity = result.rxmer_reference.unwrap();
    assert_eq!(identity.policy, "average");
    assert_eq!(identity.playback_symbol, 0);
    assert_eq!(identity.contributors, vec![(ids[0], 0.5), (ids[1], 0.5)]);
    assert_eq!(identity.source_ids, ids);
    assert!(!identity.time_varying);
    let expected_db = 22.967086218813385;
    let row = &result.carriers[index];
    assert!((row.configured_rxmer_db.unwrap() - expected_db).abs() < FRACTIONAL_DB_TOLERANCE);
    assert!((row.mer_db.unwrap() - expected_db).abs() > FRACTIONAL_DB_TOLERANCE);
    assert!(result.carriers[0].configured_rxmer_db.is_none());
}

#[test]
fn unassigned_and_zero_loaded_bins_keep_distinct_roles_and_never_acquire_mer() {
    let mut document = ConfigurationDocument::from_json(UNIFORM_50).unwrap();
    let groups = document.presets[0].channel.bursts[0]
        .data_profile
        .as_mut()
        .unwrap();
    // Reserve the first minislot at zero; omit the last advertised (loaded) slot from this grant.
    let mut untouched = groups[0].clone();
    groups[0].modulation_index = 0;
    groups[0].pilot_pattern = 0;
    groups[0].additional_minislots = 0;
    untouched.additional_minislots -= 1;
    groups.push(untouched);
    document.simulation.minislots.pop().unwrap();
    let mut session = Simulation::new(Default::default()).unwrap();
    session.configure_document(document).unwrap();
    let result = session.run().unwrap().iuc_performance(0, 0).unwrap();
    let empty = &result.carriers[FIRST_UNIFORM_CARRIER];
    assert_eq!(empty.allocation, IucAllocation::ZeroLoaded);
    assert_eq!(empty.loading, Some(0));
    assert_eq!(empty.mer_state, IucMerState::NoObservations);
    let unselected = &result.carriers[184]; // Eighth advertised 8-carrier slot, omitted above.
    assert_eq!(unselected.allocation, IucAllocation::Unallocated);
    assert_eq!(unselected.mer_state, IucMerState::NoObservations);
    assert!(unselected.mer_db.is_none());
}

#[test]
fn corrected_words_are_counted_from_actual_hard_decision_changes() {
    let mut session = uniform();
    // Deterministic sample AWGN on the uniform example produces real correctable sign errors.
    const CORRECTABLE_NOISE_VARIANCE: f64 = 0.04;
    let mut config = session.configuration().unwrap().clone();
    config.channel.noise_variance = CORRECTABLE_NOISE_VARIANCE;
    session.configure(config).unwrap();
    let report = session.run().unwrap();
    let view = report.iuc_performance(FIRST_UNIFORM_CARRIER, 1).unwrap();
    let corrected = report
        .grants
        .iter()
        .flat_map(|grant| &grant.words)
        .filter(|word| {
            word.decoded.converged
                && word.decoded.parity_valid
                && word.decoded.shortened_zeros_valid
                && word.decoded.hard_decision_changes > 0
        })
        .count();
    assert!(corrected > 0);
    assert_eq!(view.fec.ccw, corrected);
    assert_eq!(
        view.fec.total_cw,
        view.fec.clean_cw + view.fec.ccw + view.fec.ufec
    );
    assert!(view.verification.reference_recovered);
    assert_eq!(view.fec.undetected_error_words, 0);
}
