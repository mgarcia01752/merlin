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
    objectName: "upstreamSimulationSetupDialog"
    title: qsTr("Upstream Simulation Setup")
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
    readonly property var draftPlan: preview.value
    readonly property alias editor: policyFields
    readonly property bool didEdit: selectedIuc !== inventory?.selected || editor.edited
    property bool submittedPreview: false
    property bool submittedApply: false
    property int selectedIuc: -1
    property string origin: ""
    signal errorReported(string diagnostic)
    signal policyAccepted()
    background: Rectangle { color: setup.theme.panel; border.color: setup.theme.line }

    property PresentationOwner previewOwner: PresentationOwner { id: preview; theme: setup.theme }

    function acceptedSummary() {
        const selected = inventory?.choices?.find(choice => choice.iuc === inventory.selected)
        const policy = editor.snapshot.policy
        if (!configured) return qsTr("Configure the upstream channel to choose a transmitting IUC.")
        if (!selected || !policy) return qsTr("Upstream execution settings")
        if (policy.mode === "allocation") return selected.label + " · " + qsTr("Configured allocation")
        const amount = editor.displayAmount(policy.requested_bits)
        return selected.label + " · " + amount.text + " " + editor.unitField.textAt(amount.unit)
    }

    function restoreFields() {
        editor.refresh()
        editor.loadAcceptedFields(editor.snapshot.policy)
        selectedIuc = inventory?.selected ?? -1
        iuc.currentIndex = (inventory?.choices ?? []).findIndex(choice => choice.iuc === selectedIuc)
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
        const error = backend.simulation_setup(selectedIuc, JSON.stringify(editor.policyEntry()), apply, origin)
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
        const result = JSON.parse(backend.simulation_setup_status())
        if (result.pending) return
        const apply = submittedApply
        submittedApply = false
        submittedPreview = false
        if (result.error) {
            preview.clear()
            errorReported(result.error)
        } else if (apply && result.applied) {
            policyAccepted()
            close()
        } else if (!apply && result.plan) {
            if (!preview.replace(result.plan)) theme.presentationAdmissionRejected = true
        }
    }

    onIdentityChanged: if (visible && origin !== identity && !submittedApply) reject()
    onReadOnlyChanged: if (visible && readOnly && !submittedApply) restoreFields()
    onOpened: if (iuc.enabled) iuc.forceActiveFocus(Qt.TabFocusReason)
    onAboutToHide: {
        backend.cancel_simulation_setup()
        submittedPreview = false
        submittedApply = false
        preview.clear()
        editor.edited = false
    }

    contentItem: ColumnLayout {
        spacing: 8
        Label {
            text: qsTr("Transmit IUC")
            color: setup.theme.accent
            font.bold: true
        }
        ComboBox {
            id: iuc
            objectName: "upstreamTransmitIuc"
            Accessible.name: qsTr("Transmit IUC")
            Layout.fillWidth: true
            textRole: "label"
            valueRole: "iuc"
            model: setup.inventory?.choices ?? []
            enabled: !setup.readOnly && !setup.pending && !!setup.inventory?.editable
            displayText: currentIndex >= 0 ? currentText : qsTr("No configured profile")
            delegate: ItemDelegate {
                required property var modelData
                required property int index
                width: iuc.popup.width
                text: modelData.label
                enabled: modelData.available
                highlighted: iuc.highlightedIndex === index
            }
            onActivated: function(index) {
                const row = model[index]
                if (enabled && row?.available) {
                    setup.selectedIuc = row.iuc
                    preview.clear()
                }
                currentIndex = model.findIndex(choice => choice.iuc === setup.selectedIuc)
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
            direction: "upstream"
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
            text: !setup.configured ? qsTr("Configure the upstream channel to enable execution settings.")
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
        Label {
            visible: !!setup.draftPlan
            Layout.fillWidth: true
            color: setup.theme.text
            wrapMode: Text.WordWrap
            text: !setup.draftPlan ? "" : qsTr("%1 grants · %2 frames · %3 symbols · %4 codewords\nCapacity %5 bits · Physical duration %6 ns")
                .arg(setup.draftPlan.grants).arg(setup.draftPlan.frames).arg(setup.draftPlan.symbols)
                .arg(setup.draftPlan.codewords).arg(setup.draftPlan.capacity_bits).arg(setup.draftPlan.duration_ns)
        }
    }
    footer: ApplyCancelFooter {
        theme: setup.theme
        applyObjectName: "simulationApply"
        cancelObjectName: "simulationSetupCancel"
        cancelText: setup.readOnly ? qsTr("Close") : qsTr("Cancel")
        applyEnabled: !setup.readOnly && !setup.pending && setup.didEdit
        onApplied: setup.submit(true)
        onCancelled: setup.reject()
        WorkbenchActionButton {
            theme: setup.theme
            objectName: "simulationPreview"
            text: qsTr("Preview")
            enabled: !setup.readOnly && !setup.pending
            onClicked: setup.submit(false)
        }
    }
}
