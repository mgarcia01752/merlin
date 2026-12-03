/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "fixtures"
import "../qml/shared/theme"
import "../qml/downstream/receiver"
import "../qml/upstream"

Pane {
    id: host
    width: 980; height: 700
    PresentationBudget { id: budget; maximumBytes: 2000000; maximumEntries: 20000; maximumViews: 12; maximumOpen: 2 }
    Theme { id: colors; presentationBackendFactory: budget.createAdapter }
    ThemePalette { targetControl: host; theme: colors }
    QtObject {
        id: fixtureApi
        property var snapshot: ({})
        property int enables: 0
        function verify() { enables++ }
        function fec() { return JSON.stringify({available:true,verification_charts:snapshot}) }
    }
    Component { id: ds; VerificationDialog { theme:colors; backend:fixtureApi; diagnosticsBackend:fixtureApi; runState:({}) } }
    Component { id: us; UpstreamVerificationDialog { theme:colors; presentation:fixtureApi.snapshot } }
    SignalSpy { id: navigation; signalName:"fecRequested" }

    TestCase {
        name: "SharedPrbsRecovery"
        when: windowShown
        property var popup: null

        // Display-edge fixture. Scientific outcomes and denominators are tested on native reports.
        function sample() {
            return {origin:"Previous report",origin_label:"Previous report · Run 7 · Cancelled",run:"7",
                lifecycle:"Cancelled",active_lifecycle:"Running",
                rows:[{label:"Full reference recovery",value:"Not verified"}],
                metrics:[{key:"prbsComparedBits",label:"Compared bits",value:"9007199254740993"},
                         {key:"prbsBitErrors",label:"Bit errors",value:"0"},
                         {key:"prbsBer",label:"Bit error ratio",value:"0"}],
                recovery:{maximum:"8",points:[{label:"Compared",count:"8",fraction:1,attention:false}]},
                word_errors:{maximum:"0",points:[{label:"7",count:"0",fraction:0,attention:false}]},
                recovery_heading:"Generated source bits",error_heading:"Bit errors by grant",error_axis:"Original grant ID",
                recovery_scope:"All generated source bits.",error_scope:"Started grants with compared bits."}
        }
        function init() {
            fixtureApi.snapshot = sample(); fixtureApi.enables = 0
            host.width = 980; host.height = 700
            navigation.clear()
        }
        function cleanup() {
            if (popup) { popup.close(); popup.destroy(); popup = null }
            navigation.target = null
            tryCompare(budget,"open",0)
        }
        function item(name) {
            tryVerify(() => findChild(popup,name) !== null, 2000, name)
            return findChild(popup,name)
        }
        function test_upstream_keeps_prior_origin_scopes_and_wide_integer_data() {
            return [{tag:"light narrow",dark:false,width:510},{tag:"dark normal",dark:true,width:980}]
        }
        function test_upstream_keeps_prior_origin_scopes_and_wide_integer(data) {
            colors.dark = data.dark; host.width = data.width
            popup = us.createObject(host)
            verify(popup.openChecked()); tryCompare(popup,"opened",true)
            const panel = item("recoveredDataPanel")
            compare(panel.policyText,"Automatic comparison")
            compare(panel.statusText,"Running")
            compare(panel.originText,"Previous report · Run 7 · Cancelled")
            tryCompare(item("prbsComparedBits"),"text","9007199254740993")
            compare(item("prbsBer").text,"0")
            compare(item("prbsRecoveryScope").text,"All generated source bits.")
            compare(item("verificationWordErrors").chart.points[0].label,"7")
            compare(item("verificationWordErrors").chart.points[0].fraction,0)
            verify(!item("verificationApply").visible)
            navigation.target = popup
            item("upstreamDetailFecInspect").forceActiveFocus(); keyClick(Qt.Key_Space)
            tryCompare(navigation,"count",1)
            tryCompare(popup,"visible",false)
        }
        function test_downstream_policy_empty_result_and_current_diagnostics() {
            popup = ds.createObject(host,{runState:{busy:false,verified:false,result:null}})
            verify(popup.openChecked()); tryCompare(popup,"opened",true)
            verify(!findChild(popup.footer, "prbsReportDetails").enabled)
            compare(item("prbsComparedBits").text,"—"); compare(item("prbsBer").text,"Unavailable")
            mouseClick(item("verificationApply")); compare(fixtureApi.enables,1)
            popup.runState = {busy:false,verified:true,result:{status:"cancelled"},result_token:"r1"}
            const panel = item("recoveredDataPanel")
            compare(panel.policyText,"Comparison enabled"); compare(item("verificationApply").visible,false)
            tryCompare(item("prbsComparedBits"),"text","9007199254740993")
            compare(item("verificationStatus").text,"Cancelled · Partial Result")
            popup.runState = {busy:true,paused:true,verified:true,result:null,result_token:"r1"}
            compare(item("verificationStatus").text,"Paused")
            tryCompare(item("prbsBer"),"text","Unavailable")
            verify(!item("verificationFecOpen").enabled)
        }

        function test_details_are_separate_and_follow_the_visible_report_data() {
            return [{tag:"downstream",downstream:true}, {tag:"upstream",downstream:false}]
        }

        function test_details_are_separate_and_follow_the_visible_report(data) {
            const exact = "9007199254740993"
            const snapshot = sample()
            snapshot.rows.push({label:"Compared source bits", value:exact})
            fixtureApi.snapshot = snapshot
            popup = data.downstream
                ? ds.createObject(host, {runState:{busy:false, verified:true, result:{status:"complete"}, result_token:"1"}})
                : us.createObject(host)
            verify(popup.openChecked())
            tryCompare(popup, "opened", true)
            const action = findChild(popup.footer, "prbsReportDetails")
            const details = popup.detailsPopup
            const rows = findChild(details.contentItem, "prbsReportRows")
            verify(action.enabled)
            compare(findChild(popup.contentItem, "prbsReportRows"), null)
            compare(rows.count, 0)
            action.forceActiveFocus()
            keyClick(Qt.Key_Space)
            tryCompare(details, "opened", true)
            compare(rows.count, 2)
            tryVerify(() => details.contentItem.availableHeight >= rows.itemAt(0).height && rows.itemAt(0).height > 0)
            verify(details.width <= popup.width && details.height <= popup.height)
            compare(rows.itemAt(0).parameter, "Full reference recovery")
            compare(rows.itemAt(1).editor.text, exact)
            keyClick(Qt.Key_Escape)
            tryCompare(details, "visible", false)
            verify(popup.opened)
            compare(rows.count, 0)
            mouseClick(action)
            tryCompare(details, "opened", true)
            popup.close()
            tryCompare(details, "visible", false)
            verify(popup.openChecked())
            tryCompare(popup, "opened", true)
            mouseClick(action)
            tryCompare(details, "opened", true)
            if (data.downstream) {
                popup.runState = {busy:true, verified:true, result:null}
            } else {
                fixtureApi.snapshot = {}
            }
            tryCompare(details, "visible", false)
            verify(!action.enabled)
            verify(popup.opened)
            popup.close()
            tryCompare(details, "visible", false)
            tryCompare(budget, "open", 0)
        }
    }
}
