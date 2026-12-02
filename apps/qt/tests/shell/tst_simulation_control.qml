/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "../fixtures"
import "../../qml/shared/theme"
import "../../qml/shared/components"
import "../../qml/shell/directions"

Pane {
    id: host
    width: 960
    height: 640
    PresentationBudget { id: budget; maximumBytes: 200000; maximumEntries: 10000; maximumViews: 12; maximumOpen: 2 }
    Theme { id: colors; presentationBackendFactory: budget.createAdapter }
    QtObject {
        id: receiver
        property var lastEntry: null
        property bool applied: false
        property string immediateError: ""
        property var state: ({policy:{mode:"allocation"},plans:[],error:""})
        function execution_status() { return JSON.stringify(state) }
        function execution_control(request, apply) {
            lastEntry = JSON.parse(request)
            applied = apply
            return JSON.stringify(immediateError ? {error:immediateError} : {pending:true})
        }
    }
    SimulationControl {
        id: control
        width: host.availableWidth
        theme: colors
        direction: "upstream"
        identity: "upstream/1/1"
        backend: receiver
        available: true
        busy: false
        onErrorReported: diagnostic => popup.report("Simulation control", diagnostic, amountInput)
        onPolicyAccepted: identity = "upstream/1/2"
    }
    WorkbenchErrorDialog { id: popup; theme: colors }
    SignalSpy { id: reports; target: control; signalName: "errorReported" }
    TestCase {
        name: "MainSimulationControl"
        when: windowShown
        function init() {
            control.detailsPopup.close()
            reports.clear()
            receiver.immediateError = ""
            receiver.state = {policy:{mode:"allocation"},plans:[],error:""}
            control.identity = "upstream/1/1"
            control.resetContext()
            control.refresh()
        }

        function test_immediate_failure_retains_prior_result_and_user_can_retry() {
            const field = control.amountInput
            const unit = control.unitField
            control.modeField.currentIndex = 1
            control.modeField.activated(1)
            field.text = "bad"
            field.textEdited()
            unit.currentIndex = 1
            unit.activated(1)
            receiver.state = {policy:{mode:"allocation"},plans:[],error:"",
                progress:{compared_bits:"1976",error_bits:"0"}}
            control.refresh()
            receiver.immediateError = "Enter a whole number."
            control.submit(true)
            tryCompare(popup, "opened", true)
            compare(popup.message, receiver.immediateError)
            // The same native failure may also reach the shell through its poll.
            popup.report("Workbench error", receiver.immediateError)
            compare(popup.title, "Simulation control")
            compare(field.text, "bad")
            compare(unit.currentIndex, 1)
            verify(!control.detailsPopup.visible)
            compare(control.detailsPopup.rows, [])
            mouseClick(popup.standardButton(Dialog.Ok))
            tryCompare(popup, "visible", false)
            control.refresh()
            verify(!popup.visible)
            compare(reports.count, 1)
            control.submit(true)
            tryCompare(popup, "opened", true)
            compare(reports.count, 2)
            keyClick(Qt.Key_Escape)
            tryCompare(popup, "visible", false)
        }

        function test_results_open_in_popup_and_survive_close_and_reopen() {
            receiver.state = {policy:{mode:"allocation"},plans:[{capacity_bits:"8432"}],
                progress:{compared_bits:"8192",error_bits:"0"},error:""}
            control.elapsed = "Active elapsed: 16 ms"
            control.refresh()
            const details = control.detailsPopup
            verify(!details.visible)
            verify(!findChild(control, "simulationPlanAndProgress"))
            const button = findChild(control, "simulationPlanDetails")
            mouseClick(button)
            tryCompare(details, "opened", true)
            compare(details.parent, host.Overlay.overlay)
            verify(JSON.stringify(details.rows).includes("8192"))
            verify(JSON.stringify(details.rows).includes("8432"))
            verify(JSON.stringify(details.rows).includes("16 ms"))
            details.close()
            tryCompare(details, "visible", false)
            compare(details.rows, [])
            mouseClick(button)
            tryCompare(details, "opened", true)
            verify(JSON.stringify(details.rows).includes("8192"))
            control.identity = "upstream/2/1"
            tryCompare(details, "visible", false)
            control.elapsed = ""
        }

        function test_decimal_entry_stays_exact_and_start_waits_for_acceptance() {
            const mode = findChild(control, "simulationExecutionMode")
            const count = findChild(control, "simulationPayloadAmount")
            const unit = findChild(control, "simulationPayloadUnit")
            mode.currentIndex = 1
            mode.activated(1)
            count.text = "9007199254740993"
            count.textEdited()
            unit.currentIndex = 0
            unit.activated(0)
            verify(control.blocksStart)
            control.submit(false)
            compare(receiver.lastEntry.value, "9007199254740993")
            compare(receiver.lastEntry.unit, "bits")
            verify(!receiver.applied)
            receiver.state = {policy:{mode:"allocation"},plans:[],error:"Limit exceeded"}
            control.refresh()
            verify(control.blocksStart)
            tryCompare(popup, "opened", true)
            compare(popup.message, "Limit exceeded")
            verify(!JSON.stringify(control.detailsPopup.rows).includes(popup.message))
            compare(reports.count, 1)
            keyClick(Qt.Key_Escape)
            tryCompare(popup, "visible", false)
            control.refresh()
            control.refresh()
            compare(reports.count, 1)
            compare(count.text, "9007199254740993")
            compare(unit.currentIndex, 0)
            verify(count.enabled)
            control.detailsPopup.close()
            tryCompare(control.detailsPopup, "visible", false)
            count.text = "1500"
            count.textEdited()
            unit.currentIndex = 1
            unit.activated(1)
            control.submit(true)
            compare(receiver.lastEntry.value, "1500")
            compare(receiver.lastEntry.unit, "bytes")
            verify(receiver.applied)
            verify(control.blocksStart)
            receiver.state = {policy:{mode:"payload",requested_bits:"12000"},plans:[],error:""}
            verify(!count.enabled)
            control.refresh()
            verify(!control.blocksStart)
            verify(!control.detailsPopup.visible)
            compare(count.text, "1500")
            compare(unit.currentIndex, 1)
            control.identity = "upstream/2/1"
            tryCompare(count, "text", "12000")
            compare(unit.currentIndex, 0)
        }
    }
}
