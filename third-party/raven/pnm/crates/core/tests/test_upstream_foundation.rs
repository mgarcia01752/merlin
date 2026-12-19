/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent expected geometry/raw anchors and exact cycles for one coherent dataset.
use pnm::pnm::{
    analysis::cmts_upstream_rxmer::statistics,
    codec::{CodecDocument, CodecLimits},
    parser::{
        cm_us_ofdma_pre_eq::CmUsOfdmaPreEq, cmts_us_ofdma_rxmer::CmtsUsOfdmaRxMer,
        parse_limits::ParseLimits, pnm_header::HasPnmHeader,
    },
};
use std::{fs, path::Path};

fn fixture(name: &str) -> Vec<u8> {
    fs::read(Path::new(pnm_fixtures::UPSTREAM_FOUNDATION_DIRECTORY).join(name)).unwrap()
}

#[test]
fn full_channel_geometry_raw_histogram_and_flat_distribution_are_independent_goldens() {
    let bytes = fixture("rxmer-baseline.bin");
    assert_eq!(bytes.len(), 4097);
    assert_eq!(&bytes[..6], b"PNN\x69\x02\x00");
    assert_eq!(&bytes[10..14], &[1, 2, 3, 4]);
    assert_eq!(&bytes[290..297], &[0, 148, 25, 0, 0, 14, 216]);
    let capture = CmtsUsOfdmaRxMer::parse(&bytes, ParseLimits::default()).unwrap();
    assert_eq!(capture.capture_time(), Some(1_800_000_000));
    assert_eq!(capture.if_index(), 16_909_060);
    assert_eq!(capture.ccap_id(), "synthetic-ccap.invalid");
    assert_eq!(capture.cm_mac_address(), [0, 0xca, 0, 0, 0, 1]);
    let frequencies: Vec<_> = capture.frequencies_hz().collect();
    assert_eq!(
        (frequencies[0], frequencies[3799]),
        (13_700_000, 108_675_000)
    );
    assert_eq!(148 + frequencies.len() - 1, 3947);
    assert!(148 + frequencies.len() <= 4096);
    let values = capture.values_db().collect::<Option<Vec<_>>>().unwrap();
    let mean = statistics(&capture).arithmetic_mean_db.unwrap();
    assert_eq!(mean, 36.0);
    let variance = values
        .iter()
        .map(|value| (value - 36.0).powi(2))
        .sum::<f64>()
        / 3800.0;
    assert_eq!(variance.sqrt(), 0.75);
    let expected = [498, 479, 404, 307, 216, 122, 68, 33, 11, 7, 4];
    for (offset, count) in expected.into_iter().enumerate() {
        let low = 144 - offset as u8;
        assert_eq!(
            capture
                .raw_values()
                .iter()
                .filter(|value| **value == low)
                .count(),
            count
        );
        if offset > 0 {
            assert_eq!(
                capture
                    .raw_values()
                    .iter()
                    .filter(|value| **value == 144 + offset as u8)
                    .count(),
                count
            );
        }
    }

    // Shuffling has no intentional frequency trend/notch; local averages stay near nominal.
    for window in values.chunks(250) {
        let average = window.iter().sum::<f64>() / window.len() as f64;
        assert!((average - 36.0).abs() < 0.3, "window mean {average}");
    }
}

#[test]
fn current_and_last_coefficients_have_true_types_scaling_identity_and_correction() {
    for (name, tag, epoch, scale, varied) in [
        ("pre-eq-a-current.bin", "PNN6", 1_800_000_000, 8192.0, false),
        ("pre-eq-b-current.bin", "PNN6", 1_800_000_008, 8192.0, true),
        (
            "pre-eq-b-last-update.bin",
            "PNN7",
            1_800_000_008,
            16384.0,
            true,
        ),
    ] {
        let bytes = fixture(name);
        assert_eq!(bytes.len(), 15_234);
        assert_eq!(&bytes[30..34], &15_200u32.to_be_bytes());
        let capture = CmUsOfdmaPreEq::parse(&bytes, ParseLimits::default()).unwrap();
        assert_eq!(capture.pnm_header().descriptor().tag, tag);
        assert_eq!(capture.capture_time(), Some(epoch));
        assert_eq!(capture.channel_id, 5);
        assert_eq!(capture.mac_address, [0, 0xca, 0, 0, 0, 1]);
        assert_eq!(capture.cmts_mac_address, capture.mac_address);
        assert_eq!(capture.subcarrier_zero_frequency_hz, 10_000_000);
        assert_eq!(capture.first_active_subcarrier_index, 148);
        assert_eq!(capture.subcarrier_spacing_khz, 25);
        for (index, pair) in capture.iq().enumerate() {
            let [in_phase, quadrature] = pair.unwrap();
            let raw = &capture.raw_iq()[index * 4..index * 4 + 4];
            assert_eq!(
                in_phase,
                f64::from(i16::from_be_bytes(raw[..2].try_into().unwrap())) / scale
            );
            if varied {
                let phase = std::f64::consts::TAU * 3.0 * (148 + index) as f64 / 4096.0;
                let channel_real = 1.0 + 0.08 * phase.cos();
                let channel_imaginary = -0.08 * phase.sin();
                assert!(
                    (channel_real * in_phase - channel_imaginary * quadrature - 1.0).abs() < 0.0001
                );
                assert!((channel_imaginary * in_phase + channel_real * quadrature).abs() < 0.0001);
            } else {
                assert_eq!([in_phase, quadrature], [1.0, 0.0]);
            }
        }
    }

    // Fixed, independently inspected signed network-order anchors retain quantization differences.
    assert_eq!(
        &fixture("pre-eq-b-current.bin")[34..38],
        &[0x1e, 0x0f, 0x01, 0x6d]
    );
    assert_eq!(
        &fixture("pre-eq-b-last-update.bin")[34..38],
        &[0x3c, 0x1f, 0x02, 0xda]
    );
}

#[test]
fn every_upstream_foundation_capture_has_exact_binary_and_text_cycles() {
    let limits = CodecLimits::default();
    for name in [
        "rxmer-baseline.bin",
        "pre-eq-a-current.bin",
        "pre-eq-b-current.bin",
        "pre-eq-b-last-update.bin",
    ] {
        let original = fixture(name);
        let first = CodecDocument::from_bytes(&original, limits).unwrap();
        let text = first.to_json(limits).unwrap();
        let reconstructed = CodecDocument::from_json(&text, limits).unwrap();
        let binary = reconstructed.to_bytes(limits).unwrap();
        assert_eq!(original, binary);
        let second = CodecDocument::from_bytes(&binary, limits).unwrap();
        assert_eq!(first, second);
        assert_eq!(text, second.to_json(limits).unwrap());
        assert_eq!(
            binary,
            CodecDocument::from_json(&second.to_json(limits).unwrap(), limits)
                .unwrap()
                .to_bytes(limits)
                .unwrap()
        );
    }
}
