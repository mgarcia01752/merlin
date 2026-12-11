/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"

WorkbenchDialog {
    id: setup
    required property string direction
    readonly property bool upstream: direction === "upstream"
    objectName: direction + "SimulationSetupDialog"
    title: upstream ? qsTr("Upstream Simulation Setup") : qsTr("Downstream Simulation Setup")
    popupType: Popup.Item
    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: false
    focus: true
    closePolicy: Popup.CloseOnEscape
    readonly property int preferredWidth: 530
    readonly property int edgeInset: 24
    width: Math.min(preferredWidth, parent ? parent.width - edgeInset : preferredWidth)
    required property var backend
    required property var state
    required property string identity
    required property bool applicationBusy
    property string activity: ""
    property string elapsed: ""
    readonly property bool configured: !!state.configured
    readonly property bool readOnly: !configured || applicationBusy || !!state.application_busy
    readonly property var inventory: state.transmit_iuc
    readonly property bool pending: submittedPreview || submittedApply
    readonly property var draftPlan: Array.isArray(preview.value) ? preview.value[Math.max(0, profile.currentIndex)] : preview.value
    readonly property alias editor: policyFields
    readonly property bool didEdit: (upstream && (checkedMask !== acceptedMask || sharedPayload !== (inventory?.payload_scope === "shared_total"))) || editor.edited
    property bool submittedPreview: false
    property bool submittedApply: false
    readonly property int acceptedMask: inventory?.checked_mask ?? (inventory?.choices || []).reduce((mask, row) => row.available ? mask | (1 << row.iuc) : mask, 0)
    property int checkedMask: 0
    property bool sharedPayload: false
    readonly property var checkedChoices: (inventory?.choices || []).filter(row => checkedMask & (1 << row.iuc))
    function checkIuc(code, checked) {
        checkedMask = checked ? checkedMask | (1 << code) : checkedMask & ~(1 << code)
        preview.clear()
    }
    property string origin: ""
    signal errorReported(string diagnostic)
    signal policyAccepted()
    background: Rectangle { color: setup.theme.panel; border.color: setup.theme.line }

    property PresentationOwner previewOwner: PresentationOwner { id: preview; theme: setup.theme }

    function acceptedSummary() {
        const selected = inventory?.choices?.find(choice => choice.iuc === inventory.selected)
        const policy = editor.snapshot.policy
        if (!configured) return upstream ? qsTr("Configure the upstream channel to choose a transmitting IUC.") : qsTr("Configure the downstream receiver to edit execution settings.")
        if (!policy || (upstream && !selected)) return title
        const prefix = upstream ? (inventory.choices || []).filter(row => acceptedMask & (1 << row.iuc)).map(row => "IUC " + row.iuc).join(", ") + " · " : ""
        if (policy.mode === "allocation") return prefix + qsTr("Configured allocation")
        const amount = editor.displayAmount(policy.requested_bits)
        return prefix + amount.text + " " + editor.unitField.textAt(amount.unit) + (upstream ? inventory.payload_scope === "shared_total" ? qsTr(" total") : qsTr(" per IUC") : "")
    }

    function restoreFields() {
        editor.refresh()
        editor.loadAcceptedFields(editor.snapshot.policy)
        checkedMask = acceptedMask
        sharedPayload = inventory?.payload_scope === "shared_total"
        preview.clear()
    }

    function openSetup() {
        if (!configured && !state.project?.has_workbench) return false
        if (visible) return true
        origin = identity
        restoreFields()
        return openChecked()
    }

    function submit(apply) {
        if (readOnly || pending || origin !== identity || !editor.presentationCoverage.textAdmitted) return
        const entry = JSON.stringify(editor.policyEntry())
        const error = upstream ? backend.checked_simulation_setup(checkedMask, sharedPayload, entry, apply, origin)
            : JSON.parse(backend.execution_setup(entry, apply)).error
        if (error) {
            preview.clear()
            errorReported(error)
            return
        }
        submittedApply = apply
        submittedPreview = !apply
        pollSetup()
    }

    // The shell polls the worker. Only a matching completed Apply can dismiss this editor.
    function pollSetup() {
        if (!pending) return
        const result = JSON.parse(upstream ? backend.simulation_setup_status() : backend.execution_status())
        if (result.pending) return
        const apply = submittedApply
        submittedApply = false
        submittedPreview = false
        if (result.error) {
            preview.clear()
            errorReported(result.error)
        } else if (apply && (upstream ? result.applied : result.setup_applied)) {
            policyAccepted()
            close()
        } else if (!apply) {
            const receipt = upstream ? (result.iuc_plans?.length > 1 ? result.iuc_plans : result.plan) : result.draft_plans
            if (receipt && !preview.replace(receipt)) theme.presentationAdmissionRejected = true
        }
    }

    onIdentityChanged: if (visible && origin !== identity && !submittedApply) reject()
    onReadOnlyChanged: if (visible && readOnly && !submittedApply) restoreFields()
    onOpened: {
        const firstField = upstream && iuc.enabled && choices.count ? choices.itemAt(0) : editor.modeField
        if (firstField.enabled) firstField.forceActiveFocus(Qt.TabFocusReason)
    }
    onAboutToHide: {
        if (upstream) backend.cancel_simulation_setup()
        else backend.cancel_execution_setup()
        submittedPreview = false
        submittedApply = false
        preview.clear()
        editor.edited = false
    }

    contentItem: ColumnLayout {
        spacing: 8
        Label {
            visible: setup.upstream
            text: qsTr("Transmit IUC")
            color: setup.theme.accent
            font.bold: true
        }
        Flow {
            id: iuc
            objectName: "upstreamTransmitIuc"
            visible: setup.upstream
            enabled: !setup.readOnly && !setup.pending && !!setup.inventory?.editable
            Layout.fillWidth: true
            Repeater {
                id: choices
                model: setup.inventory?.choices || []
                CheckBox {
                    required property var modelData
                    objectName: "transmitIuc" + modelData.iuc
                    text: modelData.label
                    enabled: modelData.available
                    checked: !!(setup.checkedMask & (1 << modelData.iuc))
                    onToggled: setup.checkIuc(modelData.iuc, checked)
                }
            }
        }
        ConfigurationRow {
            visible: setup.upstream && setup.editor.modeField.currentIndex !== 0
            Layout.fillWidth: true
            theme: setup.theme
            parameter: qsTr("Payload amount")
            ComboBox {
                objectName: "payloadScope"
                model: [qsTr("Per checked IUC"), qsTr("Shared total")]
                currentIndex: setup.sharedPayload ? 1 : 0
                enabled: !setup.readOnly && !setup.pending && setup.checkedChoices.length > 1
                onActivated: index => { setup.sharedPayload = index === 1; preview.clear() }
            }
        }
        Label {
            text: qsTr("Simulation Control")
            color: setup.theme.accent
            font.bold: true
        }
        SimulationControl {
            id: policyFields
            theme: setup.theme
            backend: setup.backend
            direction: setup.direction
            identity: setup.identity
            setupFields: true
            // The footer can open Plan / Progress before Setup has ever been shown.
            detailsPopup.parent: setup.parent
            setupLocked: setup.readOnly || setup.pending
            available: setup.configured
            busy: setup.applicationBusy || !!setup.state.application_busy
            activity: setup.activity
            elapsed: setup.elapsed
            Layout.fillWidth: true
            onDraftChanged: preview.clear()
            onDraftSubmitted: apply => setup.submit(apply)
            onErrorReported: diagnostic => setup.errorReported(diagnostic)
        }
        Label {
            Layout.fillWidth: true
            text: !setup.configured ? (setup.upstream ? qsTr("Configure the upstream channel to enable execution settings.") : qsTr("Configure the downstream receiver to enable execution settings."))
                : setup.readOnly ? qsTr("Execution settings are read-only while a simulation is active.")
                : setup.pending ? qsTr("Validating execution settings…") : ""
            visible: text.length > 0
            color: setup.theme.muted
            wrapMode: Text.WordWrap
        }
        Label {
            visible: !!setup.draftPlan
            text: qsTr("Calculated draft allocation")
            color: setup.theme.accent
            font.bold: true
        }
        ComboBox {
            id: profile
            objectName: "setupPreviewProfile"
            visible: count > 1
            Accessible.name: qsTr("Preview profile")
            model: Array.isArray(setup.previewOwner.value) ? setup.previewOwner.value : []
            textRole: setup.upstream ? "iuc" : "profile_id"
            displayText: setup.upstream ? qsTr("IUC %1").arg(currentText) : qsTr("Profile %1").arg(currentText)
        }
        Label {
            visible: !!setup.draftPlan
            Layout.fillWidth: true
            color: setup.theme.text
            wrapMode: Text.WordWrap
            text: !setup.draftPlan ? "" : !setup.upstream
                ? qsTr("Profile %1 · %2 payload placement symbols · %3 codewords\nCapacity %4 bits · Payload placement %5 ns")
                    .arg(setup.draftPlan.profile_id).arg(setup.draftPlan.symbols).arg(setup.draftPlan.codewords)
                    .arg(setup.draftPlan.capacity_bits).arg(setup.draftPlan.duration_ns)
                : qsTr("%1 grants · %2 frames · %3 symbols · %4 codewords\nCapacity %5 bits · Physical duration %6 ns").concat(setup.draftPlan.policy?.requested_bits ? qsTr(" · Requested %1 bits").arg(setup.draftPlan.policy?.requested_bits) : "")
                .arg(setup.draftPlan.grants).arg(setup.draftPlan.frames).arg(setup.draftPlan.symbols)
                .arg(setup.draftPlan.codewords).arg(setup.draftPlan.capacity_bits).arg(setup.draftPlan.duration_ns)
        }
    }
    footer: ApplyCancelFooter {
        theme: setup.theme
        applyObjectName: "simulationApply"
        cancelObjectName: "simulationSetupCancel"
        cancelText: setup.readOnly ? qsTr("Close") : qsTr("Cancel")
        applyEnabled: !setup.readOnly && !setup.pending && (!setup.upstream || setup.checkedMask !== 0) && setup.didEdit
        onApplied: setup.submit(true)
        onCancelled: setup.reject()
        WorkbenchActionButton {
            theme: setup.theme
            objectName: "simulationPreview"
            text: qsTr("Preview")
            enabled: !setup.readOnly && !setup.pending && (!setup.upstream || setup.checkedMask !== 0)
            onClicked: setup.submit(false)
        }
    }
}
