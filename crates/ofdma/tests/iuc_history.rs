/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! History admission is checked against the actual receiver's independent native report.
use docsis_ofdma::api::*;

const PROJECT_50: &[u8] =
    include_bytes!("../../../examples/workbench/upstream/ideal-50khz/configuration.json");
const PROJECT_25: &[u8] =
    include_bytes!("../../../examples/workbench/upstream/ideal-25khz/configuration.json");

fn session(input: &[u8]) -> Simulation {
    let mut session = Simulation::new(Default::default()).unwrap();
    session.configure_json(input).unwrap();
    session
}

#[test]
fn original_observations_match_in_full_and_budget_rejection_is_atomic() {
    let mut simulation = session(PROJECT_50);
    let mut history = IucPerformanceHistory::new(2, MAX_IUC_HISTORY_BYTES).unwrap();
    let empty = history.retained_bytes();
    let report = simulation.run().unwrap();
    let baseline = serde_json::to_value(report.iuc_performance(0, 0).unwrap()).unwrap();
    history.add(1, 1, &report).unwrap();
    let first_size = history.retained_bytes();
    let mut tight = IucPerformanceHistory::new(2, first_size - 1).unwrap();
    assert!(matches!(
        tight.add(1, 1, &report),
        Err(PhyError::ResourceLimit {
            field: "iuc_history.bytes"
        })
    ));
    assert!(tight.entries().is_empty());
    assert_eq!(tight.retained_bytes(), empty);
    assert!(history.add(1, 1, &report).is_err());
    assert_eq!(history.retained_bytes(), first_size);
    drop(report);
    history.add(1, 2, &simulation.run().unwrap()).unwrap();
    let result = history.compare(&[(1, 2), (1, 1)]).unwrap();
    assert_eq!(result.classification, IucCompatibility::Compatible);
    assert_eq!(result.runs[1].performance.verification.ber, Some(0.0));
    assert_eq!(
        serde_json::to_value(&result.runs[1].performance).unwrap(),
        baseline
    );
    assert_ne!(
        result.runs[0].performance.run_id,
        result.runs[1].performance.run_id
    );
    assert!(history.compare(&[(1, 1), (1, 1)]).is_err());
    assert!(history.compare(&[(2, 1)]).is_err());
    assert!(history.compare(&[]).is_err());
    assert!(matches!(
        history.add(1, 3, &simulation.run().unwrap()),
        Err(PhyError::ResourceLimit {
            field: "iuc_history.count"
        })
    ));
    assert!(history.remove(1, 1));
    assert!(!history.remove(1, 1));
    assert_eq!(history.retained_bytes(), first_size);
    history.clear();
    assert_eq!(history.retained_bytes(), empty);
}

#[test]
fn mixed_grids_channel_receiver_and_playback_cannot_overlay() {
    let mut history = IucPerformanceHistory::default();
    let mut simulation = session(PROJECT_50);
    history.add(1, 1, &simulation.run().unwrap()).unwrap();
    history
        .add(1, 2, &session(PROJECT_25).run().unwrap())
        .unwrap();
    let comparison = history.compare(&[(1, 1), (1, 2)]).unwrap();
    assert_eq!(comparison.classification, IucCompatibility::Incompatible);
    assert!(comparison.runs.is_empty());
    assert!(comparison
        .reasons
        .iter()
        .any(|r| r.contains("numerologies")));
    let mut config = simulation.configuration().unwrap().clone();
    config.channel.taps = vec![Iq::default()];
    simulation.configure(config.clone()).unwrap();
    history.add(1, 3, &simulation.run().unwrap()).unwrap();
    let bad = &history.entries()[2].performance;
    assert!(bad.fec.ufec > 0 && bad.verification.bit_errors > 0);
    assert!(history
        .compare(&[(1, 1), (1, 3)])
        .unwrap()
        .reasons
        .iter()
        .any(|r| r.contains("Pre-Eq")));
    config.receiver = ReceiverConfig::new(Estimator::FrameFlatLs, 0.01, 0.0001, 1).unwrap();
    simulation.configure(config).unwrap();
    history.add(1, 4, &simulation.run().unwrap()).unwrap();
    assert!(history
        .compare(&[(1, 3), (1, 4)])
        .unwrap()
        .reasons
        .iter()
        .any(|r| r.contains("decoder settings")));

    const PLAYBACK: &[u8] =
        include_bytes!("../../../examples/cli/upstream/us-synthetic-playback.json");
    let mut doc = ConfigurationDocument::from_json(PLAYBACK).unwrap();
    simulation.configure_document(doc.clone()).unwrap();
    history.add(1, 5, &simulation.run().unwrap()).unwrap();
    let source = &mut doc.simulation.synthetic_rxmer.as_mut().unwrap().sources[0];
    *source.mer_db.iter_mut().flatten().next().unwrap() += 1.0;
    simulation.configure_document(doc).unwrap();
    history.add(1, 6, &simulation.run().unwrap()).unwrap();
    assert!(history
        .compare(&[(1, 5), (1, 6)])
        .unwrap()
        .reasons
        .iter()
        .any(|r| r.contains("Configured RxMER inputs")));
}

#[test]
fn fec_only_run_preserves_absent_measurements_and_empty_cancel_is_rejected() {
    let mut simulation = session(PROJECT_50);
    let mut options = simulation.options().clone();
    options.retained_points = 0;
    simulation.set_options(options).unwrap();
    let mut history = IucPerformanceHistory::default();
    history.add(1, 1, &simulation.run().unwrap()).unwrap();
    let result = history.compare(&[(1, 1)]).unwrap();
    assert_eq!(result.classification, IucCompatibility::Qualified);
    assert!(result.runs[0]
        .performance
        .carriers
        .iter()
        .all(|row| row.mer_db.is_none()));
    let cancel = RunControl::new();
    cancel.cancel();
    assert!(history
        .add(1, 2, &simulation.run_with_control(&cancel).unwrap())
        .is_err());
    assert_eq!(history.entries().len(), 1);
}
