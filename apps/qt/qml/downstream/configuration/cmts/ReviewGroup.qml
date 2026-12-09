/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

ColumnLayout {
    id: group
    required property var theme
    required property string heading
    required property var rows
    Layout.fillWidth: true
    Layout.alignment: Qt.AlignTop
    readonly property int labelColumnWidth: 165
    spacing: 6
    Label {
        text: group.heading
        color: group.theme.accent
        font.bold: true
        font.pixelSize: 17
        Layout.fillWidth: true
    }
    Rectangle {
        Layout.fillWidth: true
        implicitHeight: 1
        color: group.theme.line
    }
    Repeater {
        model: group.rows
        RowLayout {
            required property var modelData
            Layout.fillWidth: true
            spacing: 10
            Label {
                Layout.preferredWidth: group.labelColumnWidth
                Layout.minimumWidth: 0
                text: parent.modelData[0]
                color: group.theme.muted
                font.pixelSize: 15
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
            }
            Label {
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                text: String(parent.modelData[1] ?? "—")
                color: group.theme.text
                font.pixelSize: 15
                wrapMode: Text.Wrap
                textFormat: Text.PlainText
            }
        }
    }
}
