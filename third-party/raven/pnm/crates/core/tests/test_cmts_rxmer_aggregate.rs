/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent temporal expectations and source/domain isolation for upstream probes.
use pnm::pnm::{
    analysis::{
        common::rxmer::{AggregatePoint, RxMerAnalysisError},
        upstream::rxmer::aggregate::{CmtsRxMerAggregate, Series},
    },
    parser::{cmts_us_ofdma_rxmer::CmtsUsOfdmaRxMer, parse_limits::ParseLimits},
};
use std::{fs, path::Path};

fn observation(name: &str) -> Series {
    let root = Path::new(pnm_fixtures::CMTS_RXMER_COLLECTION_DIRECTORY);
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("manifest.json")).unwrap()).unwrap();
    let relative = format!("captures/{name}");
    let record = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|record| record["path"] == relative)
        .unwrap();
    let bytes = fs::read(root.join(&relative)).unwrap();
    let capture = CmtsUsOfdmaRxMer::parse(&bytes, ParseLimits::default()).unwrap();
    Series::from_capture(
        &capture,
        name.into(),
        record["sha256"].as_str().unwrap().into(),
    )
    .unwrap()
}

#[test]
fn exact_temporal_statistics_use_raw_quarter_db_and_keep_missing_carriers() {
    let captures: Vec<_> = ["a-last.bin", "z-first.bin", "n-third.bin", "m-second.bin"]
        .into_iter()
        .map(observation)
        .collect();
    let result = CmtsRxMerAggregate::calculate(&captures.iter().collect::<Vec<_>>()).unwrap();
    assert_eq!(
        result
            .sources
            .iter()
            .map(|source| source.capture_time)
            .collect::<Vec<_>>(),
        [1_800_000_000, 1_800_000_030, 1_800_000_060, 1_800_000_090]
    );
    assert_eq!(result.points.len(), 3800);
    assert_eq!(result.group.if_index, 16_909_060);
    let baseline = f64::from(result.sources[0].raw_rxmer_quarter_db[0]) / 4.0;
    let point = &result.points[0];
    assert_eq!(
        (
            point.minimum_db,
            point.average_db,
            point.maximum_db,
            point.valid_count
        ),
        (
            Some(baseline - 0.25),
            Some(baseline + 0.125),
            Some(baseline + 0.5),
            4
        )
    );
    assert_eq!(
        (result.points[70].average_db, result.points[70].valid_count),
        (None, 0)
    );
    assert_eq!(result.points[5].valid_count, 3);
    assert_eq!(
        result.points[5].average_db,
        Some(f64::from(result.sources[0].raw_rxmer_quarter_db[5]) / 4.0)
    );
    assert_eq!(result.points[3799].frequency_hz, 108_675_000);
    assert!(
        result
            .sources
            .iter()
            .all(|source| source.ccap_id_raw.len() == 256
                && source.raw_rxmer_quarter_db.len() == 3800)
    );
    let json = serde_json::to_value(&result).unwrap();
    assert!(json["group"].get("channel_id").is_none());
    assert_eq!(json["sources"][3]["raw_rxmer_quarter_db"][5], 255);
}

#[test]
fn every_upstream_identity_and_capture_setting_is_an_association_boundary() {
    let first = observation("z-first.bin");
    macro_rules! incompatible {
        ($field:ident,$replacement:expr) => {{
            let mut other = first.clone();
            other.key.$field = $replacement;
            assert!(
                CmtsRxMerAggregate::calculate(&[&first, &other]).is_err(),
                stringify!($field)
            );
        }};
    }
    incompatible!(mac_address, [0, 0xca, 0, 0, 0, 2]);
    incompatible!(ccap_id, "another.invalid".into());
    incompatible!(rpd_id, [0, 0xca, 0, 0, 0, 2]);
    incompatible!(rpd_port, 2);
    incompatible!(if_index, u32::MAX);
    incompatible!(major_version, 3);
    incompatible!(minor_version, 1);
    incompatible!(zero_frequency_hz, 11_000_000);
    incompatible!(first_active_subcarrier_index, 149);
    incompatible!(spacing_hz, 50_000);
    incompatible!(sample_count, 3799);
    incompatible!(number_of_averages, 26);
    incompatible!(pre_eq_raw, 2);
    assert!(CmtsRxMerAggregate::calculate(&[&first, &observation("different-ccap.bin")]).is_err());
    assert!(
        CmtsRxMerAggregate::calculate(&[&first, &observation("incompatible-grid.bin")]).is_err()
    );
}

#[test]
fn invalid_lengths_overflow_empty_input_and_provenance_are_explicit() {
    assert!(CmtsRxMerAggregate::calculate(&[]).is_err());
    let mut series = observation("z-first.bin");
    series.source.raw_rxmer_quarter_db.pop();
    assert!(CmtsRxMerAggregate::calculate(&[&series]).is_err());
    let mut series = observation("z-first.bin");
    series.key.zero_frequency_hz = u32::MAX;
    assert!(CmtsRxMerAggregate::calculate(&[&series]).is_err());
    let path =
        Path::new(pnm_fixtures::CMTS_RXMER_COLLECTION_DIRECTORY).join("captures/z-first.bin");
    let bytes = fs::read(path).unwrap();
    let capture = CmtsUsOfdmaRxMer::parse(&bytes, ParseLimits::default()).unwrap();
    for hash in ["".into(), "g".repeat(64), "0".repeat(63)] {
        assert!(Series::from_capture(&capture, "capture".into(), hash).is_err());
    }
}

#[test]
fn legacy_downstream_public_types_are_the_same_shared_nominal_types() {
    let point: pnm::pnm::analysis::rxmer::aggregate::AggregatePoint = AggregatePoint {
        sample_index: 0,
        frequency_hz: 1,
        minimum_db: None,
        average_db: None,
        maximum_db: None,
        valid_count: 0,
    };
    let shared: AggregatePoint = point;
    assert_eq!(shared.valid_count, 0);
    let legacy: pnm::pnm::analysis::rxmer::RxMerAnalysisError =
        RxMerAnalysisError("invalid test input");
    assert_eq!(legacy.to_string(), "invalid test input");
}
