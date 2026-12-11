/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Actual full-width project runs compared with independent input coordinates and public reports.
use super::{
    receiver, response, spectrum, QamRequest, ResponseMetric, ResponseRequest, ResponseSource,
    SpectrumRequest,
};
use merlin::{
    common::{ExecutionPolicy, Project},
    upstream::{QamPairRequest, ReceiverEstimateRequest, RunControl, Simulation, Tap},
};
use serde_json::{json, Value};

const EXAMPLES: &str = "../../examples/workbench/upstream/full-width-iuc-performance";
// A single non-byte-aligned short payload keeps this report-parity regression focused.
const PAYLOAD_BITS: u64 = 1501;
const UCD_BIN_ZERO_HZ: u64 = 81_800_000;
const FIRST_ACTIVE_HZ: u64 = 85_600_000;

fn simulation(project: &str) -> Simulation {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(EXAMPLES)
        .join(project);
    let mut simulation = Project::from_file(path)
        .unwrap()
        .upstream_simulation()
        .unwrap();
    simulation
        .set_execution_policy(ExecutionPolicy::Payload {
            requested_bits: PAYLOAD_BITS,
        })
        .unwrap();
    simulation
}

#[test]
fn received_graph_matches_frozen_full_width_planes_at_both_spacings_and_five_qam_orders() {
    for (file, iuc, first, spacing, bits) in [
        ("25khz/iuc-09.merlin.json", 9, 152, 25_000, 11),
        ("50khz/iuc-10.merlin.json", 10, 76, 50_000, 10),
        ("25khz/iuc-11.merlin.json", 11, 152, 25_000, 9),
        ("50khz/iuc-12.merlin.json", 12, 76, 50_000, 8),
        ("50khz/iuc-13.merlin.json", 13, 76, 50_000, 4),
    ] {
        let report = simulation(file).run().unwrap();
        let graph = receiver::project(&report).unwrap();
        let native = report.iuc_performance(0, 1).unwrap();
        let verified = report.verification().unwrap();
        assert_eq!(graph["iuc"], iuc);
        assert_eq!(graph["run_status"], json!(report.status));
        assert_eq!(graph["counts"]["total_cw"], native.fec.total_cw);
        assert_eq!(graph["counts"]["clean_cw"], native.fec.clean_cw);
        assert_eq!(graph["counts"]["ccw"], native.fec.ccw);
        assert_eq!(graph["counts"]["ufec"], native.fec.ufec);
        assert_eq!(
            graph["counts"]["compared_bits"],
            verified.compared_source_bits
        );
        assert_eq!(graph["counts"]["bit_errors"], verified.bit_errors);
        assert_eq!(graph["ber"], json!(verified.ber));
        assert_eq!(graph["reference_recovered"], verified.reference_recovered);
        for tap in [
            "RxInput",
            "RxFft",
            "RxEstimate",
            "RxEqualized",
            "RxSoft",
            "RxLdpc",
            "RxRecovery",
        ] {
            assert!(
                !graph["plots"][tap]["points"].as_array().unwrap().is_empty(),
                "{file} {tap}"
            );
        }

        let original = report.windowed_spectrum(Tap::RxInput, 60_000).unwrap();
        let analysis_spacing = u64::from(original.sample_rate_hz) / original.fft_len as u64;
        let analysis_first = (first as u64 * spacing / analysis_spacing) as usize;
        let psd = spectrum::project(
            &report,
            SpectrumRequest {
                spectrum_analyzer: 60_000.into(),
                tap: Tap::RxInput,
                first: analysis_first,
                count: 2,
            },
        )
        .unwrap();
        assert_eq!(psd["selection"]["tap"], "RxInput");
        let points = &psd["viewport"]["points"];
        assert_eq!(points[0]["frequency_hz"], FIRST_ACTIVE_HZ as f64);
        assert_eq!(
            points[1]["frequency_hz"],
            (FIRST_ACTIVE_HZ + analysis_spacing) as f64
        );
        assert_eq!(UCD_BIN_ZERO_HZ + first as u64 * spacing, FIRST_ACTIVE_HZ);
        assert_eq!(
            points[0]["baseband_frequency_hz"],
            original.frequency_hz[analysis_first]
        );
        assert_eq!(
            points[0]["power_per_hz"],
            original.power_per_hz[analysis_first]
        );

        let fft = super::qam::project(
            &report,
            QamRequest::Raw {
                tap: Tap::RxFft,
                loading: None,
                maximum_points: 2,
            },
        )
        .unwrap();
        let raw = report.qam(Tap::RxFft, None, 2).unwrap();
        for (read, point) in fft["scatter"]["points"]
            .as_array()
            .unwrap()
            .iter()
            .zip(&raw.points)
        {
            assert_eq!(
                read["detail"]["frequency_hz"],
                UCD_BIN_ZERO_HZ + point.carrier as u64 * spacing
            );
            assert_eq!(read["detail"]["role"], json!(point.role));
            assert_eq!(read["detail"]["value"], json!(point.value));
        }
        let request = receiver::equalized_request(&report);
        let QamRequest::Constellation(query) = request else {
            panic!("Missing received constellation");
        };
        assert_eq!(query.loading, bits);
        let observations = report.qam_constellation(query).unwrap();
        assert_eq!(observations.references.len(), 1 << bits);
        let equalized = super::qam::project(&report, request).unwrap();
        assert_eq!(equalized["metadata"]["iuc"], iuc);
        let mer = report.qam_mer(Tap::RxEqualized, Some(bits)).unwrap();
        assert_eq!(mer.selected_cells, observations.retained_matching_points);
        assert_eq!(mer.matched.pairs, mer.selected_cells);
        let merlin::upstream::MerValue::FiniteDb(db) = mer.mer else {
            panic!("Missing IUC {iuc} MER")
        };
        assert_eq!(
            equalized["mer_text"],
            format!(
                "Avg MER {db:.2} dB · RMS EVM {:.2}%",
                mer.rms_evm_percent.unwrap()
            )
        );
        let grid = &equalized["scatter"]["decision_grids"][0];
        assert_eq!(grid["order"], 1_u16 << bits);
        assert_eq!(grid["amplitude"], 1.0);
        assert!(!grid["segments"].as_array().unwrap().is_empty());
        assert!(!fft["scatter"]["decision_grids"]
            .as_array()
            .unwrap()
            .is_empty());
        assert_eq!(
            equalized["scatter"]["points"][0]["detail"]["unit_value"],
            json!(observations.points[0].unit_value)
        );
        assert_eq!(
            equalized["scatter"]["references"][0]["detail"]["value"],
            json!(observations.references[0].value)
        );

        let matched = QamPairRequest {
            left: Tap::TxGrid,
            right: Tap::RxEqualized,
            loading: Some(bits),
            maximum_pairs: 1,
        };
        let actual_pairs = report.qam_pairing(matched).unwrap();
        assert!(actual_pairs.matched_total > 0);
        let pair = &actual_pairs.pairs[0];
        assert_eq!(pair.left.identity, pair.right.identity);
        assert_eq!(pair.left.frame, pair.right.frame);
        assert_eq!(pair.left.symbol, pair.right.symbol);
        assert_eq!(pair.left.carrier, pair.right.carrier);
        let paired = super::qam::project(&report, QamRequest::Pairing(matched)).unwrap();
        assert_eq!(
            paired["scatter"]["points"][0]["detail"]["value"],
            json!(pair.left.value)
        );
        assert_eq!(
            paired["scatter"]["points"][1]["detail"]["value"],
            json!(pair.right.value)
        );

        let window = report
            .receiver_estimate(ReceiverEstimateRequest {
                first_carrier: first,
                carrier_count: 2,
                ..Default::default()
            })
            .unwrap();
        let rf = receiver::carrier_context(&report, first, 2).unwrap();
        let transfer = response::project_received(
            &window,
            rf.as_ref(),
            &ResponseRequest {
                source: ResponseSource::ReceivedEstimate,
                metric: ResponseMetric::Amplitude,
                grant_symbol: 0,
                retained_index: 0,
                first,
                count: 2,
            },
            &report.receiver_observations(),
        )
        .unwrap();
        let point = &transfer["viewport"]["points"][0];
        assert_eq!(point["detail"]["rf_frequency_hz"], FIRST_ACTIVE_HZ);
        assert_eq!(point["value"], json!(window.points[0].amplitude_db));
        assert_eq!(
            point["detail"]["phase_radians"],
            json!(window.points[0].phase_radians)
        );
        let soft = report.soft_cells(Default::default()).unwrap();
        assert_eq!(
            graph["plots"]["RxSoft"]["points"][0]["value"],
            soft.cells[0].demapper_llrs[0]
        );
        assert_eq!(
            graph["plots"]["RxSoft"]["points"][0]["index"],
            soft.cells[0].coded_offset
        );
    }
}

