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
import "../shared/presentation"

WorkbenchDialog {
    id: dialog
    required property var host
    signal instrumentRequested(string kind, var selection, var context)
    signal initialRequested()
    signal captureRequested(string family)
    signal designerRequested(string section)

    readonly property var state: host && host.upstreamState ? host.upstreamState : ({})
    readonly property var incoming: host && host.instrumentState ? host.instrumentState : ({})
    readonly property var envelope: coverage.value || ({})
    readonly property bool directionCurrent: !host || !host.presentation || host.presentation.selectedDirection === "upstream"
    readonly property bool configured: state.configured === true
    readonly property bool busy: state.busy === true || state.application_busy === true
    // The opaque shell token includes its own configuration generation. The scientific
    // observation generation is a separate token, echoed unchanged with selections.
    readonly property bool contextCurrent: directionCurrent && configured && !!host && !!host.presentation
        && host.presentation.upstreamIdentity === envelope.session_token
    readonly property bool matched: contextCurrent && !coverage.rejected && envelope === incoming
        && incoming.status === "ready" && !!envelope.snapshot && envelope.snapshot.kind === "rxmer_input"
    // Retain the same-session frame while a pan or preview request is in flight.
    readonly property bool loading: contextCurrent && incoming.status === "loading"
        && incoming.session_token === envelope.session_token
        && incoming.configuration_generation === envelope.configuration_generation
    readonly property var snapshot: (matched || loading) && envelope.snapshot ? envelope.snapshot : ({})
    readonly property bool available: snapshot.available === true
    readonly property var selection: snapshot.selection || ({})
    readonly property int selectedIndex: selection.source_index ?? -1
    readonly property var sources: snapshot.sources || []
    readonly property var viewport: snapshot.viewport || ({})
    readonly property bool canRequest: matched && available && !busy
    readonly property bool effective: selectedIndex < 0
    // An effective curve assembled from several sources does not identify a capture to edit.
    readonly property bool chooseDesignSource: matched && available && effective && sources.length > 1
    readonly property string designSourceId: selectedIndex >= 0 ? sources[selectedIndex]?.id || ""
        : sources.length === 1 ? sources[0].id : ""
    readonly property bool canExport: canRequest && designSourceId.length > 0 && !exportPending
    readonly property var exportState: state.rxmer_export || ({})
    readonly property alias exportFeedback: feedback
    property bool exportPending: false
    readonly property bool canOpenDesigner: directionCurrent && !busy
        && (!configured || (matched && (!available || designSourceId.length > 0)))
    readonly property bool symbolEditable: effective && (snapshot.policy === "hold" || snapshot.policy === "interpolate")
    readonly property real preferredWidth: 1120
    readonly property real preferredHeight: 720
    readonly property real windowInset: 40
    readonly property real sectionSpacing: 12
    readonly property real minimumCapturePaneWidth: 245
    readonly property real maximumCapturePaneWidth: 400
    readonly property real capturePaneShare: 0.34
    readonly property real capturePaneWidth: Math.max(minimumCapturePaneWidth,
        Math.min(maximumCapturePaneWidth, availableWidth * capturePaneShare))
    readonly property int captionSize: 11
    readonly property string statusText: !configured ? "Unavailable. Open or configure an upstream project."
        : coverage.rejected ? coverage.message
        : snapshot.reason || (available ? "" : busy ? "Waiting for the accepted input." : "No accepted upstream RxMER is available.")
    property bool needsInitial: false
    property PresentationOwner presentationCoverage: PresentationOwner { id: coverage; theme: dialog.theme }

    function requestInitial() {
        if (visible && needsInitial && configured && directionCurrent && !busy) {
            needsInitial = false
            initialRequested()
        }
    }
    function adopt() {
        if (visible && directionCurrent && incoming.status === "ready" && incoming.snapshot
            && incoming.snapshot.kind === "rxmer_input" && incoming !== coverage.value) {
            coverage.replace(incoming)
        }
    }
    function observationContext() {
        return {query_sequence: envelope.query_sequence, session_token: envelope.session_token,
                configuration_generation: envelope.configuration_generation, run: envelope.run}
    }
    function request(index, symbol, first, count) {
        if (!canRequest) return
        instrumentRequested("rxmer_input", {source_index: index < 0 ? null : index, symbol: symbol, first: first, count: count},
            observationContext())
    }
    function exportSource() {
        if (!canExport) return
        playback.playing = false
        const error = host.exportConfiguredRxmer(observationContext())
        if (error) feedback.report(qsTr("Export CMTS RxMER PNM"), error, exportButton)
        else exportPending = true
    }
    onExportStateChanged: {
        if (!exportPending || !visible) return
        const status = exportState.status
        if (status !== "saved" && status !== "error" && status !== "cancelled") return
        exportPending = false
        if (status === "saved")
            feedback.report(qsTr("RxMER export complete"),
                qsTr("Binary: %1\nProvenance: %1.merlin.json").arg(exportState.path), exportButton)
        else if (status === "error")
            feedback.report(qsTr("Export CMTS RxMER PNM"), exportState.message, exportButton)
    }
    function previewSymbol(value) {
        if (!symbolEditable || !canRequest || !Number.isSafeInteger(value) || value < 0 || value >= snapshot.symbol_count) return
        request(-1, value, viewport.start, viewport.count)
    }
    function showSource(index) {
        request(index, selection.symbol || 0, 0, 0)
    }
    onIncomingChanged: adopt()
    onOpened: {
        coverage.reserveTextFields([symbolField])
        needsInitial = true
        requestInitial()
    }
    onBusyChanged: if (!busy && needsInitial) Qt.callLater(requestInitial)
    onConfiguredChanged: if (configured && needsInitial) Qt.callLater(requestInitial)
    onDirectionCurrentChanged: if (!directionCurrent && visible) close()
    onAboutToHide: {
        if (exportPending) {
            exportPending = false
            host.cancelRxmerExport()
        }
        feedback.close()
    }
    onClosed: { needsInitial = false; playback.playing = false; coverage.clear() }
    WorkbenchErrorDialog {
        id: feedback
        objectName: "upstreamRxmerExportFeedback"
        theme: dialog.theme
        parent: dialog.parent
    }
    Component.onDestruction: if (coverage) coverage.clear()

    title: "RxMER · Upstream Capture Configuration"
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent ? parent.width - windowInset : preferredWidth)
    height: Math.min(preferredHeight, parent ? parent.height - windowInset : preferredHeight)
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    standardButtons: Dialog.Close
    contentItem: ColumnLayout {
        spacing: dialog.sectionSpacing
        RowLayout {
            Layout.fillWidth: true
            WorkbenchActionButton {
                theme: dialog.theme
                objectName: "upstreamCaptureInspect"
                text: "Inspect File…"
                enabled: !dialog.busy
                onClicked: { dialog.close(); dialog.captureRequested("rxmer") }
            }
            WorkbenchActionButton {
                theme: dialog.theme
                objectName: "upstreamRxmerDesignerOpen"
                text: "RxMER Designer"
                enabled: dialog.canOpenDesigner
                onClicked: {
                    // Capture the native ID before closing releases the viewer’s witness.
                    const section = dialog.designSourceId ? "rxmerDesigner/" + dialog.designSourceId : "rxmerDesigner"
                    dialog.close()
                    dialog.designerRequested(section)
                }
            }
            WorkbenchActionButton {
                id: exportButton
                objectName: "upstreamRxmerExportPnm"
                theme: dialog.theme
                text: qsTr("Export PNM Binary")
                enabled: dialog.canExport
                onClicked: dialog.exportSource()
            }
            Label {
                objectName: "usRxmerChooseDesignSource"
                visible: dialog.chooseDesignSource
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: "Select a source below to edit or export its RxMER."
                color: dialog.theme.text
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            spacing: 0
            ConfigurationHeader { theme: dialog.theme }
            ConfigurationRow {
                theme: dialog.theme; parameter: "Playback mode"
                Label {
                    objectName: "usRxmerPlaybackMode"
                    text: dialog.snapshot.policy || "—"
                    color: dialog.theme.text
                    verticalAlignment: Text.AlignVCenter
                }
            }
            ConfigurationRow {
                theme: dialog.theme; parameter: "Preview symbol index"; unit: "OFDMA symbols"
                RowLayout {
                    TextField {
                        id: symbolField
                        objectName: "usRxmerPreviewSymbol"
                        Accessible.name: "Preview OFDMA symbol index"
                        Layout.fillWidth: true; Layout.minimumWidth: 0
                        selectByMouse: true
                        // Reserve the entire lossless decimal editor once, before the asynchronous snapshot arrives.
                        maximumLength: String(Number.MAX_SAFE_INTEGER).length
                        enabled: coverage.textAdmitted && dialog.canRequest && dialog.symbolEditable
                        text: String(dialog.selection.symbol ?? 0)
                        validator: IntValidator { bottom: 0; top: Math.max(0, (dialog.snapshot.symbol_count || 1) - 1) }
                        onEditingFinished: {
                            if (acceptableInput) dialog.previewSymbol(Number(text))
                            text = Qt.binding(() => String(dialog.selection.symbol ?? 0))
                        }
                        Keys.onUpPressed: dialog.previewSymbol(Number(text) + 1)
                        Keys.onDownPressed: dialog.previewSymbol(Number(text) - 1)
                    }
                    StepButtons {
                        theme: dialog.theme
                        namePrefix: "usRxmerSymbol"
                        canIncrease: symbolField.enabled && Number(symbolField.text) < dialog.snapshot.symbol_count - 1
                        canDecrease: symbolField.enabled && Number(symbolField.text) > 0
                        increaseDescription: "Next OFDMA symbol"
                        decreaseDescription: "Previous OFDMA symbol"
                        onIncreaseRequested: dialog.previewSymbol(Number(symbolField.text) + 1)
                        onDecreaseRequested: dialog.previewSymbol(Number(symbolField.text) - 1)
                    }
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true; Layout.fillHeight: true
            spacing: dialog.sectionSpacing
            ColumnLayout {
                Layout.fillHeight: true
                Layout.preferredWidth: dialog.capturePaneWidth
                Layout.maximumWidth: dialog.capturePaneWidth
                Layout.minimumWidth: dialog.minimumCapturePaneWidth
                WorkbenchActionButton {
                    theme: dialog.theme
                    objectName: "usRxmerEffective"
                    Layout.fillWidth: true
                    text: "Effective RxMER / playback"
                    enabled: dialog.canRequest
                    primary: dialog.available && dialog.effective
                    onClicked: { playback.playing = false; dialog.showSource(-1) }
                }
                ListView {
                    id: sourceList
                    objectName: "usRxmerSourceList"
                    Layout.fillWidth: true; Layout.fillHeight: true
                    clip: true
                    model: dialog.sources
                    ScrollBar.vertical: ScrollBar {}
                    delegate: WorkbenchActionButton {
                        required property var modelData
                        required property int index
                        width: sourceList.width
                        theme: dialog.theme
                        text: modelData.label
                        primary: dialog.selectedIndex === index
                        enabled: dialog.canRequest
                        onClicked: { playback.playing = false; dialog.showSource(index) }
                    }
                }
                Label {
                    Layout.fillWidth: true; wrapMode: Text.WordWrap
                    color: dialog.theme.muted; font.pixelSize: dialog.captionSize
                    text: dialog.available ? dialog.sources.length + (dialog.sources.length === 1 ? " accepted input" : " accepted inputs") : ""
                }
            }
            Rectangle { Layout.fillHeight: true; implicitWidth: 1; color: dialog.theme.line }
            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true
                RowLayout {
                    Layout.fillWidth: true
                    Label {
                        Layout.fillWidth: true; wrapMode: Text.WordWrap; color: dialog.theme.accent
                        text: dialog.effective ? "Effective RxMER" : dialog.sources[dialog.selectedIndex]?.label || ""
                    }
                    WorkbenchActionButton {
                        theme: dialog.theme; objectName: "usRxmerFullSpan"; text: "Full Span"; enabled: dialog.canRequest
                        onClicked: dialog.request(dialog.selectedIndex, dialog.selection.symbol, 0, dialog.viewport.total)
                    }
                }
                MeasurementPlot {
                    objectName: "upstreamAcceptedRxmerPlot"
                    Layout.fillWidth: true; Layout.fillHeight: true
                    theme: dialog.theme
                    viewport: dialog.available ? dialog.viewport : {points:[], error:dialog.statusText, axis_label:"RxMER (dB)"}
                    onViewportRequested: function(first, count) {
                        dialog.request(dialog.selectedIndex, dialog.selection.symbol, first, count)
                    }
                }
                RxmerFrameControls {
                    id: playback
                    Layout.fillWidth: true
                    theme: dialog.theme
                    namePrefix: "usRxmerPreview"
                    frameCount: dialog.sources.length
                    frameIndex: Math.max(0, dialog.selectedIndex)
                    suspended: !dialog.available || !dialog.visible
                    loading: !dialog.canRequest
                    onFrameRequested: function(position) { dialog.showSource(position) }
                }
                Slider {
                    Layout.fillWidth: true; objectName: "usRxmerPreviewPosition"
                    Accessible.name: "Capture preview position"
                    from: 0; to: Math.max(1, dialog.sources.length - 1); stepSize: 1; snapMode: Slider.SnapAlways
                    value: playback.frameIndex; enabled: dialog.canRequest && dialog.sources.length > 1
                    onMoved: playback.jump(Math.round(value))
                }
            }
        }
        Label {
            objectName: "upstreamObservationSummary"
            Layout.fillWidth: true; wrapMode: Text.WordWrap; color: dialog.theme.muted
            text: dialog.statusText || dialog.snapshot.metadata?.reference_plane || ""
        }
    }
}
