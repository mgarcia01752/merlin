/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Derived PNM analysis, separate from binary decoding.
pub mod constellation;
pub mod modulation_profile;
pub mod upstream_pre_equalization;

pub mod rxmer;

pub mod spectrum;

pub mod channel_estimation;
pub mod cmts_upstream_rxmer;

// Directional owners are introduced with actual implementations; legacy paths remain supported.
pub mod common;
pub mod upstream;

pub mod downstream;
