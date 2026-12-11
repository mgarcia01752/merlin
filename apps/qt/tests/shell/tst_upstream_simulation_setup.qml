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
    id: scene
    width: 960
    height: 640
    PresentationBudget { id: budget; maximumBytes: 200000; maximumEntries: 10000; maximumViews: 20; maximumOpen: 4 }
    Theme { id: colors; presentationBackendFactory: budget.createAdapter }
    readonly property var choices: [{iuc:9,label:"IUC 9 · 2048-QAM",available:true},
        {iuc:13,label:"IUC 13 · 16-QAM",available:true}]
    QtObject {
        id: api
        property var policy: ({mode:"payload",requested_bits:"8388608"})
        property var request: null
        property var reply: ({pending:false})
        property string immediateError: ""
        function execution_status() { return JSON.stringify(Object.assign({policy:policy,plans:[]},reply)) }
        function execution_control(entry, apply) { return JSON.stringify({pending:true}) }
        function checked_simulation_setup(mask, shared, entry, apply, identity) {
            request = {mask:mask,shared:shared,entry:JSON.parse(entry),apply:apply,origin:identity}
            return immediateError
        }
        function simulation_setup_status() { return JSON.stringify(reply) }
        function execution_setup(entry,apply) {
            request = {entry:JSON.parse(entry),apply:apply}
            return JSON.stringify(immediateError ? {error:immediateError} : {pending:true})
        }
        function cancel_execution_setup() { reply = {pending:false} }
        function cancel_simulation_setup() { reply = {pending:false} }
    }
    UpstreamSimulationSetup {
        id: popup
        theme: colors
        backend: api
        state: ({})
        identity: "upstream/3/0"
        applicationBusy: false
    }
    SignalSpy { id: errors; target: popup; signalName: "errorReported" }
    TestCase {
        name: "UpstreamSimulationSetup"
        when: windowShown
        function configured() {
            return {configured:true,project:{has_workbench:true},
                transmit_iuc:{selected:9,editable:true,choices:scene.choices}}
        }
        function init() {
            popup.direction = "upstream"
            popup.state = configured()
            popup.applicationBusy = false
            popup.identity = "upstream/3/0"
            api.request = null
            api.immediateError = ""
            api.reply = {pending:false}
            errors.clear()
        }
        function cleanup() {
            popup.close()
            tryCompare(popup,"visible",false)
        }
        function openSetup() {
            verify(popup.openSetup())
            tryCompare(popup,"opened",true)
        }
        function test_direct_progress_without_opening_setup() {
            verify(!popup.visible)
            popup.editor.openAcceptedDetails()
            tryCompare(popup.editor.detailsPopup, "opened", true)
            compare(popup.editor.detailsPopup.parent, popup.parent)
            popup.editor.detailsPopup.close()
            tryCompare(popup.editor.detailsPopup, "visible", false)
        }
        function test_empty_start_and_explicit_blank_workbench() {
            popup.state = {configured:false,project:{has_workbench:false}}
            verify(!popup.openSetup())
            popup.state = {configured:false,project:{has_workbench:true}}
            openSetup()
            verify(popup.readOnly)
            verify(!findChild(popup.footer,"simulationApply").enabled)
        }
        function test_keyboard_preview_cancel_reopen_and_apply() {
            openSetup()
            const fields = popup.editor
            const iuc = findChild(popup.contentItem,"upstreamTransmitIuc")
            compare(fields.amountInput.text,"1")
            compare(fields.unitField.currentText,"MiB")
            compare(popup.checkedMask, (1 << 9) | (1 << 13))
            verify(fields.amountInput.visible && fields.unitField.visible && fields.modeField.visible)
            findChild(iuc, "transmitIuc9").forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            compare(popup.checkedMask, 1 << 13)
            compare(api.request,null)
            fields.amountInput.text = "2"
            fields.edit()
            api.reply = {pending:true}
            mouseClick(findChild(popup.footer,"simulationPreview"))
            compare(api.request,{mask:1 << 13,shared:false,entry:{mode:"payload",value:"2",unit:"mib"},apply:false,origin:popup.identity})
            verify(popup.pending)
            api.reply = {pending:false,plan:{grants:12,frames:12,symbols:24,codewords:30,capacity_bits:"17000000",duration_ns:"3000"}}
            popup.pollSetup()
            compare(popup.draftPlan.grants,12)
            mouseClick(findChild(popup.footer,"simulationSetupCancel"))
            tryCompare(popup,"visible",false)
            openSetup()
            compare(popup.checkedMask, (1 << 9) | (1 << 13))
            compare(fields.amountInput.text,"1")
            compare(popup.draftPlan,null)
            fields.modeField.currentIndex = 0
            fields.edit()
            api.reply = {applied:true,pending:false}
            mouseClick(findChild(popup.footer,"simulationApply"))
            tryCompare(popup,"visible",false)
            compare(api.request,{mask:(1 << 9) | (1 << 13),shared:false,entry:{mode:"allocation"},apply:true,origin:popup.identity})
        }
        function test_shared_total_preview_and_empty_selection() {
            openSetup()
            const scope = findChild(popup.contentItem, "payloadScope")
            scope.currentIndex = 1
            scope.activated(1)
            api.reply = {pending:true}
            mouseClick(findChild(popup.footer, "simulationPreview"))
            verify(api.request.shared)
            const plan = {grants:1,frames:2,symbols:12,codewords:1,capacity_bits:"128",duration_ns:"24"}
            api.reply = {pending:false,iuc_plans:[Object.assign({iuc:9}, plan), Object.assign({iuc:13}, plan)]}
            popup.pollSetup()
            const selector = findChild(popup.contentItem, "setupPreviewProfile")
            verify(selector.visible)
            compare(popup.draftPlan.iuc, 9)
            selector.currentIndex = 1
            compare(popup.draftPlan.iuc, 13)
            for (const id of [9, 13]) {
                const box = findChild(popup.contentItem, "transmitIuc" + id)
                tryVerify(() => box.visible && box.enabled && box.height > 0)
                waitForRendering(box)
                mouseClick(box, box.indicator.x + box.indicator.width / 2, box.height / 2)
                tryCompare(box, "checked", false)
            }
            compare(popup.checkedMask, 0)
            verify(!findChild(popup.footer, "simulationApply").enabled)
            verify(!findChild(popup.footer, "simulationPreview").enabled)
        }
        function test_downstream_grid_preview_cancel_apply_and_locked_inspection() {
            popup.direction = "downstream"
            popup.identity = "downstream/5/0"
            popup.state = {configured:true,project:{has_workbench:true}}
            openSetup()
            verify(!findChild(popup.contentItem,"upstreamTransmitIuc").visible)
            const fields = popup.editor
            compare(fields.unitField.currentText,"MiB")
            fields.amountInput.text = "1500"
            fields.unitField.currentIndex = 1
            fields.edit()
            api.reply = {pending:true}
            mouseClick(findChild(popup.footer,"simulationPreview"))
            compare(api.request,{entry:{mode:"payload",value:"1500",unit:"bytes"},apply:false})
            api.reply = {pending:false,draft_plans:[{profile_id:"4",symbols:"2",codewords:"1",capacity_bits:"14232",duration_ns:"48000"}]}
            popup.pollSetup()
            compare(popup.draftPlan.profile_id,"4")
            mouseClick(findChild(popup.footer,"simulationSetupCancel"))
            tryCompare(popup,"visible",false)
            openSetup()
            compare(fields.amountInput.text,"1")
            compare(popup.draftPlan,null)
            fields.modeField.currentIndex=0
            fields.edit()
            api.reply={pending:true}
            mouseClick(findChild(popup.footer,"simulationApply"))
            compare(api.request,{entry:{mode:"allocation"},apply:true})
            api.reply={pending:false,setup_applied:true,policy:{mode:"allocation"}}
            popup.pollSetup()
            tryCompare(popup,"visible",false)
            popup.applicationBusy=true
            openSetup()
            verify(popup.readOnly)
            verify(!fields.modeField.enabled)
        }
        function test_busy_and_paused_inspection_and_inflight_rejection() {
            openSetup()
            api.immediateError = "Rejected by native admission."
            popup.submit(true)
            compare(errors.count,1)
            verify(popup.visible)
            popup.applicationBusy = true
            verify(popup.readOnly)
            verify(!popup.editor.amountInput.enabled)
            verify(!findChild(popup.contentItem,"upstreamTransmitIuc").enabled)
            verify(!findChild(popup.footer,"simulationPreview").enabled)
            popup.state = Object.assign(configured(), {busy:true,progress:{status:"Paused"}})
            compare(popup.editor.amountInput.text,"1")
            compare(popup.acceptedSummary(),"IUC 9, IUC 13 · 1 MiB per IUC")
        }
    }
}
