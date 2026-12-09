/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Wire round trips and independent physical expectations for manually constructed profiles.
use docsis_ofdm_fec::api::*;
use pnm_input::{profile_export, CaptureLoader};

#[test]
fn both_spacings_round_trip_every_assignment_and_setting() {
    for spacing in [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50] {
        let settings = TransmissionSettings {
            subcarrier_spacing: spacing,
            ..Default::default()
        };
        let mut design = CmtsDesign {
            channel_id: 193,
            mac_address: [0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff],
            epoch: 123456789,
            profile_id: 3,
            ..Default::default()
        };
        for mixed in [false, true] {
            if mixed {
                design.exclusions = vec![CarrierBand {
                    start_hz: 490_000_000,
                    end_hz: 491_000_000,
                }];
                design.excluded_centers_hz = vec![480_000_000];
                design.spans = vec![ModulationSpan {
                    band: CarrierBand {
                        start_hz: 408_000_000,
                        end_hz: 500_000_000,
                    },
                    modulation: DataModulation::Qam64,
                    label: "lower band".into(),
                }];
            }
            let generated = design.build(&settings).unwrap();
            assert_eq!(generated.plc_first_hz, 410_800_000);
            assert_eq!(
                generated.plc_center_hz,
                match spacing {
                    SubcarrierSpacing::Khz25 => 410_987_500,
                    SubcarrierSpacing::Khz50 => 410_975_000,
                }
            );
            design.plc_reference = PlcReference::GroupCenter;
            design.plc_hz = Some(generated.plc_center_hz);
            let expected = design.build(&settings).unwrap();
            assert_eq!(expected.plc_first_hz, generated.plc_first_hz);
            let binary = profile_export::encode(&expected.dpd, design.epoch).unwrap();
            assert_eq!(
                &binary[..18],
                &[80, 78, 78, 10, 1, 0, 7, 91, 205, 21, 193, 170, 187, 204, 221, 238, 255, 1]
            );
            let capture = NamedCapture::new("roundtrip.bin", binary.clone()).unwrap();
            let decoded = CaptureLoader::profile(&capture, ProfileId::new(3).unwrap()).unwrap();
            assert_eq!(decoded.key(), expected.dpd.key());
            assert!(profile_export::encode(&decoded, design.epoch).is_err());
            assert_eq!(decoded.carriers().len(), expected.dpd.carriers().len());
            for (received, original) in decoded.carriers().iter().zip(expected.dpd.carriers()) {
                assert_eq!(
                    (received.carrier_type, received.bit_loading),
                    (original.carrier_type, original.bit_loading)
                );
            }
            let reopened =
                Ocd::from_profile(ProtocolScope::Docsis31, &decoded, OcdOverrides::default())
                    .unwrap();
            assert_eq!(
                reopened.configuration().layout(),
                expected.ocd.configuration().layout()
            );
            profile_export::verify_design(&design, &settings, 3, &binary).unwrap();
            assert!(profile_export::verify_design(&design, &settings, 2, &binary).is_err());
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("synthetic.bin");
            profile_export::save(&path, &expected.dpd, design.epoch).unwrap();
            assert!(profile_export::save(&path, &expected.dpd, 0).is_err());
            assert_eq!(std::fs::read(path).unwrap(), binary);
        }
    }
}
#[test]
fn all_nominal_bandwidths_and_invalid_geometry() {
    for spacing in [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50] {
        let choices = CmtsDesign::choices(spacing);
        for width in choices.bandwidth_hz {
            let settings = TransmissionSettings {
                occupied_bandwidth_hz: width,
                subcarrier_spacing: spacing,
                ..Default::default()
            };
            CmtsDesign::default().build(&settings).unwrap();
        }
    }
    let settings = TransmissionSettings::default();
    for hz in [400_000_000, 410_800_001, 410_825_000, 599_800_000] {
        assert!(CmtsDesign {
            plc_hz: Some(hz),
            ..Default::default()
        }
        .build(&settings)
        .is_err());
    }
    for (start, end) in [
        (412_000_000, 413_000_000),
        (497_000_001, 499_000_000),
        (490_000_000, 490_050_000),
        (489_000_000, 488_000_000),
        (408_000_000, 410_000_000),
    ] {
        assert!(CmtsDesign {
            exclusions: vec![CarrierBand {
                start_hz: start,
                end_hz: end
            }],
            ..Default::default()
        }
        .build(&settings)
        .is_err());
    }
    assert!(CmtsDesign::default()
        .build(&TransmissionSettings {
            roll_off_samples: 0,
            ..settings.clone()
        })
        .is_err());
    assert!(CmtsDesign::default()
        .build(&TransmissionSettings {
            roll_off_samples: 256,
            cyclic_prefix_samples: 192,
            ..settings.clone()
        })
        .is_err());
    assert!(CmtsDesign::default()
        .build(&TransmissionSettings {
            time_interleaver_depth: 17,
            ..settings
        })
        .is_err());
}
