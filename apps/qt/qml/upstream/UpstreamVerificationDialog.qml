/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import "../shared/instruments"
import "../shared/components"
import "../shared/presentation"

WorkbenchDialog {
    id: dialog
    title: "PRBS-RX / Recovered Data"
    property var presentation: ({})
    property bool captureBusy: false
    signal fecRequested()
    readonly property var displayedPresentation: coverage.value ? coverage.value.report : ({})
    readonly property var displayedRows: coverage.value ? coverage.value.rows : []
    readonly property bool presentationRejected: coverage.rejected
    property PresentationOwner presentationCoverage: PresentationOwner { id: coverage; theme: dialog.theme }
    property bool ready: false
    function adopt() {
        if (!ready) { return }
        const rows = (presentation.rows || []).map(row => row.label + ": " + row.value)
        coverage.replace({report:presentation,rows:rows})
    }
    onPresentationChanged: adopt()
    onOpened: adopt()
    Component.onCompleted: { ready = true; adopt() }
    Component.onDestruction: { ready = false; if (coverage) { coverage.clear() } }
    readonly property real windowMargin: 24
    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    focus: true
    standardButtons: Dialog.Close
    closePolicy: Popup.CloseOnEscape
    readonly property int expandedWidth: 900
    readonly property int expandedHeight: 650
    width: Math.min(expandedWidth, parent ? parent.width - windowMargin * 2 : expandedWidth)
    height: Math.min(expandedHeight, parent ? parent.height - windowMargin * 2 : expandedHeight)
    contentItem: RecoveredDataPanel {
        theme: dialog.theme
        view: dialog.displayedPresentation
        policyText: qsTr("Automatic comparison")
        statusText: view.active_lifecycle || view.lifecycle || qsTr("No run results yet")
        originText: view.origin_label || ""
        fecEnabled: !dialog.captureBusy
        fecButtonName: "upstreamDetailFecInspect"
        summaryName: "upstreamObservationSummary"
        absentSummary: qsTr("Unavailable. Start an upstream run to obtain verification results.")
        diagnostic: dialog.presentationRejected ? dialog.presentationCoverage.message : ""
        onFecRequested: { dialog.close(); dialog.fecRequested() }
    }
}
