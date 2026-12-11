/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Bounded desktop sequencing of independently planned upstream runs.
use super::{transmit_iuc::prepare_selection, Model};
use crate::{
    shell::{RetentionBudget, SessionKey},
    upstream::{PreparedRun, PreparedSession, UpstreamController},
};
pub(super) use merlin::common::IucPayloadScope as PayloadScope;
use merlin::{
    common::{ExecutionPolicy, Project},
    upstream::IntervalUsageCode,
};

/// Checked profile mask in ascending four-bit DOCSIS IUC order.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Selection {
    pub(super) mask: u16,
    pub(super) scope: PayloadScope,
}

impl Selection {
    pub(super) fn iucs(self) -> impl Iterator<Item = IntervalUsageCode> {
        (0..u16::BITS as u8).filter(move |&iuc| self.mask & (1 << iuc) != 0)
    }

    pub(super) fn policy(
        self,
        iuc: IntervalUsageCode,
        policy: ExecutionPolicy,
    ) -> Result<ExecutionPolicy, String> {
        if self.scope != PayloadScope::SharedTotal {
            return Ok(policy);
        }
        let Some(bits) = policy.requested_bits() else {
            return Ok(policy);
        };
        let count = u64::from(self.mask.count_ones());
        if count == 0 || bits < count {
            return Err("Shared payload needs at least one bit for each checked IUC.".into());
        }
        let earlier = (self.mask & ((1_u16 << iuc) - 1)).count_ones();
        Ok(ExecutionPolicy::Payload {
            requested_bits: bits / count + u64::from(u64::from(earlier) < bits % count),
        })
    }
}

/// Remaining work for one Start, bound to its initial configuration.
pub(super) struct Queue {
    pub(super) key: SessionKey,
    pub(super) selection: Selection,
    pub(super) remaining: u16,
}

/// One per-IUC acquisition, with the canonical direction-specific allocation policy.
#[derive(Clone, Copy)]
pub(super) struct Job {
    pub(super) iuc: IntervalUsageCode,
    pub(super) policy: ExecutionPolicy,
}

impl Job {
    pub(super) fn prepare(
        self,
        controller: &UpstreamController,
        budget: &RetentionBudget,
    ) -> Result<PreparedRun, String> {
        let (same_iuc, same_policy) = controller
            .inspect(|sim| {
                (
                    sim.configuration()
                        .map(|c| c.us_configuration.selected_profile().iuc())
                        == Some(self.iuc),
                    sim.options().execution_policy == self.policy,
                )
            })
            .map_err(|e| format!("{e:?}"))?;
        if same_iuc && same_policy {
            return controller.prepare_run().map_err(|e| format!("{e:?}"));
        }
        let session = if same_iuc {
            let bytes = controller.project_document()?;
            let project = Project::from_bytes(&bytes).map_err(|e| e.to_string())?;
            PreparedSession::from_project_with_policy(&project, budget, Some(self.policy))?
        } else {
            controller
                .inspect_with_source(|sim, measured| {
                    prepare_selection(sim, measured, self.iuc, self.policy, budget)
                })
                .map_err(|e| format!("{e:?}"))??
        };
        controller
            .prepare_variant(session)
            .map_err(|e| format!("{e:?}"))
    }
}

impl Model {
    pub(super) fn batch_selection(&self) -> Selection {
        self.checked_iucs.unwrap_or_else(|| Selection {
            mask: self.transmit_iuc.available_mask(),
            scope: PayloadScope::PerIuc,
        })
    }

    /// Starts one independent native receiver run per checked profile in the current project.
    pub(crate) fn start_checked(&mut self) -> Result<(), String> {
        let key = self
            .key
            .filter(|_| self.current())
            .ok_or("Configure the upstream workbench first.")?;
        if self.batch_queue.is_some()
            || self.pending.is_some()
            || self.is_running()
            || self.application.active().is_some()
        {
            return Err("Another simulation or preparation is active.".into());
        }
        let selection = self.batch_selection();
        self.batch_queue = Some(Queue {
            key,
            selection,
            remaining: selection.mask,
        });
        self.next_checked()
    }

    pub(super) fn next_checked(&mut self) -> Result<(), String> {
        let Some(mut queue) = self.batch_queue.take() else {
            return Ok(());
        };
        if !self.current() || self.key != Some(queue.key) {
            return Err("Upstream configuration changed during the IUC run.".into());
        }
        if queue.remaining == 0 {
            return Ok(());
        }
        let iuc = queue.remaining.trailing_zeros() as IntervalUsageCode;
        let policy = queue.selection.policy(
            iuc,
            self.batch_policy
                .or(self.transmit_iuc.policy)
                .ok_or("No accepted execution policy.")?,
        )?;
        self.start_job(Some(Job { iuc, policy }))?;
        queue.remaining &= !(1 << iuc);
        self.batch_queue = Some(queue);
        Ok(())
    }

    /// Validates every checked profile against the accepted native inventory before setup.
    pub(crate) fn checked_setup(
        &mut self,
        mask: i32,
        shared: bool,
        entry: &str,
        apply: bool,
        identity: &str,
    ) -> Result<(), String> {
        let mask = u16::try_from(mask).map_err(|_| "Invalid IUC selection.")?;
        if mask == 0 || mask & !self.transmit_iuc.available_mask() != 0 {
            return Err("Select at least one available IUC.".into());
        }
        let selection = Selection {
            mask,
            scope: if shared {
                PayloadScope::SharedTotal
            } else {
                PayloadScope::PerIuc
            },
        };
        let first = selection.iucs().next().ok_or("Select an IUC.")?;
        // Keep the scheduled IUC when included. Save the batch intent separately from its share.
        let anchor = self
            .transmit_iuc
            .selected
            .filter(|&i| mask & (1 << i) != 0)
            .unwrap_or(first);
        self.setup_selection = Some(selection);
        let result = self.simulation_setup(i32::from(anchor), entry, apply, identity);
        self.setup_selection = None;
        result
    }
}
