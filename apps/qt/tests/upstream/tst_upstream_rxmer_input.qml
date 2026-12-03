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

Pane {
    id: window
    width: 960
    height: 640
    PresentationBudget { id: budget; maximumBytes: 1000000; maximumEntries: 100000; maximumViews: 12; maximumOpen: 2 }
    Theme { id: fixtureTheme; presentationBackendFactory: budget.createAdapter }
    QtObject {
        id: nativeHost
        property var presentation: ({})
        property var upstreamState: ({})
        property var instrumentState: ({})
        property var exportContext: null
        property bool exportCancelled: false
        function exportConfiguredRxmer(context) { exportContext = context; return "" }
        function cancelRxmerExport() { exportCancelled = true }
    }
    Component { id: factory; RxmerDialog { theme: fixtureTheme; host: nativeHost } }
    SignalSpy { id: initial; target: tests.popup; signalName: "initialRequested" }
    SignalSpy { id: changes; target: tests.popup; signalName: "instrumentRequested" }
    SignalSpy { id: file; target: tests.popup; signalName: "captureRequested" }
    SignalSpy { id: designer; target: tests.popup; signalName: "designerRequested" }
    TestCase {
        id: tests
        name: "UpstreamAcceptedRxmer"
        when: windowShown
        property var popup: null
        // Separate shell and scientific generations, before the first simulation run.
        readonly property string session: "upstream/7/4"
        readonly property string nativeGeneration: "1"
        function ready() {
            return {status:"ready", session_token:session, configuration_generation:nativeGeneration, query_sequence:"12", run:null,
                snapshot:{kind:"rxmer_input", available:true, measured:true, policy:"hold", symbol_count:6,
                    selection:{source_index:null,symbol:0}, metadata:{reference_plane:"Effective CMTS RxMER from accepted measured playback"},
                    sources:[{id:"38",label:"Source 1 · ID 38"},{id:"39",label:"Source 2 · ID 39"}],
                    viewport:{start:0,count:3,total:3,maximum_count:3,axis_label:"RxMER (dB)",frequency_label:"Frequency (MHz)",
                        points:[{x:0,y:0.1,minimum_y:0.1,physical_carrier:128,readout:"First source reading"},
                            {x:0.5,y:null,minimum_y:null,physical_carrier:129,gap:true},
                            {x:1,y:0.7,minimum_y:0.7,physical_carrier:130,readout:"Last source reading"}]}}}
        }
        function init() {
            nativeHost.presentation = {selectedDirection:"upstream", upstreamIdentity:session}
            nativeHost.upstreamState = {configured:true, generation:"4", result:null}
            nativeHost.instrumentState = {}
            nativeHost.exportContext = null
            nativeHost.exportCancelled = false
            popup = createTemporaryObject(factory, window)
            verify(popup)
            initial.clear(); changes.clear(); file.clear(); designer.clear()
            verify(popup.openChecked())
            tryCompare(initial, "count", 1)
            nativeHost.instrumentState = ready()
            tryCompare(popup, "available", true)
        }
        function cleanup() {
            popup.close(); tryCompare(popup,"visible",false)
            popup = null
        }
        function control(name) {
            const item = findChild(popup, name)
            verify(item !== null, name)
            return item
        }
        function test_accepted_curve_before_start_both_themes_data() {
            return [{tag:"dark", dark:true}, {tag:"light", dark:false}]
        }
        function test_accepted_curve_before_start_both_themes(data) {
            fixtureTheme.dark = data.dark
            const plot = control("upstreamAcceptedRxmerPlot")
            const symbol = control("usRxmerPreviewSymbol")
            compare(plot.viewport.points[0].physical_carrier,128)
            compare(plot.viewport.points[1].y,null)
            compare(control("usRxmerSourceList").count,2)
            compare(control("usRxmerPlaybackMode").text,"hold")
            compare(symbol.text,"0")
            verify(symbol.enabled)
            verify(plot.width > 0 && plot.height >= 100)
            verify(findChild(popup,"measurementZoomPlc") === null)
            compare(changes.count,0)
            mouseClick(control("usRxmerSymbolUp"))
            compare(changes.count,1)
            const request = changes.signalArguments[0]
            compare(request[0],"rxmer_input")
            compare(request[1],{source_index:null,symbol:1,first:0,count:3})
            compare(request[2],{query_sequence:"12",session_token:session,configuration_generation:nativeGeneration,run:null})
        }
        function test_source_selection_range_and_inflight() {
            mouseClick(control("usRxmerPreviewNextFrame"))
            compare(changes.count,1)
            compare(changes.signalArguments[0][1],{source_index:1,symbol:0,first:0,count:0})
            const view = ready()
            view.snapshot.selection.source_index = 1
            nativeHost.instrumentState = view
            tryCompare(popup,"selectedIndex",1)
            verify(!control("usRxmerPreviewSymbol").enabled)
            control("upstreamAcceptedRxmerPlot").viewportRequested(1,2)
            compare(changes.signalArguments[1][1],{source_index:1,symbol:0,first:1,count:2})
            nativeHost.instrumentState = {status:"loading",session_token:session,configuration_generation:nativeGeneration}
            tryCompare(popup,"loading",true)
            verify(popup.available)
            verify(!control("usRxmerFullSpan").enabled)
            nativeHost.instrumentState = ready()
            tryCompare(popup,"canRequest",true)
            mouseClick(control("usRxmerFullSpan"))
            compare(changes.signalArguments[2][1],{source_index:null,symbol:0,first:0,count:3})
        }
        function test_no_accepted_input_and_stale_direction() {
            const ideal = ready()
            ideal.snapshot = {kind:"rxmer_input",available:false,reason:"This upstream configuration has no accepted RxMER input."}
            nativeHost.instrumentState = ideal
            tryCompare(popup,"available",false)
            compare(control("upstreamAcceptedRxmerPlot").viewport.error,ideal.snapshot.reason)
            verify(!control("usRxmerFullSpan").enabled)
            nativeHost.instrumentState = ready()
            tryCompare(popup,"available",true)
            nativeHost.presentation = {selectedDirection:"upstream",upstreamIdentity:"upstream/7/5"}
            tryCompare(popup,"available",false)
            verify(!control("upstreamRxmerDesignerOpen").enabled)
            compare(control("upstreamAcceptedRxmerPlot").viewport.points.length,0)
            nativeHost.presentation = {selectedDirection:"downstream"}
            tryCompare(popup,"visible",false)
        }
        function test_loaded_designer_uses_individual_native_id_data() {
            return [{tag:"sole source on effective view",single:true},{tag:"selected source in multi-source playback",single:false}]
        }
        function test_loaded_designer_uses_individual_native_id(data) {
            const button = control("upstreamRxmerDesignerOpen")
            verify(!button.enabled)
            verify(control("usRxmerChooseDesignSource").visible)
            const value = ready()
            const sourceId = "18446744073709551611"
            if (data.single) {
                value.snapshot.sources = [{id:sourceId,label:"Only input"}]
            } else {
                value.snapshot.sources[1].id = sourceId
                value.snapshot.selection.source_index = 1
            }
            nativeHost.instrumentState = value
            tryCompare(button,"enabled",true)
            mouseClick(button)
            tryCompare(popup,"visible",false)
            compare(designer.count,1)
            compare(designer.signalArguments[0][0],"rxmerDesigner/" + sourceId)
            compare(file.count,0)
        }
        function test_ideal_configuration_uses_cmts_designer() {
            const value = ready()
            value.snapshot = {kind:"rxmer_input",available:false,sources:[]}
            nativeHost.instrumentState = value
            const button = control("upstreamRxmerDesignerOpen")
            tryCompare(button,"enabled",true)
            mouseClick(button)
            compare(designer.signalArguments[0][0],"rxmerDesigner")
        }
        function test_export_selection_and_feedback_data() {
            return [{tag:"sole-effective", sourceCount:1, selected:null, outcome:"saved"},
                    {tag:"selected-of-two", sourceCount:2, selected:1, outcome:"error"},
                    {tag:"native-cancel", sourceCount:1, selected:null, outcome:"cancelled"}]
        }
        function test_export_selection_and_feedback(data) {
            const button = control("upstreamRxmerExportPnm")
            verify(!button.enabled)
            const view = ready()
            view.snapshot.sources = view.snapshot.sources.slice(0, data.sourceCount)
            view.snapshot.selection.source_index = data.selected
            nativeHost.instrumentState = view
            tryCompare(button, "enabled", true)
            mouseClick(button)
            verify(popup.exportPending)
            compare(nativeHost.exportContext,
                    {query_sequence:"12",session_token:session,configuration_generation:nativeGeneration,run:null})
            verify(!button.enabled)
            nativeHost.upstreamState = {configured:true, busy:false, rxmer_export:
                {status:data.outcome, path:"/exports/test.bin", message:"Destination already exists."}}
            tryCompare(popup, "exportPending", false)
            const feedback = popup.exportFeedback
            if (data.outcome !== "cancelled") {
                tryCompare(feedback, "opened", true)
                if (data.outcome === "saved") verify(feedback.message.includes("/exports/test.bin.merlin.json"))
                else compare(feedback.message, "Destination already exists.")
                feedback.close()
                tryCompare(feedback, "visible", false)
            } else {
                verify(!feedback.visible)
            }
            verify(popup.visible && button.enabled)
        }
        function test_export_closing_view_cancels_only_pending_publication() {
            const view = ready()
            view.snapshot.selection.source_index = 0
            nativeHost.instrumentState = view
            const button = control("upstreamRxmerExportPnm")
            tryCompare(button, "enabled", true)
            mouseClick(button)
            popup.close()
            tryCompare(popup, "visible", false)
            verify(nativeHost.exportCancelled)
        }
        function test_file_inspector_does_not_edit_a_source() {
            mouseClick(control("upstreamCaptureInspect"))
            tryCompare(popup,"visible",false)
            compare(file.count,1)
            compare(file.signalArguments[0][0],"rxmer")
            compare(designer.count,0)
        }
    }
}
