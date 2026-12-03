/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

UpstreamConfigurationDraftDialog {
    sectionId: "channel"
    channelPreview: true
    approvedFields: ["fir_taps", "delay_samples", "noise_seed", "noise_variance", "phase_radians", "frequency_offset_hz"]
    title: "Physical Channel Model"
    purpose: "Causal complex FIR, propagation delay, phase rotation and sample noise."
    referencePlane: hostState.options?.read_only ? "Captured plan · Read-only. Replace the complete plan to preserve its source associations." : "Physical response H and effective response C×H are distinct. CMTS-measured RxMER follows the admitted residual model."
    stages: []
}
