/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../instruments/selection"
WorkbenchDialog {
    id: dialog
    property bool output: false
    property bool available: true
    property string description: ""
    property string availabilityMessage: ""
    signal spectrumRequested()
    signal qamRequested()
    title: output ? "Channel Output · Instruments" : "Channel Input · Instruments"
    parent: Overlay.overlay; anchors.centerIn: parent
    width: Math.min(440,parent ? parent.width-40 : 440)
    modal:true;standardButtons:Dialog.Close
    contentItem: ColumnLayout {
        spacing: 12
        Label {
            visible: text.length > 0
            text: dialog.description
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: dialog.theme.text
        }
        RowLayout {
            Layout.fillWidth: true
            enabled: dialog.available
            spacing: 16
            InstrumentChoice { objectName:"channelSpectrum";theme:dialog.theme;text:"Spectrum Analyzer";Layout.fillWidth:true;Layout.preferredWidth:1;onClicked:{dialog.close();dialog.spectrumRequested()} }
            InstrumentChoice { objectName:"channelQam";theme:dialog.theme;text:"QAM Analyzer";constellation:true;Layout.fillWidth:true;Layout.preferredWidth:1;onClicked:{dialog.close();dialog.qamRequested()} }
        }
        Label {
            visible: !dialog.available
            text: dialog.availabilityMessage
            Layout.fillWidth: true
            color: dialog.theme.muted
            wrapMode: Text.WordWrap
        }
    }
}
