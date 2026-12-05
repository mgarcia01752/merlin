/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Passive, bounded spatial projection of the pilot mask used by the frame planner.
use super::{
    grid::participating_slots,
    role,
    view::{extent, ResourceGridRequest, MAX_RESOURCE_GRID_CELLS},
    CellRole,
};
use crate::{
    configuration::{EffectiveCarrierRole, Profile, UsConfiguration},
    error::{invalid, limit},
    PhyResult,
};
use serde::{Deserialize, Serialize};

/// The advertised profile template and its actual base-grant assignment have different edges.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PilotPatternMode {
    /// All minislots of the inspected IUC, with edge/body relative to full-profile participation.
    Configured,
    /// Only the accepted grant's selected minislots, at its actual frame identity.
    Scheduled,
}

/// Interpreted resource at an original physical FFT carrier and frame symbol.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PilotPatternRole {
    /// Ordinary loaded data cell.
    Data,
    /// Data-bearing complementary pilot.
    Complementary,
    /// Known pilot with prescribed BPSK reference.
    KnownPilot,
    /// Participating minislot with configured loading zero.
    ZeroLoaded,
    /// Physical carrier in an exclusion or fixed FFT guard.
    Excluded,
    /// UCD unused band outside the eligible minislot map.
    Unused,
    /// No allocation in this context, including typed inputs without UCD band information.
    Unallocated,
}

/// Exact population of every role in one displayed physical interval.
#[derive(Debug, Clone, Copy, Default, Serialize)]
pub struct PilotPatternCounts {
    /// Ordinary loaded data cells.
    pub data: usize,
    /// Data-bearing complementary pilot cells.
    pub complementary: usize,
    /// Known pilot cells.
    pub known_pilot: usize,
    /// Zero-loaded cells.
    pub zero_loaded: usize,
    /// Excluded cells including fixed guard.
    pub excluded: usize,
    /// UCD unused cells.
    pub unused: usize,
    /// Unallocated cells.
    pub unallocated: usize,
}
impl PilotPatternCounts {
    fn count(&mut self, role: PilotPatternRole) {
        let count = match role {
            PilotPatternRole::Data => &mut self.data,
            PilotPatternRole::Complementary => &mut self.complementary,
            PilotPatternRole::KnownPilot => &mut self.known_pilot,
            PilotPatternRole::ZeroLoaded => &mut self.zero_loaded,
            PilotPatternRole::Excluded => &mut self.excluded,
            PilotPatternRole::Unused => &mut self.unused,
            PilotPatternRole::Unallocated => &mut self.unallocated,
        };
        *count += 1;
    }
}

/// Metadata owned by one exact physical coordinate in the requested context.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct PilotPatternDetail {
    /// Role at the original physical carrier and frame symbol.
    pub role: PilotPatternRole,
    /// Carrier center in absolute hertz only when the effective UCD provides an origin.
    pub frequency_hz: Option<u64>,
    /// Original zero-based logical position within the advertised profile.
    pub minislot_index: Option<usize>,
    /// Zero-based effective loading/pilot group as used by profile inspection.
    pub modulation_group: Option<usize>,
    /// Original data bits per cell before pilot adjustments.
    pub configured_data_loading: Option<merlin_dsp::types::qam::BitsPerSymbol>,
    /// Original configured pilot ID, including zero for a zero-loaded slot.
    pub pilot_pattern: Option<crate::types::PilotPatternId>,
    /// Edge/body classification only for a participating loaded minislot.
    pub edge: Option<bool>,
    /// Base-grant identity only for actually assigned minislots in scheduled mode.
    pub grant_id: Option<crate::types::BaseGrantId>,
}

/// One symbol and contiguous physical-carrier interval, independent of plot pixels.
#[derive(Debug, Clone, Serialize)]
pub struct PilotPatternBin {
    /// Original symbol within the frame.
    pub frame_symbol: usize,
    /// Inclusive first original physical FFT bin.
    pub physical_carrier: usize,
    /// Number of contiguous carriers represented, including holes.
    pub carrier_count: usize,
    /// Exact counts for this interval; counts sum to carrier_count.
    pub counts: PilotPatternCounts,
    /// Exact metadata if the interval covers one physical cell.
    pub detail: Option<PilotPatternDetail>,
}

