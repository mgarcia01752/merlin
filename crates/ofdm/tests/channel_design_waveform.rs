/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Downstream design scenarios on the actual transmitter, receiver and BCH/LDPC path.
#![cfg(feature = "high-level-api")]
mod acquisition_support;
use docsis_ofdm_fec::{
    api::{
        ChannelDesignRequest, ChannelFilterSettings, EchoPreset, FrequencyGrid, IndependentEcho,
        ReflectionCoefficient, ReflectionTunnel,
    },
    signal_processing::receiver::channel_estimation::ReceiverMode,
    simulation::{
        channel::{
            constellation::ConstellationSelection, run_channel, ChannelJobLimits,
            ChannelRunSettings,
        },
        test_points::{NoopObserver, TestPointProbe},
    },
    transmission::SubcarrierSpacing,
};
use std::{sync::atomic::AtomicBool, time::Duration};

#[test]
fn actual_receiver_transfer_and_payload_on_physical_designs() {
    let (mut transmission, layout) =
        acquisition_support::acquisition_setup(SubcarrierSpacing::Khz50, false);
    transmission.time_interleaver_depth = 32; // Match the published CLI fixture.
    let unity = ChannelDesignRequest::unity(FrequencyGrid {
        zero_frequency_hz: layout.zero_frequency_hz,
        first_subcarrier_index: 0,
        spacing_hz: transmission.subcarrier_spacing.frequency_hz(),
        sample_count: transmission.subcarrier_spacing.fft_samples() as usize,
    });
    let mut short = unity.clone();
    short.preset = EchoPreset::Short;
    short.echoes = short.preset.echoes();
    let mut multiple = short.clone();
    multiple.echoes.extend(EchoPreset::Medium.echoes());
    let mut cavity = unity.clone();
    cavity.tunnel = Some(ReflectionTunnel {
        line_ohms: 75.0,
        near: ReflectionCoefficient::Resistance { ohms: 50.0 },
        far: ReflectionCoefficient::Resistance { ohms: 112.5 },
        separation_metres: 59.9584916,
        velocity_factor: 0.8,
        one_way_loss_db: 0.0,
        maximum_round_trips: 2,
        minimum_level_dbc: -100.0,
    });
    let mut long = unity.clone();
    long.echoes = vec![IndependentEcho {
        enabled: true,
        delay_us: 10.0,
        level_dbc: -22.0,
        phase_degrees: 0.0,
    }];
    for (case, recipe, mode, expect_clean) in [
        ("unity", &unity, ReceiverMode::MerlinChannelEstimated, true),
        (
            "short/reference",
            &short,
            ReceiverMode::CmChannelEstimated,
            true,
        ),
        ("short/pilot", &short, ReceiverMode::PilotEstimated, true),
        (
            "short/MCE",
            &short,
            ReceiverMode::MerlinChannelEstimated,
            true,
        ),
        (
            "multiple/MCE",
            &multiple,
            ReceiverMode::MerlinChannelEstimated,
            true,
        ),
        (
            "cavity/MCE",
            &cavity,
            ReceiverMode::MerlinChannelEstimated,
            true,
        ),
        (
            "beyond guard/reference",
            &long,
            ReceiverMode::CmChannelEstimated,
            false,
        ),
    ] {
        let mut settings = ChannelRunSettings::new(transmission.clone(), layout.clone());
        settings.duration = Duration::from_millis(1);
        settings.impairments.seed = 41;
        settings.impairments.noise =
            docsis_ofdm_fec::signal_processing::channel::impairments::NoiseModel::Awgn {
                sample_power: 1e-5,
            };
        settings.receiver_mode = mode;
        settings.channel_filter = ChannelFilterSettings::Designed {
            recipe: Box::new(recipe.clone()),
        };
        settings.constellation = Some(ConstellationSelection {
            requested_pairs: 512,
            ..Default::default()
        });
        let run = run_channel(
            &settings,
            &ChannelJobLimits::default(),
            &AtomicBool::new(false),
            &mut TestPointProbe::disabled(),
            &mut NoopObserver,
            |_| {},
        )
        .unwrap();
        let totals = &run.summary;
        eprintln!("{case}: status={:?} MER={:?} dB compared={} errors={} clean={} corrected={} UFEC={} PLC={} NCP={} retained IQ={}",
            run.status,totals.measured_mer_db,totals.comparison.bits_tested,totals.comparison.bit_errors,
            totals.fec.clean_codewords(),totals.fec.corrected_codewords(),totals.fec.uncorrectable_codewords(),
            totals.plc_frames,totals.accepted_ncp_fields,run.constellation.as_ref().map_or(0,|c|c.pairs.len()));
        if expect_clean {
            assert!(totals.comparison.bits_tested > 0, "{case}");
            assert_eq!(totals.comparison.bit_errors, 0, "{case}");
            assert_eq!(totals.fec.uncorrectable_codewords(), 0, "{case}");
            assert!(
                !run.constellation.as_ref().unwrap().pairs.is_empty(),
                "{case}"
            );
        } else {
            assert!(
                totals.fec.uncorrectable_codewords() > 0 || totals.comparison.bit_errors > 0,
                "The strong excess-guard echo should impair actual decoding."
            );
        }
    }
}
