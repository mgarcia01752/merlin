/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"

ColumnLayout {
    id: panel
    required property var theme
    required property var backend
    required property string direction
    required property string identity
    required property bool available
    required property bool busy
    property alias modeField: mode
    property alias unitField: unit
    property alias amountInput: amount
    property bool edited: false
    property bool awaitingApply: false
    property bool awaitingPreview: false
    readonly property var snapshot: coverage.value || ({})
    property PresentationOwner feedbackCoverage: PresentationOwner {
        id: fieldFeedback
        theme: panel.theme
        initialValue: ""
    }
    readonly property bool blocksStart: edited || awaitingApply || awaitingPreview || coverage.rejected || fieldFeedback.rejected
    // u64::MAX in decimal has twenty digits. Native Rust performs final admission.
    readonly property int decimalDigits: 20
    readonly property int amountFieldWidth: 125
    readonly property int detailRowsHeight: 145
    spacing: 2

    property PresentationOwner presentationCoverage: PresentationOwner {
        id: coverage
        theme: panel.theme
        initialValue: ({})
    }

    /** Display polled facts and only acknowledge a submitted edit after admission. */
    function refresh() {
        if (!visible || !backend || !identity)
            return
        const state = JSON.parse(backend.execution_status()) || {}
        if (!coverage.replace(state))
            return
        if (state.pending)
            return
        if (awaitingApply || awaitingPreview) {
            if (state.error)
                fieldFeedback.replace(String(state.error))
            if (awaitingApply && !state.error && state.policy)
                edited = false
            awaitingApply = false
            awaitingPreview = false
        }
        if (!edited && !amount.activeFocus && state.policy) {
            const payload = state.policy.mode === "payload"
            mode.currentIndex = payload ? 1 : 0
            if (payload && amount.text !== String(state.policy.requested_bits) && !keepEnteredUnit) {
                unit.currentIndex = 0
                amount.text = String(state.policy.requested_bits)
            }
        }
    }

    // Only the editable display unit is local. A new project rehydrates canonical bits.
    property bool keepEnteredUnit: false
    function resetContext() {
        if (!awaitingApply) {
            edited = false
            fieldFeedback.replace("")
            keepEnteredUnit = false
            amount.text = ""
            mode.currentIndex = 0
            unit.currentIndex = 0
            coverage.clear()
        }
        Qt.callLater(refresh)
    }
    onIdentityChanged: Qt.callLater(resetContext)
    onVisibleChanged: if (visible) Qt.callLater(refresh)
    Component.onCompleted: {
        coverage.reserveTextFields([amount])
        Qt.callLater(refresh)
    }

    /** Send decimal text unchanged; both adapters validate via the public Rust API. */
    function submit(apply) {
        if (!available || busy || awaitingApply || awaitingPreview || !coverage.textAdmitted)
            return
        const entry = mode.currentIndex === 0 ? {mode:"allocation"}
            : {mode:"payload", value:amount.text, unit:["bits","bytes","kib","mib"][unit.currentIndex]}
        const response = JSON.parse(backend.execution_control(JSON.stringify(entry), apply)) || {}
        if (!coverage.replace(response))
            return
        if (response.error) {
            edited = true
            fieldFeedback.replace(String(response.error))
            return
        }
        fieldFeedback.replace("")
        awaitingPreview = !apply && !!response.pending
        awaitingApply = apply && !!response.pending
        if (apply && !response.pending)
            edited = false
        keepEnteredUnit = mode.currentIndex === 1
        details.checked = true
    }

    function edit() {
        edited = true
        fieldFeedback.replace("")
    }

    RowLayout {
        Layout.fillWidth: true
        Label { text: qsTr("Simulation control"); color: panel.theme.text; font.bold: true }
        ComboBox {
            id: mode
            objectName: "simulationExecutionMode"
            Accessible.name: qsTr("Execution mode")
            model: [qsTr("Allocation"), qsTr("Payload")]
            enabled: panel.available && !panel.busy
            onActivated: panel.edit()
        }
        TextField {
            id: amount
            objectName: "simulationPayloadAmount"
            Accessible.name: panel.direction === "downstream" ? qsTr("Meaningful payload per selected profile") : qsTr("Meaningful payload amount")
            placeholderText: qsTr("Amount")
            Layout.preferredWidth: panel.amountFieldWidth
            visible: mode.currentIndex === 1
            enabled: panel.available && !panel.busy && coverage.textAdmitted
            maximumLength: panel.decimalDigits
            inputMethodHints: Qt.ImhDigitsOnly
            selectByMouse: true
            onTextEdited: panel.edit()
            onAccepted: panel.submit(true)
        }
        ComboBox {
            id: unit
            objectName: "simulationPayloadUnit"
            Accessible.name: qsTr("Payload unit")
            visible: mode.currentIndex === 1
            enabled: amount.enabled
            model: ["bits", "bytes", "KiB", "MiB"]
            onActivated: panel.edit()
        }
        WorkbenchActionButton {
            theme: panel.theme
            objectName: "simulationPreview"
            text: qsTr("Preview")
            enabled: panel.available && !panel.busy && !panel.awaitingPreview && !panel.awaitingApply
            onClicked: panel.submit(false)
        }
        WorkbenchActionButton {
            theme: panel.theme
            objectName: "simulationApply"
            text: qsTr("Apply")
            enabled: panel.edited && panel.available && !panel.busy && !panel.awaitingPreview && !panel.awaitingApply
            onClicked: panel.submit(true)
        }
        ToolButton {
            id: details
            objectName: "simulationPlanDetails"
            text: qsTr("Plan / progress")
            checkable: true
            Accessible.name: qsTr("Show calculated plan and actual progress")
            onClicked: if (checked && !panel.edited && panel.available && !panel.busy
                          && !(panel.snapshot.plans || []).length) panel.submit(false)
        }
        Item { Layout.fillWidth: true }
    }

    Label {
        text: fieldFeedback.value || ""
        Layout.fillWidth: true
        color: panel.theme.statusError
        visible: !!text
        wrapMode: Text.Wrap
    }

    ScrollView {
        visible: details.checked
        Layout.fillWidth: true
        Layout.preferredHeight: Math.min(detailText.implicitHeight, panel.detailRowsHeight)
        contentWidth: availableWidth
        Text {
            id: detailText
            width: parent.width
            objectName: "simulationPlanAndProgress"
            color: panel.theme.text
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            text: {
                const state = panel.snapshot
                if (state.pending)
                    return qsTr("Calculating execution plan…")
                const lines = []
                if (state.error)
                    lines.push(String(state.error))
                if (state.progress)
                    lines.push(qsTr("Actual run") + (state.progress.profile_id === undefined ? "" : " · Profile " + state.progress.profile_id) + " — " + panel.fields(state.progress, [
                        ["requested_bits","requested bits"], ["generated_bits","generated"], ["transmitted_bits","transmitted"],
                        ["recovered_bits","recovered"], ["compared_bits","compared"], ["error_bits","errors"],
                        ["untransmitted_bits","untransmitted"], ["coding_padding_bits","coding padding"],
                        ["other_overhead_bits","other overhead"], ["symbols",panel.direction === "downstream" ? "payload placement symbols" : "symbols"], ["frames","frames"],
                        ["grants","completed scheduled grants"], ["codewords",panel.direction === "downstream" ? "fully emitted TX codewords" : "receiver codeword decisions"]]))
                for (const plan of state.plans || []) {
                    const prefix = plan.profile_id === undefined ? "" : " · Profile " + plan.profile_id + " (independent run)"
                    lines.push(qsTr("Calculated allocation") + prefix + " — " + panel.fields(plan, [
                        ["capacity_bits","capacity (bits)"], ["symbols",panel.direction === "downstream" ? "payload placement symbols" : "symbols"], ["frames","frames"],
                        ["grants","synthetic grants"], ["codewords","codewords"], ["duration_ns",panel.direction === "downstream" ? "payload placement (ns)" : "physical duration (ns)"],
                        ["coding_padding_bits","coding padding (bits)"], ["transport_padding_bits","transport padding (bits)"],
                        ["requested_bytes","requested bytes"], ["throughput_bps","meaningful bit/s"]]))
                    if (plan.policy && plan.policy.requested_bits !== undefined)
                        lines.push(qsTr("Requested source bits") + "  " + plan.policy.requested_bits)
                }
                return lines.length ? lines.join("\n") : qsTr("Preview the current allocation to see its calculated requirements.")
            }
        }
    }

    /** Format only present observations with their native scope and unit. */
    function fields(record, inventory) {
        return inventory.filter(pair => record[pair[0]] !== null && record[pair[0]] !== undefined)
            .map(pair => pair[1] + " " + record[pair[0]]).join("  ·  ")
    }
}
