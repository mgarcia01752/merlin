/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "../../qml/shell/directions"
import "../../qml/shared/theme"
import "../fixtures"

Item {
    id: window
    width: 1240
    height: 300
    // Independent logical fixture limits, distinct from production desktop policy.
    readonly property int fixtureLogicalBytes: 100000
    readonly property int fixtureEntries: 10000
    readonly property int fixtureViews: 16
    readonly property int fixtureOpenViews: 4
    PresentationBudget {
        id: budget
        // Independent capacity for these small routing/text fixtures, not desktop policy.
        maximumBytes: window.fixtureLogicalBytes
        maximumEntries: window.fixtureEntries
        maximumViews: window.fixtureViews
        maximumOpen: window.fixtureOpenViews
    }
    Theme { id: fixtureTheme; presentationBackendFactory: budget.createAdapter }
    QtObject {
        id: metadata
        property string selected: "downstream"
        property string downstreamIdentity: "downstream/18446744073709551614/9007199254740993"
        property string upstreamIdentity: "upstream/18446744073709551613/9007199254740995"
        function state() {
            return JSON.stringify({selectedDirection:selected,downstreamIdentity:downstreamIdentity,
                upstreamIdentity:upstreamIdentity,downstreamDirty:false,upstreamDirty:false,
                executionDirection:downstream.busy ? "downstream" : upstream.busy ? "upstream" : null,
                executionStatus:"",applicationBusy:downstream.busy || upstream.busy})
        }
        function select(direction) { selected=direction; return true }
        function accepts(direction, identity) {
            return direction === selected && identity === (direction === "downstream"
                ? downstreamIdentity : upstreamIdentity)
        }
    }
    Component {
        id: engineComponent
        QtObject {
            property bool busy: false
            property bool paused: false
            property bool canStart: true
            property string startError: ""
            property string asynchronousError: ""
            property string designerAdmissionError: ""
            property string designerSaveError: ""
            property bool preparing: false
            property bool voidControls: false
            property string reason: ""
            property string resultToken: "original"
            property var timing: null
            property bool finishImmediately: false
            property var calls: []
            function state() { return poll() }
            function poll() { return JSON.stringify({configured:true,preparing:preparing,busy:busy,
                can_start:canStart && !busy,has_result:false,result:null,error:asynchronousError,progress:null,
                reason:reason,result_token:resultToken,timing:timing}) }
            function start() {
                calls=calls.concat(["start"])
                reason=startError
                if (!startError) {
                    busy=!finishImmediately
                    resultToken="new run"
                    timing={completed:true}
                }
                // ClosedLoop Start/Stop/Pause return void; UpstreamSession returns text.
                if (!voidControls) return startError
            }
            function preview_rxmer_design(request) {
                preparing = !designerAdmissionError
                return designerAdmissionError
            }
            function save_rxmer_design(name) { return designerSaveError }
            function pause() { calls=calls.concat(["pause"]); paused=!paused; return "" }
            function stop() { calls=calls.concat(["stop"]); busy=false; return "" }
        }
    }
    property var downstream: null
    property var upstream: null
    QtObject {
        id: downstreamFixture
        property var runState: ({})
        property string progressText: ""
        property string lifecycleText: ""
        property bool hasProject: true
        property bool allBlocksComplete: true
        property bool loadingProject: false
        property int configured: 0
        property int polled: 0
        function configureProject() { configured+=1 }
        function pollRun() { polled+=1 }
    }
    QtObject {
        id: upstreamFixture
        property string openedSection: ""
        function openConfigurationEditor(section) { openedSection=section }
        function openConfigurationWorkspace(section) { openedSection=section }
    }
    Component {
        id: hostFactory
        DirectionShellHost {
            theme: fixtureTheme
            backend: metadata
            downstreamBackend: window.downstream
            upstreamBackend: window.upstream
            downstreamView: downstreamFixture
            upstreamView: upstreamFixture
        }
    }
    Component {
        id: controlsFactory
        DirectionRunControls {
            theme: fixtureTheme
            direction: "downstream"
            identity: metadata.downstreamIdentity
            canConfigure: true
            canStart: true
            busy: true
            status: "Accepted downstream status"
            property var requests: []
            property var helpRequests: []
            property var requestedIuc: null
            onTransmitIucRequested: function(iuc, identity) { requestedIuc = [iuc, identity] }
            onActionRequested: function(action, direction, identity) {
                requests=requests.concat([{action:action,direction:direction,identity:identity}])
            }
            onHelpRequested: function(code, direction, identity) {
                helpRequests=helpRequests.concat([{code:code,direction:direction,identity:identity}])
            }
        }
    }
    TestCase {
        id: cases
        name: "DirectionShellHost"
        when: windowShown
        function test_transmit_iuc_follows_admitted_selection_and_keyboard() {
            const advertised = [{iuc: 9, label: "IUC 9 · 2048-QAM", available: true},
                {iuc: 13, label: "IUC 13 · 16-QAM", available: true}]
            const controls = createTemporaryObject(controlsFactory, window, {
                direction: "upstream", identity: metadata.upstreamIdentity, busy: false,
                width: 960, canSelectIuc: true,
                transmitIuc: {choices: advertised, selected: 9, editable: true}
            })
            const selector = findChild(controls, "upstreamTransmitIuc")
            tryCompare(selector, "enabled", true)
            compare(selector.displayText, advertised[0].label)
            selector.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Down)
            compare(controls.requestedIuc, [13, metadata.upstreamIdentity])
            compare(selector.displayText, advertised[0].label)
            controls.transmitIuc = {choices: advertised, selected: 13, editable: true}
            tryCompare(selector, "currentIndex", 1)
            compare(selector.displayText, advertised[1].label)
            controls.busy = true
            tryCompare(selector, "enabled", false)
            controls.busy = false
            controls.transmitIuc = {choices: advertised, selected: 13, editable: false}
            compare(selector.enabled, false)
            controls.direction = "downstream"
            compare(selector.visible, false)
        }
        function init() {
            compare(budget.bytes,0)
            compare(budget.entries,0)
            compare(budget.views,0)
            budget.maximumBytes=window.fixtureLogicalBytes
            metadata.selected="downstream"
            metadata.downstreamIdentity="downstream/18446744073709551614/9007199254740993"
            downstream=createTemporaryObject(engineComponent,window)
            downstream.voidControls=true
            upstream=createTemporaryObject(engineComponent,window)
            downstreamFixture.hasProject=true
            downstreamFixture.allBlocksComplete=true
            downstreamFixture.loadingProject=false
            downstreamFixture.configured=0
            upstreamFixture.openedSection=""
        }
        function host() {
            const result=createTemporaryObject(hostFactory,window)
            verify(result!==null)
            return result
        }
        function test_only_current_selected_origin_reaches_its_native_owner() {
            const value=host()
            verify(value.runAction("configure","downstream",metadata.downstreamIdentity))
            compare(downstreamFixture.configured,1)
            verify(value.selectDirection("upstream"))
            verify(!value.runAction("start","downstream",metadata.downstreamIdentity))
            compare(downstream.calls.length,0)
            verify(value.runAction("configure","upstream",metadata.upstreamIdentity))
            compare(upstreamFixture.openedSection,"overview")
            verify(value.runAction("start","upstream",metadata.upstreamIdentity))
            compare(upstream.calls,["start"])
            verify(value.runAction("pause","upstream",metadata.upstreamIdentity))
            verify(value.runAction("stop","upstream",metadata.upstreamIdentity))
            compare(upstream.calls,["start","pause","stop"])
            compare(downstream.calls.length,0)
        }
        function test_stale_key_and_downstream_readiness_never_dispatch() {
            const value=host()
            const old=metadata.downstreamIdentity
            metadata.downstreamIdentity=old+"/changed"
            verify(!value.runAction("start","downstream",old))
            compare(downstream.calls.length,0)
            verify(value.poll())
            downstreamFixture.allBlocksComplete=false
            verify(!value.runAction("start","downstream",metadata.downstreamIdentity))
            compare(downstream.calls.length,0)
            downstreamFixture.allBlocksComplete=true
            verify(value.runAction("start","downstream",metadata.downstreamIdentity))
            compare(downstream.calls,["start"])
        }
        function test_rejected_selection_preserves_native_and_visible_context() {
            const value=host()
            const old=value.presentation
            budget.maximumBytes=budget.bytes
            verify(!value.selectDirection("upstream"))
            compare(value.presentation,old)
            compare(value.presentation.selectedDirection,"downstream")
            compare(metadata.selected,"downstream")
            verify(fixtureTheme.presentationAdmissionRejected)
        }
        function test_native_success_and_controls_survive_optional_detail_rejection() {
            const value=host()
            budget.maximumBytes=budget.bytes
            verify(value.runAction("start","downstream",metadata.downstreamIdentity))
            compare(downstream.calls,["start"])
            verify(value.presentationRejected)
            verify(value.presentation.applicationBusy)
            verify(value.runAction("pause","downstream",metadata.downstreamIdentity))
            verify(value.runAction("stop","downstream",metadata.downstreamIdentity))
            compare(downstream.calls,["start","pause","stop"])
        }
        function test_original_capture_alias_survives_poll_but_changes_with_source_viewport_or_error() {
            const value=host()
            const capture={family:"rxmer",view:{metadata_rows:[{label:"Original binary SHA-256",value:"source-one"}],
                page:{summary:"Records 1–64 of 400",next_first:64},error:"",
                plot:{start:0,count:400,total:400,maximum_count:4096,points:[]}}}
            verify(value.adopt(value.candidate(JSON.parse(metadata.state()),{capture_view:capture},"",false)))
            const same=JSON.parse(JSON.stringify(capture))
            verify(value.candidate(JSON.parse(metadata.state()),{capture_view:same},"",false).upstreamState.capture_view===capture,
                "Unchanged native polling must retain the parent plot alias and hovered readout.")
            for (const change of ["source","viewport","error"]) {
                const changed=JSON.parse(JSON.stringify(capture))
                if (change==="source") {changed.view.metadata_rows[0].value="source-two"}
                else if (change==="viewport") {changed.view.plot.start=64;changed.view.plot.count=100}
                else {changed.view.error="Original new diagnostic"}
                verify(value.candidate(JSON.parse(metadata.state()),{capture_view:changed},"",false).upstreamState.capture_view===changed)
            }
        }

        function test_native_error_is_not_reported_as_success() {
            const value=host()
            downstream.startError="Original native admission error"
            verify(!value.runAction("start","downstream",metadata.downstreamIdentity))
            compare(value.presentation.feedbackMessage,"Original native admission error")
            verify(value.presentation.feedbackIsError)
        }
        function test_downstream_worker_failure_keeps_operational_status_on_frame() {
            const value = host()
            const errors = []
            value.errorReported.connect(message => errors.push(message))
            const failure = "Simulated worker failure"
            downstreamFixture.lifecycleText = "Downstream simulation stopped"
            downstreamFixture.progressText = failure
            downstreamFixture.runState = {run_error:failure}
            compare(value.downstreamStatus, "Downstream simulation stopped")
            compare(errors, [failure])
            downstreamFixture.runState = {run_error:failure}
            compare(errors.length, 1)
            downstreamFixture.progressText = "Previous run completed"
            verify(value.downstreamStatus !== downstreamFixture.progressText)
            compare(value.downstreamStatus, downstreamFixture.lifecycleText)
            downstreamFixture.runState = {run_error:""}
            downstreamFixture.progressText = ""
        }

        function test_run_footer_updates_live_counters_and_releases_them_at_terminal() {
            const controls = createTemporaryObject(controlsFactory, window, {direction:"upstream", identity:"generation-1"})
            verify(controls)
            const label = findChild(controls,"directionRunProgress")
            const clock = findChild(controls,"directionRunElapsed")
            controls.busy = true
            controls.status = "Upstream running"
            controls.liveProgress = "Grants: 1 · Emitted samples: 123 · Compared bits: 8"
            controls.elapsed = "Elapsed 00:00:01"
            tryCompare(label,"text",controls.status+" · "+controls.liveProgress)
            tryCompare(clock,"text",controls.elapsed)
            controls.liveProgress = "Grants: 2 · Emitted samples: 246 · Compared bits: 16"
            tryCompare(label,"text",controls.status+" · "+controls.liveProgress)
            controls.status = "Upstream paused"
            tryCompare(label,"text",controls.status+" · "+controls.liveProgress)
            budget.maximumBytes = budget.bytes
            controls.busy = false
            controls.status = "Upstream completed"
            tryCompare(controls.presentationCoverage,"rejected",true)
            compare(label.text,"")
            compare(clock.visible,false)
            budget.maximumBytes = window.fixtureLogicalBytes
            controls.retryRejectedText()
            tryCompare(label,"text",controls.status)
            tryCompare(clock,"visible",false)
        }

        function test_upstream_error_reports_once_and_preserves_run_status() {
            const value = host()
            const errors = []
            value.errorReported.connect(message => errors.push(message))
            upstream.asynchronousError = "Actual resource rejection"
            verify(value.poll())
            compare(errors, ["Actual resource rejection"])
            compare(value.presentation.display.upstreamStatus, "Upstream ready")
            verify(value.poll())
            compare(errors.length, 1)
            // The submitted payload editor owns its own error notification.
            value.upstreamExecutionPending = true
            upstream.asynchronousError = "Pending payload rejection"
            verify(value.poll())
            value.upstreamExecutionPending = false
            verify(value.poll())
            compare(errors.length, 1)
            upstream.asynchronousError = ""
        }

        function test_designer_live_validation_is_local_and_explicit_action_errors_remain_modal() {
            const value = host(), errors = []
            value.errorReported.connect(message => errors.push(message))
            upstream.designerAdmissionError = "Incomplete live input"
            compare(value.previewRxmerDesign("first"),upstream.designerAdmissionError)
            compare(errors.length,0)
            upstream.designerAdmissionError = ""
            compare(value.previewRxmerDesign("second"),"")
            verify(value.liveDesignerCalculationPending)
            upstream.asynchronousError = "Separate error before Designer completion"
            verify(value.poll())
            compare(errors,[upstream.asynchronousError])
            errors.pop()
            upstream.asynchronousError = "Native Designer validation failed"
            upstream.preparing = false
            verify(value.poll())
            compare(value.upstreamState.error,upstream.asynchronousError)
            compare(errors.length,0)
            verify(!value.liveDesignerCalculationPending)
            upstream.designerSaveError = "Save failed"
            verify(!value.saveRxmerDesign("bundle"))
            compare(errors,[upstream.designerSaveError])
            upstream.asynchronousError = "Independent worker failed"
            verify(value.poll())
            compare(errors,[upstream.designerSaveError,upstream.asynchronousError])
        }
        function test_void_downstream_start_can_complete_before_its_first_poll() {
            const value=host()
            downstream.finishImmediately=true
            verify(value.runAction("start","downstream",metadata.downstreamIdentity))
            compare(downstream.busy,false)
            compare(downstream.resultToken,"new run")
            compare(value.presentation.feedbackMessage,"")
        }
        function test_absent_identity_and_optional_diagnostic_admit_without_enabling_actions() {
            fixtureTheme.presentationAdmissionRejected = false
            const controls = createTemporaryObject(controlsFactory, window,
                {identity: undefined, diagnostic: undefined})
            verify(controls !== null)
            tryVerify(() => controls.presentationCoverage.value !== null)
            compare(controls.presentationCoverage.value.identity, null)
            compare(controls.presentationCoverage.value.diagnostic, null)
            verify(!controls.contextCurrent)
            verify(!findChild(controls, "directionStart").enabled)
            verify(!fixtureTheme.presentationAdmissionRejected)
            controls.identity = metadata.downstreamIdentity
            tryCompare(controls, "contextCurrent", true)
            verify(findChild(controls, "directionStart").enabled)
            verify(!fixtureTheme.presentationAdmissionRejected)
        }
        function test_controls_keep_live_stop_but_reject_a_new_context_under_pressure() {
            const controls=createTemporaryObject(controlsFactory,window)
            verify(controls!==null)
            controls.liveProgress = "Symbols: 12"
            controls.elapsed = "Elapsed 00:00:03"
            tryCompare(controls,"contextCurrent",true)
            const clock = findChild(controls,"directionRunElapsed")
            tryCompare(clock,"text",controls.elapsed)
            const stop=findChild(controls,"directionStop")
            const start=findChild(controls,"directionStart")
            const original=controls.presentationCoverage.value
            budget.maximumBytes=budget.bytes
            controls.status="A rejected optional status replacement"
            tryCompare(controls.presentationCoverage,"rejected",true)
            compare(controls.presentationCoverage.value,original)
            compare(stop.enabled,true)
            compare(start.enabled,false)
            budget.maximumBytes=window.fixtureLogicalBytes
            controls.retryRejectedText()
            tryCompare(controls.presentationCoverage,"rejected",false)
            compare(stop.enabled,true)
            compare(start.enabled,true)
            budget.maximumBytes=budget.bytes
            controls.direction="upstream"
            controls.identity=metadata.upstreamIdentity
            tryCompare(controls,"contextCurrent",false)
            compare(findChild(controls,"directionRunProgress").text,"")
            compare(clock.visible,false)
            compare(stop.enabled,false)
            compare(start.enabled,false)
            compare(controls.requests.length,0)
        }
        function test_admitted_contextual_status_keeps_keyboard_help_and_activity() {
            const controls=createTemporaryObject(controlsFactory,window)
            verify(controls!==null)
            controls.diagnostic={code:"fixture.help",tooltip:"Original bounded diagnostic"}
            controls.activityTooltip="Original progress age"
            const progress=findChild(controls,"directionRunProgress")
            tryCompare(progress,"hasHelp",true)
            progress.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_F1)
            compare(controls.helpRequests,[{code:"fixture.help",direction:"downstream",
                identity:metadata.downstreamIdentity}])
            controls.diagnostic=null
            tryCompare(progress,"hasHelp",false)
            compare(progress.activityTooltip,"Original progress age")
        }
    }
}
