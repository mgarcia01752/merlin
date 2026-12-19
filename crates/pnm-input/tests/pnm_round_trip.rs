/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Consumer contracts for the six accepted RAVEN codecs. No file I/O during testing.
use docsis_ofdm_fec::api::*;
use docsis_ofdma::api::{ExperimentOptions, Simulation as Upstream};
use pnm::pnm::codec::{CodecDocument, CodecLimits};
use pnm_input::{
    upstream::{MeasuredExperiment, PreEqCapture, RxmerCapture},
    CaptureLoader,
};

const PROFILE: &[u8] =
    include_bytes!("../../../examples/workbench/downstream/single/modulation-profile.bin");
const RX: &[u8] = include_bytes!("../../../examples/workbench/downstream/single/rxmer.bin");
const CHANNEL: &[u8] =
    include_bytes!("../../../examples/workbench/downstream/single/ds-channel-estimate.bin");
const CMTS: &[u8] = include_bytes!(
    "../../../third-party/raven/pnm/tests/fixtures/synthetic/cmts-upstream-rxmer/golden.bin"
);
const CURRENT: &[u8] = include_bytes!(
    "../../../third-party/raven/pnm/tests/fixtures/pypnm/tests/files/us_pre_equalizer_coef.bin"
);
const LAST: &[u8] = include_bytes!(
    "../../../third-party/raven/pnm/tests/fixtures/pypnm/tests/files/us_pre_equalizer_coef_last.bin"
);
const PLAN: &[u8] =
    include_bytes!("../../../examples/measurements/upstream/measured/capture-driven.json");
const PLAN25: &[u8] =
    include_bytes!("../../../examples/measurements/upstream/measured/capture-driven-25khz.json");

fn rebuilt(bytes: &[u8]) -> Vec<u8> {
    let limits = CodecLimits::default();
    let first = CodecDocument::from_bytes(bytes, limits).unwrap();
    let encoded = first.to_bytes(limits).unwrap();
    assert_eq!(bytes, encoded);
    let second = CodecDocument::from_bytes(&encoded, limits).unwrap();
    assert_eq!(first, second);
    assert_eq!(encoded, second.to_bytes(limits).unwrap());
    let json = first.to_json(limits).unwrap();
    assert_eq!(CodecDocument::from_json(&json, limits).unwrap(), first);
    encoded
}

#[test]
fn six_lossless_binary_and_codec_json_contracts() {
    for original in [PROFILE, RX, CHANNEL, CMTS, CURRENT, LAST] {
        let copy = rebuilt(original);
        let limits = CodecLimits {
            max_binary_bytes: original.len() - 1,
            ..Default::default()
        };
        assert!(CodecDocument::from_bytes(original, limits).is_err());
        let doc = CodecDocument::from_bytes(original, Default::default()).unwrap();
        assert!(doc.to_bytes(limits).is_err());
        assert!(
            CodecDocument::from_bytes(&original[..original.len() - 1], Default::default()).is_err()
        );
        if [CURRENT, LAST].contains(&original) {
            assert_eq!(
                PreEqCapture::from_pnm(original).unwrap(),
                PreEqCapture::from_pnm(&copy).unwrap()
            );
        }
    }
}

#[test]
fn independent_table_410_values_detect_one_changed_quarter_db_step() {
    let observed = RxmerCapture::from_pnm(CMTS).unwrap();
    let expected = [Some(0.), Some(0.25), Some(23.75), Some(63.5), None];
    assert_eq!(observed.readings_db(), expected);
    assert_eq!(observed.header().first_active_subcarrier, 16);
    assert_eq!(observed.header().subcarrier_zero_hz, 20_000_000);
    assert_eq!(observed.header().subcarrier_spacing_khz, 25);
    let mut altered = expected;
    altered[2] = Some(24.);
    assert_ne!(observed.readings_db(), altered);
    let mut damaged = CMTS.to_vec();
    damaged[297 + 2] += 1;
    assert_eq!(
        RxmerCapture::from_pnm(&damaged).unwrap().readings_db(),
        altered
    );
    assert_eq!(observed.original_bytes(), CMTS);
}

