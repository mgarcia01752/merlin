/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Borrowed wire arrays and Serde views; exclusions are PNM interpretation.
use crate::pnm::{
    data_type::{units::QUARTER_DB_PER_DB, CounterValue, IqPair, RxMerDb},
    lib::fixed_point_decoder::{decode_iq, QFormat},
};
use serde::{Serialize, Serializer};

const RXMER_UNAVAILABLE: u8 = 0xff;

pub(crate) const IQ_PAIR_BYTES: usize = 4;
pub(crate) const COUNTER_BYTES: usize = 4;
pub(crate) const AMPLITUDE_BYTES: usize = 2;
const EXCLUDED_COMPONENT: i16 = i16::MIN;

/// Borrowed fixed-point pairs. Channel estimates alone recognize exclusion pairs.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct IqSamples<'input> {
    pub bytes: &'input [u8],
    pub format: QFormat,
    pub excluded_pair: bool,
}
impl IqSamples<'_> {
    /// Lazily converts signed complex components, preserving exclusion markers.
    ///
    /// # Returns
    /// Fixed-point real/imaginary pairs or None for configured exclusions.
    pub(crate) fn iq(&self) -> impl Iterator<Item = Option<IqPair>> + '_ {
        let (pairs, _) = self.bytes.as_chunks::<IQ_PAIR_BYTES>();
        pairs.iter().map(|pair| {
            let in_phase = i16::from_be_bytes([pair[0], pair[1]]);
            let quadrature = i16::from_be_bytes([pair[2], pair[3]]);
            if self.excluded_pair
                && in_phase == EXCLUDED_COMPONENT
                && quadrature == EXCLUDED_COMPONENT
            {
                None
            } else {
                Some(decode_iq(in_phase, quadrature, self.format))
            }
        })
    }
}
impl Serialize for IqSamples<'_> {
    /// Streams decoded pairs without allocating a sample array.
    ///
    /// # Arguments
    /// * `serializer` - Output destination.
    /// # Returns
    /// A sequence containing null for excluded channel-estimate samples.
    /// # Errors
    /// Propagates destination errors.
    fn serialize<Output: Serializer>(
        &self,
        serializer: Output,
    ) -> Result<Output::Ok, Output::Error> {
        serializer.collect_seq(self.iq())
    }
}
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CounterValues<'input>(pub &'input [u8]);
impl CounterValues<'_> {
    /// Lazily reads validated unsigned counters.
    ///
    /// # Returns
    /// Counters in original capture order.
    pub(crate) fn values(&self) -> impl Iterator<Item = CounterValue> + '_ {
        let (counters, _) = self.0.as_chunks::<COUNTER_BYTES>();
        counters.iter().copied().map(u32::from_be_bytes)
    }
}
impl Serialize for CounterValues<'_> {
    /// Streams unsigned counters from borrowed bytes.
    ///
    /// # Arguments
    /// * `serializer` - Output destination.
    /// # Returns
    /// A sequence of counters.
    /// # Errors
    /// Propagates destination errors.
    fn serialize<Output: Serializer>(
        &self,
        serializer: Output,
    ) -> Result<Output::Ok, Output::Error> {
        serializer.collect_seq(self.values())
    }
}

/// Converts one encoded RxMER sample for both typed iteration and JSON output.
///
/// # Arguments
/// * `raw_value` - Original quarter-dB byte, including the unavailable sentinel.
/// # Returns
/// A dB reading or None for unavailable data, without clamping the input.
pub(crate) fn decode_rxmer_value(raw_value: u8) -> Option<RxMerDb> {
    if raw_value == RXMER_UNAVAILABLE {
        None
    } else {
        Some(f64::from(raw_value) / QUARTER_DB_PER_DB)
    }
}
