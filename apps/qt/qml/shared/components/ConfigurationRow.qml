/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// A row lays out the caller's original widget without taking over its value or focus.
Control {
    id: row
    required property var theme
    required property string parameter
    property string parameterHelp: ""
    property string unit: ""
    property bool heading: false
    property bool highlighted: false
    property alias parameterEditor: customParameter.contentItem
    property alias unitEditor: customUnit.contentItem
    default property alias editor: valueCell.contentItem
    readonly property int cellInset: 6
    readonly property int cellMargin: 3
    readonly property int minimumRowHeight: 30
    readonly property real parameterShare: 0.40
    readonly property real unitShare: 0.18
    readonly property real maximumParameterWidth: 260
    readonly property real maximumUnitWidth: 105
    readonly property real parameterWidth: Math.min(maximumParameterWidth, width * parameterShare)
    property real minimumUnitWidth: 0
    readonly property real unitWidth: Math.min(maximumUnitWidth, Math.max(minimumUnitWidth, width * unitShare))
    Layout.fillWidth: true
    Layout.minimumWidth: 0
    padding: 0
    implicitHeight: Math.max(minimumRowHeight, parameterLabel.implicitHeight + cellMargin * 2,
                             unitLabel.implicitHeight + cellMargin * 2, customParameter.implicitContentHeight, customUnit.implicitContentHeight, valueCell.implicitContentHeight + cellMargin * 2)
    focusPolicy: Qt.NoFocus
    background: Rectangle {
        color: row.highlighted ? row.theme.accentSoft : row.heading ? row.theme.button : row.theme.panel
        border.color: row.theme.line
    }
    contentItem: Item {
        Label {
            id: parameterLabel
            objectName: row.parameterHelp ? "parameterHelpLabel" : ""
            Accessible.description: row.parameterHelp
            ToolTip.text: row.parameterHelp
            ToolTip.delay: row.theme.tooltipDelayMs
            ToolTip.visible: row.parameterHelp.length > 0 && labelHover.hovered
            HoverHandler { id: labelHover; enabled: row.parameterHelp.length > 0 }
            visible: !row.parameterEditor
            x: row.cellInset
            width: Math.max(0, row.parameterWidth - row.cellInset * 2)
            anchors.verticalCenter: parent.verticalCenter
            text: row.parameter
            textFormat: Text.PlainText
            color: row.theme.text
            font.bold: row.heading
            wrapMode: Text.Wrap
        }
        Control {
            id: customParameter
            width: row.parameterWidth
            height: parent.height
            padding: row.cellMargin
            background: null
            contentItem: null
            focusPolicy: Qt.NoFocus
        }
        Control {
            id: customUnit
            anchors.right: parent.right
            width: row.unitWidth
            height: parent.height
            padding: row.cellMargin
            background: null
            contentItem: null
            focusPolicy: Qt.NoFocus
        }
        Rectangle { x: row.parameterWidth; height: parent.height; width: 1; color: row.theme.line }
        Control {
            id: valueCell
            x: row.parameterWidth
            width: Math.max(0, parent.width - row.parameterWidth - row.unitWidth)
            height: parent.height
            padding: row.cellMargin
            focusPolicy: Qt.NoFocus
            background: null
        }
        Rectangle { x: parent.width - row.unitWidth; height: parent.height; width: 1; color: row.theme.line }
        Label {
            id: unitLabel
            visible: !row.unitEditor
            anchors.right: parent.right
            anchors.rightMargin: row.cellInset
            anchors.verticalCenter: parent.verticalCenter
            width: Math.max(0, row.unitWidth - row.cellInset * 2)
            text: row.unit
            textFormat: Text.PlainText
            color: row.heading ? row.theme.text : row.theme.muted
            font.bold: row.heading
            wrapMode: Text.Wrap
        }
    }
}
