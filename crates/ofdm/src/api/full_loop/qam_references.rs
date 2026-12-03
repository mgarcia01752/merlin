/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Nominal QAM references from the original TX configuration and retained carrier roles.
use super::{FullLoopResult, FullLoopStage, PhysicalCarrierRole};
use crate::signal_processing::pilots::PilotPower;
use crate::transmission::{
    plc::geometry::{PLC_BITS_PER_CELL, PLC_DATA_SYMBOLS},
    symbols::PAYLOAD_ORDER,
};
use std::collections::BTreeSet;

impl FullLoopResult {
    /// Lists mapper references applicable to a transmitted scatter observation.
    /// # Arguments
    /// * `stage` - Mapped/interleaved cells, PLC or physical bins.
    /// * `physical` - Retained in-range physical bins and authoritative carrier roles.
    /// * `plc_phase` - Retained PLC phase for a physical observation.
    /// # Returns
    /// Distinct order and nominal amplitude pairs, before any amplifier gain.
    /// Data bins may also carry transported NCP. Unknown PLC phase supplies no PLC reference.
    pub fn transmit_qam_references(
        &self,
        stage: FullLoopStage,
        physical: impl IntoIterator<Item = (u16, PhysicalCarrierRole)>,
        plc_phase: Option<u8>,
    ) -> Vec<(u16, f64)> {
        const BPSK_ORDER: u16 = 2;
        const PLC_DATA_ORDER: u16 = 1 << PLC_BITS_PER_CELL;
        let settings = &self.report().settings;
        let mut orders = BTreeSet::new();
        let mut pilots = false;
        match stage {
            FullLoopStage::PlcIq => {
                orders.insert(PLC_DATA_ORDER);
            }
            FullLoopStage::PlcPreamble => {
                orders.insert(BPSK_ORDER);
            }
            FullLoopStage::PayloadMapped | FullLoopStage::PayloadInterleaved => {
                if let Some(loadings) = &settings.data_bit_loading {
                    orders.extend(
                        loadings
                            .iter()
                            .filter(|&&bits| bits > 0)
                            .filter_map(|&bits| 1_u16.checked_shl(bits.into())),
                    );
                } else {
                    orders.insert(PAYLOAD_ORDER);
                }
                orders.insert(settings.ncp_modulation.order());
            }
            FullLoopStage::PhysicalBins => {
                for (bin, role) in physical {
                    match role {
                        PhysicalCarrierRole::Data => {
                            match &settings.data_bit_loading {
                                Some(loadings) => {
                                    if let Some(&bits) =
                                        loadings.get(usize::from(bin)).filter(|&&bits| bits > 0)
                                    {
                                        if let Some(order) = 1_u16.checked_shl(bits.into()) {
                                            orders.insert(order);
                                        }
                                    }
                                }
                                None => {
                                    orders.insert(PAYLOAD_ORDER);
                                }
                            }
                            orders.insert(settings.ncp_modulation.order());
                        }
                        PhysicalCarrierRole::Plc => {
                            if let Some(phase) = plc_phase {
                                orders.insert(if usize::from(phase) < PLC_DATA_SYMBOLS {
                                    PLC_DATA_ORDER
                                } else {
                                    BPSK_ORDER
                                });
                            }
                        }
                        PhysicalCarrierRole::ContinuousPilot
                        | PhysicalCarrierRole::ScatteredPilot => pilots = true,
                        PhysicalCarrierRole::Excluded => {}
                    }
                }
            }
            _ => {}
        }
        let mut levels: Vec<_> = orders.into_iter().rev().map(|order| (order, 1.0)).collect();
        if pilots {
            levels.push((
                BPSK_ORDER,
                PilotPower::new(1.0)
                    .expect("unit reference RMS is valid")
                    .amplitude(),
            ));
        }
        levels
    }
}
