/*
 * Copyright 2026 DOCSIS OFDM FEC Toolkit contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Starts the standalone driver and owns process signal/exit handling.
mod arguments;
mod commands;
mod json_io;
mod logging;
mod source_io;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
/// Runs the standalone JSON driver without network access or device operations.
///
/// Errors go to stderr and return status1; Ctrl-C requests bounded cancellation.
fn main() {
    if let Err(error) = logging::initialize() {
        // The backend is unavailable here; this is the only bootstrap fallback.
        eprintln!("ERROR: logging-initialization-failed error={error}");
        std::process::exit(1);
    }
    let result = (|| {
        let Some(arguments) = arguments::parse()? else {
            return Ok(());
        };
        let cancel = Arc::new(AtomicBool::new(false));
        let signal = cancel.clone();
        let upstream_cancel = merlin::common::RunControl::new();
        let upstream_signal = upstream_cancel.clone();
        ctrlc::set_handler(move || {
            signal.store(true, Ordering::Relaxed);
            upstream_signal.cancel();
        })
        .map_err(|error| error.to_string())?;
        commands::run(arguments, &cancel, &upstream_cancel)
    })();
    if let Err(error) = result {
        match error {
            commands::CommandError::Message(message) => {
                log::error!("command-failed error={message}")
            }
            commands::CommandError::Basic(cause) => {
                // Basic diagnostics form a single public JSON record, including its source pointer.
                if serde_json::to_writer(std::io::stderr().lock(), &cause).is_ok() {
                    eprintln!();
                }
            }
        }
        std::process::exit(1);
    }
}
