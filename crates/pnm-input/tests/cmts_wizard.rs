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
                    skip_modulation: None,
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

#[test]
fn misplaced_plc_reports_the_computed_protected_lower_edge() {
    let settings = TransmissionSettings::default();
    for (reference, requested_hz) in [
        (PlcReference::FirstCarrier, 450_000_000),
        (PlcReference::GroupCenter, 450_187_500),
    ] {
        let design = CmtsDesign {
            plc_reference: reference,
            plc_hz: Some(requested_hz),
            ..Default::default()
        };
        let message = design.build(&settings).err().unwrap();
        assert!(message.message().contains("447.2 MHz"));
        assert!(message.message().contains("1 MHz grid"));
    }
    let corrected = CmtsDesign {
        plc_hz: Some(449_800_000),
        ..Default::default()
    };
    assert_eq!(
        corrected.build(&settings).unwrap().protected_hz.start,
        447_000_000
    );
}

#[test]
fn profile_catalog_round_trips_all_eight_ids_without_combining_their_loadings() {
    let mut design = CmtsDesign::default();
    let settings = TransmissionSettings::default();
    for id in 1..MAX_CMTS_PROFILES as u8 {
        design.other_profiles.push(CmtsProfile {
            profile_id: id,
            base: DataModulation::Qam64,
            spans: vec![],
            origins: Default::default(),
        });
    }
    let profiles = design.build_profiles(&settings).unwrap();
    let encoded = profile_export::encode_profiles(&profiles, design.epoch).unwrap();
    let capture =
        CaptureLoader::profile_capture(&NamedCapture::new("eight.bin", encoded.clone()).unwrap())
            .unwrap();
    assert_eq!(capture.profile_ids(), &[0, 1, 2, 3, 4, 5, 6, 7]);
    for dpd in &profiles {
        assert_eq!(
            capture
                .simulation_profile(dpd.profile_id())
                .unwrap()
                .carriers()
                .iter()
                .map(|c| c.bit_loading)
                .collect::<Vec<_>>(),
            dpd.carriers()
                .iter()
                .map(|c| c.bit_loading)
                .collect::<Vec<_>>()
        );
        profile_export::verify_design(&design, &settings, dpd.profile_id().value(), &encoded)
            .unwrap();
    }
    design.other_profiles[0].profile_id = 0;
    assert!(design.build_profiles(&settings).is_err());
    let mut ninth = design.other_profiles[0].clone();
    design.other_profiles[0].profile_id = 1;
    ninth.profile_id = 8;
    design.other_profiles.push(ninth);
    assert!(design.build_profiles(&settings).is_err());
}

#[test]
fn physical_bandwidth_matches_per_symbol_mapping_for_mixed_loadings() {
    use docsis_ofdm_fec::transmission::layout::physical::PILOT_PERIOD_SYMBOLS;
    use docsis_ofdm_fec::transmission::layout::{CarrierLayout, PhysicalCarrierRole};
    for spacing in [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50] {
        let settings = TransmissionSettings {
            subcarrier_spacing: spacing,
            ..Default::default()
        };
        let mut design = CmtsDesign::default();
        let uniform = design
            .build(&settings)
            .unwrap()
            .profile_bandwidth()
            .unwrap();
        design.spans.push(ModulationSpan {
            skip_modulation: None,
            band: CarrierBand {
                start_hz: 490_000_000,
                end_hz: 520_000_000,
            },
            modulation: DataModulation::Qam1024,
            label: "Upper".into(),
        });
        let channel = design.build(&settings).unwrap();
        let physical = CarrierLayout::new(&settings, channel.ocd.configuration().layout()).unwrap();
        let mut counts = std::collections::BTreeMap::new();
        let mut pilots = 0u64;
        let first = usize::from(channel.dpd.grid().first_subcarrier_index);
        for symbol in 0..PILOT_PERIOD_SYMBOLS {
            let assigned = physical.symbol_roles(symbol);
            for (role, carrier) in assigned[first..].iter().zip(channel.dpd.carriers()) {
                match role {
                    PhysicalCarrierRole::Data => {
                        *counts.entry(carrier.bit_loading.unwrap()).or_insert(0u64) += 1
                    }
                    PhysicalCarrierRole::ContinuousPilot | PhysicalCarrierRole::ScatteredPilot => {
                        pilots += 1
                    }
                    _ => {}
                }
            }
        }
        let report = channel.profile_bandwidth().unwrap();
        assert_eq!(report.loadings.len(), 2);
        assert_eq!(uniform.data_hz, report.data_hz);
        assert_eq!(uniform.occupied_hz, report.occupied_hz);
        assert!(report.gross_bps > uniform.gross_bps);
        let weight = f64::from(spacing.frequency_hz()) / PILOT_PERIOD_SYMBOLS as f64;
        assert_eq!(report.pilot_hz, pilots as f64 * weight);
        let symbol_seconds =
            f64::from(spacing.fft_samples() + u32::from(settings.cyclic_prefix_samples))
                / f64::from(docsis_ofdm_fec::transmission::settings::SAMPLE_RATE_HZ);
        let mut total_rate = 0.0;
        for row in report.loadings {
            let count = counts[&row.bits_per_cell] as f64;
            assert_eq!(row.data_hz, count * weight);
            let expected = count * f64::from(row.bits_per_cell)
                / (PILOT_PERIOD_SYMBOLS as f64 * symbol_seconds);
            assert!((row.gross_bps - expected).abs() <= expected * f64::EPSILON * 2.0);
            total_rate += row.gross_bps;
        }
        assert_eq!(report.gross_bps, total_rate);
    }
}

