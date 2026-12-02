/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// Paired compact mouse and keyboard actions beside a numeric text field.
ColumnLayout {
    id:stepper
    required property var theme
    required property string namePrefix
    required property string increaseDescription
    required property string decreaseDescription
    property bool canIncrease: false
    property bool canDecrease: false
    signal increaseRequested()
    signal decreaseRequested()
    readonly property real arrowWidth: 26
    readonly property real arrowHeight: 14
    readonly property real arrowFontSize: 10
    spacing:2
    Layout.alignment:Qt.AlignVCenter
    WorkbenchActionButton {
        theme:stepper.theme;objectName:stepper.namePrefix+"Up";text:"▴";compact:true
        implicitWidth:stepper.arrowWidth;implicitHeight:stepper.arrowHeight;padding:0;font.pixelSize:stepper.arrowFontSize
        enabled:stepper.canIncrease;onClicked:stepper.increaseRequested()
        Accessible.name:stepper.increaseDescription
        ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus;ToolTip.text:Accessible.name
    }
    WorkbenchActionButton {
        theme:stepper.theme;objectName:stepper.namePrefix+"Down";text:"▾";compact:true
        implicitWidth:stepper.arrowWidth;implicitHeight:stepper.arrowHeight;padding:0;font.pixelSize:stepper.arrowFontSize
        enabled:stepper.canDecrease;onClicked:stepper.decreaseRequested()
        Accessible.name:stepper.decreaseDescription
        ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus;ToolTip.text:Accessible.name
    }
}