/// Read-only bounded projection, independent of source state, samples and saved-project schemas.
#[derive(Debug, Clone, Serialize)]
#[non_exhaustive]
pub struct PilotPatternSnapshot {
    /// Accepted configuration generation.
    pub configuration_generation: u64,
    /// Interpretation of all returned cells and their edge/body context.
    pub mode: PilotPatternMode,
    /// The passively selected, advertised IUC.
    pub iuc: crate::types::IntervalUsageCode,
    /// Internal original profile identity independent of the IUC.
    pub profile_id: crate::types::BurstProfileId,
    /// Bin spacing in hertz.
    pub spacing_hz: merlin_dsp::types::rf::CarrierSpacingHz,
    /// Physical Fourier transform length.
    pub fft_samples: usize,
    /// Complete number of symbols in a frame.
    pub frame_symbols: usize,
    /// Zero for a template, otherwise the requested index within the finite base grant.
    pub frame_index: usize,
    /// Absolute frame identity, only in scheduled mode.
    pub absolute_frame: Option<u64>,
    /// Accepted base-grant identity, only in scheduled mode.
    pub grant_id: Option<crate::types::BaseGrantId>,
    /// Finite number of configured base-grant frames, only in scheduled mode.
    pub grant_frames: Option<usize>,
    /// First requested symbol within the frame.
    pub first_symbol: usize,
    /// Returned number of symbol columns.
    pub symbol_count: usize,
    /// First original carrier in the rectangle.
    pub first_carrier: usize,
    /// Total number of original physical carriers in the rectangle.
    pub carrier_count: usize,
    /// First profile or scheduled carrier depending on mode, including zero-loaded slots.
    pub allocation_first_carrier: Option<usize>,
    /// Inclusive last physical carrier in that same profile or grant.
    pub allocation_last_carrier: Option<usize>,
    /// Maximum carriers per returned bin. The last bin can be shorter.
    pub bin_width: usize,
    /// Symbol-major bins in increasing physical carrier order.
    pub cells: Vec<PilotPatternBin>,
}

// The carrier axis is bounded by the admitted FFT. Store one entry per carrier
// and stream the symbol dimension into the requested number of output bins.
/// Associates a carrier's pilot role with its minislot, loading and grant assignment.
#[derive(Clone, Copy)]
struct Carrier {
    role: PilotPatternRole,
    first: usize,
    minislot: Option<usize>,
    group: Option<usize>,
    loading: Option<merlin_dsp::types::qam::BitsPerSymbol>,
    pattern: Option<u8>,
    edge: Option<bool>,
    allocated_grant: Option<u64>,
}

fn carrier_context(
    configuration: &UsConfiguration,
    profile: &Profile,
    mode: PilotPatternMode,
) -> (Vec<Carrier>, Option<usize>, Option<usize>) {
    let width = configuration
        .waveform()
        .numerology()
        .carriers_per_minislot();
    let slots = profile.minislots();
    let scheduled = mode == PilotPatternMode::Scheduled;
    let grant = configuration.grant();
    let indices: Vec<_> = if scheduled {
        grant.minislots.clone()
    } else {
        (0..slots.len()).collect()
    };
    let mut edges = vec![None; slots.len()];
    for (index, edge) in participating_slots(profile, width, indices.iter().copied()) {
        edges[index] = Some(edge);
    }
    let empty = Carrier {
        role: PilotPatternRole::Unallocated,
        first: 0,
        minislot: None,
        group: None,
        loading: None,
        pattern: None,
        edge: None,
        allocated_grant: None,
    };
    let mut carriers = vec![empty; configuration.waveform().numerology().fft_len()];
    for span in configuration.effective_spans(profile) {
        let role = match span.role {
            EffectiveCarrierRole::Excluded | EffectiveCarrierRole::FixedGuard => {
                PilotPatternRole::Excluded
            }
            EffectiveCarrierRole::Unused => PilotPatternRole::Unused,
            EffectiveCarrierRole::Eligible | EffectiveCarrierRole::Unallocated => {
                PilotPatternRole::Unallocated
            }
        };
        carriers[span.first..=span.last].fill(Carrier { role, ..empty });
    }
    for (group_index, group) in profile.loading_groups(width).iter().enumerate() {
        for index in group.first_minislot..group.first_minislot + group.count {
            let slot = &slots[index];
            let participates = indices.binary_search(&index).is_ok();
            let role = if participates && slot.loading == 0 {
                PilotPatternRole::ZeroLoaded
            } else {
                PilotPatternRole::Unallocated
            };
            carriers[slot.first_carrier..slot.first_carrier + width].fill(Carrier {
                role,
                first: slot.first_carrier,
                minislot: Some(index),
                group: Some(group_index),
                loading: Some(slot.loading),
                pattern: Some(slot.pilot_pattern),
                edge: edges[index],
                allocated_grant: (participates && scheduled).then_some(grant.id),
            });
        }
    }
    let first = indices.first().map(|&idx| slots[idx].first_carrier);
    let last = indices
        .last()
        .map(|&idx| slots[idx].first_carrier + width - 1);
    (carriers, first, last)
}

