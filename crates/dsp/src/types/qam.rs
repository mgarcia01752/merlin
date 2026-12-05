/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Numerical meanings shared by QAM mappers, measurement code and public consumers.
pub use crate::complex::ComplexSample as IqPair;

/// Number of possible symbol labels in the selected physical constellation.
pub type ConstellationOrder = u16;
/// Number of coded bits represented by a mapper label in one cell.
pub type BitsPerSymbol = u8;
/// Integer obtained by reading a cell's bits most significant bit first.
pub type SymbolLabel = u16;
/// Multiplier converting integer mapper coordinates to unit mean squared amplitude.
pub type QamScaleFactor = f64;
/// Multiplicative gain applied to a reference symbol in the observation's I/Q plane.
pub type ReferenceAmplitude = f64;
/// One in-phase or quadrature amplitude in the observation's coordinate system.
pub type IqAmplitude = f64;
/// Two endpoints of a decision line segment in normalized mapper I/Q coordinates.
pub type DecisionSegment = [IqPair; 2];
/// Lower and upper I/Q corners of an occupied rectangular strip in the mapper.
pub type MapperBounds = [IqPair; 2];
/// Distance parameter along a bisector, measured in multiples of its direction vector.
pub type BoundaryParameter = f64;
/// Integer Cartesian coordinates of a mapper symbol before amplitude normalization.
pub type LatticePoint = [i16; 2];
/// Ordered I and Q coordinates consumed by the pinned decision-boundary generator.
pub type LatticeSite = (i16, i16);
/// Number of incoming I/Q observations supplied, including missing or invalid samples.
pub type SuppliedSampleCount = usize;
/// Number of selected constellation cells, including cells without a matching reference.
pub type SelectedCellCount = usize;
/// Number of valid same-bin comparisons accumulated across a downstream run.
pub type AccumulatedPairCount = u64;
/// Number of actual received/reference pairs contributing to both accumulated sums.
pub type MatchedPairCount = usize;
/// Ten times the base-ten logarithm of summed reference energy divided by summed error energy.
pub type MerDecibels = f64;
/// RMS magnitude of the I/Q error divided by RMS reference magnitude, expressed as a percentage.
pub type RmsEvmPercent = f64;
/// Public numeric representation of a sum of squared I/Q amplitudes in the observation plane.
pub type SquaredIqTotal = f64;

/// Accumulates I_ref² + Q_ref² from each reference symbol in the observation's I/Q plane.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct SumOfSquaredReferenceIq(SquaredIqTotal);

impl SumOfSquaredReferenceIq {
    /// Restores the running sum from a numeric report in the same reference plane.
    /// # Arguments
    /// * `total` - Accumulated squared I/Q units at the original measurement plane.
    /// # Returns
    /// The supplied value, preserving nonfinite values for caller-side validation.
    pub fn from_total(total: SquaredIqTotal) -> Self {
        Self(total)
    }

    /// Includes one reference symbol, preserving overflow for the caller's admission policy.
    /// # Arguments
    /// * `reference` - In-phase and quadrature amplitudes of one reference symbol.
    /// # Returns
    /// The prior total plus this symbol's squared magnitude.
    pub fn including(self, reference: IqPair) -> Self {
        let [i, q] = reference;
        Self(self.0 + (i * i + q * q))
    }

    /// Returns the sum in squared I/Q units for admission or report serialization.
    /// # Returns
    /// The accumulated value without normalization or averaging.
    pub fn total(self) -> SquaredIqTotal {
        self.0
    }
}

/// Accumulates (I_rx − I_ref)² + (Q_rx − Q_ref)² for each paired symbol in the same plane.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
#[serde(transparent)]
pub struct SumOfSquaredIqError(SquaredIqTotal);

impl SumOfSquaredIqError {
    /// Restores the running squared-error sum from a numeric report.
    /// # Arguments
    /// * `total` - Accumulated squared I/Q units at the original measurement plane.
    /// # Returns
    /// The supplied value, preserving nonfinite values for caller-side validation.
    pub fn from_total(total: SquaredIqTotal) -> Self {
        Self(total)
    }

    /// Includes one observation's error relative to its corresponding reference symbol.
    /// # Arguments
    /// * `received` - Observed in-phase and quadrature amplitudes.
    /// * `reference` - Corresponding symbol in the same coordinate system.
    /// # Returns
    /// The prior total plus this pair's squared error magnitude.
    pub fn including(self, received: IqPair, reference: IqPair) -> Self {
        let i = received[0] - reference[0];
        let q = received[1] - reference[1];
        Self(self.0 + (i * i + q * q))
    }

    /// Returns the sum in squared I/Q units for admission or report serialization.
    /// # Returns
    /// The accumulated value without normalization or averaging.
    pub fn total(self) -> SquaredIqTotal {
        self.0
    }
}

/// Mean of I² + Q² over the mapper's integer lattice before unit-power scaling.
pub type MeanLatticeEnergy = f64;
