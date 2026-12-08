/*
 * Copyright 2026 DOCSIS OFDM Channel Sim contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Embed validated QAM tables; there is no runtime resource dependency.
#![forbid(unsafe_code)]
#[path = "build/qam_tables.rs"]
mod qam_tables;

// Use the pinned, licensed geometry compiler on this PHY's own mapper tables.
#[clippy::msrv = "1.85"] // Match the imported pnm crate's declared compiler floor.
#[path = "../../third-party/raven/pnm/crates/core/build/qam_boundaries.rs"]
mod qam_boundaries;
#[path = "build/qam_footprint.rs"]
mod qam_footprint;

/// Generates immutable constellation resources for this build.
fn main() {
    qam_tables::generate();
}
