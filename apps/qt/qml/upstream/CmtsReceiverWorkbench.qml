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
    signal inspectionRequested()
    signal navigateRequested(string kind, string destination)
    readonly property alias stageRepeater: stages
    readonly property var run: host.upstreamState || ({})
    readonly property var instrument: host.instrumentState || ({})
    readonly property bool idle: !run.busy && !run.application_busy
    readonly property bool canInspect: idle && run.has_result === true
    readonly property bool performanceReady: (canInspect && !!run.result && run.result.iuc_performance_available === true)
        || Number(run.history_count || 0) > 0
    readonly property bool currentPath: visible && canInspect && instrument.status === "ready"
        && !!instrument.snapshot && instrument.snapshot.kind === "rx_path" && !!run.result
        && instrument.run === run.result.run && instrument.session_token === host.presentation.upstreamIdentity
    readonly property var observation: currentPath ? instrument.snapshot : ({})
    readonly property real preferredPathWidth: 1260
    readonly property real connectorWidth: 14
    readonly property real graphInset: 6
    readonly property real markerSize: 3
    readonly property real chipHeight: 46
    readonly property real cardHeight: 84
    property int selectedStage: 0

    readonly property var stagesByPlane: [
        {title: "RX input", field: "Input spectrum", tap: "RxInput", missing: "No RX window", detail: "Power spectral density of a contiguous received waveform window, before timing and equalization.", action: "RX Spectrum", kind: "spectrum", destination: "rx_input"},
        {title: "Burst\ntiming", field: "Windows", missing: "No timing trace", detail: "Configured burst intervals and prefix geometry locate the useful symbol windows. This receiver does not perform blind timing acquisition.", action: "Configure Receiver", destination: "receiver_configuration"},
        {title: "FFT", field: "Received bins", tap: "RxFft", missing: "No FFT bins retained", detail: "Raw received physical FFT bins before pilot-based correction. Inspect a bin for its original symbol, carrier and role.", action: "Inspect FFT Bins", kind: "qam", destination: "rx_fft"},
        {title: "Pilot\nestimate", field: "Channel estimate", tap: "RxEstimate", missing: "No estimate retained", detail: "The receiver estimates the effective response from received pilots. The instrument exposes the estimate at its original frequencies.", action: "Pilot Estimate", kind: "response", destination: "rx_estimate"},
        {title: "Equalize", field: "Equalized I/Q", tap: "RxEqualized", missing: "No equalized cells", detail: "Received data cells after equalization and role-gain removal, for the transmitted profile.", action: "RX QAM", kind: "qam", destination: "rx_equalized"},
        {title: "Grant\norder", field: "Cell order", missing: "No separate capture", detail: "Resource demapping and deinterleaving restore physical data cells to grant order. No separate deinterleaver trace is retained.", action: "Grant Map", destination: "resource_grid"},
        {title: "Soft\ndemap", field: "LLRs", tap: "RxSoft", missing: "No soft cells retained", detail: "MSB-first soft decisions precede inverse randomization. The FEC instrument also exposes the distinct decoder-input plane when retained.", action: "Inspect LLR", kind: "fec", destination: "rx_soft"},
        {title: "LDPC\ndecode", field: "Codewords", tap: "RxLdpc", missing: "No decisions retained", detail: "LDPC decisions and iterations follow inverse randomization and shortening restoration. Open FEC for the selected grant and word.", action: "FEC Monitor", kind: "fec", destination: "fec"},
        {title: "Verify\nsource", field: "Compared bits", tap: "RxRecovery", missing: "No comparison", detail: "The independent verifier compares recovered meaningful bits with their source. BER uses the compared-bit count.", action: "PRBS-RX", destination: "verification"}
    ]
    readonly property string runReadout: currentPath ? "Run " + instrument.run + " · " + observation.run_status
                    + (observation.iuc === null ? "" : " · IUC " + observation.iuc)
                    : instrument.status === "error" ? instrument.reason || "Receiver observations unavailable."
                    : run.has_result ? "Loading receiver observations…" : "Run upstream to inspect received samples."
    readonly property var selected: stagesByPlane[selectedStage]
    readonly property var counts: observation.counts || ({})
    readonly property string decoderReadout: "TotalCW " + counts.total_cw + " · CleanCW " + counts.clean_cw
        + " · CCW " + counts.ccw + " · UFEC " + counts.ufec
    readonly property string recoveryReadout: "Compared " + counts.compared_bits + " bits · Errors "
        + counts.bit_errors + " · BER " + (observation.ber ?? "unavailable")

    /** Route only the selected observation plane or configuration view. */
    function openDestination(destination) {
        if (destination === "iuc_performance") {
            if (performanceReady) navigateRequested("iuc_performance", destination)
            return
        }
        const stage = stagesByPlane.find(item => item.destination === destination)
        if (stage && available(destination)) navigateRequested(stage.kind || "", destination)
    }

    function available(destination) {
        if (destination === "iuc_performance") return performanceReady
        if (["receiver_configuration", "resource_grid", "verification"].includes(destination)) return idle
        return canInspect
    }

    function selectStage(index) {
        selectedStage = index
        stages.itemAt(index).stageButton.forceActiveFocus(Qt.TabFocusReason)
    }

    title: "CMTS Receiver Workbench"
    referencePlane: "The CMTS processes received observations at the upstream receiver."
    width: Math.min(preferredPathWidth, parent ? parent.width - windowMargin * 2 : preferredPathWidth)
    height: parent ? Math.min(implicitHeight, parent.height - windowMargin * 2) : implicitHeight
    onAboutToShow: {
        selectedStage = 0
        if (canInspect) inspectionRequested()
    }

    contentItem: ScrollView {
        id: scroll
        clip: true
        contentWidth: availableWidth
        contentHeight: body.implicitHeight
        // Keep the final wrapped detail above the footer at fractional text metrics.
        implicitHeight: Math.ceil(contentHeight) + dialog.graphInset
        ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
        ColumnLayout {
            id: body
            width: scroll.availableWidth
            spacing: dialog.rowSpacing
            RowLayout {
                Layout.fillWidth: true
                Label {
                    objectName: "upstreamObservationSummary"
                    Layout.fillWidth: true
                    text: dialog.runReadout
                    color: dialog.theme.muted
                    wrapMode: Text.WordWrap
                }
                WorkbenchActionButton {
                    objectName: "upstreamIucPerformanceOpen"
                    text: "IUC Performance"
                    theme: dialog.theme
                    enabled: dialog.performanceReady
                    onClicked: dialog.openDestination("iuc_performance")
                }
                WorkbenchActionButton {
                    text: "Configure Receiver…"
                    theme: dialog.theme
                    enabled: dialog.idle
                    onClicked: dialog.openDestination("receiver_configuration")
                }
            }
            Frame {
                Layout.fillWidth: true
                padding: dialog.graphInset
                background: Rectangle { color: dialog.theme.background; radius: dialog.panelRadius; border.color: dialog.theme.line }
                RowLayout {
                    anchors.fill: parent
                    layoutDirection: Qt.RightToLeft
                    spacing: dialog.connectorWidth
                    Repeater {
                        id: stages
                        model: dialog.stagesByPlane
                        ColumnLayout {
                            id: stage
                            required property int index
                            required property var modelData
                            property alias stageButton: chip
                            readonly property var plot: dialog.observation.plots && modelData.tap ? dialog.observation.plots[modelData.tap] : null
                            readonly property bool hasPlot: !!plot && !!plot.points && plot.points.length > 0
                            Layout.fillWidth: true
                            Layout.preferredWidth: 1
                            Layout.minimumWidth: 0
                            spacing: dialog.graphInset
                            Item {
                                Layout.fillWidth: true
                                Layout.preferredHeight: dialog.chipHeight
                                StageChip {
                                    id: chip
                                    anchors.fill: parent
                                    theme: dialog.theme
                                    text: stage.modelData.title
                                    highlighted: dialog.selectedStage === stage.index
                                    padding: dialog.graphInset
                                    Accessible.description: stage.modelData.detail
                                    onClicked: dialog.selectedStage = stage.index
                                    Keys.onLeftPressed: dialog.selectStage(Math.min(stage.index + 1, stages.count - 1))
                                    Keys.onRightPressed: dialog.selectStage(Math.max(stage.index - 1, 0))
                                }
                                Label {
                                    anchors.right: parent.left
                                    anchors.verticalCenter: parent.verticalCenter
                                    width: dialog.connectorWidth
                                    horizontalAlignment: Text.AlignHCenter
                                    visible: stage.index < stages.count - 1
                                    text: "←"
                                    color: dialog.theme.muted
                                }
                            }
                            WorkbenchActionButton {
                                objectName: stage.modelData.destination === "fec" ? "upstreamFecInspect" : ""
                                visible: dialog.run.has_result === true
                                theme: dialog.theme
                                Layout.fillWidth: true
                                Layout.minimumWidth: 0
                                Layout.preferredHeight: dialog.cardHeight
                                padding: dialog.graphInset
                                primary: dialog.selectedStage === stage.index
                                Accessible.name: stage.modelData.field + ". " + stage.modelData.action
                                onClicked: {
                                    dialog.selectedStage = stage.index
                                    dialog.openDestination(stage.modelData.destination)
                                }
                                contentItem: ColumnLayout {
                                    spacing: 0
                                    Label {
                                        text: stage.modelData.field
                                        font.bold: true
                                        color: dialog.theme.text
                                        horizontalAlignment: Text.AlignHCenter
                                        Layout.fillWidth: true
                                        wrapMode: Text.WordWrap
                                    }
                                    Item {
                                        Layout.fillWidth: true
                                        Layout.fillHeight: true
                                        QamPlot {
                                            visible: stage.hasPlot && stage.modelData.tap === "RxEqualized"
                                            anchors.fill: parent
                                            plotInset: dialog.graphInset
                                            theme: dialog.theme
                                            observation: stage.plot || ({})
                                            roleMarkers: false
                                        }
                                        Canvas {
                                            id: trace
                                            anchors.fill: parent
                                            anchors.margins: dialog.graphInset
                                            visible: stage.hasPlot && stage.modelData.tap !== "RxEqualized"
                                            readonly property var series: stage.plot
                                            readonly property color ink: dialog.theme.accent
                                            onSeriesChanged: requestPaint()
                                            onVisibleChanged: if (visible) requestPaint()
                                            onInkChanged: requestPaint()
                                            onPaint: {
                                                const ctx = getContext("2d")
                                                ctx.reset()
                                                if (!stage.hasPlot) return
                                                ctx.fillStyle = ink
                                                ctx.strokeStyle = ink
                                                const pts = series.points
                                                if (["RxLdpc", "RxRecovery"].includes(stage.modelData.tap)) {
                                                    const barWidth = Math.max(dialog.markerSize, width / (pts.length + 1) / 2)
                                                    for (const pt of pts) {
                                                        const barX = pt.x * (width - barWidth)
                                                        ctx.fillRect(barX, pt.y * height, barWidth, (1 - pt.y) * height)
                                                    }
                                                } else if (stage.modelData.tap === "RxInput") {
                                                    ctx.beginPath()
                                                    ctx.moveTo(pts[0].x * width, pts[0].y * height)
                                                    for (const pt of pts) ctx.lineTo(pt.x * width, pt.y * height)
                                                    ctx.stroke()
                                                } else {
                                                    for (const pt of pts)
                                                        ctx.fillRect(pt.x * (width - dialog.markerSize), pt.y * (height - dialog.markerSize), dialog.markerSize, dialog.markerSize)
                                                }
                                            }
                                        }
                                        Label {
                                            anchors.fill: parent
                                            visible: !stage.hasPlot
                                            text: !stage.modelData.tap ? stage.modelData.missing : !dialog.currentPath ? "Unavailable" : stage.modelData.missing
                                            color: dialog.theme.muted
                                            horizontalAlignment: Text.AlignHCenter
                                            verticalAlignment: Text.AlignVCenter
                                            wrapMode: Text.WordWrap
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            RowLayout {
                Layout.fillWidth: true
                ColumnLayout {
                    Layout.fillWidth: true
                    spacing: dialog.graphInset
                    Label {
                        color: dialog.theme.accent
                        font.bold: true
                        text: dialog.selected.field
                    }
                    Label {
                        Layout.fillWidth: true
                        color: dialog.theme.text
                        wrapMode: Text.WordWrap
                        text: {
                            const plot = dialog.observation.plots && dialog.observation.plots[dialog.selected.tap]
                            return dialog.selected.detail + (plot && plot.caption ? " " + plot.caption : "")
                        }
                    }
                }
                WorkbenchActionButton {
                    theme: dialog.theme
                    text: dialog.selected.action
                    enabled: dialog.available(dialog.selected.destination)
                    onClicked: dialog.openDestination(dialog.selected.destination)
                }
            }
            Label {
                visible: dialog.currentPath && ["RxLdpc", "RxRecovery"].includes(dialog.selected.tap)
                Layout.fillWidth: true
                color: dialog.theme.muted
                wrapMode: Text.WordWrap
                text: dialog.selected.tap === "RxLdpc" ? dialog.decoderReadout : dialog.recoveryReadout
            }
        }
    }
}
