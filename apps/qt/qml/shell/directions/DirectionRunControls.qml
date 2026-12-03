/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"

RowLayout {
    id: controls
    required property var theme
    required property string direction
    required property var identity
    property bool canConfigure: false
    property bool canStart: false
    property bool busy: false
    property bool paused: false
    property var transmitIuc: null
    property bool canSelectIuc: false
    property string status: ""
    property string liveProgress: ""
    property string elapsed: ""
    property var diagnostic: null
    property string activityTooltip: ""
    readonly property int actionWidth: 104
    readonly property int controlGap: 10
    readonly property int statusGap: 4
    signal actionRequested(string action, string direction, var identity)
    signal helpRequested(string code, string direction, var identity)
    signal transmitIucRequested(int iuc, var identity)
    spacing: controlGap

    readonly property bool contextCurrent: !!identity && !!coverage.value
        && coverage.value.direction === direction && coverage.value.identity === identity
    property PresentationOwner presentationCoverage: PresentationOwner {
        id: coverage
        theme: controls.theme
        initialValue: controls.textCandidate()
    }
    /** Represent unavailable startup identity and optional help as JSON null for admission. */
    function textCandidate() {
        const live = busy && liveProgress.length > 0
        return {direction: direction, identity: identity ?? null, status: status,
            diagnostic: diagnostic ?? null, activity: activityTooltip,
            display: {live: live, status: live ? status + " · " + liveProgress : status, elapsed: live ? elapsed : ""}}
    }
    /** Admit independent native text copies before their visible replacement. */
    function refreshText() {
        if (!coverage.replace(textCandidate())) {
            theme.presentationAdmissionRejected = true
        }
    }
    /** Retry unchanged rejected text on the existing application poll cadence. */
    function retryRejectedText() {
        if (coverage.rejected) {
            refreshText()
        }
        if (progress.presentationCoverage.rejected) {
            progress.refreshPresentation()
        }
    }
    onDirectionChanged: Qt.callLater(refreshText)
    onIdentityChanged: Qt.callLater(refreshText)
    onStatusChanged: Qt.callLater(refreshText)
    onLiveProgressChanged: Qt.callLater(refreshText)
    onElapsedChanged: Qt.callLater(refreshText)
    onBusyChanged: Qt.callLater(refreshText)
    onDiagnosticChanged: Qt.callLater(refreshText)
    onActivityTooltipChanged: Qt.callLater(refreshText)
    ColumnLayout {
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        spacing: controls.statusGap
        ContextualStatus {
            id: progress
            objectName: "directionRunProgress"
            theme: controls.theme
            text: controls.contextCurrent && (controls.busy || !coverage.value.display.live)
                ? coverage.value.display.status : ""
            diagnostic: controls.contextCurrent && !coverage.rejected && coverage.value
                ? coverage.value.diagnostic : null
            activityTooltip: controls.contextCurrent && !coverage.rejected && coverage.value
                ? coverage.value.activity : ""
            onHelpRequested: function(code) {
                if (controls.contextCurrent && !coverage.rejected) {
                    controls.helpRequested(code, coverage.value.direction, coverage.value.identity)
                }
            }
            Layout.fillWidth: true
        }
        Label {
            objectName: "directionRunElapsed"
            Layout.fillWidth: true
            text: controls.contextCurrent && controls.busy ? coverage.value.display.elapsed : ""
            visible: text.length > 0
            color: controls.theme.muted
        }
        Label {
            objectName: "shellPresentationAdmissionNotice"
            visible: controls.theme.presentationAdmissionRejected
            text: "Presentation limits reached; previous view preserved."
            color: controls.theme.statusAttention
            wrapMode: Text.WordWrap
            Layout.fillWidth: true
        }
    }
    WorkbenchActionButton {
        theme: controls.theme
        objectName: "directionConfigure"
        text: "Configure WorkBench"
        enabled: controls.canConfigure && controls.contextCurrent && !coverage.rejected
        onClicked: controls.actionRequested("configure", coverage.value.direction, coverage.value.identity)
    }
    Label {
        visible: iuc.visible
        text: qsTr("Transmit IUC")
        color: controls.theme.text
    }
    ComboBox {
        id: iuc
        objectName: "upstreamTransmitIuc"
        visible: controls.direction === "upstream" && !!controls.transmitIuc
        enabled: controls.canSelectIuc && !!controls.transmitIuc?.editable
            && !controls.busy && controls.contextCurrent && !coverage.rejected
        Accessible.name: qsTr("Transmit IUC")
        Accessible.description: qsTr("Select the upstream burst profile for the next run.")
        model: controls.transmitIuc?.choices ?? []
        textRole: "label"
        valueRole: "iuc"
        implicitContentWidthPolicy: ComboBox.WidestText
        readonly property int acceptedIndex: controls.transmitIuc
            ? model.findIndex(choice => choice.iuc === controls.transmitIuc.selected) : -1
        currentIndex: acceptedIndex
        displayText: acceptedIndex >= 0 ? model[acceptedIndex].label : qsTr("Unavailable")
        delegate: ItemDelegate {
            required property var modelData
            required property int index
            width: iuc.popup.width
            text: modelData.label
            enabled: modelData.available
            highlighted: iuc.highlightedIndex === index
        }
        onActivated: function(index) {
            const requested = model[index]
            // ComboBox selects on activation. Keep showing the admitted configuration
            // until the asynchronous planner publishes a new accepted generation.
            currentIndex = Qt.binding(() => acceptedIndex)
            if (enabled && requested?.available)
                controls.transmitIucRequested(requested.iuc, controls.identity)
        }
    }
    WorkbenchActionButton {
        theme: controls.theme
        objectName: "directionStart"
        text: "▶  Start"
        primary: true
        Layout.preferredWidth: controls.actionWidth
        enabled: controls.canStart && controls.contextCurrent && !coverage.rejected
        onClicked: controls.actionRequested("start", coverage.value.direction, coverage.value.identity)
        Accessible.name: "Start simulation"
        Accessible.description: "Every block must be ready and the application simulation slot available."
    }
    WorkbenchActionButton {
        theme: controls.theme
        objectName: "directionStop"
        text: "■  Stop"
        Layout.preferredWidth: controls.actionWidth
        enabled: controls.busy && controls.contextCurrent
        onClicked: controls.actionRequested("stop", coverage.value.direction, coverage.value.identity)
        Accessible.name: "Stop simulation"
    }
    WorkbenchActionButton {
        theme: controls.theme
        objectName: "directionPause"
        text: controls.paused ? "▶  Resume" : "Ⅱ  Pause"
        Layout.preferredWidth: controls.actionWidth
        enabled: controls.busy && controls.contextCurrent
        onClicked: controls.actionRequested("pause", coverage.value.direction, coverage.value.identity)
        Accessible.name: controls.paused ? "Resume simulation" : "Pause simulation"
    }
}
