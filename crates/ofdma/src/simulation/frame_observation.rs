/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Passive comparison outside the receiver, joined on physical frame and cell coordinates.
use crate::{
    instruments::{MatchedMer, ObservationStore, Tap},
    receiver::Receiver,
    resources::ResourcePlan,
    transmitter::TransmittedFrame,
    PhyResult,
};

/// Projects newly available receiver decisions without passing transmitted references to RX.
pub(super) fn record(
    observations: &mut ObservationStore,
    grant_mer: &mut MatchedMer,
    receiver: &Receiver,
    transmitted: &TransmittedFrame,
    receiver_frame: u64,
    resources: &ResourcePlan,
    complete_frame: bool,
) -> PhyResult<()> {
    let identity = transmitted.block.identity;
    if let Some(grid) = receiver.last_grid().filter(|_| complete_frame) {
        let reference =
            (receiver_frame == transmitted.frame).then_some(transmitted.grid.as_slice());
        observations.record_grid(
            Tap::RxFft,
            identity,
            receiver_frame,
            grid,
            reference,
            resources,
        );
    }
    let fft_bins = transmitted.grid.len();
    for (cell, value) in receiver.last_payload_cells() {
        let Some(received) = value else {
            continue;
        };
        let ideal =
            transmitted.reference_grid[cell.symbol * fft_bins + cell.carrier] * cell.gain.recip();
        if complete_frame {
            // The established grant metric and QAM history cover completed frames.
            grant_mer.observe(ideal, *received)?;
            let reference = (receiver_frame == transmitted.frame).then_some(ideal);
            observations.record_cell(
                Tap::RxEqualized,
                identity,
                receiver_frame,
                cell,
                *received,
                reference,
            );
        }
        if receiver_frame == transmitted.frame {
            observations
                .performance
                .observe_pair(cell, ideal, *received);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        api::ConfigurationDocument, source::Prbs15, transmitter::Transmitter, types::Identity,
    };
    use std::sync::Arc;

    #[test]
    fn midframe_stop_observes_only_actual_equalized_prefix_and_preserves_complete_frame_taps() {
        const INTERRUPT_AFTER_VISITS: usize = 10;
        let document = ConfigurationDocument::from_json(include_bytes!(
            "../../../../examples/cli/upstream/us-50khz.json"
        ))
        .unwrap();
        let (config, _) = document.prepare().unwrap();
        let us = Arc::new(config.us_configuration);
        let id = Identity {
            run: 1,
            generation: 1,
            grant: us.grant().id,
        };
        let mut source = Prbs15::new(config.source_seed).unwrap();
        let mut tx = Transmitter::new(us.clone(), id, &mut source, config.pre_eq).unwrap();
        let frame = tx.next_frame().unwrap().unwrap();
        let resources = ResourcePlan::new(&us).unwrap();
        let mut receiver = Receiver::new(us.clone(), id, config.receiver.clone()).unwrap();
        let mut visited = 0;
        let received = receiver
            .push_with_control(&frame.block, &mut || {
                visited += 1;
                visited == INTERRUPT_AFTER_VISITS
            })
            .unwrap();
        assert!(received.interrupted);
        assert_eq!(receiver.frames(), 0);
        let observed = receiver
            .last_payload_cells()
            .iter()
            .filter(|(_, value)| value.is_some())
            .count();
        assert!(observed > 0 && observed < resources.visits.len());
        let mut store = ObservationStore::new(1, &[Tap::RxEqualized]).unwrap();
        store.prepare_performance(
            us.waveform().numerology().fft_len(),
            config.receiver.iterations(),
        );
        let mut grant_mer = MatchedMer::default();
        record(
            &mut store,
            &mut grant_mer,
            &receiver,
            &frame,
            frame.frame,
            &resources,
            false,
        )
        .unwrap();
        assert_eq!(grant_mer.pairs, 0);
        assert!(store.qam(Tap::RxEqualized, None, 1).is_err());
        assert_eq!(store.performance.pair_count(), observed);
        // A different TX frame can never supply this prefix's ideal symbols.
        record(
            &mut store,
            &mut grant_mer,
            &receiver,
            &frame,
            frame.frame + 1,
            &resources,
            false,
        )
        .unwrap();
        assert_eq!(store.performance.pair_count(), observed);
    }
}
