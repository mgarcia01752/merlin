/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Bounded stdin/stdout parity and release benchmark driver; never writes intermediate captures.
use pnm::pnm::{
    codec::{CodecDocument, CodecLimits},
    parser::{
        parse_limits::ParseLimits,
        pnm_file::{DecodedPnm, PnmFile},
    },
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    hint::black_box,
    io::{Read, Write},
    time::Instant,
};

#[derive(Serialize)]
struct Inspect {
    codec_json: String,
    encoded: Vec<u8>,
}
#[derive(Serialize)]
struct Distribution {
    samples: usize,
    iterations: usize,
    minimum_ns: u128,
    median_ns: u128,
    maximum_ns: u128,
    p95_ns: Option<u128>,
    mad_ns: u128,
    throughput_mib_s: Option<f64>,
}
#[derive(Serialize)]
struct Bench {
    api: &'static str,
    operations: BTreeMap<&'static str, Distribution>,
    rss_bytes: Vec<u64>,
    peak_rss_bytes: Option<u64>,
    native_allocation_count: Option<u64>,
}
fn measure(
    mut operation: impl FnMut(),
    samples: usize,
    iterations: usize,
    bytes: usize,
) -> Distribution {
    operation();
    let mut times = Vec::new();
    for _ in 0..samples {
        let start = Instant::now();
        for _ in 0..iterations {
            operation();
        }
        times.push(start.elapsed().as_nanos() / iterations as u128);
    }
    times.sort();
    let median = times[times.len() / 2];
    let mut deviations = times
        .iter()
        .map(|sample| sample.abs_diff(median))
        .collect::<Vec<_>>();
    deviations.sort();
    Distribution {
        samples,
        iterations,
        minimum_ns: times[0],
        median_ns: median,
        maximum_ns: *times.last().unwrap(),
        p95_ns: if samples >= 20 {
            Some(times[(samples * 95).div_ceil(100) - 1])
        } else {
            None
        },
        mad_ns: deviations[deviations.len() / 2],
        throughput_mib_s: Some(
            bytes as f64 / (1024.0 * 1024.0) / (median.max(1) as f64 / 1_000_000_000.0),
        ),
    }
}
fn first_record(capture: &DecodedPnm<'_>) {
    match capture {
        DecodedPnm::RxMer(capture) => {
            black_box(capture.values_db().next());
        }
        DecodedPnm::CmtsUpstreamRxMer(capture) => {
            black_box(capture.samples().next());
        }
        DecodedPnm::ChannelEstimate(capture) => {
            black_box(capture.iq().next());
        }
        DecodedPnm::ConstellationDisplay(capture) => {
            black_box(capture.iq().next());
        }
        DecodedPnm::UpstreamPreEqualization(capture) => {
            black_box(capture.iq().next());
        }
        DecodedPnm::Histogram(capture) => {
            black_box(capture.dwell_counts().next());
        }
        DecodedPnm::FecSummary(capture) => {
            black_box(
                capture
                    .fec_summary_data
                    .first()
                    .and_then(|profile| profile.entries().next()),
            );
        }
        DecodedPnm::SpectrumAnalysis(capture) => {
            black_box(capture.amplitudes_db().next());
        }
        DecodedPnm::ModulationProfile(capture) => {
            black_box(
                capture
                    .profiles
                    .first()
                    .and_then(|profile| profile.schemes.first()),
            );
        }
        DecodedPnm::LatencyReport(capture) => {
            black_box(
                capture
                    .latency_data
                    .first()
                    .and_then(|flow| flow.snapshots.first()),
            );
        }
    }
}
fn rss(field: &str) -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        if parts.next()? == field {
            parts.next()?.parse::<u64>().ok()?.checked_mul(1024)
        } else {
            None
        }
    })
}
fn benchmark(input: &[u8], full: bool) -> Bench {
    let limits = CodecLimits::default();
    let doc = CodecDocument::from_bytes(input, limits).unwrap();
    let text = doc.to_json(limits).unwrap();
    let file = PnmFile::from_bytes(input);
    let decoded = file.decode(ParseLimits::default()).unwrap();
    let (samples, iterations, cycles) = if full { (21, 3, 64) } else { (5, 1, 8) };
    let mut operations = BTreeMap::new();
    operations.insert(
        "binary_decode",
        measure(
            || {
                black_box(CodecDocument::from_bytes(black_box(input), limits).unwrap());
            },
            samples,
            iterations,
            input.len(),
        ),
    );
    operations.insert(
        "typed_record_access",
        measure(
            || first_record(black_box(&decoded)),
            samples,
            iterations,
            input.len(),
        ),
    );
    operations.insert(
        "analysis_json",
        measure(
            || {
                black_box(decoded.to_json(limits.max_text_bytes).unwrap());
            },
            samples,
            iterations,
            input.len(),
        ),
    );
    operations.insert(
        "codec_json",
        measure(
            || {
                black_box(doc.to_json(limits).unwrap());
            },
            samples,
            iterations,
            input.len(),
        ),
    );
    operations.insert(
        "text_deserialize",
        measure(
            || {
                black_box(CodecDocument::from_json(black_box(&text), limits).unwrap());
            },
            samples,
            iterations,
            input.len(),
        ),
    );
    operations.insert(
        "binary_encode",
        measure(
            || {
                black_box(doc.to_bytes(limits).unwrap());
            },
            samples,
            iterations,
            input.len(),
        ),
    );
    operations.insert(
        "round_trip",
        measure(
            || {
                let document = CodecDocument::from_bytes(input, limits).unwrap();
                black_box(
                    CodecDocument::from_json(&document.to_json(limits).unwrap(), limits)
                        .unwrap()
                        .to_bytes(limits)
                        .unwrap(),
                );
            },
            samples,
            iterations,
            input.len(),
        ),
    );
    operations
        .get_mut("typed_record_access")
        .unwrap()
        .throughput_mib_s = None;
    let mut rss_bytes = Vec::new();
    for _ in 0..cycles {
        {
            let document = CodecDocument::from_bytes(input, limits).unwrap();
            let encoded = CodecDocument::from_json(&document.to_json(limits).unwrap(), limits)
                .unwrap()
                .to_bytes(limits)
                .unwrap();
            black_box(encoded);
            assert!(CodecDocument::from_json("{}", limits).is_err());
        }
        if let Some(bytes) = rss("VmRSS:") {
            rss_bytes.push(bytes);
        }
    }
    Bench {
        api: "rust",
        operations,
        rss_bytes,
        peak_rss_bytes: rss("VmHWM:"),
        native_allocation_count: None,
    }
}
fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "inspect".into());
    let limits = CodecLimits::default();
    let mut input = Vec::new();
    std::io::stdin()
        .take(limits.max_binary_bytes as u64 + 1)
        .read_to_end(&mut input)?;
    let document = CodecDocument::from_bytes(&input, limits)?;
    let output = match mode.as_str() {
        "inspect" => pnm::common::json::to_json(
            &Inspect {
                codec_json: document.to_json(limits)?,
                encoded: document.to_bytes(limits)?,
            },
            limits.max_text_bytes,
        )?,
        "benchmark-smoke" | "benchmark-full" => {
            drop(document);
            pnm::common::json::to_json(
                &benchmark(&input, mode == "benchmark-full"),
                limits.max_text_bytes,
            )?
        }
        _ => return Err("Use inspect, benchmark-smoke or benchmark-full".into()),
    };
    std::io::stdout().lock().write_all(output.as_bytes())?;
    Ok(())
}
fn main() {
    if let Err(error) = run() {
        eprintln!("pnm-codec: {error}");
        std::process::exit(1);
    }
}
