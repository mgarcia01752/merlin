/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "../fixtures"
import "../../qml/shared/theme"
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
        property var state: ({policy:{mode:"allocation"},plans:[],error:""})
        function execution_status() { return JSON.stringify(state) }
        function execution_control(request, apply) {
            lastEntry = JSON.parse(request)
            applied = apply
            return JSON.stringify({pending:true})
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
    }
    TestCase {
        name: "MainSimulationControl"
        when: windowShown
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
            control.refresh()
            verify(!control.blocksStart)
            compare(count.text, "1500")
            control.identity = "upstream/2/1"
            tryCompare(count, "text", "12000")
            compare(unit.currentIndex, 0)
        }
    }
}
