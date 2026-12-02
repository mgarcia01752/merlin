/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// One ordered row per exact-value edit. The owning Designer admits the displayed
// strings and stages all changes. The table never recalculates a measurement.
ColumnLayout {
    id: table
    required property var theme
    required property var records
    required property string frequencyUnit
    signal editRequested(int index)
    signal removeRequested(int index)
    Layout.fillWidth: true
    spacing: 1

    // Include formatted strings in the parent's existing PresentationOwner.
    function displayRecord(edit, frequencyDivisor) {
        return {first: String(Number(edit.first_hz) / frequencyDivisor),
                last: String(Number(edit.last_hz) / frequencyDivisor),
                level: String(edit.value_db),
                scope: edit.scope.mode === "all" ? qsTr("All") : edit.scope.first + "–" + edit.scope.last}
    }

    component Cell: Label {
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        Layout.preferredWidth: 1
        padding: 3
        color: table.theme.text
        textFormat: Text.PlainText
        wrapMode: Text.WrapAnywhere
        verticalAlignment: Text.AlignVCenter
    }
    component BandRow: RowLayout {
        id: band
        required property var values
        property int recordIndex: -1
        readonly property bool heading: recordIndex < 0
        Layout.fillWidth: true
        spacing: 1
        Cell { text: band.values.first; font.bold: band.heading }
        Cell { text: band.values.last; font.bold: band.heading }
        Cell { text: band.values.level; font.bold: band.heading }
        Cell { text: band.values.scope; font.bold: band.heading }
        Item {
            Layout.preferredWidth: actionStack.implicitWidth
            Layout.minimumWidth: actionStack.implicitWidth
            Layout.preferredHeight: band.heading ? actionHeading.implicitHeight : actionStack.implicitHeight
            Label {
                id: actionHeading
                anchors.centerIn: parent
                visible: band.heading
                text: qsTr("Actions")
                color: table.theme.text
                font.bold: true
            }
            GridLayout {
                id: actionStack
                visible: !band.heading
                columns: table.width >= table.wideActionThreshold ? 2 : 1
                anchors.centerIn: parent
                columnSpacing: 2
                rowSpacing: 2
                WorkbenchActionButton {
                    theme: table.theme
                    compact: true
                    objectName: "editRxmerBand"
                    text: qsTr("Edit")
                    onClicked: table.editRequested(band.recordIndex)
                }
                WorkbenchActionButton {
                    theme: table.theme
                    compact: true
                    objectName: "removeRxmerBand"
                    text: qsTr("Remove")
                    onClicked: table.removeRequested(band.recordIndex)
                }
            }
        }
    }
    readonly property int wideActionThreshold: 520
    BandRow {
        values: ({first: qsTr("First (%1)").arg(table.frequencyUnit),
                  last: qsTr("Last (%1)").arg(table.frequencyUnit),
                  level: qsTr("RxMER (dB)"), scope: qsTr("Captures")})
    }
    Rectangle { Layout.fillWidth: true; implicitHeight: 1; color: table.theme.line }
    Repeater {
        model: table.records
        delegate: BandRow {
            required property var modelData
            required property int index
            objectName: "rxmerBandRecord"
            recordIndex: index
            values: modelData
        }
    }
}
