/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"

ColumnLayout {
    id: schedule
    required property var theme
    required property var observation
    required property bool interactive
    signal inspectProfile(int iuc)
    signal inspectCells()
    readonly property var plan: observation ? observation.plan : null
    readonly property int gutter: 12
    readonly property int identityWidth: 76
    readonly property int laneHeight: 36
    readonly property int laneRadius: 4
    spacing: gutter

    // Format the backend's decimal strings without converting wide counters to a JS number.
    function digits(value) {
        return String(value).replace(/\B(?=(\d{3})+(?!\d))/g, ",")
    }

    component Caption: Label {
        color: schedule.theme.text
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
    }
    Caption {
        objectName: "mapPlannedTotals"
        Layout.fillWidth: true
        font.bold: true
        text: !schedule.plan ? "Execution plan unavailable. Open Preview in Simulation control for details." :
            (schedule.plan.policy.mode === "payload"
                ? "Payload · " + schedule.digits(schedule.plan.policy.requested_bits) + " bits"
                : "Configured allocation") + "   ·   " + schedule.digits(schedule.plan.grants)
                + (schedule.plan.grants === "1" ? " planned grant" : " planned grants")
                + "   ·   " + schedule.digits(schedule.plan.frames) + (schedule.plan.frames === "1" ? " frame" : " frames")
    }
    Caption {
        text: "Grant sequence by burst profile"
        color: schedule.theme.muted
    }
    Repeater {
        objectName: "mapProfileRows"
        model: schedule.observation ? schedule.observation.profiles : []
        delegate: RowLayout {
            id: row
            required property var modelData
            readonly property bool allocated: modelData.scheduled && modelData.grants != null
            Layout.fillWidth: true
            spacing: schedule.gutter
            Caption {
                Layout.preferredWidth: schedule.identityWidth
                text: "IUC " + row.modelData.iuc
                font.bold: true
            }
            Rectangle {
                Layout.fillWidth: true
                Layout.preferredHeight: schedule.laneHeight
                radius: schedule.laneRadius
                color: row.allocated ? schedule.theme.accentSoft : schedule.theme.background
                border.color: row.allocated ? schedule.theme.accent : schedule.theme.line
                Caption {
                    visible: row.allocated && row.modelData.grants !== "1"
                    anchors.left: parent.left
                    anchors.leftMargin: schedule.gutter
                    anchors.verticalCenter: parent.verticalCenter
                    text: "1"
                    color: schedule.theme.muted
                }
                Caption {
                    objectName: "mapGrantsIuc" + row.modelData.iuc
                    anchors.centerIn: parent
                    color: row.allocated ? schedule.theme.accent : schedule.theme.muted
                    text: row.modelData.grants == null ? "Count unavailable"
                        : row.allocated ? schedule.digits(row.modelData.grants) + (row.modelData.grants === "1" ? " grant" : " grants")
                        : "Advertised · " + schedule.digits(row.modelData.grants) + " grants"
                }
                Caption {
                    visible: row.allocated && row.modelData.grants !== "1"
                    anchors.right: parent.right
                    anchors.rightMargin: schedule.gutter
                    anchors.verticalCenter: parent.verticalCenter
                    text: row.modelData.grants == null ? "" : schedule.digits(row.modelData.grants)
                    color: schedule.theme.muted
                }
            }
            WorkbenchActionButton {
                objectName: "mapInspectIuc" + row.modelData.iuc
                theme: schedule.theme
                text: "Inspect profile"
                Accessible.name: "Inspect IUC " + row.modelData.iuc + " burst profile"
                enabled: schedule.interactive
                onClicked: schedule.inspectProfile(row.modelData.iuc)
            }
        }
    }
    WorkbenchActionButton {
        objectName: "mapInspectCells"
        text: "Inspect base-grant cells"
        theme: schedule.theme
        enabled: schedule.interactive
        onClicked: schedule.inspectCells()
    }
}
