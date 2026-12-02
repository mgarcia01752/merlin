/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Passive downstream execution planning through the same pilot map and packer as TX.
use super::{
    config::{MAX_CHANNEL_DURATION_SECONDS, QUEUED_PAYLOAD_TARGET},
    ChannelRunSettings,
};
use crate::{
    error::invalid,
    simulation::source::{file::MAX_FILE_BITS, PayloadSourceConfig},
    transmission::{
        layout::{bit_loading::source_bit_loading, CarrierLayout, PilotReference},
        packing::{PackedCell, PackingSettings, SymbolPacker},
        symbols::PAYLOAD_PROFILE_ID,
    },
    SimulationError,
};
use fec_codec::parameters::{BCH_INPUT_BITS, LDPC_CODEWORD_BITS};
use merlin_api::{ExecutionPlan, ExecutionPolicy};
use std::time::Duration;

/// Translates a complete-word count into meaningful source bits with a partial last word.
pub(super) fn meaningful_bits(words: u64, target: Option<u64>) -> u64 {
    (words * BCH_INPUT_BITS as u64).min(target.unwrap_or(u64::MAX))
}

impl ChannelRunSettings {
    /// Resolves the exact meaningful source length without consuming input.
    ///
    /// # Returns
    /// The finite PRBS target or the file's accepted whole meaningful length.
    /// # Errors
    /// Rejects zero/excessive payload requests or conflicting file/fill lengths.
    pub(super) fn meaningful_target(&self) -> Result<Option<u64>, SimulationError> {
        let file_bits = match &self.source {
            PayloadSourceConfig::Prbs15 => None,
            PayloadSourceConfig::File { payload } => Some(payload.target_bits()),
        };
        match self.execution_policy {
            ExecutionPolicy::Allocation => Ok(file_bits),
            ExecutionPolicy::Payload { requested_bits } => {
                if requested_bits == 0 || requested_bits > MAX_FILE_BITS {
                    return Err(invalid(
                        "Requested payload is outside the downstream finite bit limit.",
                    ));
                }
                if file_bits.is_some_and(|actual| actual != requested_bits) {
                    return Err(invalid(
                        "Requested payload must match the exact file and its accepted fill.",
                    ));
                }
                Ok(Some(requested_bits))
            }
        }
    }

    /// Plans the current profile using actual per-symbol pilot positions, NCP
    /// reservations, rolling start limits and mapper grouping. Inert label values
    /// carry the same lengths as real words and never reach TX or RX.
    ///
    /// # Returns
    /// Source-domain schedule excluding acquisition, downstream interleaver drain
    /// and filter/window tails. Allocation includes the already-queued final words.
    /// # Errors
    /// Rejects invalid settings, incompatible sources or duration/work limits.
    pub fn execution_plan(&self) -> Result<ExecutionPlan, SimulationError> {
        let original_timing = self.transmission.duration_timing(self.duration)?;
        let maximum_symbols = self
            .transmission
            .duration_timing(Duration::from_secs(MAX_CHANNEL_DURATION_SECONDS))?
            .complete_symbols;
        let allocation = matches!(self.execution_policy, ExecutionPolicy::Allocation);
        let target = self.meaningful_target()?;
        let word_limit = target.map_or(u64::MAX, |bits| bits.div_ceil(BCH_INPUT_BITS as u64));
        let layout = CarrierLayout::new(&self.transmission, &self.layout)?;
        let reference = PilotReference::new(
            &layout,
            usize::from(self.transmission.time_interleaver_depth),
        )?;
        let geometry = PackingSettings {
            subcarrier_spacing: self.transmission.subcarrier_spacing,
            interleaver_cells: reference.settings().cells(),
            ncp_modulation: self.ncp_modulation,
            data_profile_id: PAYLOAD_PROFILE_ID,
        };
        let mut packer = if let Some(physical) = &self.data_bit_loading {
            SymbolPacker::with_bit_loading(geometry, source_bit_loading(&layout, physical)?)?
        } else {
            SymbolPacker::new(geometry)?
        };
        let mut words = 0;
        let mut symbols = 0;
        let mut mapper_bits = 0u64;
        loop {
            let admitting = !allocation || symbols < original_timing.complete_symbols;
            while admitting
                && words < word_limit
                && packer.queued_codewords() < QUEUED_PAYLOAD_TARGET
            {
                packer.enqueue_planning_word()?;
                words += 1;
            }
            if packer.queued_codewords() == 0 && (!allocation || !admitting) {
                break;
            }
            if symbols >= maximum_symbols {
                return Err(invalid(
                    "Planned downstream symbols exceed the duration limit.",
                ));
            }
            let packed = packer.pack_symbol(reference.roles(symbols))?;
            for (rank, cell) in packed.cells.iter().enumerate() {
                mapper_bits += match cell {
                    PackedCell::Data { .. } | PackedCell::BitData { .. } => packer.data_width(rank),
                    _ => 0,
                };
            }
            symbols += 1;
        }
        let capacity_bits = words * BCH_INPUT_BITS as u64;
        let total = meaningful_bits(words, target);
        let samples = symbols * u64::from(original_timing.symbol_period_samples);
        let duration_ns = (u128::from(samples) * crate::common::constants::NANOSECONDS_PER_SECOND)
            .div_ceil(u128::from(original_timing.sample_rate_hz));
        Ok(ExecutionPlan {
            policy: self.execution_policy,
            capacity_bits,
            symbols: Some(symbols),
            frames: None,
            grants: None,
            codewords: words,
            duration_ns: Some(
                u64::try_from(duration_ns).map_err(|_| invalid("Payload airtime overflow."))?,
            ),
            coding_padding_bits: Some(capacity_bits - total),
            transport_padding_bits: Some(mapper_bits - words * LDPC_CODEWORD_BITS as u64),
        })
    }
}

/// TX-only audit of the last physical symbol carrying each in-flight source word.
/// Entries retire after the packer consumes the complete word and its delayed
/// cells leave the transmit interleaver. The RX never sees these identities.
#[derive(Default)]
pub(super) struct TransmittedWords {
    last_symbol: std::collections::BTreeMap<u64, u64>,
    packed_words: u64,
    completed: u64,
    meaningful: u64,
}

impl TransmittedWords {
    /// Marks actual packed cell placements before the symbol goes on the channel.
    pub(super) fn placed(
        &mut self,
        symbol: &crate::simulation::payload::transmitter::PayloadTransmitSymbol,
        packed_words: u64,
        depth: usize,
    ) {
        self.packed_words = packed_words;
        for (rank, cell) in symbol.packed.cells.iter().enumerate() {
            let word = match cell {
                PackedCell::Data { codeword_id, .. } | PackedCell::BitData { codeword_id, .. } => {
                    *codeword_id
                }
                _ => continue,
            };
            let physical = symbol.channel.channel_symbol_index
                + crate::signal_processing::interleaving::transmit_delay(rank, depth) as u64;
            let latest = self.last_symbol.entry(word).or_default();
            *latest = (*latest).max(physical);
        }
    }

    /// Retires words once their last delayed cells left TX on a processed symbol.
    pub(super) fn emitted(&mut self, physical_symbol: u64, target: Option<u64>) {
        self.last_symbol.retain(|word, last| {
            if *word < self.packed_words && *last <= physical_symbol {
                self.completed += 1;
                self.meaningful +=
                    meaningful_bits(*word + 1, target) - meaningful_bits(*word, target);
                return false;
            }
            true
        });
    }

    pub(super) fn bits(&self) -> u64 {
        self.meaningful
    }
    pub(super) fn words(&self) -> u64 {
        self.completed
    }
}
