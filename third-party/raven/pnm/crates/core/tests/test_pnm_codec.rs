/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! In-memory golden reconstruction, independent anchors and adversarial limits.
use pnm::{
    diagnostic::ErrorCode,
    pnm::{
        codec::{model::*, CodecDocument, CodecLimits},
        parser::{parse_limits::ParseLimits, pnm_file::PnmFile},
    },
};
use pnm_fixtures::*;

fn round_trip(original: &[u8], tag: &str) {
    let limits = CodecLimits::default();
    let first = CodecDocument::from_bytes(original, limits).unwrap();
    assert_eq!(first.measurement.file_type(), tag);
    let text = first.to_json(limits).unwrap();
    let rebuilt = CodecDocument::from_json(&text, limits).unwrap();
    assert_eq!(first, rebuilt);
    let encoded = rebuilt.to_bytes(limits).unwrap();
    assert_eq!(original, encoded);
    let second = CodecDocument::from_bytes(&encoded, limits).unwrap();
    assert_eq!(first, second);
    assert_eq!(text, second.to_json(limits).unwrap());
    assert_eq!(
        encoded,
        CodecDocument::from_json(&second.to_json(limits).unwrap(), limits)
            .unwrap()
            .to_bytes(limits)
            .unwrap()
    );
    let first_file = PnmFile::from_bytes(original);
    let second_file = PnmFile::from_bytes(&encoded);
    let before = first_file.decode(ParseLimits::default()).unwrap();
    let after = second_file.decode(ParseLimits::default()).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        before.to_json(32 * 1024 * 1024).unwrap(),
        after.to_json(32 * 1024 * 1024).unwrap()
    );
}
macro_rules! golden {
    ($name:ident,$bytes:ident,$tag:literal) => {
        #[test]
        fn $name() {
            round_trip($bytes, $tag);
        }
    };
}
golden!(rxmer, RXMER, "PNN4");
golden!(channel, CHANNEL_ESTIMATE, "PNN2");
golden!(constellation, CONSTELLATION, "PNN3");
golden!(histogram, HISTOGRAM, "PNN5");
golden!(upstream, UPSTREAM_PRE_EQ, "PNN6");
golden!(upstream_last, UPSTREAM_PRE_EQ_LAST, "PNN7");
golden!(fec, FEC_SUMMARY, "PNN8");
golden!(spectrum, SPECTRUM, "PNN9");
golden!(modulation, MODULATION_PROFILE, "PNN10");
golden!(cmts, CODEC_CMTS, "PNN105");
golden!(latency, CODEC_LATENCY, "LLD01");
#[test]
fn explicit_raw_edits_are_encoded_and_scientifically_decoded() {
    let limits = CodecLimits::default();
    let mut doc = CodecDocument::from_bytes(RXMER, limits).unwrap();
    if let MeasurementFields::RxMer(capture) = &mut doc.measurement {
        assert_eq!(capture.grid.zero_frequency_hz, 631100000);
        assert_eq!(capture.grid.first_subcarrier_index, 356);
        assert_eq!(capture.raw_samples[0], 171);
        capture.raw_samples[0] = 144;
        capture.raw_samples[1] = 255;
    } else {
        panic!("wrong fixture");
    }
    let bytes = doc.to_bytes(limits).unwrap();
    assert_ne!(bytes, RXMER);
    if let pnm::pnm::parser::pnm_file::DecodedPnm::RxMer(capture) = PnmFile::from_bytes(&bytes)
        .decode(ParseLimits::default())
        .unwrap()
    {
        assert_eq!(
            capture.values_db().take(2).collect::<Vec<_>>(),
            vec![Some(36.0), None]
        );
    } else {
        panic!("wrong type");
    }
}
#[test]
fn malformed_text_version_kind_counts_and_limits_fail() {
    let limits = CodecLimits::default();
    let mut doc = CodecDocument::from_bytes(RXMER, limits).unwrap();
    assert_eq!(
        CodecDocument::from_json("{}", limits).unwrap_err().code,
        ErrorCode::InvalidField
    );
    let text = doc.to_json(limits).unwrap();
    assert!(
        CodecDocument::from_json(&text.replacen("{", "{\"unexpected\":1,", 1), limits).is_err()
    );
    doc.schema_version = 99;
    assert_eq!(doc.to_bytes(limits).unwrap_err().field, "codec_schema");
    doc.schema_version = 1;
    doc.header.format_version.major = 99;
    assert_eq!(
        doc.to_bytes(limits).unwrap_err().code,
        ErrorCode::UnsupportedVersion
    );
    doc.header.format_version.major = 1;
    doc.header.signature = *b"PNN\x02";
    assert_eq!(doc.to_bytes(limits).unwrap_err().field, "codec_kind");
    doc.header.signature = *b"PNN\x04";
    doc.header.capture_time = None;
    assert_eq!(doc.to_bytes(limits).unwrap_err().field, "capture_time");
    assert_eq!(
        CodecDocument::from_bytes(
            RXMER,
            CodecLimits {
                max_binary_bytes: 4,
                ..limits
            }
        )
        .unwrap_err()
        .code,
        ErrorCode::LimitExceeded
    );
    assert!(CodecDocument::from_bytes(
        RXMER,
        CodecLimits {
            max_samples: 0,
            ..limits
        }
    )
    .is_err());
    let doc = CodecDocument::from_bytes(RXMER, limits).unwrap();
    assert!(doc
        .to_bytes(CodecLimits {
            max_binary_bytes: 4,
            ..limits
        })
        .is_err());
    assert!(doc
        .to_json(CodecLimits {
            max_text_bytes: 8,
            ..limits
        })
        .is_err());
    assert!(CodecDocument::from_json(
        &text,
        CodecLimits {
            max_text_bytes: 8,
            ..limits
        }
    )
    .is_err());
}
#[test]
fn raw_padding_reserved_and_wire_states_are_not_defaulted() {
    let limits = CodecLimits::default();
    let mut doc = CodecDocument::from_bytes(CODEC_CMTS, limits).unwrap();
    doc.header.format_version.minor = 37;
    if let MeasurementFields::Cmts(capture) = &mut doc.measurement {
        capture.ccap_id_raw[255] = 0xab;
        capture.pre_eq_raw = 17;
    } else {
        panic!("wrong fixture");
    }
    let bytes = doc.to_bytes(limits).unwrap();
    assert_eq!(doc, CodecDocument::from_bytes(&bytes, limits).unwrap());
    let mut doc = CodecDocument::from_bytes(CODEC_LATENCY, limits).unwrap();
    if let MeasurementFields::Latency(capture) = &mut doc.measurement {
        assert_eq!(capture.flows[0].snapshots[0].bin_counts[0], u64::MAX);
        capture.flows[0].snapshots[0].reserved = u32::MAX;
        capture.flows[0].sf_label_bytes[15] = 0xff;
    } else {
        panic!("wrong fixture");
    }
    let bytes = doc.to_bytes(limits).unwrap();
    assert_eq!(doc, CodecDocument::from_bytes(&bytes, limits).unwrap());
    if let MeasurementFields::Latency(capture) = &mut doc.measurement {
        capture.flows[0].snapshots[0].bin_counts.pop();
    }
    assert_eq!(doc.to_bytes(limits).unwrap_err().field, "bin_counts");
}

