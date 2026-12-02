/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/instruments"
import "../../shared/presentation"

WorkbenchDialog {
    id: dialog
    required property string direction
    required property var snapshot
    required property bool running
    required property string activity
    required property string elapsed
    readonly property bool downstream: direction === "downstream"
    readonly property int preferredWidth: 740
    readonly property int preferredHeight: 540
    readonly property int viewportInset: 24
    readonly property var rows: display.value || []
    title: downstream ? qsTr("Downstream plan / progress") : qsTr("Upstream plan / progress")
    objectName: "simulationDetailsDialog"
    popupType: Popup.Item
    modal: false
    focus: true
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent ? parent.width - viewportInset : preferredWidth)
    height: Math.min(preferredHeight, parent ? parent.height - viewportInset : preferredHeight)
    closePolicy: Popup.CloseOnEscape
    standardButtons: Dialog.Close
    background: Rectangle { color: dialog.theme.panel; border.color: dialog.theme.line }

    property PresentationOwner displayOwner: PresentationOwner { id: display; theme: dialog.theme }

    /** Keep values in their native units and preserve full-width decimal strings. */
    function refreshRows() {
        if (!visible) return
        const rows = []
        function append(scope, record, fields) {
            for (const [key, label] of fields) {
                if (record[key] !== undefined && record[key] !== null)
                    rows.push([scope, label, record[key]])
            }
        }
        const progress = snapshot.progress
        if (progress) {
            const scope = (running ? qsTr("Current run") : qsTr("Last run"))
                + (progress.profile_id === undefined ? "" : qsTr(" · Profile ") + progress.profile_id)
            append(scope, progress, [
                ["requested_bits","Requested bits"], ["generated_bits","Generated bits"],
                ["transmitted_bits","Transmitted bits"], ["recovered_bits","Recovered bits"],
                ["compared_bits","Compared bits"], ["error_bits","Bit errors"],
                ["untransmitted_bits","Untransmitted bits"], ["coding_padding_bits","Coding padding (bits)"],
                ["other_overhead_bits","Other overhead (bits)"],
                ["symbols",downstream ? "Payload placement symbols" : "Symbols"], ["frames","Frames"],
                ["grants","Completed scheduled grants"], ["codewords",downstream ? "Fully emitted TX codewords" : "Receiver codeword decisions"]])
        }
        if (elapsed) rows.push([running ? qsTr("Current run") : qsTr("Last run"), qsTr("Elapsed time"), elapsed])
        for (const plan of snapshot.plans || []) {
            const scope = qsTr("Calculated allocation")
                + (plan.profile_id === undefined ? "" : qsTr(" · Profile ") + plan.profile_id)
            if (plan.policy) append(scope, plan.policy, [["requested_bits","Requested bits"]])
            append(scope, plan, [
                ["requested_bytes","Requested bytes"], ["capacity_bits","Capacity (bits)"],
                ["symbols",downstream ? "Payload placement symbols" : "Symbols"], ["frames","Frames"],
                ["grants","Synthetic grants"], ["codewords","Codewords"],
                ["duration_ns",downstream ? "Payload placement (ns)" : "Physical duration (ns)"],
                ["coding_padding_bits","Coding padding (bits)"], ["transport_padding_bits","Transport padding (bits)"],
                ["throughput_bps","Meaningful bit/s"]])
        }
        if (!display.replace(rows)) theme.presentationAdmissionRejected = true
    }
    onVisibleChanged: {
        if (visible) refreshRows()
        else display.clear()
    }
    onSnapshotChanged: refreshRows()
    onElapsedChanged: refreshRows()
    onRunningChanged: refreshRows()
    contentItem: ColumnLayout {
        Label {
            visible: !!text
            text: dialog.activity
            color: dialog.theme.muted
            textFormat: Text.PlainText
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
        ObservationTable {
            theme: dialog.theme
            headings: [qsTr("Source"), qsTr("Parameter"), qsTr("Value")]
            rows: dialog.rows
            rowsObjectName: "simulationDetailRows"
            emptyText: dialog.snapshot.pending ? qsTr("Calculating execution plan…") : qsTr("No plan or run is available.")
            Layout.fillWidth: true
            Layout.fillHeight: true
        }
    }
}
