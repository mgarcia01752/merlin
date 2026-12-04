// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
import QtQuick
import QtQuick.Controls
import QtTest
import "../fixtures"
import "../../qml/shared/theme"
import "../../qml/upstream"

Pane {
    id: window
    width: 1024; height: 720
    PresentationBudget { id: budget; maximumBytes: 1000000; maximumEntries: 100000; maximumViews: 12; maximumOpen: 2 }
    Theme { id: colors; presentationBackendFactory: budget.createAdapter }
    QtObject {
        id: host
        property var presentation: ({selectedDirection:"upstream",upstreamIdentity:"session"})
        property var upstreamState: ({configured:true})
        property var instrumentState: ({})
    }
    Component { id: factory; PreEqualizationDialog { theme: colors; host: hostObject } }
    readonly property var hostObject: host
    SignalSpy { id: changes; target: test.popup; signalName:"instrumentRequested" }
    TestCase {
        id: test
        name: "CorrectionViewer"
        when: windowShown
        property var popup
        function test_controls_data() {
            return [{tag:"wide",width:920},{tag:"narrow",width:660}]
        }
        function test_controls(data) {
            host.instrumentState = {}
            popup = createTemporaryObject(factory, window)
            popup.width = data.width
            verify(popup.openChecked())
            tryCompare(popup,"opened",true)
            const selection = {symbol:0,plane:"applied",metric:"magnitude",first:0,count:0}
            const snapshot = {kind:"pre_eq_input",selection:selection,selected:0,
                banks:[{symbol:0,label:"Initial"},{symbol:3,label:"ADJUST"}],viewport:{total:2,points:[]}}
            host.instrumentState = {status:"ready",session_token:"session",configuration_generation:"1",run:null,query_sequence:"2",snapshot:snapshot}
            tryCompare(popup,"canRequest",true)
            changes.clear()
            const metric = findChild(popup,"preEqMetric")
            compare(metric.textAt(1),"Group delay (ns)")
            metric.activated(1)
            compare(changes.signalArguments[0][0].metric,"group_delay")
            compare(changes.signalArguments[0][1].query_sequence,"2")
            const compact = findChild(popup,"preEqCompactBank")
            compare(compact.visible,data.width < popup.compactThreshold)
            if (compact.visible) compact.activated(1)
            else mouseClick(findChild(popup,"preEqBankList").itemAtIndex(1))
            compare(changes.signalArguments[1][0].symbol,3)
            const updated = Object.assign({}, snapshot, {selected:1, banks:snapshot.banks.slice()})
            host.instrumentState = Object.assign({}, host.instrumentState, {snapshot:updated})
            tryCompare(compact, "currentIndex", 1)
            compare(compact.displayText, "ADJUST")
            host.instrumentState = {status:"loading",session_token:"session",configuration_generation:"1"}
            tryCompare(popup,"canRequest",false)
            host.presentation = {selectedDirection:"downstream",upstreamIdentity:"session"}
            tryCompare(popup,"visible",false)
            host.presentation = {selectedDirection:"upstream",upstreamIdentity:"session"}
        }
    }
}
