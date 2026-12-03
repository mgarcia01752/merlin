/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../downstream/channel" as ChannelViews

WorkbenchDialog {
    id: dialog
    required property var host
    readonly property var state: host.upstreamState || ({})
    readonly property bool idle: !state.busy && !state.application_busy && !state.preparing
    readonly property bool configured: state.configured === true
    readonly property bool captured: state.configuration_view?.input_mode === "measured"
    readonly property bool canInspect: configured && idle
    property var presentation: ({})
    readonly property alias instrumentChooser: chooser
    signal modelRequested()
    signal rxmerRequested()
    signal navigateRequested(string kind, string destination)
    title: "Upstream Channel Simulator Workbench"
    parent: Overlay.overlay
    anchors.centerIn: parent
    readonly property int windowMargin: 24
    width: parent.width - windowMargin * 2
    height: parent.height - windowMargin * 2
    modal: true
    focus: true
    standardButtons: Dialog.Close
    onClosed: chooser.close()
    onOpened: inputStage.forceActiveFocus()

    function openTap(output) {
        chooser.output = output
        return chooser.openChecked()
    }

    contentItem: ColumnLayout {
        RowLayout {
            Layout.fillWidth: true
            Label {
                Layout.fillWidth: true
                text: "Upstream channel signal path"
                font.bold: true
                font.pixelSize: 20
                color: dialog.theme.text
            }
            Label {
                text: dialog.captured ? "Captured plan · read-only" : dialog.configured ? "Synthetic channel" : "No configuration"
                color: dialog.theme.muted
            }
        }
        Item {
            id: graph
            Layout.fillWidth: true
            Layout.fillHeight: true
            readonly property real edge: 32
            readonly property real cardWidth: Math.min(190, width * 0.21)
            readonly property real cardHeight: Math.min(96, height * 0.22)
            component Card: StageChip {
                theme: dialog.theme
                width: graph.cardWidth
                height: graph.cardHeight
            }
            component Wire: Connection {
                anchors.fill: parent
                theme: dialog.theme
            }
            component Waveform: Wire {
                required property Item sourceStage
                required property Item destinationStage
                fromX: sourceStage.x
                fromY: graph.height / 2
                toX: destinationStage.x + destinationStage.width
                toY: fromY
            }
            Waveform { objectName: "usWaveInput"; sourceStage: inputStage; destinationStage: inputTap }
            Waveform { objectName: "usWaveToModel"; sourceStage: inputTap; destinationStage: modelStage }
            Waveform { objectName: "usWaveFromModel"; sourceStage: modelStage; destinationStage: outputTap }
            Waveform { objectName: "usWaveOutput"; sourceStage: outputTap; destinationStage: outputStage }
            Wire { fromX: correction.x + correction.width / 2; fromY: correction.y + correction.height; toX: fromX; toY: inputStage.y }
            Wire { fromX: residual.x + residual.width / 2; fromY: residual.y + residual.height; toX: fromX; toY: modelStage.y }
            Wire { arrowHead: false; fromX: modelStage.x + modelStage.width / 2; fromY: modelStage.y + modelStage.height; toX: fromX; toY: physical.y }
            Card {
                id: inputStage
                objectName: "usChannelInput"
                x: graph.width - graph.edge - width
                anchors.verticalCenter: parent.verticalCenter
                text: "Channel Input\nCM Transmitter Output"
                KeyNavigation.left: inputTap
                KeyNavigation.tab: inputTap
                onClicked: dialog.openTap(false)
            }
            ChannelTestPoint {
                id: inputTap
                theme: dialog.theme
                objectName: "usInputTap"
                x: (modelStage.x + modelStage.width + inputStage.x - width) / 2
                anchors.verticalCenter: parent.verticalCenter
                Accessible.name: "Channel input instruments after CM transmit correction"
                KeyNavigation.left: modelStage
                KeyNavigation.tab: modelStage
                onClicked: dialog.openTap(false)
            }
            Card {
                id: modelStage
                objectName: "usChannelModel"
                anchors.centerIn: parent
                text: "Channel Model\nPhysical channel H"
                enabled: dialog.idle
                KeyNavigation.left: outputTap
                KeyNavigation.tab: outputTap
                onClicked: dialog.modelRequested()
            }
            ChannelTestPoint {
                id: outputTap
                theme: dialog.theme
                objectName: "usOutputTap"
                x: (outputStage.x + outputStage.width + modelStage.x - width) / 2
                anchors.verticalCenter: parent.verticalCenter
                Accessible.name: "Channel output instruments before receiver equalization"
                KeyNavigation.left: outputStage
                KeyNavigation.tab: outputStage
                onClicked: dialog.openTap(true)
            }
            Card {
                id: outputStage
                objectName: "usChannelOutput"
                x: graph.edge
                anchors.verticalCenter: parent.verticalCenter
                text: "Channel Output\nCMTS Receiver Input"
                onClicked: dialog.openTap(true)
            }
            Card {
                id: correction
                objectName: "usChannelCorrection"
                x: inputStage.x
                y: (inputStage.y - height) / 2
                text: "CM Pre-Eq\nCorrection C"
                enabled: dialog.canInspect
                onClicked: dialog.navigateRequested("response", "channel_c")
            }
            Card {
                id: residual
                objectName: "usChannelResidual"
                x: modelStage.x
                y: correction.y
                text: "CMTS RxMER\nResidual impairment"
                enabled: dialog.canInspect
                onClicked: dialog.rxmerRequested()
            }
            Card {
                id: physical
                objectName: "usChannelResponse"
                x: modelStage.x
                y: graph.height - correction.y - height
                text: "Physical response H"
                enabled: dialog.canInspect
                onClicked: dialog.navigateRequested("response", "response")
            }
            Card {
                objectName: "usChannelComposite"
                x: outputStage.x
                y: physical.y
                text: "Effective response C×H"
                enabled: dialog.canInspect
                onClicked: dialog.navigateRequested("response", "channel_ch")
            }
            Wire { arrowHead: false; fromX: physical.x; fromY: physical.y + physical.height / 2; toX: outputStage.x + outputStage.width; toY: fromY }
        }
        RowLayout {
            Layout.fillWidth: true
            visible: dialog.configured && dialog.idle
            spacing: dialog.windowMargin
            Repeater {
                model: dialog.visible ? dialog.presentation.rows || [] : []
                Label {
                    required property var modelData
                    text: modelData.label + "  " + modelData.value
                    color: dialog.theme.muted
                }
            }
        }
    }
    ChannelViews.ChannelInstrumentDialog {
        id: chooser
        theme: dialog.theme
        available: dialog.idle && dialog.state.has_result === true
        description: output ? "Spectrum uses received samples. QAM uses raw receiver FFT bins before equalization."
                            : "Spectrum uses transmitted samples entering H. QAM uses physical bins after CM transmit correction."
        availabilityMessage: dialog.state.has_result ? "Wait for the current operation to finish." : "Run upstream to inspect retained observations."
        onSpectrumRequested: dialog.navigateRequested("spectrum", output ? "channel_output" : "channel_input")
        onQamRequested: dialog.navigateRequested("qam", output ? "rx_fft" : "tx_corrected")
    }
}