#[test]
fn nearest_raster_respects_reference_ties_channel_edges_and_exclusions() {
    let settings = TransmissionSettings::default();
    for (reference, input, nearest) in [
        (PlcReference::FirstCarrier, 450_000_000, 449_800_000),
        (PlcReference::FirstCarrier, 450_300_000, 449_800_000),
        (PlcReference::GroupCenter, 450_000_000, 449_987_500),
        (PlcReference::FirstCarrier, 1, 410_800_000),
    ] {
        let design = CmtsDesign {
            plc_hz: Some(input),
            plc_reference: reference,
            ..Default::default()
        };
        assert_eq!(design.nearest_plc(&settings).unwrap(), Some(nearest));
        assert_eq!(design.plc_hz, Some(input));
    }
    let design = CmtsDesign {
        plc_hz: Some(450_000_000),
        exclusions: vec![CarrierBand {
            start_hz: 448_000_000,
            end_hz: 449_000_000,
        }],
        ..Default::default()
    };
    assert_eq!(design.nearest_plc(&settings).unwrap(), Some(451_800_000));
}

#[test]
fn documented_wizard_json_is_editable_and_transmitter_ready() {
    let reference = include_str!("../../../docs/user/api/projects.md");
    let (_, section) = reference
        .split_once("## Downstream CMTS wizard fields")
        .unwrap();
    let (_, fence) = section.split_once("```json\n").unwrap();
    let (example, _) = fence.split_once("\n```").unwrap();
    let design = CmtsDesign::from_json(example.as_bytes()).unwrap();
    let settings = TransmissionSettings::default();
    design.check_channel_plan(&settings).unwrap();
    design.check_transmitter(&settings).unwrap();
    let serialized = serde_json::to_value(&design).unwrap();
    assert_eq!(
        serialized,
        serde_json::from_str::<serde_json::Value>(example).unwrap()
    );
    let restored: CmtsDesign = serde_json::from_value(serialized).unwrap();
    assert_eq!(design.mac_address, restored.mac_address);
    assert_eq!(design.epoch, restored.epoch);
}

#[test]
fn skip_modulation_uses_physical_offsets_and_round_trips_every_carrier() {
    for spacing in [SubcarrierSpacing::Khz25, SubcarrierSpacing::Khz50] {
        let settings = TransmissionSettings {
            subcarrier_spacing: spacing,
            ..Default::default()
        };
        let mut design = CmtsDesign::default();
        let grid = design.grid(&settings).unwrap();
        // Deliberately start on the second physical carrier and finish one carrier before the edge.
        let first = grid.frequency(1).unwrap();
        let end = grid.frequency(grid.sample_count - 1).unwrap();
        let original = design.build(&settings).unwrap();
        design.spans.push(ModulationSpan {
            band: CarrierBand {
                start_hz: first,
                end_hz: end,
            },
            modulation: DataModulation::Qam64,
            skip_modulation: Some(DataModulation::Qam1024),
            label: String::new(),
        });
        let saved = serde_json::to_vec(&design).unwrap();
        let restored = CmtsDesign::from_json(&saved).unwrap();
        restored.check_transmitter(&settings).unwrap();
        let channel = restored.build(&settings).unwrap();
        let wire = profile_export::encode(&channel.dpd, design.epoch).unwrap();
        let capture =
            CaptureLoader::profile_capture(&NamedCapture::new("skip.bin", wire).unwrap()).unwrap();
        let decoded = capture
            .simulation_profile(channel.dpd.profile_id())
            .unwrap();
        for (offset, (before, after)) in original
            .dpd
            .carriers()
            .iter()
            .zip(decoded.carriers())
            .enumerate()
        {
            assert_eq!(before.carrier_type, after.carrier_type);
            let expected = if before.carrier_type != ProfileCarrierRole::Data
                || offset == 0
                || offset == grid.sample_count - 1
            {
                before.bit_loading
            } else if offset % 2 == 1 {
                Some(6)
            } else {
                Some(10)
            };
            assert_eq!(after.bit_loading, expected, "offset {offset}");
        }
    }
}