/// Inspect configured or scheduled coordinates using the same edge selection and role mask as TX.
pub(crate) fn project(
    configuration: &UsConfiguration,
    generation: u64,
    iuc: crate::types::IntervalUsageCode,
    mode: PilotPatternMode,
    request: ResourceGridRequest,
) -> PhyResult<PilotPatternSnapshot> {
    let profile = configuration.profile_for_iuc(iuc)?;
    let waveform = configuration.waveform();
    let numerology = waveform.numerology();
    let grant = configuration.grant();
    let scheduled = mode == PilotPatternMode::Scheduled;
    if scheduled && grant.profile_id != profile.id() {
        return Err(invalid("pilot_pattern.unscheduled_iuc"));
    }
    let frames = if scheduled { grant.frames } else { 1 };
    if request.frame_index >= frames {
        return Err(invalid("pilot_pattern.frame_index"));
    }
    let absolute_frame = if scheduled {
        Some(
            grant
                .first_frame
                .checked_add(request.frame_index as u64)
                .ok_or_else(|| limit("pilot_pattern.frame_identity"))?,
        )
    } else {
        None
    };
    let symbols = extent(
        request.first_symbol,
        request.symbol_count,
        waveform.frame_symbols(),
    )?;
    let carrier_count = extent(
        request.first_carrier,
        request.carrier_count,
        numerology.fft_len(),
    )?;
    if request.max_cells < symbols || request.max_cells > MAX_RESOURCE_GRID_CELLS {
        return Err(limit("pilot_pattern.max_cells"));
    }
    let bin_width = carrier_count.div_ceil(request.max_cells / symbols);
    let (carriers, allocation_first_carrier, allocation_last_carrier) =
        carrier_context(configuration, profile, mode);
    let centers = configuration.rf_centers();
    let mut cells = Vec::with_capacity(symbols * carrier_count.div_ceil(bin_width));
    let end_carrier = request.first_carrier + carrier_count;
    for symbol in request.first_symbol..request.first_symbol + symbols {
        for start in (request.first_carrier..end_carrier).step_by(bin_width) {
            let end = (start + bin_width).min(end_carrier);
            let mut counts = PilotPatternCounts::default();
            let mut detail = None;
            for (offset, carrier) in carriers[start..end].iter().enumerate() {
                let index = start + offset;
                let cell_role = match (carrier.edge, carrier.pattern) {
                    (Some(edge), Some(pattern)) => {
                        match role(
                            pattern,
                            waveform.frame_symbols(),
                            symbol,
                            index - carrier.first,
                            edge,
                        )?
                        .0
                        {
                            CellRole::KnownPilot => PilotPatternRole::KnownPilot,
                            CellRole::Complementary => PilotPatternRole::Complementary,
                            CellRole::Data => PilotPatternRole::Data,
                        }
                    }
                    _ => carrier.role,
                };
                counts.count(cell_role);
                if end - start == 1 {
                    detail = Some(PilotPatternDetail {
                        role: cell_role,
                        frequency_hz: centers.as_ref().map(|axis| axis[index]),
                        minislot_index: carrier.minislot,
                        modulation_group: carrier.group,
                        configured_data_loading: carrier.loading,
                        pilot_pattern: carrier.pattern,
                        edge: carrier.edge,
                        grant_id: carrier.allocated_grant,
                    });
                }
            }
            cells.push(PilotPatternBin {
                frame_symbol: symbol,
                physical_carrier: start,
                carrier_count: end - start,
                counts,
                detail,
            });
        }
    }
    Ok(PilotPatternSnapshot {
        configuration_generation: generation,
        mode,
        iuc,
        profile_id: profile.id(),
        spacing_hz: numerology.spacing_hz(),
        fft_samples: numerology.fft_len(),
        frame_symbols: waveform.frame_symbols(),
        frame_index: request.frame_index,
        absolute_frame,
        grant_id: scheduled.then_some(grant.id),
        grant_frames: scheduled.then_some(grant.frames),
        first_symbol: request.first_symbol,
        symbol_count: symbols,
        first_carrier: request.first_carrier,
        carrier_count,
        allocation_first_carrier,
        allocation_last_carrier,
        bin_width,
        cells,
    })
}
