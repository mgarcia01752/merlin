/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "../shared/components"

UpstreamConfigurationDraftDialog {
    id: receiver
    signal iucPerformanceRequested()
    readonly property bool performanceReady: !!host && !!host.upstreamState
        && ((!!host.upstreamState.result && host.upstreamState.result.iuc_performance_available === true
        && canLoadConfiguration) || Number(host.upstreamState.history_count || 0) > 0)
    // Fit the three receiver navigation actions and the standard Apply/Cancel footer.
    preferredDialogWidth: 780
    sectionId: "receiver"
    receiverInstrumentAction: Component {
        WorkbenchActionButton {
            objectName: "upstreamIucPerformanceOpen"
            theme: receiver.theme
            text: "IUC Performance"
            enabled: receiver.performanceReady
            Accessible.description: "Inspect the transmitted IUC from a completed or partial receiver run."
            onClicked: receiver.iucPerformanceRequested()
        }
    }
    responseInspection: true
    fecInspection: true
    approvedFields: ["estimator", "maximum_pilot_gap", "reference_variance", "equalizer_power_floor", "ldpc_iterations"]
    title: "Configure CMTS Receiver"
    purpose: "Receiver processing obtains its observations from the modeled channel."
    referencePlane: "Normal receiver operations use received observations, rather than transmitter truth."
    stages: ["Burst detection / framing → timing → FFT", "Pilot-based channel estimation → equalization", "Resource deinterleaving → soft demapping → LDPC decoding", "Received-data recovery"]
}
