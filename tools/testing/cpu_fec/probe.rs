// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: Apache-2.0
//! Benchmark-only operations in a private build copy of fec-codec.
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Mutex;
use std::time::Instant;

/// One process runs exactly one PHY request at a time.
static TRACE: Mutex<Option<std::io::BufWriter<std::fs::File>>> = Mutex::new(None);

/// Streams one bounded measurement to the experiment's private descriptor.
/// The harness serializes requests and empties the trace between trials.
pub fn record(arguments: std::fmt::Arguments<'_>) {
    use std::io::Write;
    let mut guard = TRACE.lock().unwrap();
    let stream = guard.get_or_insert_with(|| {
        let path = std::env::var_os("MERLIN_TRACE").expect("Missing benchmark trace");
        std::io::BufWriter::new(std::fs::OpenOptions::new().append(true).open(path).unwrap())
    });
    writeln!(stream, "{arguments}").unwrap();
    stream.flush().unwrap();
}

/// Measures a production operation without timing output formatting.
/// Returns the unmodified result including every failure outcome.
pub fn timed<T>(name: &str, operation: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let result = operation();
    let elapsed = start.elapsed().as_nanos();
    record(format_args!("time {name} {elapsed}"));
    result
}

/// Computes a repeatable within-toolchain checksum outside the timed region.
/// The original input remains owned by the caller.
pub fn digest(value: impl Hash) -> u64 {
    let mut hash = DefaultHasher::new();
    value.hash(&mut hash);
    hash.finish()
}

/// Pending transmitter references are private to the observer and never enter decoding.
static SENT: Mutex<std::collections::VecDeque<Vec<u8>>> =
    Mutex::new(std::collections::VecDeque::new());

/// Retain the systematic bits until the matching in-order receiver observation.
/// This observer is limited to a single grant or the existing TX queue.
pub fn sent(bits: &[u8]) {
    let mut queue = SENT.lock().unwrap();
    if queue.len() == 4096 {
        panic!("Benchmark observer capacity exceeded");
    }
    queue.push_back(bits.to_vec());
    record(format_args!("tx {} {}", bits.len(), digest(bits)));
}

/// Compare a completed decision to corresponding transmitted bits after decoding.
/// The measured native BER independently checks the final counter.
pub fn received(
    llrs: &[f64],
    bits: usize,
    decisions: &[u8],
    iterations: usize,
    changes: usize,
    valid: bool,
) {
    let sent = SENT.lock().unwrap().pop_front().expect("Missing reference");
    export_first(llrs, &sent);
    let hard = llrs.iter().take(bits).map(|value| u8::from(*value <= 0.0));
    let pre = hard.zip(&sent).filter(|(a, b)| a != *b).count();
    let post = decisions[..bits]
        .iter()
        .zip(&sent)
        .filter(|(a, b)| a != b)
        .count();
    let mut hash = DefaultHasher::new();
    for llr in llrs {
        llr.to_bits().hash(&mut hash);
    }
    record(format_args!(
        "rx {bits} {pre} {post} {iterations} {changes} {valid} {} {}",
        digest(decisions),
        hash.finish()
    ));
}

/// Optional first-word export to a new local fixture for independent worker trials.
/// Only an explicitly requested observer build can produce this file.
fn export_first(llrs: &[f64], sent: &[u8]) {
    use std::io::Write;
    static EXPORTED: std::sync::OnceLock<()> = std::sync::OnceLock::new();
    EXPORTED.get_or_init(|| {
        if let Some(path) = std::env::var_os("MERLIN_FIRST_WORD") {
            let file = std::fs::File::create_new(path).unwrap();
            let mut output = std::io::BufWriter::new(file);
            output.write_all(sent).unwrap();
            for value in llrs {
                output.write_all(&value.to_le_bytes()).unwrap();
            }
            output.flush().unwrap();
        }
    });
}
