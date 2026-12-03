/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls

Button {
    id: tap
    required property var theme
    implicitWidth: 40
    implicitHeight: implicitWidth
    text: "TP"
    hoverEnabled: true
    HoverHandler { cursorShape: Qt.PointingHandCursor }
    ToolTip.visible: hovered
    ToolTip.text: Accessible.name
    background: Rectangle {
        radius: width / 2
        color: tap.down || tap.hovered ? tap.theme.accentSoft : tap.theme.panel
        border.color: tap.theme.accent
        border.width: tap.visualFocus ? 2 : 1
    }
}
