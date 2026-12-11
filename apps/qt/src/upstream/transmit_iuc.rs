/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Fixed-size presentation metadata from the immutable accepted native grant.
use super::session::MeasuredInputInfo;
use merlin::upstream::{Profile, Simulation};
use serde::Deserialize;
use serde_json::{json, Value};

// The DOCSIS IUC is a four-bit interval usage code. Fixed inline slots retain no heap owner.
pub(super) const IUC_CODEPOINTS: usize = 16;

/// Records a transmit profile's availability and modulation assignment.
#[derive(Clone, Copy)]
struct Choice {
    loading: Loading,
    available: bool,
}

/// Distinguishes unassigned, uniform and mixed payload bits per cell.
#[derive(Clone, Copy)]
enum Loading {
    Empty,
    Uniform(u8),
    Mixed,
}

impl Loading {
    fn from_profile(profile: &Profile) -> Self {
        let mut loaded = profile
            .minislots()
            .iter()
            .map(|slot| slot.loading)
            .filter(|bits| *bits > 0);
        let Some(first) = loaded.next() else {
            return Self::Empty;
        };
        if loaded.all(|bits| bits == first) {
            Self::Uniform(first)
        } else {
            Self::Mixed
        }
    }

    fn label(self, iuc: usize) -> String {
        match self {
            Self::Uniform(bits) => format!("IUC {iuc} · {}-QAM", 1_u32 << bits),
            Self::Mixed => format!("IUC {iuc} · Mixed QAM"),
            Self::Empty => format!("IUC {iuc} · No data loading"),
        }
    }
}

/// Indexed scalar metadata stays readable when the worker owns the actual simulation.
#[derive(Clone, Copy, Default)]
pub(super) struct Inventory {
    pub(super) selected: Option<u8>,
    pub(super) policy: Option<merlin::common::ExecutionPolicy>,
    choices: [Option<Choice>; IUC_CODEPOINTS],
}

// Basic's optional assignment controls whether a singleton can follow selection. Read only
// its presence from the original recipe; with_selected_iuc enforces the complete contract.
/// Reads the simulation section when inspecting a Basic recipe.
#[derive(Deserialize)]
struct BasicInput {
    simulation: BasicSettings,
}
/// Detects the presence of explicit IUC assignments in a Basic recipe.
#[derive(Deserialize)]
struct BasicSettings {
    assigned_iucs: Option<serde::de::IgnoredAny>,
}

impl Inventory {
    /// Projects accepted profile/modulation identities once during off-GUI admission.
    /// # Arguments
    /// * `simulation`, `measured` - Accepted scientific session and capture inventory.
    /// # Returns
    /// A bounded view of the scheduled IUC and other selectable, advertised profiles.
    pub(super) fn from_simulation(
        simulation: &Simulation,
        measured: Option<MeasuredInputInfo>,
    ) -> Self {
        let Some(config) = simulation.configuration() else {
            return Self::default();
        };
        let us = &config.us_configuration;
        let selected = us.selected_profile().iuc();
        let document = simulation.document();
        let preset = document.and_then(|document| {
            document
                .presets
                .iter()
                .find(|preset| preset.id == document.selected_preset)
        });
        let synthetic = document
            .is_some_and(|document| document.simulation.mode == "scheduled_data")
            && measured.is_none_or(|input| input.ucd_fragments == 0)
            && preset.is_some_and(|preset| preset.map.is_none() && preset.probe_map.is_none());
        let basic_assignment_follows_selection = simulation.basic_source().is_none_or(|basic| {
            serde_json::from_slice::<BasicInput>(basic.original_bytes())
                .is_ok_and(|input| input.simulation.assigned_iucs.is_none())
        });
        let mut inventory = Self {
            selected: Some(selected),
            policy: Some(simulation.options().execution_policy),
            ..Default::default()
        };
        for profile in us.profiles() {
            let iuc = profile.iuc();
            let assignment_allows = preset.is_some_and(|preset| {
                preset.assignment.permits(iuc)
                    || (basic_assignment_follows_selection
                        && preset.assignment.registered
                        && preset.assignment.assigned_iucs.as_slice() == [selected])
            });
            let slots = profile.minislots();
            let grant = &us.grant().minislots;
            let transmits = grant.iter().all(|index| *index < slots.len())
                && grant.iter().any(|&index| slots[index].loading > 0);
            inventory.choices[usize::from(iuc)] = Some(Choice {
                loading: Loading::from_profile(profile),
                available: iuc == selected || (synthetic && assignment_allows && transmits),
            });
        }
        inventory
    }

    /// Looks up this exact advertised choice without selecting a fallback.
    pub(super) fn available(&self, iuc: merlin::upstream::IntervalUsageCode) -> bool {
        self.choices
            .get(usize::from(iuc))
            .copied()
            .flatten()
            .is_some_and(|choice| choice.available)
    }

    /// Bit mask of admissible four-bit codes in the current assignment.
    pub(super) fn available_mask(&self) -> u16 {
        (0..IUC_CODEPOINTS as u8)
            .filter(|&iuc| self.available(iuc))
            .fold(0, |mask, iuc| mask | (1 << iuc))
    }

    /// Projects the ordered choices with their current lifecycle editability.
    pub(super) fn display(&self, idle: bool) -> Value {
        let choices = self.choices.iter().enumerate().filter_map(|(iuc, choice)| {
            let choice = choice.as_ref()?;
            Some(json!({"iuc":iuc, "label":choice.loading.label(iuc), "available":choice.available}))
        }).collect::<Vec<_>>();
        let editable = idle
            && self
                .choices
                .iter()
                .flatten()
                .filter(|choice| choice.available)
                .count()
                > 1;
        json!({"selected":self.selected, "choices":choices, "editable":editable})
    }
}
