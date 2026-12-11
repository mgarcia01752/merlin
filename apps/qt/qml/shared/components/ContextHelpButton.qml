// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
import QtQuick
import QtQuick.Controls

ToolButton {
    id: button
    required property var theme
    required property string helpText
    text: "?"
    implicitWidth: implicitHeight
    hoverEnabled: true
    focusPolicy: Qt.StrongFocus
    Accessible.description: helpText
    ToolTip.text: helpText
    ToolTip.delay: theme.tooltipDelayMs
    ToolTip.visible: (hovered || visualFocus) && !down
    background: Rectangle {
        radius: width / 2
        color: button.hovered ? button.theme.line : button.theme.button
        border.color: button.visualFocus ? button.theme.accent : button.theme.muted
    }
    contentItem: Label {
        text: button.text
        color: button.theme.text
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
    }
}
