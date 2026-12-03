/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"
import "../instruments/fec"
import "../instruments/profile_performance"
import "../instruments/qam"
import "../instruments/response"
import "../instruments/slicer"
import "../instruments/spectrum"

WorkbenchDialog {
    property var spectrumSettingsOwner: null
    id: dialog
    required property var backend
    required property var runState
    readonly property string seenToken: presentation.value ? presentation.value.seenToken : ""
    readonly property var display: presentation.value ? presentation.value.display : ({})
    property PresentationOwner presentationCoverage: PresentationOwner {id:presentation;theme:dialog.theme}
    /** Admit tap metadata, result identity and derived receiver headings together. */
    function adoptSpectrum(value,index) {
        const suffix=runState.result && runState.result.profile_id!==undefined ? " · Latest Profile "+runState.result.profile_id : ""
        return presentation.replace({spectrum:value,seenToken:runState.result_token || "",tap:index,display:{
            title:"Receiver Workbench"+suffix,qam:"QAM Instruments · Latest Profile "+(runState.result ? runState.result.profile_id : "—")
        }})
    }
    Component.onCompleted: adoptSpectrum({has_result:false,can_generate:false,busy:false},0)
    signal contextHelpRequested(string code)
    signal configurationRequested()
    onRunStateChanged: { if (runState.result_token !== seenToken) { qam.refresh(); selectTap(selectedTap) } }
    property alias qamPopup: qam
    property alias spectrumPopup: spectrum
    property alias responsePopup: response
    property alias slicerPopup: slicer
    property alias performancePopup: performance
    property alias fecPopup: fec
    readonly property int selectedTap:presentation.value ? presentation.value.tap : 0
    readonly property var spectrumState: presentation.value ? presentation.value.spectrum : ({has_result:false,can_generate:false,busy:false})
    function openQam(signal, view) { qam.signalIndex = signal; qam.viewIndex = view; qam.openChecked() }
    function selectTap(index) { if (!backend) { return }; const value=JSON.parse(backend.spectrum(index)); if (!adoptSpectrum(value,index)) {return false}; spectrum.clearView(); spectrum.updateResult();return true }
    function openSpectrum(index) {if (!selectTap(index)) {return false};return spectrum.openChecked()}
    function openSlicer() { slicer.useSelection(qam.selectionControls.query()); slicer.openChecked() }
    title: dialog.display.title || "Receiver Workbench"
    parent: Overlay.overlay; anchors.centerIn: parent
    width: Math.min(1140, parent ? parent.width - 40 : 1140)
    height: Math.min(560, parent ? parent.height - 40 : 560)
    modal: true; standardButtons: Dialog.Close
    closePolicy: Popup.CloseOnEscape
    contentItem: ColumnLayout {
        spacing: 14
        Label {visible:presentation.rejected;text:presentation.message;color:dialog.theme.statusAttention;Layout.fillWidth:true;wrapMode:Text.WordWrap}
        RowLayout { Layout.fillWidth:true; Label { text: "Receiver Signal Path"; font.pixelSize:19; font.bold:true; color:dialog.theme.text; Layout.fillWidth:true } WorkbenchActionButton { theme: dialog.theme; objectName:"receiverConfigure"; text:"Configure Receiver…"; onClicked:dialog.configurationRequested() } }
        Rectangle {
            Layout.fillWidth: true; Layout.preferredHeight: 142
            color: dialog.theme.background; radius: 12; border.color: dialog.theme.line
            RowLayout {
                anchors.fill: parent; anchors.margins: 16; spacing: 10
                ColumnLayout {
                    Layout.fillWidth: true; Layout.preferredWidth: 1; Layout.minimumWidth: 0; spacing: 10
                    StageChip { theme: dialog.theme; text: "Sync / CP"; Layout.fillWidth: true;  Layout.preferredHeight: 64; onClicked: dialog.openSpectrum(1) }
                    ReceiverChip { theme: dialog.theme; objectName: "receiverInputTap"; text: "● RX Input · SA"; compact: true; Layout.preferredHeight: 30; Layout.fillWidth: true; onClicked: dialog.openSpectrum(0) }
                }
                Label { text: "→"; color: dialog.theme.muted; font.pixelSize: 18; Layout.alignment: Qt.AlignTop; Layout.topMargin: 26 }
                ColumnLayout {
                    Layout.fillWidth: true; Layout.preferredWidth: 1; Layout.minimumWidth: 0; spacing: 10
                    StageChip { theme: dialog.theme; text: "FFT"; Layout.fillWidth: true;  Layout.preferredHeight: 64; onClicked: dialog.openQam(qam.signalIndex, qam.viewIndex) }
                    ReceiverChip { theme: dialog.theme; objectName: "receiverFftTap"; text: "● FFT Bins"; compact: true; Layout.preferredHeight: 30; Layout.fillWidth: true; onClicked: dialog.openSpectrum(3) }
                }
                Label { text: "→"; color: dialog.theme.muted; font.pixelSize: 18; Layout.alignment: Qt.AlignTop; Layout.topMargin: 26 }
                ColumnLayout {
                    Layout.fillWidth: true; Layout.preferredWidth: 1; Layout.minimumWidth: 0; spacing: 10
                    StageChip { theme: dialog.theme; text: "Equalizer"; Layout.fillWidth: true;  Layout.preferredHeight: 64; onClicked: response.openChecked() }
                    ReceiverChip { theme: dialog.theme; text: "● Equalized I/Q"; compact: true; Layout.preferredHeight: 30; Layout.fillWidth: true; onClicked: dialog.openQam(qam.signalIndex, qam.viewIndex) }
                }
                Label { text: "→"; color: dialog.theme.muted; font.pixelSize: 18; Layout.alignment: Qt.AlignTop; Layout.topMargin: 26 }
                ColumnLayout {
                    Layout.fillWidth: true; Layout.preferredWidth: 1; Layout.minimumWidth: 0; spacing: 10
                    StageChip { theme: dialog.theme; text: "DEMUX"; Layout.fillWidth: true;  Layout.preferredHeight: 64; onClicked: dialog.openQam(qam.signalIndex, qam.viewIndex) }
                    Label { text: "PLC / NCP / Data"; color: dialog.theme.muted; Layout.fillWidth: true; Layout.preferredHeight: 30; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; font.pixelSize: 11 }
                }
                Label { text: "→"; color: dialog.theme.muted; font.pixelSize: 18; Layout.alignment: Qt.AlignTop; Layout.topMargin: 26 }
                ColumnLayout {
                    Layout.fillWidth: true; Layout.preferredWidth: 1; Layout.minimumWidth: 0; spacing: 10
                    StageChip { theme: dialog.theme; text: "Slicer /\nSoft Demap"; Layout.fillWidth: true;  Layout.preferredHeight: 64; onClicked: dialog.openSlicer() }
                    Label { text: "FEC Decode"; color: dialog.theme.muted; Layout.fillWidth: true; Layout.preferredHeight: 30; horizontalAlignment: Text.AlignHCenter; verticalAlignment: Text.AlignVCenter; font.pixelSize: 11 }
                }
            }
        }
        Label { text: dialog.display.qam || ""; color: dialog.theme.accent; font.bold: true }
        RowLayout {
            Layout.fillWidth: true
            ReceiverChip { theme: dialog.theme; objectName: "receiverDataQam"; text: "Data Profile QAM"; Layout.fillWidth: true; onClicked: dialog.openQam(0, qam.viewIndex) }
            ReceiverChip { theme: dialog.theme; objectName: "receiverNcpQam"; text: "NCP QAM"; Layout.fillWidth: true; onClicked: dialog.openQam(1, qam.viewIndex) }
            ReceiverChip { theme: dialog.theme; objectName: "receiverPlcQam"; text: "PLC QAM"; Layout.fillWidth: true; onClicked: dialog.openQam(2, qam.viewIndex) }
        }
        Rectangle {
            Layout.fillWidth: true; Layout.preferredHeight: 110
            color: dialog.theme.panel; border.color: dialog.theme.line; radius: 12
            ColumnLayout {
                anchors.fill: parent; anchors.margins: 12
                Label { text: "Diagnostic Instruments"; color: dialog.theme.text; font.bold: true }
                RowLayout {
                    ReceiverChip { theme: dialog.theme; objectName: "receiverSa"; text: "Spectrum Analyzer"; Layout.fillWidth: true; onClicked: dialog.openSpectrum(dialog.selectedTap) }
                    ReceiverChip { theme: dialog.theme; text: "Channel Response / Echo"; Layout.fillWidth: true; onClicked: response.openChecked() }
                    ReceiverChip { theme: dialog.theme; text: "Slicer / LLR"; Layout.fillWidth: true; onClicked: dialog.openSlicer() }
                    ReceiverChip { theme: dialog.theme; objectName:"receiverProfilePerformance"; text: "Profile Performance"; Layout.fillWidth: true; onClicked: performance.openChecked() }
                    ReceiverChip { theme: dialog.theme; objectName: "receiverFecMonitor"; text: "FEC Monitor"; Layout.fillWidth: true; onClicked: fec.openChecked() }
                }
            }
        }
        Item { Layout.fillHeight: true }
        Label { visible: !dialog.runState.result && !dialog.runState.can_start && !dialog.runState.busy; text: dialog.runState.reason || "Configure Receiver and enable PRBS-RX before starting."; color: dialog.theme.muted; Layout.fillWidth: true; wrapMode: Text.WordWrap; font.pixelSize: 12 }
    }
    ReceiverQamDialog { id: qam;onContextHelpRequested:function(code){dialog.contextHelpRequested(code)}; theme: dialog.theme; backend: dialog.backend }
    ReceiverResponseDialog { id:response;theme:dialog.theme;backend:dialog.backend;runState:dialog.runState }
    ReceiverSlicerDialog { id:slicer;onContextHelpRequested:function(code){dialog.contextHelpRequested(code)};theme:dialog.theme;backend:dialog.backend;runState:dialog.runState }
    ProfilePerformanceDialog { id:performance;theme:dialog.theme;backend:dialog.backend;runState:dialog.runState }
    ReceiverFecDialog {
        id: fec
        // Both the receiver and PRBS-RX can open this instrument independently.
        parent: dialog.parent
        theme: dialog.theme
        backend: dialog.backend
        runState: dialog.runState
    }
    QtObject {
        id: spectrumProxy
        function cancel() {}
        function view(start,count,captureAxis,settingsDocument) { return dialog.backend.view_tap_rbw(dialog.presentationCoverage.value.tap,start,count,captureAxis,settingsDocument) }
    }
    SpectrumAnalyzerDialog { settingsOwner: dialog.spectrumSettingsOwner;
        id: spectrum; theme: dialog.theme; backend: spectrumProxy; state: dialog.spectrumState
        autoGenerate: false; showTiming: false; frequencyAxisAvailable: dialog.selectedTap < 3
        tapOptions: ["RX Input / Channel Output", "RX Framed Samples", "RX Useful Samples", "RX FFT Bin Power"]
        selectedTap: dialog.selectedTap
        onTapRequested: function(index) { dialog.selectTap(index) }
        generateDescription: "Use Start on the main workbench to run the simulation."
    }
}
