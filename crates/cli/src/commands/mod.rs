/*
 * Copyright 2026 DOCSIS OFDM FEC Toolkit contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Small command dispatch; each operation owns its adaptation layer.
mod channel;
mod evaluate;
mod import_pnm;
mod simulate;
mod upstream;
use crate::arguments::Arguments;
use std::sync::atomic::AtomicBool;

/// Terminal command failure, preserving the public Basic JSON diagnostic for machine readers.
pub(crate) enum CommandError {
    Message(String),
    Basic(Box<merlin::upstream::BasicOfdmaError>),
}

impl From<String> for CommandError {
    fn from(value: String) -> Self {
        Self::Message(value)
    }
}

impl From<merlin::upstream::BasicOfdmaError> for CommandError {
    fn from(value: merlin::upstream::BasicOfdmaError) -> Self {
        Self::Basic(Box::new(value))
    }
}

/// Dispatches one validated command request to the shared scientific library.
/// # Arguments
/// * `arguments` - Paths and indices parsed from the command line.
/// * `cancel` - Cooperative signal token shared with the job.
/// * `upstream_cancel` - Common signal request bridged into upstream execution.
/// # Returns
/// Unit after exporting the actual Rust result.
/// # Errors
/// Reports input, scientific-validation, cancellation and output failures.
pub(crate) fn run(
    arguments: Arguments,
    cancel: &AtomicBool,
    upstream_cancel: &merlin::common::RunControl,
) -> Result<(), CommandError> {
    if arguments.command == "upstream" {
        return upstream::run(arguments, upstream_cancel);
    }
    log::info!("command-start command={}", arguments.command);
    match arguments.command.as_str() {
        "import-pnm" => import_pnm::run(arguments),
        "channel" => channel::run(arguments, cancel),
        "simulate" => simulate::run(arguments, cancel),
        "evaluate" => evaluate::run(arguments, cancel),
        _ => Err("Unknown command. Use --help.".into()),
    }
    .map_err(CommandError::from)
}
