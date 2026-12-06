/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"

GridLayout {
    id: controls
    required property var theme
    required property string direction
    required property var identity
    property bool canConfigure: false
    property bool canStart: false
    property bool busy: false
    property bool paused: false
    property bool setupAvailable: false
    property string setupSummary: ""
    property bool progressAvailable: false
    property string status: ""
    property string liveProgress: ""
    property string elapsed: ""
    property var diagnostic: null
    property string activityTooltip: ""
    readonly property int actionWidth: 104
    readonly property int controlGap: 10
    readonly property int statusGap: 4
    // Native meaningful progress and symbol/grant counts are bounded by u64 (20 decimal digits).
    readonly property int maximumCounterDigits: 20
    readonly property string fieldSeparator: " · "
    FontMetrics { id: statusMetrics; font: progress.font }
    readonly property real maximumLiveWidth: {
        let digitWidth = 0
        for (const digit of "0123456789")
            digitWidth = Math.max(digitWidth, statusMetrics.advanceWidth(digit))
        const statuses = [qsTr("Downstream running"), qsTr("Downstream paused"),
                          qsTr("Upstream running"), qsTr("Upstream paused"), qsTr("Stopping upstream")]
        return Math.ceil(Math.max(...statuses.map(status => statusMetrics.advanceWidth(status)))
            + statusMetrics.advanceWidth(fieldSeparator)
            + Math.max(statusMetrics.advanceWidth(qsTr("Symbols: ")), statusMetrics.advanceWidth(qsTr("Grants: ")))
            + maximumCounterDigits * digitWidth)
    }
    signal actionRequested(string action, string direction, var identity)
    signal helpRequested(string code, string direction, var identity)
    signal setupRequested()
    signal planRequested()
    // Reserve room for the lifecycle and its single live counter.
    // If the actions would squeeze that text, place status and Plan on their own row.
    readonly property int readableStatusWidth: 310
    // The compact grid's intrinsic maximum width can be less than its parent's.
    // Choose the row count using the shell's actual available space.
    property real availableFooterWidth: width
    readonly property bool compactFooter: availableFooterWidth > 0
        && availableFooterWidth < readableStatusWidth + plan.implicitWidth + configure.implicitWidth
            + setup.implicitWidth + 3 * actionWidth + 6 * controlGap
    readonly property int actionRow: compactFooter ? 1 : 0
    readonly property int configureColumn: compactFooter ? 0 : 2
    readonly property int startColumn: configureColumn + 2
    columns: compactFooter ? 5 : 7
    columnSpacing: controlGap
    rowSpacing: statusGap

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
            display: {live: live, lifecycle: status, counter: live ? liveProgress : "", status: live ? status + fieldSeparator + liveProgress : status, elapsed: live ? elapsed : ""}}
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
        Layout.row: 0
        Layout.column: 0
        Layout.columnSpan: controls.compactFooter ? controls.columns - 1 : 1
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        spacing: controls.statusGap
        ContextualStatus {
            id: progress
            objectName: "directionRunProgress"
            theme: controls.theme
            readonly property bool reserveContinuation: width < controls.maximumLiveWidth
            readonly property bool showStatus: controls.contextCurrent && (controls.busy || !coverage.value.display.live)
            readonly property bool splitFields: showStatus && coverage.value.display.live
                && statusMetrics.advanceWidth(coverage.value.display.status) > width
            text: showStatus ? (splitFields ? coverage.value.display.lifecycle : coverage.value.display.status) : ""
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
            Layout.minimumWidth: 0
            Layout.preferredWidth: controls.readableStatusWidth
            Layout.preferredHeight: statusMetrics.height
            verticalAlignment: Text.AlignTop
            wrapMode: Text.NoWrap
            elide: Text.ElideRight
        }
        Label {
            objectName: "directionRunContinuation"
            visible: progress.reserveContinuation
            Layout.fillWidth: true
            Layout.minimumWidth: 0
            Layout.preferredWidth: controls.readableStatusWidth
            Layout.preferredHeight: statusMetrics.height
            text: progress.splitFields ? coverage.value.display.counter : ""
            color: controls.theme.muted
            elide: Text.ElideRight
        }
        Item {
            Layout.fillWidth: true
            Layout.preferredHeight: clockMetrics.height
            FontMetrics { id: clockMetrics; font: clock.font }
            Label {
                id: clock
                objectName: "directionRunElapsed"
                anchors.fill: parent
                text: controls.contextCurrent && controls.busy ? coverage.value.display.elapsed : ""
                visible: text.length > 0
                elide: Text.ElideRight
                color: controls.theme.muted
            }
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
        id: plan
        Layout.row: 0
        Layout.column: controls.compactFooter ? controls.columns - 1 : 1
        Layout.alignment: Qt.AlignRight | Qt.AlignVCenter
        objectName: "directionPlanProgress"
        theme: controls.theme
        text: qsTr("Plan / Progress")
        compact: true
        enabled: controls.progressAvailable && controls.contextCurrent
        onClicked: controls.planRequested()
    }
    WorkbenchActionButton {
        theme: controls.theme
        id: configure
        Layout.row: controls.actionRow
        Layout.column: controls.configureColumn
        objectName: "directionConfigure"
        text: "Configure WorkBench"
        enabled: controls.canConfigure && controls.contextCurrent && !coverage.rejected
        onClicked: controls.actionRequested("configure", coverage.value.direction, coverage.value.identity)
    }
    WorkbenchActionButton {
        id: setup
        Layout.row: controls.actionRow
        Layout.column: controls.configureColumn + 1
        objectName: "directionSimulationSetup"
        theme: controls.theme
        text: qsTr("Simulation Setup")
        enabled: controls.setupAvailable && controls.contextCurrent && !coverage.rejected
        Accessible.description: controls.setupSummary
        ToolTip.text: controls.setupSummary
        ToolTip.visible: (hovered || visualFocus) && ToolTip.text.length > 0
        onClicked: controls.setupRequested()
    }
    WorkbenchActionButton {
        theme: controls.theme
        Layout.row: controls.actionRow
        Layout.column: controls.startColumn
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
        Layout.row: controls.actionRow
        Layout.column: controls.startColumn + 1
        objectName: "directionStop"
        text: "■  Stop"
        Layout.preferredWidth: controls.actionWidth
        enabled: controls.busy && controls.contextCurrent
        onClicked: controls.actionRequested("stop", coverage.value.direction, coverage.value.identity)
        Accessible.name: "Stop simulation"
    }
    WorkbenchActionButton {
        theme: controls.theme
        Layout.row: controls.actionRow
        Layout.column: controls.startColumn + 2
        objectName: "directionPause"
        text: controls.paused ? "▶  Resume" : "Ⅱ  Pause"
        Layout.preferredWidth: controls.actionWidth
        enabled: controls.busy && controls.contextCurrent
        onClicked: controls.actionRequested("pause", coverage.value.direction, coverage.value.identity)
        Accessible.name: controls.paused ? "Resume simulation" : "Pause simulation"
    }
}
