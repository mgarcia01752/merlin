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
    // Setup embeds these same controls in its draft grid; downstream uses the inline row.
    property bool setupFields: false
    property bool setupLocked: false
    signal draftChanged()
    signal draftSubmitted(bool apply)
    property alias modeField: mode
    property alias unitField: unit
    property alias amountInput: amount
    property bool edited: false
    property bool awaitingApply: false
    property bool awaitingPreview: false
    readonly property var snapshot: coverage.value || ({})
    signal errorReported(string diagnostic)
    signal policyAccepted()
    readonly property bool awaitingReply: awaitingApply || awaitingPreview
    readonly property bool blocksStart: edited || awaitingReply || coverage.rejected
    property bool initialized: false
    // u64::MAX in decimal has twenty digits. Native Rust performs final admission.
    readonly property int decimalDigits: 20
    readonly property int amountFieldWidth: 125
    property alias detailsPopup: details
    property string elapsed: ""
    property string activity: ""
    property bool returningToError: false
    spacing: 2

    property PresentationOwner presentationCoverage: PresentationOwner {
        id: coverage
        theme: panel.theme
        initialValue: ({})
    }

    /** Display polled facts and only acknowledge a submitted edit after admission. */
    function refresh() {
        if ((!visible && !awaitingReply && !setupFields) || !backend || !identity)
            return
        const state = JSON.parse(backend.execution_status()) || {}
        if (!coverage.replace(state))
            return
        if (setupFields || state.pending)
            return
        if (awaitingApply || awaitingPreview) {
            if (state.error) {
                edited = true
                reportFailure(state.error)
            } else if (awaitingApply && state.policy) {
                // The native configuration revision advances on Apply. Let the shell adopt
                // that identity while this submitted edit still owns the value and unit.
                policyAccepted()
                edited = false
            }
            awaitingApply = false
            awaitingPreview = false
        }
        if (!edited && state.policy) {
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
            details.close()
            edited = false
            keepEnteredUnit = false
            amount.text = ""
            mode.currentIndex = 0
            unit.currentIndex = 0
            coverage.clear()
        }
        Qt.callLater(refresh)
    }
    onIdentityChanged: if (initialized) resetContext()
    onVisibleChanged: {
        if (visible) Qt.callLater(refresh)
        else if (!setupFields) details.close()
    }
    Component.onCompleted: {
        if (setupFields) {
            // Qt Controls adopts a contentItem visually only if it has no prior layout parent.
            mode.parent = null
            amount.parent = null
            unit.parent = null
            modeRow.editor = mode
            payloadRow.editor = amount
            payloadRow.unitEditor = unit
        }
        initialized = true
        coverage.reserveTextFields([amount])
        Qt.callLater(refresh)
    }

    // Unit formatting is presentation only. Keep large u64 values as exact decimal bits.
    function displayAmount(bits) {
        const decimal = String(bits)
        const value = Number(decimal)
        const bitsPerByte = 8
        const binaryPrefix = 1024
        const scales = [1, bitsPerByte, bitsPerByte * binaryPrefix, bitsPerByte * binaryPrefix * binaryPrefix]
        if (value > 0 && Number.isSafeInteger(value)) {
            for (let index = scales.length - 1; index > 0; --index) {
                if (value % scales[index] === 0)
                    return {text: String(value / scales[index]), unit: index}
            }
        }
        return {text: decimal, unit: 0}
    }

    function loadAcceptedFields(policy) {
        const payload = policy?.mode === "payload"
        mode.currentIndex = payload ? 1 : 0
        const value = displayAmount(payload ? policy.requested_bits : "")
        amount.text = value.text
        unit.currentIndex = value.unit
        edited = false
    }

    function policyEntry() {
        return mode.currentIndex === 0 ? {mode:"allocation"}
            : {mode:"payload", value:amount.text, unit:["bits","bytes","kib","mib"][unit.currentIndex]}
    }

    function openAcceptedDetails() {
        refresh()
        if (!details.visible && !details.openChecked()) return
        if (available && !busy && !snapshot.pending && !snapshot.plans?.length) {
            const response = JSON.parse(backend.execution_control("", false)) || {}
            if (response.error) reportFailure(response.error)
        }
    }

    /** Send decimal text unchanged; both adapters validate via the public Rust API. */
    function submit(apply) {
        if (setupFields) {
            if (!setupLocked && coverage.textAdmitted) draftSubmitted(apply)
            return
        }
        if (!available || busy || awaitingApply || awaitingPreview || !coverage.textAdmitted)
            return
        const entry = policyEntry()
        const response = JSON.parse(backend.execution_control(JSON.stringify(entry), apply)) || {}
        if (response.error) {
            edited = true
            reportFailure(response.error)
            return
        }
        if (!coverage.replace(response))
            return
        awaitingPreview = !apply && !!response.pending
        awaitingApply = apply && !!response.pending
        if (apply && !response.pending)
            edited = false
        keepEnteredUnit = mode.currentIndex === 1
        if (!apply && visible && !details.visible) details.openChecked()
    }

    /** Return input focus to the workbench before a validation popup takes it. */
    function reportFailure(message) {
        returningToError = true
        if (details.visible) details.close()
        if (panel.Window.window) panel.Window.window.requestActivate()
        errorReported(message)
        returningToError = false
    }

    function edit() {
        edited = true
        if (setupFields) draftChanged()
    }

    ColumnLayout {
        visible: panel.setupFields
        Layout.fillWidth: true
        spacing: 0
        ConfigurationHeader { theme: panel.theme }
        ConfigurationRow { id: modeRow; theme: panel.theme; parameter: qsTr("Execution mode") }
        ConfigurationRow {
            id: payloadRow
            theme: panel.theme
            visible: mode.currentIndex === 1
            parameter: qsTr("Meaningful payload")
        }
    }

    RowLayout {
        visible: !panel.setupFields
        Layout.fillWidth: true
        Label { text: qsTr("Simulation control"); color: panel.theme.text; font.bold: true }
        ComboBox {
            id: mode
            objectName: "simulationExecutionMode"
            Accessible.name: qsTr("Execution mode")
            model: [qsTr("Allocation"), qsTr("Payload")]
            enabled: panel.available && !panel.setupLocked && !panel.busy && !panel.awaitingReply
            onActivated: panel.edit()
        }
        TextField {
            id: amount
            objectName: "simulationPayloadAmount"
            Accessible.name: panel.direction === "downstream" ? qsTr("Meaningful payload per selected profile") : qsTr("Meaningful payload amount")
            placeholderText: qsTr("Amount")
            Layout.preferredWidth: panel.amountFieldWidth
            visible: mode.currentIndex === 1
            enabled: panel.available && !panel.setupLocked && !panel.busy && !panel.awaitingReply && coverage.textAdmitted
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
            objectName: panel.setupFields ? "" : "simulationPreview"
            text: qsTr("Preview")
            enabled: panel.available && !panel.setupLocked && !panel.busy && !panel.awaitingPreview && !panel.awaitingApply
            onClicked: panel.submit(false)
        }
        WorkbenchActionButton {
            theme: panel.theme
            objectName: panel.setupFields ? "" : "simulationApply"
            text: qsTr("Apply")
            enabled: panel.edited && panel.available && !panel.busy && !panel.awaitingPreview && !panel.awaitingApply
            onClicked: panel.submit(true)
        }
        WorkbenchActionButton {
            id: detailsButton
            theme: panel.theme
            objectName: panel.setupFields ? "" : "simulationPlanDetails"
            text: qsTr("Plan / progress")
            Accessible.name: qsTr("Open calculated plan and actual progress")
            onClicked: {
                if (!details.visible) details.openChecked()
                if (!panel.edited && panel.available && !panel.busy && !panel.awaitingReply
                        && !(panel.snapshot.plans || []).length)
                    panel.submit(false)
            }
        }
        Item { Layout.fillWidth: true }
    }

    ExecutionDetailsDialog {
        id: details
        theme: panel.theme
        direction: panel.direction
        snapshot: panel.snapshot
        running: panel.busy
        elapsed: panel.elapsed
        activity: visible ? panel.activity : ""
        onClosed: {
            if (panel.visible && !panel.returningToError) {
                if (panel.Window.window) panel.Window.window.requestActivate()
                detailsButton.forceActiveFocus(Qt.TabFocusReason)
            }
        }
    }
}
