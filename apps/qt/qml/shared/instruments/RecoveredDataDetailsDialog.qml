/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

WorkbenchDialog {
    id: details
    required property var rows
    readonly property real preferredWidth: 720
    title: qsTr("PRBS-RX / Report details")
    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    standardButtons: Dialog.Close

    contentItem: ScrollView {
        id: scroll
        clip: true
        contentWidth: availableWidth
        ColumnLayout {
            width: scroll.availableWidth
            Repeater {
                objectName: "prbsReportRows"
                model: details.rows
                delegate: ConfigurationRow {
                    id: row
                    required property var modelData
                    parameter: modelData.label
                    theme: details.theme
                    Label {
                        text: row.modelData.value
                        color: details.theme.text
                        textFormat: Text.PlainText
                        verticalAlignment: Text.AlignVCenter
                        wrapMode: Text.WrapAnywhere
                    }
                }
            }
        }
    }
}