#[test]
fn receiver_cards_leave_cancelled_unobserved_history_empty() {
    let mut simulation = simulation("50khz/iuc-13.merlin.json");
    let control = RunControl::new();
    control.cancel();
    let report = simulation.run_with_control(&control).unwrap();
    let graph = receiver::project(&report).unwrap();
    assert_eq!(graph["run_status"], json!(report.status));
    assert_eq!(graph["counts"]["compared_bits"], 0);
    assert_eq!(graph["ber"], Value::Null);
    assert_eq!(graph["reference_recovered"], false);
    for stage in [
        "RxInput",
        "RxFft",
        "RxEstimate",
        "RxEqualized",
        "RxSoft",
        "RxLdpc",
        "RxRecovery",
    ] {
        assert!(graph["plots"][stage].is_null(), "{stage}");
    }
}

#[test]
fn transmitter_capture_cannot_populate_missing_receiver_taps() {
    let mut session = simulation("50khz/iuc-13.merlin.json");
    let mut options = session.options().clone();
    options.retained_taps = vec![Tap::TxOutput, Tap::TxGrid];
    session.set_options(options).unwrap();
    session
        .set_receiver_observation_policy(Default::default())
        .unwrap();
    let report = session.run().unwrap();
    let mode = report
        .configuration
        .us_configuration
        .waveform()
        .numerology();
    assert!(report.spectrum(Tap::TxOutput, mode).is_ok());
    assert!(report.qam(Tap::TxGrid, None, 1).is_ok());
    let graph = receiver::project(&report).unwrap();
    for stage in ["RxInput", "RxFft", "RxEstimate", "RxEqualized", "RxSoft"] {
        assert!(graph["plots"][stage].is_null(), "{stage}");
    }
    assert_eq!(graph["counts"]["compared_bits"], PAYLOAD_BITS);
    let psd = spectrum::project(
        &report,
        SpectrumRequest {
            spectrum_analyzer: merlin::upstream::DEFAULT_RBW_HZ.into(),
            tap: Tap::RxInput,
            first: 0,
            count: 0,
        },
    )
    .unwrap();
    assert_eq!(psd["status"], "unavailable");
    assert_eq!(psd["metadata"]["reason"], "spectrum.unretained_tap");
    assert!(psd["message"]
        .as_str()
        .unwrap()
        .contains("did not retain RX input samples"));
    assert_eq!(psd["viewport"]["points"], json!([]));
    let equalized = super::qam::project(&report, receiver::equalized_request(&report)).unwrap();
    assert_eq!(equalized["selection"]["tap"], "RxEqualized");
    assert_eq!(equalized["status"], "unavailable");
    assert_eq!(equalized["scatter"]["points"], json!([]));
    assert_eq!(equalized["scatter"]["references"], json!([]));
}
