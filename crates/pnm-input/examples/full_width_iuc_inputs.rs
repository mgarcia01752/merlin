// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0

//! Reproduce the two synthetic PNM engineering references and the ten measured
//! inputs passed to the desktop's saved-project encoder. No execution outcomes
//! or receiver observations are manufactured by this fixture builder.

use docsis_ofdm_fec::scenario::FrequencyGrid;
use docsis_ofdma::api::BasicOfdmaConfiguration;
use pnm_input::{
    upstream::{MeasuredExperiment, RxmerCapture, SyntheticRxmerCapture},
    RandomVariation, RxmerRecipe,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{error::Error, fs, path::Path};

/// Returns a constructed measurement fixture or its input, generation or file error.
type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Basic takes active-center bounds. The distinct nominal envelope is metadata.
const NOMINAL_LOW_HZ: u32 = 85_000_000;
const NOMINAL_HIGH_HZ: u32 = 181_000_000;
const ORIGIN_HZ: u32 = 81_800_000;
const LOWER_CENTER_HZ: u32 = 85_600_000;
const EXCLUSIVE_UPPER_CENTER_HZ: u32 = 180_400_000;
const HZ_PER_KHZ: u32 = 1000;
const MEAN_DB: f64 = 32.0;
const RESIDUAL_SD_DB: f64 = 0.5;
const TILT_DB: f64 = -4.0;
const CAPTURE_EPOCH: u32 = 1_700_000_000;
const SYNTHETIC_INTERFACE: u32 = 101;
const SYNTHETIC_CM: [u8; 6] = [2, 0, 0, 0, 0, 1];
const SYNTHETIC_CMTS: [u8; 6] = [2, 0, 0, 0, 0, 2];
const SYMBOLS_PER_FRAME: u8 = 6;
const FRAMES_PER_GRANT: u8 = 1;
const PER_GRANT_TIMEOUT_MS: u64 = 300_000;
const PROFILES: [(u8, &str); 5] = [
    (9, "2048qam"),
    (10, "1024qam"),
    (11, "512qam"),
    (12, "256qam"),
    (13, "16qam"),
];

/// Pairs an example's carrier spacing in kilohertz with its pilot pattern and seed.
#[derive(Clone, Copy)]
struct Mode {
    spacing_khz: u8,
    pilot_pattern: docsis_ofdma::api::PilotPatternId,
    random_seed: u32,
}

const MODES: [Mode; 2] = [
    Mode {
        spacing_khz: 50,
        pilot_pattern: 1,
        random_seed: 50_181,
    },
    Mode {
        spacing_khz: 25,
        pilot_pattern: 8,
        random_seed: 25_181,
    },
];

impl Mode {
    fn grid(self) -> FrequencyGrid {
        let spacing_hz = u32::from(self.spacing_khz) * HZ_PER_KHZ;
        FrequencyGrid {
            zero_frequency_hz: ORIGIN_HZ,
            first_subcarrier_index: ((LOWER_CENTER_HZ - ORIGIN_HZ) / spacing_hz) as u16,
            sample_count: ((EXCLUSIVE_UPPER_CENTER_HZ - LOWER_CENTER_HZ) / spacing_hz) as usize,
            spacing_hz,
        }
    }

    fn basic_request(self, iuc: docsis_ofdma::api::IntervalUsageCode) -> Value {
        let profiles: Vec<_> = PROFILES
            .into_iter()
            .map(|(id, loading)| {
                json!({"iuc": id, "default_modulation": loading,
                   "default_pilot_pattern": self.pilot_pattern})
            })
            .collect();
        json!({
            "format": "merlin.ofdma", "schema_version": 1,
            "channel": {
                "lower_frequency_hz": LOWER_CENTER_HZ, "upper_frequency_hz": EXCLUSIVE_UPPER_CENTER_HZ,
                "subcarrier_zero_hz": ORIGIN_HZ, "subcarrier_spacing_khz": self.spacing_khz,
                "symbols_per_frame": SYMBOLS_PER_FRAME,
            },
            "iuc_profiles": profiles,
            "simulation": {"selected_iuc": iuc, "frames": FRAMES_PER_GRANT}
        })
    }
}

/// Summarizes the average, tilt, detrended deviation and extrema of RxMER readings in decibels.
#[derive(Serialize)]
struct Fit {
    mean_db: f64,
    tilt_db: f64,
    detrended_population_sd_db: f64,
    minimum_db: f64,
    maximum_db: f64,
}

// Normalized physical center frequency on the equally spaced raster, [-0.5,+0.5].
// A least-squares slope against x therefore reports the full edge-to-edge tilt.
fn coordinate(index: usize, count: usize) -> f64 {
    index as f64 / (count - 1) as f64 - 0.5
}

fn fit(values: &[f64]) -> Fit {
    let count = values.len();
    let mean = values.iter().sum::<f64>() / count as f64;
    let mut cross = 0.0;
    let mut sum_x_squared = 0.0;
    for (index, &value) in values.iter().enumerate() {
        let x = coordinate(index, count);
        cross += x * (value - mean);
        sum_x_squared += x * x;
    }
    let tilt = cross / sum_x_squared;
    let sum_squared_residual = values
        .iter()
        .enumerate()
        .map(|(index, value)| (value - mean - tilt * coordinate(index, count)).powi(2))
        .sum::<f64>();
    Fit {
        mean_db: mean,
        tilt_db: tilt,
        detrended_population_sd_db: (sum_squared_residual / count as f64).sqrt(),
        minimum_db: values.iter().copied().fold(f64::INFINITY, f64::min),
        maximum_db: values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    }
}

fn exact_readings(values: &[Option<f64>]) -> Result<Vec<f64>> {
    values
        .iter()
        .copied()
        .collect::<Option<_>>()
        .ok_or_else(|| {
            "unexpected unavailable observation inside the contiguous full-width allocation".into()
        })
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    fs::write(path, bytes)?;
    Ok(())
}

fn capture(mode: Mode, path: &Path) -> Result<RxmerCapture> {
    let grid = mode.grid();
    let recipe = RxmerRecipe {
        random_variation: Some(RandomVariation {
            standard_deviation_db: RESIDUAL_SD_DB,
            seed: mode.random_seed,
        }),
        ..Default::default()
    };
    let baseline = vec![Some(MEAN_DB); grid.sample_count];
    let raw = exact_readings(&recipe.apply(&grid, &baseline, 1, 1)?)?;
    let noise = fit(&raw);
    let levels: Vec<_> = raw
        .iter()
        .enumerate()
        .map(|(index, value)| {
            let x = coordinate(index, raw.len());
            let residual = value - noise.mean_db - noise.tilt_db * x;
            MEAN_DB + TILT_DB * x + residual * RESIDUAL_SD_DB / noise.detrended_population_sd_db
        })
        .collect();
    let request = json!({
        "format":"merlin.upstream.synthetic-rxmer-request","schema_version":1,
        "capture_time_epoch_seconds": CAPTURE_EPOCH, "if_index":SYNTHETIC_INTERFACE,
        "ccap_id":"full-width.synthetic.merlin.invalid", "rpd_id":[0,0,0,0,0,0], "rpd_port":0,
        "cm_mac":SYNTHETIC_CM, "number_of_averages":1, "pre_eq_enabled":false,
        "subcarrier_zero_hz":ORIGIN_HZ, "first_active_subcarrier":grid.first_subcarrier_index,
        "subcarrier_spacing_khz":mode.spacing_khz, "values":{"kind":"samples","readings_db":levels},
        "range_policy":"reject"
    });
    let generated = SyntheticRxmerCapture::from_json(&serde_json::to_string(&request)?)?;
    let binary = generated.capture().original_bytes();
    fs::write(path.join("synthetic-cmts-rxmer.bin"), binary)?;
    // Independent read back from the exact file exported to the engineering reference.
    let decoded = RxmerCapture::from_pnm(&fs::read(path.join("synthetic-cmts-rxmer.bin"))?)?;
    let observed = exact_readings(decoded.readings_db())?;
    let differences = observed
        .iter()
        .zip(&levels)
        .map(|(after, before)| after - before);
    let max_abs = differences.clone().map(f64::abs).fold(0.0, f64::max);
    let rms = (differences.map(|d| d * d).sum::<f64>() / observed.len() as f64).sqrt();
    let first = grid.frequency(0)?;
    let last = grid.frequency(grid.sample_count - 1)?;
    let header = decoded.header();
    let summary = json!({
        "origin":"synthetic CMTS RxMER, generated offline; no hardware capture",
        "sha256":decoded.original_sha256(), "seed":mode.random_seed,
        "generator":"MERLIN RxmerRecipe seeded ChaCha8 StandardNormal, stream 0; remove OLS mean and tilt, normalize population residual SD, add requested mean and tilt",
        "requested":{"mean_db":MEAN_DB,"detrended_population_sd_db":RESIDUAL_SD_DB,"tilt_db":TILT_DB,
                     "trend_low_db":MEAN_DB-TILT_DB/2.0,"trend_high_db":MEAN_DB+TILT_DB/2.0},
        "carrier_geometry":{"nominal_low_hz":NOMINAL_LOW_HZ,"nominal_high_hz":NOMINAL_HIGH_HZ,
              "carrier_zero_hz":header.subcarrier_zero_hz, "spacing_khz":header.subcarrier_spacing_khz,
              "first_index":header.first_active_subcarrier,"last_index":usize::from(header.first_active_subcarrier)+grid.sample_count-1,
              "first_center_hz":first,"last_center_hz":last, "count":header.data_length_bytes,
              "active_lower_edge_hz":first-grid.spacing_hz/2,"active_upper_edge_hz":last+grid.spacing_hz/2},
        "before_quantization":fit(&levels),"after_binary_decode":fit(&observed),
        "quarter_db_quantization":{"maximum_absolute_difference_db":max_abs,"rms_difference_db":rms},
        "header":header,"byte_count":binary.len()
    });
    write_json(&path.join("verification.json"), &summary)?;
    // The native generator's sidecar includes its entire reproducible "request".
    fs::write(path.join("provenance.json"), generated.to_json()?)?;
    Ok(decoded)
}

fn measured_input(
    mode: Mode,
    iuc: docsis_ofdma::api::IntervalUsageCode,
    capture: &RxmerCapture,
) -> Result<Vec<u8>> {
    let basic = BasicOfdmaConfiguration::from_json(&serde_json::to_vec(&mode.basic_request(iuc))?)
        .map_err(|e| format!("{} kHz IUC {iuc}: {e:?}", mode.spacing_khz))?;
    let mut document = basic.document().clone();
    document.presets[0].description = format!("Synthetic 5–204 MHz high-split; nominal 85–181 MHz OFDMA envelope, centered at 133 MHz. Active carrier centers use [85.6, 180.4) MHz on the {} kHz raster.", mode.spacing_khz);
    document.simulation.timeout_ms = PER_GRANT_TIMEOUT_MS;
    let header = capture.header();
    let evidence = format!("MERLIN synthetic CCAP-OSSI I18 Table 410, MS-octet first, Boolean 0/1. ChaCha8 seed {}, 32 dB mean, 0.5 dB detrended population SD, -4 dB tilt. SHA-256 {}.", mode.random_seed, capture.original_sha256());
    let candidate = json!({
        "format":"merlin.upstream.measured-experiment","schema_version":1,"configuration":document,
        "association":{"ccap_id_raw":header.ccap_id_raw,"if_index":header.if_index,
            "rpd_id":header.rpd_id, "rpd_port":header.rpd_port, "cmts_mac":SYNTHETIC_CMTS,
            "earliest_epoch_seconds":CAPTURE_EPOCH,"latest_epoch_seconds":CAPTURE_EPOCH,
            "adapter_evidence":evidence},
        "ucd_fragments":[],"rxmer":[{"id":1,"bytes":capture.original_bytes()}],
        "rxmer_policy":"single","rxmer_offsets":null,"pre_eq_initial":null,
        "pre_eq_initial_id":1,"pre_eq_events":[],"probes":[]
    });
    let source = serde_json::to_vec(&candidate)?;
    MeasuredExperiment::from_json(&source)?.admit()?;
    Ok(source)
}

/// Generates the reference inputs without changing previously generated files.
///
/// # Arguments
/// One new output directory with an existing parent, on the command line.
///
/// # Returns
/// Two PNM datasets and ten natively admitted measured inputs.
///
/// # Errors
/// Fails if the destination exists, I/O fails, or any dataset fails admission.
fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1);
    let root = args.next().ok_or("expected a new output directory")?;
    if args.next().is_some() {
        return Err("expected exactly one output directory".into());
    }
    let root = Path::new(&root);
    fs::create_dir(root)?;
    for mode in MODES {
        let path = root.join(format!("{}khz", mode.spacing_khz));
        fs::create_dir(&path)?;
        let measurements = path.join("measurements");
        fs::create_dir(&measurements)?;
        let observed = capture(mode, &measurements)?;
        for (iuc, _) in PROFILES {
            let source = measured_input(mode, iuc, &observed)?;
            fs::write(path.join(format!("iuc-{iuc:02}.measured.json")), source)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use merlin_api::ExecutionPolicy;
    use pnm_input::project::Project;

    // Expectations are independent of the generator's frequency-bound arithmetic.
    const RASTERS: [(u8, u16, u16, usize, u8); 2] =
        [(25, 152, 3943, 4096, 8), (50, 76, 1971, 2048, 1)];
    const FULL_PAYLOAD_BITS: u64 = 8_388_608;
    const FULL_MINISLOTS: usize = 237;
    const SINGLE_QUARTER_DB_MAX_ERROR: f64 = 0.125;

    #[test]
    fn shared_binaries_preserve_active_centers_and_the_requested_rxmer_statistics() -> Result<()> {
        for (spacing, first, last, _, _) in RASTERS {
            let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/measurements/upstream/rxmer/full-width-iuc-performance")
                .join(format!("{spacing}khz"));
            let raw = fs::read(folder.join("synthetic-cmts-rxmer.bin"))?;
            let sidecar: Value =
                serde_json::from_slice(&fs::read(folder.join("provenance.json"))?)?;
            let summary: Value =
                serde_json::from_slice(&fs::read(folder.join("verification.json"))?)?;
            let reproduced = SyntheticRxmerCapture::from_json(&sidecar["request"].to_string())?;
            assert_eq!(reproduced.capture().original_bytes(), raw);
            let observed = RxmerCapture::from_pnm(&raw)?;
            assert_eq!(sidecar["binary_sha256"], observed.original_sha256());
            assert_eq!(summary["sha256"], observed.original_sha256());
            assert_eq!(raw.get(..6), Some(b"PNNi\x02\x00".as_slice()));
            let header = observed.header();
            assert_eq!(header.capture_time_epoch_seconds, CAPTURE_EPOCH);
            assert_eq!(header.subcarrier_zero_hz, ORIGIN_HZ);
            assert_eq!(header.cm_mac, SYNTHETIC_CM);
            assert_eq!(header.if_index, SYNTHETIC_INTERFACE);
            assert_eq!(header.rpd_id, [0; 6]);
            assert_eq!(header.rpd_port, 0);
            assert_eq!(header.number_of_averages, 1);
            assert_eq!(
                usize::try_from(header.data_length_bytes)?,
                observed.readings_db().len()
            );
            assert_eq!(observed.header().first_active_subcarrier, first);
            assert_eq!(observed.header().subcarrier_spacing_khz, spacing);
            assert_eq!(observed.readings_db().len(), usize::from(last - first + 1));
            assert_eq!(observed.pre_eq_enabled(), Some(false));
            let readings: Vec<f64> =
                serde_json::from_value(sidecar["request"]["values"]["readings_db"].clone())?;
            let before = fit(&readings);
            let roundoff_tolerance = 1e-10;
            assert!((before.mean_db - MEAN_DB).abs() < roundoff_tolerance);
            assert!((before.tilt_db - TILT_DB).abs() < roundoff_tolerance);
            assert!(
                (before.detrended_population_sd_db - RESIDUAL_SD_DB).abs() < roundoff_tolerance
            );
            let decoded = exact_readings(observed.readings_db())?;
            for (&full_precision, &wire) in readings.iter().zip(&decoded) {
                assert!((full_precision - wire).abs() <= SINGLE_QUARTER_DB_MAX_ERROR);
            }
            assert_eq!(decoded.len(), readings.len());
            let actual = fit(&decoded);
            assert_eq!(
                summary["after_binary_decode"],
                serde_json::to_value(actual)?
            );
        }
        Ok(())
    }

    #[test]
    fn original_seeds_reproduce_both_pnm_binaries() -> Result<()> {
        for mode in MODES {
            let generated = tempfile::tempdir()?;
            let reproduced = capture(mode, generated.path())?;
            let directory = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../examples/measurements/upstream/rxmer/full-width-iuc-performance")
                .join(format!("{}khz", mode.spacing_khz));
            assert_eq!(
                reproduced.original_bytes(),
                fs::read(directory.join("synthetic-cmts-rxmer.bin"))?
            );
        }
        Ok(())
    }

    #[test]
    fn every_desktop_project_restores_the_exact_measurement_profile_and_payload() -> Result<()> {
        let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
        for (spacing, first, last, fft, pilot) in RASTERS {
            let mode = format!("{spacing}khz");
            let binary = fs::read(
                examples
                    .join("measurements/upstream/rxmer/full-width-iuc-performance")
                    .join(&mode)
                    .join("synthetic-cmts-rxmer.bin"),
            )?;
            for iuc in 9..=13 {
                let path = examples
                    .join("workbench/upstream/full-width-iuc-performance")
                    .join(&mode)
                    .join(format!("iuc-{iuc:02}.merlin.json"));
                let bytes = fs::read(path)?;
                let envelope: Value = serde_json::from_slice(&bytes)?;
                let source = envelope["contents"]["input"]["document"].as_str().unwrap();
                let input = MeasuredExperiment::from_json(source.as_bytes())?;
                assert_eq!(input.rxmer.len(), 1);
                assert_eq!(input.rxmer[0].bytes, binary);
                assert_eq!(input.rxmer_policy, "single");
                assert!(input.pre_eq_initial.is_none());
                assert!(input.pre_eq_events.is_empty());
                let config = &input.configuration;
                assert_eq!(config.simulation.selected_iuc, iuc);
                assert_eq!(config.simulation.source_seed, 1);
                assert_eq!(config.simulation.frames, 1);
                assert!(config.simulation.channel.is_none());
                assert!(config.simulation.synthetic_pre_eq.is_none());
                assert!(config.simulation.synthetic_rxmer.is_none());
                assert_eq!(config.simulation.estimator, "frame_flat_ls");
                assert_eq!(config.simulation.ldpc_iterations, 50);
                assert_eq!(config.simulation.timeout_ms, PER_GRANT_TIMEOUT_MS);
                assert_eq!(config.simulation.minislots.len(), FULL_MINISLOTS);
                assert_eq!(config.presets[0].assignment.assigned_iucs, [iuc]);
                let channel = &config.presets[0].channel;
                assert_eq!(channel.encompassed_bandwidth_hz, 94_800_000);
                assert_eq!(channel.frame_symbols, 6);
                assert_eq!(channel.subcarrier_zero_hz, 81_800_000);
                assert_eq!(channel.excluded_bands.len(), 2);
                assert_eq!(channel.excluded_bands[0].first, 0);
                assert_eq!(channel.excluded_bands[0].last, first - 1);
                assert_eq!(channel.excluded_bands[1].first, last + 1);
                assert_eq!(usize::from(channel.excluded_bands[1].last), fft - 1);
                let advertised: Vec<_> = channel.bursts.iter().map(|b| b.iuc).collect();
                assert_eq!(advertised, [9, 10, 11, 12, 13]);
                for (burst, bits_per_symbol) in channel.bursts.iter().zip([11, 10, 9, 8, 4]) {
                    let groups = burst.data_profile.as_ref().unwrap();
                    assert_eq!(groups.len(), 1);
                    assert_eq!(groups[0].modulation_index, bits_per_symbol);
                    assert_eq!(groups[0].pilot_pattern, pilot);
                    assert_eq!(
                        usize::from(groups[0].additional_minislots) + 1,
                        FULL_MINISLOTS
                    );
                }
                let session = Project::from_bytes(&bytes)?.upstream_simulation()?;
                let preview = session.preview()?;
                assert_eq!(
                    preview.execution.policy,
                    ExecutionPolicy::Payload {
                        requested_bits: FULL_PAYLOAD_BITS
                    }
                );
                assert_eq!(preview.source_bits as u64, FULL_PAYLOAD_BITS);
                assert!(preview.execution.grants.unwrap() > 1);
            }
        }
        Ok(())
    }
}
