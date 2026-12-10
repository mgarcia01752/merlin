/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Physical units shared by downstream transfer design and receiver diagnostics.

/// Voltage phase angle at the selected complex baseband reference in degrees.
pub type PhaseDegrees = f64;
/// Echo voltage relative to the direct path, expressed as 20 log10 of the magnitude ratio.
pub type EchoLevelDbc = f64;
/// Resistive line or load impedance in ohms at an interface.
pub type ResistanceOhms = f64;
/// Physical distance along the line between the two reflecting interfaces, in metres.
pub type SeparationMetres = f64;
/// Propagation speed divided by the speed of light in vacuum.
pub type VelocityFactor = f64;
/// Positive attenuation expressed as a voltage-ratio loss in decibels.
pub type AttenuationDb = f64;
/// Absolute error between dimensionless complex transfer coefficients.
pub type TransferError = f64;
