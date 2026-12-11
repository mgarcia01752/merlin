/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "../fixtures"
import "../../qml/shared/theme"
import "../../qml/upstream"

// Native-shaped presentation fixtures only; actual science is exercised in Rust.
Pane {
    id: window
    width: 1280
    height: 780
    visible: true
    readonly property int fixtureBytes: 8 * 1024 * 1024
    readonly property int fixtureEntries: 100000
    readonly property int fixtureTextCharacters: 128
    readonly property int fixtureRequestCharacters: 4096
    PresentationBudget {id:budget;maximumBytes:window.fixtureBytes;maximumEntries:window.fixtureEntries;maximumViews:8;maximumOpen:1}
    Theme {id:fixtureTheme;presentationBackendFactory:budget.createAdapter}
    ThemePalette {targetControl:window;theme:fixtureTheme}
    QtObject {
        id:fixtureHost
        property var draftState: ({})
        property var upstreamState: ({})
        property string submitted: ""
        property int previewRequests: 0
        property bool delayPreview: false
        property string admissionError: ""
        property bool presentationRejected: false
        property string savedName: ""
        property string savedRequest: ""
        property string appliedToken: ""
        property string appliedRequest: ""
        property var plotted: null
        property int cancellations: 0
        function previewRxmerDesign(request) {
            previewRequests++
            submitted = request
            if (admissionError) return admissionError
            if (delayPreview) {
                upstreamState = Object.assign({},upstreamState,{preparing:true,busy:true,error:""})
            } else {
                completeDesign(request)
            }
            return ""
        }
        function completeDesign(request, error = "") {
            if (error) {
                upstreamState = Object.assign({},upstreamState,{preparing:false,busy:false,error:error})
                return
            }
            const plot = {fixtureRequest:request,points:[{x:0,y:0.5,minimum_y:0.5,gap:false,record:0,physical_carrier:128,rxmer_db:35}],comparison:[],bands:[],x_ticks:[],y_ticks:[],start:0,count:8,total:8,maximum_count:4096}
            upstreamState = {preparing:false,busy:false,application_busy:false,error:"",rxmer_designer_view:{family:"rxmer",view:{request:request,plot:plot}}}
        }
        function plotRxmerDesign(first,count) { plotted={first:first,count:count};return true }
        function saveRxmerDesign(name) {
            savedName = name
            savedRequest = upstreamState.rxmer_designer_view.view.request
            return true
        }
        function applyDraft(section,token,values) {
            appliedToken = token
            appliedRequest = values["field/0"]
            return true
        }
        function cancelRxmerDesign() { cancellations++ }
        function cancelDraft(token) { return true }
    }
    Component {id:factory;UpstreamRxmerDesignerDialog {theme:fixtureTheme;host:fixtureHost}}
    TestCase {
        id:tests
        name:"UpstreamRxmerDesignerPresentation"
        when:windowShown
        property var popup: null

        function initial() {
            const request = {format:"merlin.upstream.synthetic-rxmer-request",schema_version:1,
                capture_time_epoch_seconds:1700000000,if_index:102,ccap_id:"synthetic-cmts.fixture.invalid",
                rpd_id:[0,0,0,0,0,0],rpd_port:0,cm_mac:[2,0,0,0,0,1],number_of_averages:1,pre_eq_enabled:true,
                subcarrier_zero_hz:0,first_active_subcarrier:128,subcarrier_spacing_khz:25,
                values:{kind:"flat",mer_db:35,count:8,missing_subcarriers:[130]},range_policy:"reject"}
            return {section:"rxmerDesigner",token:"upstream-draft/fixture",can_apply:true,outcome:"editing",error:"",
                values:{"field/0":JSON.stringify({format:"merlin.upstream.rxmer-design",schema_version:1,request:request,recipe:{}})},
                options:{loading_overlay:{selected:5, profiles:[{id:5,bins:"ii"},{id:13,bins:"gg"}], categories:{i:{bits:8,label:"256-QAM"},g:{bits:6,label:"64-QAM"}}},carrier_spacings_khz:[25,50],designer_limits:{scalar_characters:window.fixtureTextCharacters,
                    metadata_characters:window.fixtureTextCharacters,maximum_value_edits:2,request_bytes:window.fixtureRequestCharacters,
                    maximum_random_standard_deviation_db:2,maximum_absolute_tilt_db:10,
                    maximum_ripple_peak_to_peak_db:9,maximum_notch_depth_db:15,maximum_frequency_hz:4294967295,
                    output_name_characters:window.fixtureTextCharacters}}}
        }
        function init() {
            fixtureHost.draftState = initial()
            fixtureHost.upstreamState = {preparing:false,busy:false,application_busy:false,error:""}
            fixtureHost.submitted = "";fixtureHost.appliedToken = "";fixtureHost.appliedRequest = "";fixtureHost.cancellations = 0
            fixtureHost.plotted = null
            fixtureHost.savedName = "";fixtureHost.savedRequest = ""
            fixtureHost.previewRequests = 0
            fixtureHost.delayPreview = false
            fixtureHost.admissionError = ""
            fixtureHost.presentationRejected = false
            window.width = 1280;window.height = 780
            budget.maximumBytes = window.fixtureBytes
            popup = factory.createObject(window)
            verify(popup !== null)
            verify(popup.openChecked())
            tryCompare(popup,"opened",true)
            verify(popup.fieldsAdmitted)
            verify(popup.currentRequest.length > 0)
            tryVerify(() => popup.previewCurrent)
            fixtureHost.previewRequests = 0 // Count edits after the initial materialization.
        }
        function cleanup() {
            budget.maximumBytes = window.fixtureBytes
            if (popup) {popup.close();popup.destroy();popup = null}
            tryCompare(budget,"bytes",0)
            tryCompare(budget,"open",0)
        }
        function control(name) { const item=findChild(popup,name);verify(item !== null,name);return item }
        function typeText(text) { for (const character of text) { keyClick(character.charCodeAt(0)) } }

        function test_overlay_visibility_preserves_source_and_draft() {
            const controls = control("loadingOverlayControls")
            const original = popup.currentRequest
            verify(controls.selected(5))
            verify(!controls.selected(13))
            controls.toggle(13, true)
            verify(controls.selected(5) && controls.selected(13))
            compare(popup.currentRequest,original)
            compare(fixtureHost.previewRequests,0)
        }
        function test_physical_cmts_request_and_no_plc_actions() {
            const design = JSON.parse(popup.currentRequest)
            compare(design.request.subcarrier_spacing_khz,25)
            compare(design.request.first_active_subcarrier,128)
            compare(design.request.values.missing_subcarriers[0],130)
            compare(design.request.ccap_id,"synthetic-cmts.fixture.invalid")
            compare(design.request.cm_mac[0],2)
            verify(findChild(popup,"designerZoomPlc") === null)
            verify(control("usDesignerApply").enabled)
            verify(findChild(popup,"usDesignerPreview") === null)
        }
        function test_live_curve_then_apply_uses_exact_token_and_values() {
            verify(fixtureHost.submitted.length > 0)
            compare(popup.preview.request, popup.currentRequest)
            tryVerify(function(){return popup.previewCurrent})
            mouseClick(control("usDesignerFullSpan"))
            compare(fixtureHost.plotted.first,0)
            compare(fixtureHost.plotted.count,0)
            verify(control("usDesignerApply").enabled)
            mouseClick(control("usDesignerApply"))
            compare(fixtureHost.appliedToken,"upstream-draft/fixture")
            compare(fixtureHost.appliedRequest,fixtureHost.submitted)
            popup.receiveControl({token:fixtureHost.appliedToken,outcome:"accepted"})
            tryCompare(popup,"visible",false)
        }
        function test_keyboard_edit_invalidates_old_preview_and_blank_stays_invalid() {
            const level=control("usDesignerFlatDb")
            level.forceActiveFocus();keyClick(Qt.Key_A,Qt.ControlModifier);typeText("36.5")
            verify(!popup.previewCurrent)
            compare(JSON.parse(popup.currentRequest).request.values.mer_db,36.5)
            keyClick(Qt.Key_A,Qt.ControlModifier);keyClick(Qt.Key_Backspace)
            compare(popup.currentRequest,"")
            wait(popup.liveEditDelayMs * 2)
            compare(fixtureHost.previewRequests,0)
            verify(!control("usDesignerSave").enabled)
        }
        function setLevel(value) {
            const level = control("usDesignerFlatDb")
            level.forceActiveFocus()
            keyClick(Qt.Key_A,Qt.ControlModifier)
            if (value.length) typeText(value)
            else keyClick(Qt.Key_Backspace)
        }
        function test_live_edits_coalesce_and_ignore_obsolete_completion() {
            const previous = popup.currentRequest
            fixtureHost.delayPreview = true
            setLevel("36")
            tryCompare(fixtureHost,"previewRequests",1)
            const obsolete = fixtureHost.submitted
            verify(control("usDesignerFlatDb").enabled)
            setLevel("38"); setLevel(""); setLevel("37.5")
            wait(popup.liveEditDelayMs * 2)
            compare(fixtureHost.previewRequests,1)
            verify(!control("usDesignerApply").enabled && !control("usDesignerSave").enabled)
            compare(popup.visiblePlot.fixtureRequest,previous)
            fixtureHost.completeDesign(obsolete)
            tryCompare(fixtureHost,"previewRequests",2)
            compare(JSON.parse(fixtureHost.submitted).request.values.mer_db,37.5)
            compare(popup.visiblePlot.fixtureRequest,previous)
            verify(!popup.previewCurrent)
            fixtureHost.completeDesign(fixtureHost.submitted)
            tryVerify(() => popup.previewCurrent)
            compare(popup.visiblePlot.fixtureRequest,popup.currentRequest)
            verify(control("usDesignerApply").enabled && control("usDesignerSave").enabled)
        }
        function test_save_exports_the_current_live_curve_without_applying_the_draft() {
            setLevel("37.25")
            verify(!control("usDesignerSave").enabled)
            tryVerify(() => popup.previewCurrent)
            const folder = control("usDesignerOutputName")
            folder.forceActiveFocus()
            keyClick(Qt.Key_A,Qt.ControlModifier)
            keyClick(Qt.Key_E)
            compare(folder.text,"e")
            verify(control("usDesignerSave").enabled)
            mouseClick(control("usDesignerSave"))
            compare(fixtureHost.savedName,folder.text)
            compare(fixtureHost.savedRequest,popup.currentRequest)
            compare(JSON.parse(fixtureHost.savedRequest).request.values.mer_db,37.25)
            compare(fixtureHost.appliedRequest,"")
            compare(fixtureHost.previewRequests,1)
        }
        function test_rejected_live_calculation_does_not_retry_or_accept_an_earlier_curve_data() {
            return [{tag:"admission",immediate:true},{tag:"worker",immediate:false}]
        }
        function test_rejected_live_calculation_does_not_retry_or_accept_an_earlier_curve(data) {
            const previous = popup.currentRequest
            const diagnostic = "Rejected by native Designer"
            fixtureHost.delayPreview = !data.immediate
            fixtureHost.admissionError = data.immediate ? diagnostic : ""
            setLevel("36")
            tryCompare(fixtureHost,"previewRequests",1)
            if (!data.immediate) fixtureHost.completeDesign(fixtureHost.submitted,diagnostic)
            tryVerify(() => popup.form.error === diagnostic)
            verify(!control("usDesignerApply").enabled && !control("usDesignerSave").enabled)
            compare(popup.visiblePlot.fixtureRequest,previous)
            wait(popup.liveEditDelayMs * 2)
            compare(fixtureHost.previewRequests,1)
            fixtureHost.delayPreview = false
            fixtureHost.admissionError = ""
            setLevel("37")
            tryVerify(() => popup.previewCurrent)
            compare(popup.form.error,"")
            compare(fixtureHost.previewRequests,2)
        }
        function test_effects_are_serialized_and_do_not_compute_qml_samples() {
            const toggle=control("usDesignerRandom")
            mouseClick(toggle)
            const design=JSON.parse(popup.currentRequest)
            compare(design.recipe.random_variation.seed,41)
            compare(design.request.values.kind,"flat")
            verify(design.request.values.readings_db === undefined)
        }
        // The native owner supplies this geometry and marks only CMTS-derived, initially untouched drafts.
        function reopenCmtsDraft(busy, writable) {
            popup.close(); popup.destroy(); popup = null
            const draft = initial()
            draft.options.initial_grid_from_cmts = true
            draft.can_apply = writable
            draft.options.read_only = !writable
            const design = JSON.parse(draft.values["field/0"])
            design.request.subcarrier_zero_hz = 81800000
            design.request.first_active_subcarrier = 64
            design.request.subcarrier_spacing_khz = 50
            design.request.values.count = 1920
            draft.values["field/0"] = JSON.stringify(design)
            fixtureHost.draftState = draft
            fixtureHost.upstreamState = {preparing:busy,busy:busy}
            popup = factory.createObject(window)
            verify(popup.openChecked()); tryCompare(popup,"opened",true)
            if (!busy) tryVerify(() => popup.previewCurrent)
        }
        function test_cmts_grid_is_read_only_and_effects_remain_editable() {
            compare(fixtureHost.previewRequests,0)
            reopenCmtsDraft(false,false)
            compare(fixtureHost.previewRequests,1)
            compare(fixtureHost.appliedRequest,"")
            verify(!control("usDesignerApply").enabled)
            const projected = JSON.parse(fixtureHost.submitted).request
            compare(projected.subcarrier_zero_hz,81800000)
            compare(projected.first_active_subcarrier,64)
            compare(projected.subcarrier_spacing_khz,50)
            compare(projected.values.count,1920)
            compare(projected.values.missing_subcarriers,[130])
            fixtureHost.upstreamState = Object.assign({},fixtureHost.upstreamState)
            verify(!control("usDesignerSpacing").enabled)
            for (const name of ["usDesignerFirst","usDesignerCount","usDesignerZeroHz","usDesignerMissing","usDesignerCm"]) {
                verify(control(name).readOnly, name)
            }
            const first = control("usDesignerFirst")
            first.forceActiveFocus(); keyClick(Qt.Key_A,Qt.ControlModifier); typeText("129")
            compare(first.text,"64")
            setLevel("38")
            tryVerify(() => popup.previewCurrent)
            const updated = JSON.parse(fixtureHost.submitted).request
            compare(updated.first_active_subcarrier,64)
            compare(updated.values.mer_db,38)
        }
        function test_live_curve_waits_for_idle_and_honors_edits_close_and_token_data() {
            return [{tag:"idle",change:"none",expected:1}, {tag:"closed",change:"close",expected:0},
                    {tag:"edited",change:"edit",expected:1}, {tag:"stale",change:"stale",expected:0}]
        }
        function test_live_curve_waits_for_idle_and_honors_edits_close_and_token(data) {
            reopenCmtsDraft(true,true)
            compare(fixtureHost.previewRequests,0)
            if (data.change === "close") {
                popup.close(); tryCompare(popup,"visible",false)
            } else if (data.change === "edit") {
                setLevel("39")
            } else if (data.change === "stale") {
                fixtureHost.draftState = Object.assign({}, fixtureHost.draftState, {outcome:"stale"})
            }
            fixtureHost.upstreamState = {preparing:false,busy:false}
            if (data.expected) {
                tryCompare(fixtureHost,"previewRequests",data.expected)
                if (data.change === "edit") compare(JSON.parse(fixtureHost.submitted).request.values.mer_db,39)
            } else {
                wait(popup.liveEditDelayMs * 2)
                compare(fixtureHost.previewRequests,0)
            }
        }
        // Two different currently admitted series model the original and a reopened derived source.
        function openLoaded(readings, token, previousView, sourceKind) {
            popup.close(); popup.destroy(); popup = null
            const draft = initial()
            draft.token = token
            draft.options.loaded_rxmer_id = "18446744073709551611"
            const design = JSON.parse(draft.values["field/0"])
            design.recipe = {}
            design.source = {id:draft.options.loaded_rxmer_id,kind:sourceKind || "measured",baseline_sha256:"a".repeat(64)}
            design.request.values = {kind:"samples",readings_db:readings}
            draft.values["field/0"] = JSON.stringify(design)
            fixtureHost.draftState = draft
            fixtureHost.upstreamState = {preparing:false,busy:false,rxmer_designer_view:previousView}
            popup = factory.createObject(window)
            verify(popup.openChecked()); tryCompare(popup,"opened",true)
            if (!fixtureHost.delayPreview) tryVerify(() => popup.previewCurrent)
            return design.request
        }
        function test_loaded_series_edits_keep_original_and_reopen_current_materialization() {
            const baseline = openLoaded([35,null,26.25],"upstream-draft/loaded")
            verify(control("usDesignerApplyScope").text.includes("preserves the original capture"))
            compare(fixtureHost.previewRequests,1)
            compare(JSON.parse(fixtureHost.submitted).request,baseline)
            verify(control("usDesignerLoadedSource").text.includes("18446744073709551611"))
            verify(!control("usDesignerSource").visible)
            verify(!control("usDesignerFlatDb").visible)
            verify(control("usDesignerRandom").enabled)
            verify(!control("usDesignerSpacing").enabled)
            verify(control("usDesignerFirst").readOnly)
            compare(control("usDesignerCount").text,"3")
            verify(control("usDesignerCount").readOnly)
            verify(control("usDesignerZeroHz").readOnly)
            compare(control("usDesignerReadings").text,"")
            verify(control("loadingOverlayControls").imported)
            compare(control("usDesignerEditScope").currentText,"This source")

            const first = control("usDesignerEditFirst"), last = control("usDesignerEditLast")
            verify(first.visible && !control("usDesignerMetadata").checked)
            first.text = "3200000"; last.text = first.text
            control("usDesignerEditDb").text = "32.5"
            control("usDesignerAddEdit").clicked()
            verify(!popup.previewCurrent)
            compare(fixtureHost.previewRequests,1)
            verify(!control("usDesignerApply").enabled)
            tryVerify(() => popup.previewCurrent)
            const edited = JSON.parse(fixtureHost.submitted)
            compare(edited.request,baseline)
            compare(edited.recipe.edits[0].value_db,32.5)
            compare(edited.source,{id:"18446744073709551611",kind:"measured",baseline_sha256:"a".repeat(64)})
            verify(control("usDesignerApply").enabled)
            control("usDesignerApply").clicked()
            compare(fixtureHost.appliedToken,"upstream-draft/loaded")
            compare(fixtureHost.appliedRequest,fixtureHost.submitted)
            const next = openLoaded([32.5,null,26.25],"upstream-draft/reopened")
            compare(fixtureHost.previewRequests,3)
            const fresh = JSON.parse(fixtureHost.submitted)
            compare(fresh.request,next)
            compare(fresh.recipe.edits.length,0)
            compare(fresh.recipe.tilt,null)
        }
        function test_loaded_variation_updates_live_recipe_from_same_baseline() {
            const baseline = openLoaded([35,null,26.25],"upstream-draft/variation")
            mouseClick(control("usDesignerRandom"))
            tryVerify(() => popup.previewCurrent)
            compare(JSON.parse(fixtureHost.submitted).recipe.random_variation.seed,41)
            mouseClick(control("usDesignerDeviationUp"))
            control("usDesignerSeed").forceActiveFocus()
            control("usDesignerSeed").selectAll()
            keyClick(Qt.Key_1); keyClick(Qt.Key_7)
            tryVerify(() => popup.previewCurrent && JSON.parse(fixtureHost.submitted).recipe.random_variation.seed === 17)
            const edited = JSON.parse(fixtureHost.submitted)
            compare(edited.recipe.random_variation.standard_deviation_db,2)
            compare(edited.request,baseline)
            mouseClick(control("usDesignerRandom"))
            tryVerify(() => popup.previewCurrent && JSON.parse(fixtureHost.submitted).recipe.random_variation === null)
            compare(JSON.parse(fixtureHost.submitted).request,baseline)
        }

        function test_loaded_source_waits_for_its_own_preview_before_displaying_a_curve() {
            const previous = {family:"rxmer",view:{request:"previous draft",plot:{points:[{x:0,y:1}]}}}
            fixtureHost.delayPreview = true
            openLoaded([30,null,31],"upstream-draft/loaded",previous)
            verify(!popup.previewCurrent)
            compare(control("usDesignerPlot").viewport.points.length,0)
            verify(!control("usDesignerFullSpan").enabled)
            tryCompare(fixtureHost,"previewRequests",1)
            fixtureHost.completeDesign(fixtureHost.submitted)
            tryVerify(() => popup.previewCurrent)
            compare(control("usDesignerPlot").viewport.points.length,1)
        }
        function test_identical_loaded_request_on_reopen_needs_its_own_admitted_result() {
            const readings = [30,null,31]
            openLoaded(readings,"upstream-draft/original")
            const previousView = fixtureHost.upstreamState.rxmer_designer_view
            fixtureHost.delayPreview = true
            openLoaded(readings,"upstream-draft/new",previousView)
            compare(previousView.view.request,popup.currentRequest)
            verify(!popup.previewCurrent && !popup.visiblePlot)
            tryCompare(fixtureHost,"previewRequests",2)
            fixtureHost.presentationRejected = true
            fixtureHost.completeDesign(fixtureHost.submitted)
            wait(popup.liveEditDelayMs)
            verify(!popup.previewCurrent && !popup.visiblePlot)
            fixtureHost.presentationRejected = false
            tryVerify(() => popup.previewCurrent)
            compare(fixtureHost.previewRequests,2)
        }
        function test_loaded_cancel_preserves_accepted_source() {
            openLoaded([30,null,31],"upstream-draft/loaded",null,"synthetic")
            verify(control("usDesignerApplyScope").text.includes("current playback"))
            control("usDesignerTilt").toggle()
            control("usDesignerTilt").toggled()
            verify(!popup.previewCurrent)
            control("usDesignerCancel").clicked()
            tryCompare(popup,"visible",false)
            compare(fixtureHost.appliedRequest,"")
            compare(fixtureHost.previewRequests,1)
        }
        function test_step_buttons_edit_same_draft_and_respect_published_limits() {
            mouseClick(control("usDesignerRandom"))
            const deviation = control("usDesignerDeviation")
            const increase = control("usDesignerDeviationUp")
            verify(increase.enabled)
            mouseClick(increase)
            compare(JSON.parse(popup.currentRequest).recipe.random_variation.standard_deviation_db, 2)
            verify(!increase.enabled)
            deviation.forceActiveFocus()
            keyClick(Qt.Key_Down)
            compare(deviation.text, "1.5")

            control("usDesignerTilt").toggle()
            control("usDesignerTilt").toggled()
            const direction = control("usDesignerTiltDirection")
            const initialTilt = JSON.parse(popup.currentRequest).recipe.tilt.tilt_db
            verify(direction.enabled)
            direction.clicked()
            compare(JSON.parse(popup.currentRequest).recipe.tilt.tilt_db, -initialTilt)

            control("usDesignerRipple").toggle()
            control("usDesignerRipple").toggled()
            const spacing = control("usDesignerRippleSpacing")
            const originalMhz = Number(spacing.text)
            control("usDesignerRippleSpacingUp").clicked()
            compare(Number(spacing.text), originalMhz + 1)
            compare(JSON.parse(popup.currentRequest).recipe.ripple.spacing.spacing_hz, (originalMhz + 1) * 1000000)
        }
        function test_existing_frequency_recipe_keeps_original_scope_and_precision() {
            popup.close(); popup.destroy(); popup = null
            const draft = initial(), design = JSON.parse(draft.values["field/0"])
            const selected = {mode:"range",first:1,last:1}
            design.recipe = {tilt:{scope:selected,tilt_db:-1.875},
                ripple:{scope:selected,peak_to_peak_db:1.625,spacing:{mode:"frequency",spacing_hz:312500}},
                edits:[{scope:selected,first_hz:3200000,last_hz:3225000,value_db:27.125}]}
            draft.values["field/0"] = JSON.stringify(design)
            fixtureHost.draftState = draft
            popup = factory.createObject(window)
            verify(popup.openChecked()); tryCompare(popup,"opened",true)
            const restored = JSON.parse(popup.currentRequest).recipe
            compare(restored.tilt.tilt_db,-1.875); compare(restored.tilt.scope.mode,"range")
            compare(restored.ripple.spacing.spacing_hz,312500)
            compare(restored.edits.length,1); compare(restored.edits[0].value_db,27.125)
            compare(control("usDesignerEditTable").records[0].scope,"1–1")
        }
        function test_persistent_dialog_created_before_a_draft_restores_effect_presets() {
            popup.close();popup.destroy();popup=null
            fixtureHost.draftState={}
            popup=factory.createObject(window)
            fixtureHost.draftState=initial()
            verify(popup.openChecked())
            tryCompare(popup,"opened",true)
            compare(control("usDesignerSeed").text,"41")
            compare(control("usDesignerDeviation").text,"1.5")
            compare(control("usDesignerNotchDepth").text,"12")
            compare(control("usDesignerOutputName").text,"upstream-rxmer-design")
        }
        function test_rejected_presentation_cannot_apply_an_old_request() {
            budget.maximumBytes = budget.bytes
            const level=control("usDesignerFlatDb")
            level.forceActiveFocus();keyClick(Qt.Key_A,Qt.ControlModifier);typeText("36")
            verify(!control("usDesignerApply").enabled)
            verify(!control("usDesignerSave").enabled)
        }
        function test_dark_light_narrow_layout_data() {return [{tag:"dark",dark:true},{tag:"light",dark:false}]}
        function test_dark_light_narrow_layout(data) {
            fixtureTheme.dark=data.dark
            // The dialog is owned by the native overlay. Resize that window too.
            const surface = window.Window.window
            const originalWidth = surface.width, originalHeight = surface.height
            window.width=640;window.height=480
            surface.width = window.width
            surface.height = window.height
            tryVerify(() => popup.width <= window.width && popup.height <= window.height)
            const apply=control("usDesignerApply"),cancel=control("usDesignerCancel"),save=control("usDesignerSave")
            const origin=apply.mapToItem(window,0,0),right=cancel.mapToItem(window,0,0),left=save.mapToItem(window,0,0)
            verify(left.x < origin.x)
            verify(origin.x < right.x)
            verify(right.x+cancel.width<=window.width)
            checkPlotBounds()
            surface.width = originalWidth
            surface.height = originalHeight
        }
        function checkPlotBounds() {
            const plot = control("usDesignerPlot"), legend = control("loadingOverlayControls")
            const fullSpan = control("usDesignerFullSpan"), settings = control("usDesignerEffectsScroll")
            const content = popup.contentItem
            const top = plot.mapToItem(content,0,0)
            const legendBottom = legend.mapToItem(content,0,legend.height)
            const actionsBottom = fullSpan.mapToItem(content,fullSpan.width,fullSpan.height)
            verify(top.x >= 0 && top.y >= legendBottom.y)
            verify(top.y >= actionsBottom.y && actionsBottom.x <= content.width + 1)
            tryVerify(() => {
                const corner = plot.mapToItem(content, plot.width, plot.height)
                return corner.x <= content.width + 1 && corner.y <= content.height + 1
            })
            verify(plot.height >= 100 && plot.width > 0)
            verify(settings.contentHeight > settings.height)
        }
        function test_complete_plot_fits_beside_scrollable_effects() {
            checkPlotBounds()
            control("usDesignerMetadata").checked = true
            waitForRendering(control("usDesignerEffectsScroll"))
            checkPlotBounds()
        }
        function test_banded_edits_are_ordered_bounded_and_invalidate_preview_data() {
            return [{tag:"dark",dark:true},{tag:"light",dark:false}]
        }
        function test_banded_edits_are_ordered_bounded_and_invalidate_preview(data) {
            fixtureTheme.dark = data.dark
            window.width = 640; window.height = 600
            control("usDesignerMetadata").checked = true
            const first = control("usDesignerEditFirst"), last = control("usDesignerEditLast")
            const level = control("usDesignerEditDb"), scope = control("usDesignerEditScope")
            const action = control("usDesignerAddEdit"), table = control("usDesignerEditTable")
            first.text = "3200000"; last.text = "3225000"; level.text = "32.125"
            scope.currentIndex = 1
            action.clicked()
            compare(table.records[0].scope,"1–1")
            compare(JSON.parse(popup.currentRequest).recipe.edits[0].value_db,32.125)
            first.text = "3250000"; last.text = first.text; level.text = "29.75"; scope.currentIndex = 0
            action.clicked()
            compare(table.records.length,2); verify(!action.enabled)
            tryVerify(() => popup.previewCurrent)
            table.editRequested(0); verify(action.enabled)
            compare(first.text,"3200000"); compare(scope.currentIndex,1)
            level.text = "31.875"; action.clicked(); verify(!popup.previewCurrent)
            const records = JSON.parse(popup.currentRequest).recipe.edits
            compare(records[0].value_db,31.875); compare(records[1].value_db,29.75)
            compare(records[0].scope.first,1); compare(records[0].scope.last,1)
            table.removeRequested(0)
            compare(table.records.length,1); verify(action.enabled)
            compare(JSON.parse(popup.currentRequest).recipe.edits[0].first_hz,3250000)
            compare(table.records[0].scope,"All")
            verify(table.visible); verify(table.width > 0 && table.width < window.width)
        }
        function test_cancel_never_calls_simulation_stop() {
            mouseClick(control("usDesignerCancel"))
            tryCompare(popup,"visible",false)
            compare(fixtureHost.cancellations,1)
        }
    }
}
