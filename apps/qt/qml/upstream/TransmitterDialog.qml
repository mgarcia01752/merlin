/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/instruments"

UpstreamDetailDialog {
    id: dialog
    required property var host
    signal sourceConfigurationRequested()
    signal resourceGridRequested()
    signal instrumentRequested(string kind, string destination)
    signal configurationRequested(string section)
    signal inspectionRequested()

    readonly property alias stageRepeater: stageRepeater
    readonly property real pathHeadingSize: 19
    readonly property real desktopWidth: 1320
    readonly property real desktopHeight: 570
    readonly property real minimumStageWidth: 122
    readonly property bool compactPath: availableWidth < minimumStageWidth * stagesByPlane.length
        + rowSpacing * (stagesByPlane.length - 1) + panelPadding * 2
    readonly property real pathGap: compactPath ? 5 : panelPadding
    readonly property real stageChipHeight: compactPath ? 46 : 74
    readonly property real observationHeight: compactPath ? 86 : 104
    readonly property real graphInset: 6
    readonly property var run: host.upstreamState || ({})
    readonly property var instrument: host.instrumentState || ({})
    readonly property bool canInspect: run.has_result === true && !run.busy && !run.application_busy
    // Only the shell retains the observation. These bindings borrow the matching
    // session and run while the dialog is visible.
    readonly property bool currentPath: visible && canInspect && instrument.status === "ready"
        && instrument.snapshot && instrument.snapshot.kind === "tx_path"
        && instrument.session_token === host.presentation.upstreamIdentity
        && !!run.result && instrument.run === run.result.run
    readonly property var observation: currentPath ? instrument.snapshot : ({})
    property int selectedStage: 0
    readonly property var stagesByPlane: [
        {title: "Source /\nGrant Packing", field: "PRBS-TX", detail: "Meaningful PRBS15 source bits are packed for the scheduled grant. The count covers the retained run.", action: "Configure Source", destination: "source"},
        {title: "LDPC\nEncoder", field: "LDPC words", counter: "planned_words", detail: "The admitted grant determines upstream LDPC packing, shortening and padding. The count is the planned number of words. Encoded word bits are not retained.", action: "MAP / Grants", destination: "grants"},
        {title: "Grant\nRandomizer", field: "Coded bits", detail: "The grant-seeded 23-bit randomizer processes the transmitted coded bits. Its output bitstream has no public capture.", action: "MAP / Grants", destination: "grants"},
        {title: "QAM\nMapper", field: "MSB-first labels", detail: "The burst profile supplies the mapping for each data cell. The first retained QAM plane is the physical grid after pilot insertion and interleaving.", action: "IUC / Burst Profiles", destination: "profiles"},
        {title: "Pilots / Joint\nInterleaving", field: "Physical grid", tap: "TxGrid", detail: "Allocated and interleaved physical cells with role gains applied, before CM correction C.", action: "Open QAM · TxGrid", destination: "tx_grid"},
        {title: "CM\nPre-Eq", field: "Corrected grid", tap: "TxPreEq", detail: "Physical cells after transmitter correction C and before propagation through H.", action: "Open QAM · TxPreEq", destination: "tx_corrected"},
        {title: "Useful\nIFFT", field: "Useful samples", tap: "TxUseful", detail: "The useful IFFT output precedes the cyclic prefix and taper. Spectrum needs a complete contiguous retained window at this plane.", action: "Open Spectrum · TxUseful", destination: "tx_useful"},
        {title: "CP / Window /\nBurst Output", field: "TX output", tap: "TxOutput", detail: "Spectrum of the indexed assembled burst entering the channel after cyclic prefix, windowing and overlap.", action: "Open Spectrum · TxOutput", destination: "tx_output"}
    ]

    function openDestination(destination) {
        switch (destination) {
        case "source": sourceConfigurationRequested(); break
        case "tx_grid": case "tx_corrected": instrumentRequested("qam", destination); break
        case "tx_output": case "tx_useful": instrumentRequested("spectrum", destination); break
        default: configurationRequested(destination); break
        }
    }

    function stageValue(stage) {
        if (stage.destination === "source") return currentPath ? observation.generated_bits + (observation.generated_bits === "1" ? " bit generated" : " bits generated") : "PRBS15 source"
        if (stage.counter === "planned_words") return currentPath ? observation.planned_words + (observation.planned_words === "1" ? " word planned" : " words planned") : "Grant packing"
        if (stage.destination === "profiles") return "Burst profile"
        if (!stage.tap) return "Grant-seeded"
        return !run.has_result ? "Awaiting run" : !currentPath ? "Unavailable" : "No capture"
    }

    title: "CM Transmitter Workbench"
    width: Math.min(desktopWidth, parent ? parent.width - windowMargin * 2 : desktopWidth)
    height: Math.min(desktopHeight, parent ? parent.height - windowMargin * 2 : desktopHeight)
    onAboutToShow: {
        selectedStage = 0
        if (canInspect) inspectionRequested()
    }

    contentItem: ScrollView {
        id: scroll
        clip: true
        contentWidth: availableWidth
        ColumnLayout {
            width: scroll.availableWidth
            spacing: dialog.pathGap
            Label {
                Layout.fillWidth: true
                text: "CM Transmitter Signal Path"
                color: dialog.theme.text
                font.pixelSize: dialog.pathHeadingSize
                font.bold: true
            }
            Frame {
                Layout.fillWidth: true
                padding: dialog.pathGap
                background: Rectangle {
                    color: dialog.theme.background
                    border.color: dialog.theme.line
                    radius: dialog.panelRadius
                }
                contentItem: GridLayout {
                    id: path
                    readonly property int stagesPerRow: Math.max(1, Math.min(dialog.stagesByPlane.length,
                        Math.floor((dialog.availableWidth - dialog.panelPadding * 2 + columnSpacing) / (dialog.minimumStageWidth + columnSpacing))))
                    columns: stagesPerRow >= dialog.stagesByPlane.length ? dialog.stagesByPlane.length :
                        stagesPerRow >= dialog.stagesByPlane.length / 2 ? dialog.stagesByPlane.length / 2 : stagesPerRow
                    columnSpacing: dialog.rowSpacing
                    rowSpacing: dialog.pathGap
                    Repeater {
                        id: stageRepeater
                        model: dialog.stagesByPlane
                        ColumnLayout {
                            id: stage
                            property alias stageButton: stageButton
                            required property int index
                            required property var modelData
                            readonly property var plot: dialog.observation.plots && modelData.tap ? dialog.observation.plots[modelData.tap] : null
                            readonly property bool scatter: modelData.tap === "TxGrid" || modelData.tap === "TxPreEq"
                            Layout.fillWidth: true
                            Layout.minimumWidth: 0
                            Layout.preferredWidth: dialog.minimumStageWidth
                            spacing: dialog.rowSpacing
                            RowLayout {
                                Layout.fillWidth: true
                                StageChip {
                                    id: stageButton
                                    objectName: "upstreamTxStage" + stage.index
                                    theme: dialog.theme
                                    text: stage.modelData.title
                                    Accessible.description: stage.modelData.detail
                                    Layout.preferredHeight: dialog.stageChipHeight
                                    onClicked: dialog.selectedStage = stage.index
                                }
                                Label {
                                    visible: stage.index < dialog.stagesByPlane.length - 1
                                    text: "→"
                                    color: dialog.theme.muted
                                }
                            }
                            WorkbenchActionButton {
                                objectName: "upstreamTxObservation" + stage.index
                                Layout.fillWidth: true
                                Layout.preferredHeight: dialog.observationHeight
                                Layout.minimumWidth: 0
                                theme: dialog.theme
                                primary: dialog.selectedStage === stage.index
                                text: stage.modelData.field
                                Accessible.name: stage.modelData.field + (stage.modelData.tap ? " · " + stage.modelData.tap : "")
                                padding: dialog.graphInset
                                onClicked: dialog.selectedStage = stage.index
                                contentItem: ColumnLayout {
                                    spacing: 0
                                    Label {
                                        Layout.fillWidth: true
                                        text: stage.modelData.field
                                        color: dialog.theme.text
                                        font.bold: true
                                        wrapMode: Text.WordWrap
                                        horizontalAlignment: Text.AlignHCenter
                                    }
                                    Item {
                                        Layout.fillWidth: true
                                        Layout.fillHeight: true
                                        QamPlot {
                                            anchors.fill: parent
                                            theme: dialog.theme
                                            visible: !!stage.plot && stage.scatter
                                            observation: stage.plot || ({})
                                            roleMarkers: false
                                            plotInset: dialog.graphInset
                                        }
                                        Canvas {
                                            id: trace
                                            anchors.fill: parent
                                            anchors.margins: dialog.graphInset
                                            visible: !!stage.plot && !stage.scatter
                                            property var series: stage.plot
                                            property color ink: dialog.theme.accent
                                            onSeriesChanged: requestPaint()
                                            onInkChanged: requestPaint()
                                            onVisibleChanged: if (visible) requestPaint()
                                            onPaint: {
                                                const ctx = getContext("2d")
                                                ctx.reset()
                                                const points = series ? series.points : []
                                                if (!points.length) return
                                                ctx.strokeStyle = ink
                                                ctx.beginPath()
                                                ctx.moveTo(points[0].x * width, points[0].y * height)
                                                for (const point of points) ctx.lineTo(point.x * width, point.y * height)
                                                ctx.stroke()
                                            }
                                        }
                                        Label {
                                            anchors.fill: parent
                                            visible: !stage.plot
                                            text: dialog.stageValue(stage.modelData)
                                            color: dialog.theme.muted
                                            horizontalAlignment: Text.AlignHCenter
                                            verticalAlignment: Text.AlignVCenter
                                            wrapMode: Text.WordWrap
                                        }
                                    }
                                    Label {
                                        visible: !!stage.modelData.tap
                                        Layout.fillWidth: true
                                        text: stage.modelData.tap || ""
                                        color: dialog.theme.muted
                                        horizontalAlignment: Text.AlignHCenter
                                    }
                                }
                            }
                        }
                    }
                }
            }
            RowLayout {
                Layout.fillWidth: true
                spacing: dialog.rowSpacing
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: dialog.graphInset
                    Label {
                        text: dialog.stagesByPlane[dialog.selectedStage].title.replace(/\n/g, " ")
                        color: dialog.theme.accent
                        font.bold: true
                    }
                    Label {
                        Layout.fillWidth: true
                        text: dialog.stagesByPlane[dialog.selectedStage].detail
                        color: dialog.theme.text
                        wrapMode: Text.WordWrap
                    }
                }
                WorkbenchActionButton {
                    objectName: dialog.selectedStage === 0 ? "upstreamTransmitterConfigureSource" : "upstreamTransmitterStageAction"
                    theme: dialog.theme
                    text: dialog.stagesByPlane[dialog.selectedStage].action
                    enabled: !dialog.run.busy && (!dialog.stagesByPlane[dialog.selectedStage].tap || dialog.canInspect)
                    onClicked: dialog.openDestination(dialog.stagesByPlane[dialog.selectedStage].destination)
                }
            }
            Label {
                text: "Diagnostic Instruments"
                color: dialog.theme.accent
                font.bold: true
            }
            GridLayout {
                Layout.fillWidth: true
                readonly property int instrumentCount: 3
                columns: dialog.availableWidth >= dialog.minimumStageWidth * instrumentCount ? instrumentCount : 1
                WorkbenchActionButton {
                    objectName: "upstreamTransmitterResourceGrid"
                    theme: dialog.theme; text: "Resource Grid"; Layout.fillWidth: true
                    enabled: !dialog.run.busy
                    onClicked: dialog.resourceGridRequested()
                }
                WorkbenchActionButton {
                    objectName: "upstreamTransmitterQam"
                    theme: dialog.theme; text: "QAM · TX Grid"; Layout.fillWidth: true
                    enabled: dialog.canInspect
                    onClicked: dialog.openDestination("tx_grid")
                }
                WorkbenchActionButton {
                    objectName: "upstreamTransmitterSpectrum"
                    theme: dialog.theme; text: "Spectrum · TX Output"; Layout.fillWidth: true
                    enabled: dialog.canInspect
                    onClicked: dialog.openDestination("tx_output")
                }
            }
            Label {
                objectName: "upstreamObservationSummary"
                Layout.fillWidth: true
                text: dialog.presentationRejected ? dialog.presentationCoverage.message
                    : dialog.currentPath ? "Retained run " + dialog.instrument.run + " · Stage plots show retained samples."
                    : dialog.displayedPresentation.summary || "Unavailable. Configure this direction to inspect the transmitter."
                textFormat: Text.PlainText
                color: dialog.theme.muted
                wrapMode: Text.WordWrap
            }
            Repeater {
                model: dialog.displayedRows
                Label {
                    required property string modelData
                    text: modelData; color: dialog.theme.text
                    textFormat: Text.PlainText
                    Layout.fillWidth: true; wrapMode: Text.WrapAnywhere
                }
            }
        }
    }
}