#[test]
fn iq_signed_markers_and_compact_skip_assignments_round_trip() {
    let limits = CodecLimits::default();
    for source in [
        CHANNEL_ESTIMATE,
        CONSTELLATION,
        UPSTREAM_PRE_EQ,
        UPSTREAM_PRE_EQ_LAST,
    ] {
        let mut doc = CodecDocument::from_bytes(source, limits).unwrap();
        let raw = match &mut doc.measurement {
            MeasurementFields::ChannelEstimate(capture) => &mut capture.raw_samples,
            MeasurementFields::Constellation(capture) => &mut capture.raw_iq,
            MeasurementFields::UpstreamCurrent(capture)
            | MeasurementFields::UpstreamLast(capture) => &mut capture.samples.raw_samples,
            _ => panic!("wrong fixture"),
        };
        raw[..4].copy_from_slice(&[0x80, 0, 0x80, 0]);
        let bytes = doc.to_bytes(limits).unwrap();
        assert_eq!(
            doc,
            CodecDocument::from_json(
                &CodecDocument::from_bytes(&bytes, limits)
                    .unwrap()
                    .to_json(limits)
                    .unwrap(),
                limits
            )
            .unwrap()
        );
    }
    let mut doc = CodecDocument::from_bytes(MODULATION_PROFILE, limits).unwrap();
    if let MeasurementFields::Modulation(capture) = &mut doc.measurement {
        capture.profiles[0].schemes = vec![SchemeFields::Skip {
            main_code: 255,
            skip_code: 3,
            subcarriers: 9,
        }];
    } else {
        panic!("wrong fixture");
    }
    assert_eq!(
        doc,
        CodecDocument::from_bytes(&doc.to_bytes(limits).unwrap(), limits).unwrap()
    );
}
#[test]
fn checked_nested_counts_and_unsupported_inputs_are_rejected() {
    let limits = CodecLimits::default();
    let mut doc = CodecDocument::from_bytes(FEC_SUMMARY, limits).unwrap();
    if let MeasurementFields::Fec(capture) = &mut doc.measurement {
        capture.profiles = vec![capture.profiles[0].clone(); 256];
    } else {
        panic!("wrong fixture");
    }
    assert_eq!(doc.to_bytes(limits).unwrap_err().field, "profile_count");
    for input in [b"BAD!\x01\0".as_slice(), b"PNMi", b"PNN\x01\x01\0\0\0\0\0"] {
        assert!(CodecDocument::from_bytes(input, limits).is_err());
    }
    for input in [
        RXMER,
        CHANNEL_ESTIMATE,
        CONSTELLATION,
        HISTOGRAM,
        UPSTREAM_PRE_EQ,
        UPSTREAM_PRE_EQ_LAST,
        FEC_SUMMARY,
        SPECTRUM,
        MODULATION_PROFILE,
        CODEC_CMTS,
        CODEC_LATENCY,
    ] {
        assert!(CodecDocument::from_bytes(&input[..input.len() - 1], limits).is_err());
    }
}