#[test]
fn inspectable_extents_outside_both_ffts_fail_before_association() {
    for (source, n) in [(PLAN, 2048u16), (PLAN25, 4096)] {
        let admitted = MeasuredExperiment::from_json(source).unwrap();
        for (first, count) in [(n, 0u32), (n, 1), (n - 1, 2)] {
            let mut candidate = admitted.clone();
            let bytes = &mut candidate.rxmer[0].bytes;
            bytes[290..292].copy_from_slice(&first.to_be_bytes());
            bytes[293..297].copy_from_slice(&count.to_be_bytes());
            bytes.resize(297 + count as usize, 255);
            assert_eq!(
                RxmerCapture::from_pnm(bytes).unwrap().readings_db().len(),
                count as usize
            );
            let error = candidate.prepare().unwrap_err();
            assert!(
                error.to_string().contains("measured.rxmer_subcarrier_grid"),
                "{error}"
            );
        }
        admitted.prepare().unwrap();
    }
}

#[test]
fn upstream_measured_replay_preserves_all_science_and_originals() {
    let execute = |plan: MeasuredExperiment| {
        let mut simulation = Upstream::new(ExperimentOptions::default()).unwrap();
        simulation
            .configure_measured(plan.admit().unwrap())
            .unwrap();
        let result = simulation.run().unwrap();
        assert!(result.reference_recovered && result.compared_source_bits > 0);
        let mut report = serde_json::to_value(&result).unwrap();
        report.as_object_mut().unwrap().remove("elapsed_ms");
        remove_session_ids(&mut report);
        report
    };
    for source in [PLAN, PLAN25] {
        let plan = MeasuredExperiment::from_json(source).unwrap();
        let mut copy = plan.clone();
        for capture in copy
            .rxmer
            .iter_mut()
            .chain(copy.pre_eq_initial.iter_mut())
            .chain(copy.pre_eq_events.iter_mut().map(|e| &mut e.source))
        {
            capture.bytes = rebuilt(&capture.bytes);
        }
        assert_eq!(plan.prepare().unwrap(), copy.prepare().unwrap());
        assert_eq!(execute(plan), execute(copy));
    }
}

#[test]
fn downstream_measured_replay_preserves_carriers_mer_and_fec() {
    let execute = |round_trip: bool| {
        let input = |name: &str, bytes: &[u8]| {
            NamedCapture::new(
                name,
                if round_trip {
                    rebuilt(bytes)
                } else {
                    bytes.to_vec()
                },
            )
            .unwrap()
        };
        let profile =
            CaptureLoader::profile(&input("profile", PROFILE), ProfileId::PROFILE_A).unwrap();
        let rx = CaptureLoader::rxmer(&input("rx", RX)).unwrap();
        let channel = CaptureLoader::channel_estimate(&input("channel", CHANNEL)).unwrap();
        assert_eq!(profile.sources()[0].original_bytes(), PROFILE);
        assert_eq!(rx.provenance().original_bytes(), RX);
        assert_eq!(channel.provenance().original_bytes(), CHANNEL);
        let ocd = Ocd::from_profile(ProtocolScope::Docsis31, &profile, Default::default()).unwrap();
        let mut sim = Merlin::new(ocd);
        sim.set_profile(profile).unwrap();
        sim.add_rxmer(rx).unwrap();
        let id = sim.add_channel_estimate(channel).unwrap();
        let mut options = EvaluationOptions::default()
            .with_channel_selection(ChannelSelection::Explicit(id))
            .with_profile_tolerance(AssociationTolerance::new(u32::MAX).unwrap());
        options.observation = ObservationDuration::new(1).unwrap();
        options.limits.runtime = RuntimeLimit::new(300_000).unwrap();
        sim.set_options(options).unwrap();
        let batch = sim.run().unwrap();
        let report = batch.iter().next().unwrap().report().unwrap();
        let engine = report.diagnostics().unwrap();
        assert!(engine.summary.window.is_some() && engine.summary.comparison.bits_tested > 0);
        serde_json::json!([
            engine.status,
            engine.settings,
            engine.summary,
            engine.carrier_mer,
            engine.receiver_reliability
        ])
    };
    assert!(execute(false) == execute(true));
}

// Generation and run IDs distinguish two real executions even with identical inputs.
fn remove_session_ids(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(fields) => {
            if let Some(serde_json::Value::Object(identity)) = fields.get_mut("identity") {
                identity.remove("generation");
                identity.remove("run");
            }
            for child in fields.values_mut() {
                remove_session_ids(child);
            }
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(remove_session_ids),
        _ => {}
    }
}
