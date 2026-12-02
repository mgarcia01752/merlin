/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"
import "../../shared/instruments"

WorkbenchDialog {
    id: dialog
    required property var backend
    required property var diagnosticsBackend
    required property var runState
    readonly property var statistics: presentation.value ? presentation.value.statistics : ({available:false})
    readonly property string seenToken: presentation.value ? presentation.value.token : ""
    property PresentationOwner presentationCoverage: PresentationOwner {id:presentation;theme:dialog.theme}
    readonly property bool hasResult: !runState.busy && !!runState.result
    readonly property bool previousReport: hasResult && statistics.available && seenToken !== (runState.result_token || "")
    readonly property var comparisonResult: presentation.value ? presentation.value.result : ({})
    readonly property string statusText: runState.busy ? (runState.paused ? "Paused" : "Running") : hasResult ? ({complete: "Complete", cancelled: "Cancelled · Partial Result", runtime_exceeded: "Runtime Limit · Partial Result", failed: "Failed · Partial Result"})[comparisonResult.status] || comparisonResult.status || "No Run Results Yet" : "No Run Results Yet"
    signal configurationApplied()
    signal fecRequested()
    /** Keep only the bounded verification projection from the native FEC response. */
    function refresh() {
        const raw = hasResult ? JSON.parse(diagnosticsBackend.fec()) : ({available:false})
        const result = hasResult ? runState.result : ({})
        return presentation.replace({statistics:{available:raw.available === true,
            verification_charts:raw.available ? raw.verification_charts || {} : {}},
            result:{status:result.status || ""},token:runState.result_token || ""})
    }
    Component.onCompleted: refresh()
    onOpened: refresh()
    onHasResultChanged: {
        if (opened) {
            refresh()
        }
    }
    onRunStateChanged: {
        if (opened && (seenToken !== (runState.result_token || "") || !hasResult)) {
            refresh()
        }
    }
    title: "PRBS-RX / Recovered Data"
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(900, parent ? parent.width - 40 : 900)
    height: Math.min(650, parent ? parent.height - 40 : 650)
    modal: true
    standardButtons: Dialog.Close
    contentItem: RecoveredDataPanel {
        theme: dialog.theme
        view: dialog.hasResult && dialog.statistics.available ? dialog.statistics.verification_charts || ({}) : ({})
        policyText: dialog.runState.verified ? qsTr("Comparison enabled") : qsTr("Comparison disabled")
        statusText: dialog.statusText
        originText: dialog.previousReport ? qsTr("Previous profile result") : dialog.hasResult ? qsTr("Current profile result") : ""
        policyEditable: !dialog.runState.verified
        canEnableComparison: !dialog.runState.busy
        fecEnabled: !dialog.runState.busy
        diagnostic: presentation.rejected ? presentation.message : ""
        onEnableRequested: { dialog.backend.verify(); dialog.configurationApplied() }
        onFecRequested: { dialog.close(); dialog.fecRequested() }
    }
}
