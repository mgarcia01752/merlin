/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Physical PLC placement and profile bandwidth derived before codeword packing.
use super::*;
use crate::transmission::layout::{physical::PILOT_PERIOD_SYMBOLS, CarrierLayout};
use crate::types::{GrossModulationRateBps, MeanCellBandwidthHz};
use std::collections::BTreeMap;

/// Mean data-cell bandwidth and gross QAM rate for one loading over a complete pilot cycle.
#[derive(Debug, Serialize)]
pub struct ProfileLoadingBandwidth {
    pub bits_per_cell: crate::types::BitsPerSymbol,
    pub data_hz: MeanCellBandwidthHz,
    pub gross_bps: GrossModulationRateBps,
}

/// Occupied RF width and mean data and pilot bandwidth before NCP scheduling and FEC packing.
#[derive(Debug, Serialize)]
pub struct ProfileBandwidth {
    pub occupied_hz: merlin_dsp::types::rf::ChannelBandwidthHz,
    pub data_hz: MeanCellBandwidthHz,
    pub pilot_hz: MeanCellBandwidthHz,
    pub gross_bps: GrossModulationRateBps,
    pub loadings: Vec<ProfileLoadingBandwidth>,
}

impl DesignedChannel {
    /// Counts actual static roles and scattered-pilot visits using the accepted OCD/DPD.
    pub fn profile_bandwidth(&self) -> ApiResult<ProfileBandwidth> {
        let tx = &self.ocd.transmission;
        let layout = CarrierLayout::new(tx, self.ocd.configuration().layout())?;
        let visits = layout.scattered_visits();
        let grid = self.dpd.grid();
        let first = usize::from(grid.first_subcarrier_index);
        let mut data_cells = BTreeMap::new();
        let mut pilot_cells = 0;
        for (carrier, scattered) in self.dpd.carriers().iter().zip(&visits[first..]) {
            match carrier.carrier_type {
                ProfileCarrierRole::Data => {
                    let bits = carrier
                        .bit_loading
                        .ok_or_else(|| invalid("Missing profile loading."))?;
                    *data_cells.entry(bits).or_insert(0u64) += PILOT_PERIOD_SYMBOLS - scattered;
                    pilot_cells += scattered;
                }
                ProfileCarrierRole::ContinuousPilot => pilot_cells += PILOT_PERIOD_SYMBOLS,
                _ => {}
            }
        }
        let cycles = PILOT_PERIOD_SYMBOLS as f64;
        let hz_per_cycle_cell = f64::from(grid.spacing_hz) / cycles;
        let samples_per_symbol =
            tx.subcarrier_spacing.fft_samples() + u32::from(tx.cyclic_prefix_samples);
        let symbols_per_second = f64::from(SAMPLE_RATE_HZ) / f64::from(samples_per_symbol);
        let loadings: Vec<_> = data_cells
            .into_iter()
            .map(|(bits, cells)| ProfileLoadingBandwidth {
                bits_per_cell: bits,
                data_hz: cells as f64 * hz_per_cycle_cell,
                gross_bps: cells as f64 * f64::from(bits) * symbols_per_second / cycles,
            })
            .collect();
        Ok(ProfileBandwidth {
            occupied_hz: tx.occupied_bandwidth_hz,
            data_hz: loadings.iter().map(|row| row.data_hz).sum(),
            pilot_hz: pilot_cells as f64 * hz_per_cycle_cell,
            gross_bps: loadings.iter().map(|row| row.gross_bps).sum(),
            loadings,
        })
    }
}

impl CmtsDesign {
    /// Finds the nearest admissible PLC reference in this channel; ties favor the lower frequency.
    pub fn nearest_plc(&self, settings: &TransmissionSettings) -> ApiResult<Option<FrequencyHz>> {
        let Some(request) = self.plc_hz else {
            return Ok(None);
        };
        let grid = self.grid(settings)?;
        let spacing = grid.spacing_hz;
        let width = u32::from(settings.subcarrier_spacing.plc_carriers());
        let side = (PLC_NEIGHBORHOOD_HZ - width * spacing) / 2;
        let reference_offset = side
            + match self.plc_reference {
                PlcReference::FirstCarrier => 0,
                PlcReference::GroupCenter => (width - 1) * spacing / 2,
            };
        let first =
            u64::from(grid.frequency(0)?).div_ceil(u64::from(PLC_GRID_HZ)) * u64::from(PLC_GRID_HZ);
        let end = u64::from(grid.frequency(grid.sample_count - 1)?) + u64::from(spacing);
        let mut candidates: Vec<_> = (first..end)
            .step_by(PLC_GRID_HZ as usize)
            .take_while(|lower| lower + u64::from(PLC_NEIGHBORHOOD_HZ) <= end)
            .filter_map(|lower| FrequencyHz::try_from(lower + u64::from(reference_offset)).ok())
            .collect();
        candidates.sort_unstable_by_key(|&hz| (request.abs_diff(hz), hz));
        let mut candidate = self.clone();
        for hz in candidates {
            candidate.plc_hz = Some(hz);
            if candidate.build(settings).is_ok() {
                return Ok(Some(hz));
            }
        }
        Ok(None)
    }
}
