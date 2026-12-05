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

/// Independent preview CPU ceiling in visited source-rank cells. Valid large
/// legacy allocation runs do not invoke the optional planning operation.
const MAX_PLANNING_CELL_VISITS: u64 = 64 * 1024 * 1024;

#[cfg(all(test, feature = "high-level-api"))]
std::thread_local! {
    // Thread-local to make native startup regressions independent of test scheduling.
    static PLACEMENT_PASSES: std::cell::Cell<usize> = const {std::cell::Cell::new(0)};
}

/// Translates a complete-word count into meaningful source bits with a partial last word.
pub(super) fn meaningful_bits(words: u64, target: Option<u64>) -> u64 {
    (words * BCH_INPUT_BITS as u64).min(target.unwrap_or(u64::MAX))
}

impl ChannelRunSettings {
    /// Reads the actual number of placement passes on the current test thread.
    /// # Returns
    /// A deterministic work counter independent of wall time and compiler optimization.
    #[cfg(all(test, feature = "high-level-api"))]
    pub(crate) fn placement_passes() -> usize {
        PLACEMENT_PASSES.get()
    }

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
        self.plan_until(Duration::from_secs(MAX_CHANNEL_DURATION_SECONDS), &|| false)
    }

    /// Applies an owner-provided maximum observation time and a cooperative stop
    /// boundary before each real packer step. No run or stream is advanced.
    pub(crate) fn plan_until(
        &self,
        maximum_duration: Duration,
        stop: &impl Fn() -> bool,
    ) -> Result<ExecutionPlan, SimulationError> {
        #[cfg(all(test, feature = "high-level-api"))]
        PLACEMENT_PASSES.set(PLACEMENT_PASSES.get() + 1);
        let original_timing = self.transmission.duration_timing(self.duration)?;
        let maximum_symbols = self
            .transmission
            .duration_timing(maximum_duration)?
            .complete_symbols;
        let allocation = matches!(self.execution_policy, ExecutionPolicy::Allocation);
        let maximum_symbols = if allocation {
            maximum_symbols + super::config::MAX_COMPLETION_SYMBOLS
        } else {
            maximum_symbols
        };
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
        let max_packer_steps = MAX_PLANNING_CELL_VISITS / geometry.interleaver_cells as u64;
        let mut packer = if let Some(physical) = &self.data_bit_loading {
            SymbolPacker::with_bit_loading(geometry, source_bit_loading(&layout, physical)?)?
        } else {
            SymbolPacker::new(geometry)?
        };
        let mut words = 0;
        let mut symbols = 0;
        let mut mapper_bits = 0u64;
        loop {
            if stop() {
                return Err(invalid(super::config::PLANNING_CANCELLED));
            }
            let admitting = !allocation || symbols < original_timing.complete_symbols;
            while admitting
                && words < word_limit
                && packer.queued_codewords() < QUEUED_PAYLOAD_TARGET
            {
                packer.enqueue_planning_word()?;
                words += 1;
            }
            if packer.queued_codewords() == 0 {
                if allocation {
                    // The remaining allocation consists entirely of idle symbols;
                    // it cannot add mapper bits or start a fresh finite source.
                    symbols = symbols.max(original_timing.complete_symbols);
                }
                break;
            }
            if symbols >= max_packer_steps {
                return Err(invalid(
                    "Profile exceeds the bounded downstream execution planning work budget.",
                ));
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

/// Counts the systematic source bits and overhead that actually leave the TX
/// interleaver, even when a run stops partway through a word. Both small maps
/// are bounded by the admitted delay depth and the packer's codeword-start limit.
#[derive(Default)]
pub(super) struct TransmittedWords {
    last_symbol: std::collections::BTreeMap<u64, u64>,
    by_symbol: std::collections::BTreeMap<u64, Emission>,
    // Finite sources bound the entire coordinate inventory by their word count.
    starts: std::collections::BTreeMap<(u64, usize), u64>,
    packed_words: u64,
    completed: u64,
    sent: Emission,
}

/// Counts payload, coding padding and other emitted bits for a downstream transmission.
#[derive(Default)]
struct Emission {
    payload: u64,
    coding_padding: u64,
    other: u64,
}

impl TransmittedWords {
    /// Schedules genuine mapper positions against the scientific TX branch delay.
    pub(super) fn placed(
        &mut self,
        symbol: &crate::simulation::payload::transmitter::PayloadTransmitSymbol,
        tx: &crate::simulation::payload::transmitter::PayloadTransmitter,
        packed_words: u64,
        depth: usize,
        target: Option<u64>,
    ) {
        self.packed_words = packed_words;
        if target.is_some() {
            for entry in &symbol.packed.ncp_entries {
                if let crate::transmission::packing::NcpPlanEntry::CodewordStart {
                    codeword_id,
                    pointer,
                    ..
                } = entry
                {
                    self.starts.insert(
                        (symbol.source_symbol_index, usize::from(*pointer)),
                        *codeword_id,
                    );
                }
            }
        }
        for (rank, cell) in symbol.packed.cells.iter().enumerate() {
            let Some((word, positions, width)) = tx.placement_bits(rank, cell) else {
                continue;
            };
            if width == 0 {
                continue;
            }
            let physical = symbol.channel.channel_symbol_index
                + crate::signal_processing::interleaving::transmit_delay(rank, depth) as u64;
            let latest = self.last_symbol.entry(word).or_default();
            *latest = (*latest).max(physical);
            let meaningful = meaningful_bits(word + 1, target) - meaningful_bits(word, target);
            let bucket = self.by_symbol.entry(physical).or_default();
            for &position in positions {
                if (position as u64) < meaningful {
                    bucket.payload += 1;
                } else if position < BCH_INPUT_BITS {
                    bucket.coding_padding += 1;
                } else {
                    bucket.other += 1;
                }
            }
            bucket.other += width - positions.len() as u64;
        }
    }

    /// Records only the coded/source positions emitted at this physical-symbol boundary.
    pub(super) fn emitted(&mut self, physical_symbol: u64) {
        if let Some(counts) = self.by_symbol.remove(&physical_symbol) {
            self.sent.payload += counts.payload;
            self.sent.coding_padding += counts.coding_padding;
            self.sent.other += counts.other;
        }
        self.last_symbol.retain(|word, last| {
            if *word < self.packed_words && *last <= physical_symbol {
                self.completed += 1;
                return false;
            }
            true
        });
    }

    /// Resolves a received NCP coordinate only after independent decoding. No
    /// TX identity is passed to the receiver. Discontinuities are explicit.
    pub(super) fn recovered_identity(
        &mut self,
        symbol: u64,
        pointer: usize,
    ) -> Result<u64, SimulationError> {
        self.starts.remove(&(symbol, pointer)).ok_or_else(|| {
            invalid("Unmatched received word start; independent source comparison unavailable.")
        })
    }

    pub(super) fn bits(&self) -> u64 {
        self.sent.payload
    }
    pub(super) fn coding_padding(&self) -> u64 {
        self.sent.coding_padding
    }
    pub(super) fn other(&self) -> u64 {
        self.sent.other
    }
    pub(super) fn words(&self) -> u64 {
        self.completed
    }
}
