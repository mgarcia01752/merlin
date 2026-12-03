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
    width: Math.min(1120, parent.width - windowMargin * 2)
    height: Math.min(590, parent.height - windowMargin * 2)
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
        Rectangle {
            id: graph
            Layout.fillWidth: true
            Layout.fillHeight: true
            color: dialog.theme.panel
            border.color: dialog.theme.line
            radius: 12
            readonly property real edge: width * 0.04
            readonly property real cardWidth: Math.min(210, width * 0.23)
            readonly property real cardHeight: Math.min(76, height * 0.20)
            component Card: StageChip {
                theme: dialog.theme
                width: graph.cardWidth
                height: graph.cardHeight
            }
            component Wire: Connection {
                anchors.fill: parent
                theme: dialog.theme
            }
            Wire { fromX: inputStage.x + inputStage.width; fromY: graph.height / 2; toX: modelStage.x; toY: fromY }
            Wire { fromX: modelStage.x + modelStage.width; fromY: graph.height / 2; toX: outputStage.x; toY: fromY }
            Wire { fromX: correction.x + correction.width / 2; fromY: correction.y + correction.height; toX: fromX; toY: inputStage.y }
            Wire { fromX: residual.x + residual.width / 2; fromY: residual.y + residual.height; toX: fromX; toY: graph.height / 2 }
            Wire { fromX: modelStage.x + modelStage.width / 2; fromY: modelStage.y + modelStage.height; toX: fromX; toY: physical.y }
            Card {
                id: inputStage
                objectName: "usChannelInput"
                x: graph.edge
                anchors.verticalCenter: parent.verticalCenter
                text: "Channel Input\nCM Transmitter Output"
                onClicked: dialog.openTap(false)
            }
            Card {
                id: modelStage
                objectName: "usChannelModel"
                anchors.centerIn: parent
                text: "Channel Model\nPhysical channel H"
                enabled: dialog.idle
                onClicked: dialog.modelRequested()
            }
            Card {
                id: outputStage
                objectName: "usChannelOutput"
                x: graph.width - graph.edge - width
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
                x: (modelStage.x + modelStage.width + outputStage.x - width) / 2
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
            Wire { arrowHead: false; fromX: physical.x + physical.width; fromY: physical.y + physical.height / 2; toX: outputStage.x; toY: fromY }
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
