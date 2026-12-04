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
    property var bankPresentation: ({})
    signal initialRequested()
    signal instrumentRequested(var selection, var context)
    signal configurationRequested()
    signal captureRequested()
    readonly property string referencePlane: qsTr("CM transmit correction C before the physical channel H; this is not a CMTS channel estimate.")
    readonly property real preferredWidth: 1100
    readonly property real preferredHeight: 680
    readonly property real windowInset: 32
    readonly property real bankPaneWidth: 245
    // Leave room for the full metric unit and the native dropdown indicator.
    readonly property real selectorWidth: 178
    readonly property int compactThreshold: 780
    readonly property bool compact: width < compactThreshold
    readonly property var state: host?.upstreamState || ({})
    readonly property var incoming: host?.instrumentState || ({})
    readonly property var envelope: owner.value || ({})
    readonly property bool currentDirection: !host?.presentation || host.presentation.selectedDirection === "upstream"
    readonly property bool busy: state.busy === true || state.application_busy === true
    readonly property bool sameSession: currentDirection && state.configured === true && envelope.session_token === host?.presentation?.upstreamIdentity
    readonly property bool current: !!sameSession && !owner.rejected && incoming === envelope
    readonly property bool loading: !!sameSession && incoming.status === "loading" && incoming.session_token === envelope.session_token && incoming.configuration_generation === envelope.configuration_generation
    readonly property var snapshot: current || loading ? envelope.snapshot || ({}) : ({})
    readonly property var selection: snapshot.selection || ({})
    readonly property var banks: snapshot.banks || []
    readonly property var bank: banks[snapshot.selected] || ({})
    readonly property bool canRequest: current && !!snapshot.viewport && !busy
    readonly property var metrics: [
        {value:"magnitude", label:qsTr("Magnitude (dB)")}, {value:"group_delay", label:qsTr("Group delay (ns)")},
        {value:"phase", label:qsTr("Phase (degrees)")}, {value:"real", label:qsTr("Real C")},
        {value:"imaginary", label:qsTr("Imaginary C")}
    ]
    property bool needsInitial: false
    property PresentationOwner observation: PresentationOwner { id: owner; theme: dialog.theme }

    function loadInitial() {
        if (visible && needsInitial && currentDirection && state.configured && !busy) {
            needsInitial = false
            initialRequested()
        }
    }
    function adopt() {
        if (visible && currentDirection && incoming.status === "ready" && incoming.snapshot?.kind === "pre_eq_input" && owner.value !== incoming)
            owner.replace(incoming)
    }
    function select(changes) {
        if (!canRequest) return
        instrumentRequested(Object.assign({}, selection, {details:false}, changes), {
            query_sequence: envelope.query_sequence, session_token: envelope.session_token,
            configuration_generation: envelope.configuration_generation, run: envelope.run
        })
    }
    onIncomingChanged: adopt()
    onOpened: { needsInitial = true; loadInitial() }
    onBusyChanged: if (!busy) Qt.callLater(loadInitial)
    onStateChanged: if (needsInitial) Qt.callLater(loadInitial)
    onCurrentDirectionChanged: if (visible && !currentDirection) close()
    onClosed: { needsInitial = false; details.close(); owner.clear() }
    title: qsTr("CM Pre-Eq · Transmit Correction")
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent ? parent.width - windowInset : preferredWidth)
    height: Math.min(preferredHeight, parent ? parent.height - windowInset : preferredHeight)
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    contentItem: ColumnLayout {
        RowLayout {
            Layout.fillWidth: true
            WorkbenchActionButton {
                theme: dialog.theme; text: qsTr("Inspect File…"); enabled: !dialog.busy
                onClicked: { dialog.close(); dialog.captureRequested() }
            }
            WorkbenchActionButton {
                theme: dialog.theme; text: qsTr("Configuration…"); enabled: !dialog.busy
                onClicked: { dialog.close(); dialog.configurationRequested() }
            }
        }
        RowLayout {
            Layout.fillHeight: true; Layout.fillWidth: true
            ColumnLayout {
                Layout.fillHeight: true; Layout.preferredWidth: dialog.bankPaneWidth; Layout.maximumWidth: dialog.bankPaneWidth
                visible: !dialog.compact
                Label { text: qsTr("Correction banks"); color: dialog.theme.text; font.bold: true }
                ListView {
                    id: bankList
                    objectName: "preEqBankList"
                    Layout.fillWidth: true; Layout.fillHeight: true; clip: true
                    model: dialog.banks
                    currentIndex: dialog.snapshot.selected ?? -1
                    spacing: 4
                    ScrollBar.vertical: ScrollBar {}
                    delegate: WorkbenchActionButton {
                        required property var modelData
                        required property int index
                        theme: dialog.theme; width: bankList.width; primary: index === bankList.currentIndex
                        enabled: dialog.canRequest; text: modelData.label
                        onClicked: dialog.select({symbol:modelData.symbol})
                    }
                }
            }
            Rectangle { visible: !dialog.compact; Layout.fillHeight: true; implicitWidth: 1; color: dialog.theme.line }
            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true
                RowLayout {
                    visible: dialog.compact
                    Label { text: qsTr("Correction bank"); color: dialog.theme.text }
                    ComboBox {
                        objectName: "preEqCompactBank"
                        Layout.minimumWidth: dialog.selectorWidth
                        implicitContentWidthPolicy: ComboBox.WidestText
                        model: dialog.banks; textRole: "label"
                        currentIndex: dialog.snapshot.selected ?? -1
                        displayText: dialog.bank.label || ""
                        // A fresh viewport also replaces the model. Restore the accepted
                        // activation after Qt resets a replacement model to its first row.
                        onModelChanged: Qt.callLater(restoreAcceptedIndex)
                        function restoreAcceptedIndex() {
                            currentIndex = Qt.binding(() => dialog.snapshot.selected ?? -1)
                        }
                        enabled: dialog.canRequest
                        onActivated: index => dialog.select({symbol:dialog.banks[index].symbol})
                    }
                }
                RowLayout {
                    Label { text: qsTr("Coefficients"); color: dialog.theme.text }
                    ComboBox {
                        objectName: "preEqPlane"
                        Layout.minimumWidth: dialog.selectorWidth
                        implicitContentWidthPolicy: ComboBox.WidestText
                        model: [qsTr("Applied correction"), qsTr("Source input")]
                        currentIndex: dialog.selection.plane === "input" ? 1 : 0; enabled: dialog.canRequest
                        onActivated: index => dialog.select({plane:index === 0 ? "applied" : "input"})
                    }
                }
                RowLayout {
                    Label { text: qsTr("Metric"); color: dialog.theme.text }
                    ComboBox {
                        id: metric
                        Layout.minimumWidth: dialog.selectorWidth
                        implicitContentWidthPolicy: ComboBox.WidestText
                        objectName: "preEqMetric"; model: dialog.metrics; textRole: "label"
                        currentIndex: dialog.metrics.findIndex(item => item.value === (dialog.selection.metric || "magnitude"))
                        enabled: dialog.canRequest
                        onActivated: index => dialog.select({metric:dialog.metrics[index].value})
                    }
                    Item { Layout.fillWidth: true }
                    WorkbenchActionButton {
                        theme: dialog.theme; text: qsTr("Full Span"); enabled: dialog.canRequest
                        onClicked: dialog.select({first:0, count:0})
                    }
                }
                MeasurementPlot {
                    objectName: "preEqMeasurementPlot"
                    Layout.fillWidth: true; Layout.fillHeight: true
                    theme: dialog.theme
                    viewport: dialog.snapshot.viewport || ({points:[],error:dialog.busy ? qsTr("Waiting for upstream configuration…") : dialog.state.configured ? qsTr("Loading correction…") : qsTr("Open or configure an upstream workbench.")})
                    onViewportRequested: (start, count) => dialog.select({first:start, count:count})
                }
            }
        }
    }
    footer: DialogButtonBox {
        alignment: Qt.AlignRight
        background: Item {}
        WorkbenchActionButton {
            objectName: "preEqDetailsButton"; theme: dialog.theme; text: qsTr("Details"); enabled: dialog.canRequest
            onClicked: { dialog.select({details:true}); details.openChecked() }
        }
        WorkbenchActionButton { theme: dialog.theme; text: qsTr("Close"); onClicked: dialog.close() }
    }
    UpstreamDetailDialog {
        id: details
        theme: dialog.theme
        title: qsTr("CM Pre-Eq · Correction details")
        referencePlane: dialog.referencePlane
        purpose: dialog.snapshot.plane || ""
        readonly property var origin: dialog.snapshot.origin
        presentation: ({summary:dialog.bankPresentation.summary || dialog.snapshot.plane || "", rows:[
            {label:qsTr("Activation"),value:dialog.bank.label || ""},
            {label:qsTr("Bank ID"),value:dialog.bank.bank || "—"},
            {label:qsTr("Probe base bank"),value:dialog.bank.base || "—"},
            {label:qsTr("Corresponding probe"),value:dialog.bank.probe || "—"}
        ].concat(origin ? [
            {label:qsTr("Source bytes"),value:String(origin.octets)},
            {label:qsTr("Source SHA-256"),value:origin.sha256}
        ] : [], origin?.captured_messages != null ? [
            {label:qsTr("Captured multipart messages"),value:String(origin.captured_messages)}
        ] : [])})
    }
}
