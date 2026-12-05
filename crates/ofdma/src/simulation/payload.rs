/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Counts emitted meaningful systematic positions after interleaving into physical symbols.
use super::GrantReport;
use crate::{grant::GrantPlan, resources::ResourcePlan};
use merlin_api::{ExecutionPolicy, ExecutionProgress};

/// Counts meaningful, fill, padding, parity and coded bits in one allocated symbol.
#[derive(Clone, Default)]
pub(super) struct SymbolCoverage {
    meaningful: usize,
    fill: usize,
    transport_padding: usize,
    parity: usize,
    coded: usize,
}

/// Project the transmitter's actual systematic, parity and fill bit coordinates into emission order.
pub(super) fn symbol_coverage(
    resources: &ResourcePlan,
    grant: &GrantPlan,
    meaningful: usize,
    frame: usize,
    symbols: usize,
) -> Vec<SymbolCoverage> {
    let mut coverage = vec![SymbolCoverage::default(); symbols];
    for cell in &resources.visits {
        if cell.loading == 0 {
            continue;
        }
        let start = frame * resources.frame_bits + cell.bit_offset;
        let end = start + usize::from(cell.loading);
        let count = &mut coverage[cell.symbol];
        count.coded += usize::from(cell.loading);
        let first = grant
            .codewords
            .partition_point(|word| word.coded_offset + word.transmitted_bits <= start);
        for word in grant.codewords[first..]
            .iter()
            .take_while(|word| word.coded_offset < end)
        {
            let overlap =
                |lower: usize, upper: usize| end.min(upper).saturating_sub(start.max(lower));
            count.meaningful += overlap(
                word.coded_offset,
                word.coded_offset + word.prefix_bits(meaningful),
            );
            count.transport_padding += overlap(
                word.coded_offset + word.prefix_bits(meaningful),
                word.coded_offset + word.prefix_bits(grant.source_bits),
            );
            count.parity += overlap(
                word.coded_offset + word.information_bits,
                word.coded_offset + word.transmitted_bits,
            );
            count.fill += overlap(
                word.coded_offset + word.prefix_bits(grant.source_bits),
                word.coded_offset + word.information_bits,
            );
        }
    }
    coverage
}

/// Credit only CP/useful windows delivered to the channel, excluding guards/rolloff.
pub(super) fn record_emission(
    outcome: &mut GrantReport,
    frame: usize,
    symbols: &[SymbolCoverage],
    leading_guard: usize,
    stride: usize,
) {
    let first = frame * symbols.len();
    let completed =
        (outcome.emitted_samples.saturating_sub(leading_guard) / stride).min(first + symbols.len());
    let start = outcome.transmitted_symbols.saturating_sub(first);
    let stop = completed.saturating_sub(first);
    for count in &symbols[start..stop] {
        outcome.transmitted_bits += count.meaningful;
        outcome.coding_padding_bits += count.fill;
        let overhead = count.coded - count.meaningful - count.fill;
        outcome.other_overhead_bits += overhead;
        outcome.transport_padding_bits += count.transport_padding;
        outcome.parity_bits += count.parity;
        outcome.grant_padding_bits += overhead - count.transport_padding - count.parity;
    }
    outcome.transmitted_symbols = completed;
    outcome.transmitted_frames = completed / symbols.len();
}

/// Initialize all available scientific counters before the first generated grant.
pub(super) fn initial_progress(policy: ExecutionPolicy) -> ExecutionProgress {
    ExecutionProgress {
        requested_bits: policy.requested_bits(),
        untransmitted_bits: policy.requested_bits(),
        generated_bits: Some(0),
        transmitted_bits: Some(0),
        recovered_bits: Some(0),
        compared_bits: Some(0),
        error_bits: Some(0),
        coding_padding_bits: Some(0),
        other_overhead_bits: Some(0),
        symbols: Some(0),
        frames: Some(0),
        grants: Some(0),
        codewords: Some(0),
    }
}

/// Add the current grant once to the prior committed grant prefix.
pub(super) fn with_grant(
    mut previous: ExecutionProgress,
    grant: &GrantReport,
) -> ExecutionProgress {
    let add = |field: &mut Option<u64>, count: usize| {
        *field = field.map(|prior| prior + count as u64);
    };
    add(
        &mut previous.generated_bits,
        grant.generated_source.length(),
    );
    add(&mut previous.transmitted_bits, grant.transmitted_bits);
    add(&mut previous.recovered_bits, grant.recovered_bits);
    add(&mut previous.compared_bits, grant.compared_bits);
    add(&mut previous.error_bits, grant.bit_errors);
    add(&mut previous.coding_padding_bits, grant.coding_padding_bits);
    add(&mut previous.other_overhead_bits, grant.other_overhead_bits);
    add(&mut previous.symbols, grant.transmitted_symbols);
    add(&mut previous.frames, grant.transmitted_frames);
    add(&mut previous.grants, usize::from(grant.completed));
    add(&mut previous.codewords, grant.words.len());
    previous.untransmitted_bits = previous
        .requested_bits
        .zip(previous.transmitted_bits)
        .map(|(requested, sent)| requested - sent);
    previous
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resources::{Cell, CellRole};

    #[test]
    fn interleaved_visits_credit_only_their_physical_symbols_and_bit_roles() {
        // A physical symbol can carry later coded positions than its successor. The first
        // label straddles the five-bit payload boundary; the pilot consumes no position.
        let cell = |symbol, loading, bit_offset| Cell {
            symbol,
            carrier: 0,
            role: if loading == 0 {
                CellRole::KnownPilot
            } else {
                CellRole::Data
            },
            loading,
            gain: 1.0,
            bit_offset,
        };
        let grant = crate::grant::select(1000).unwrap();
        assert!(grant.transmit);
        let word = &grant.codewords[0];
        let visits = vec![
            cell(1, 8, 0),
            cell(0, 2, 8),
            cell(0, 2, word.information_bits),
            cell(0, 0, 0),
        ];
        let resources = ResourcePlan {
            visits,
            frame_bits: grant.capacity_bits,
            grant_bits: grant.capacity_bits,
        };
        let actual = symbol_coverage(&resources, &grant, 5, 0, 2);
        assert_eq!(
            (
                actual[0].meaningful,
                actual[0].transport_padding,
                actual[0].parity,
                actual[0].coded
            ),
            (0, 2, 2, 4)
        );
        assert_eq!(
            (
                actual[1].meaningful,
                actual[1].transport_padding,
                actual[1].parity,
                actual[1].coded
            ),
            (5, 3, 0, 8)
        );
    }
}
