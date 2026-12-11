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
    PresentationBudget { id: budget; maximumBytes: 1000000; maximumEntries: 100000; maximumViews: 8; maximumOpen: 2 }
    Theme { id: fixtureTheme; presentationBackendFactory: budget.createAdapter }
    QtObject {
        id: nativeHost
        property var presentation: ({selectedDirection:"upstream",upstreamIdentity:"upstream/4/1"})
        property var upstreamState: ({})
        property var instrumentState: ({})
        property var historyRows: []
        property bool incompatible: false
        property string lastError: ""
        function errorReported(message) { lastError = message }
        property var upstreamBackend: ({
            iuc_history: function(action, json) {
                const request = JSON.parse(json)
                if (request.session_id !== "4") return JSON.stringify({error:"Stale session"})
                const selected = request.selection.map(key => nativeHost.historyRows.find(row => row.run_token === key.run_token))
                if (action === "remove") nativeHost.historyRows = nativeHost.historyRows.filter(row => row !== selected[0])
                if (action === "clear") nativeHost.historyRows = []
                return JSON.stringify({entries:nativeHost.historyRows, runs:action === "compare" ? selected : [],
                    classification:action === "compare" ? (nativeHost.incompatible ? "incompatible" : "compatible") : null,
                    reasons:nativeHost.incompatible ? ["Receiver configuration differs"] : [], error:""})
            }
        })
    }
    Component { id: factory; UpstreamIucPerformanceDialog { theme: fixtureTheme; host: nativeHost } }
    SignalSpy { id: changes; target: cases.popup; signalName: "instrumentRequested" }
    TestCase {
        id: cases
        name: "UpstreamIucPerformance"
        when: windowShown
        property var popup
        function comparisonFixture(token, spacing) {
            return {session_id:"4",run_token:token,run_id:token,iuc:13,loading:[4],spacing_hz:spacing,
                    run_status:"Completed",frequency_hz:[50000000,50050000,50100000],mer_db:[31,null,32],
                    shannon_spans:[{first:0,last:0,shannon_db:11.7609},{first:2,last:2,shannon_db:11.7609}],
                    reference_db:[32.5,null,32.1],zero_error_hz:[],requested_bits:"8",bit_errors:"0",
                    compared_bits:"8",unverified_bits:"0",ber:0,grants:"1",symbols:"2",frames:"1",duration_ns:"1000",
                    fec:{total_cw:1,clean_cw:1,ccw:0,ufec:0,mean_iterations:0,maximum_iterations:0}}
        }
        function init() {
            nativeHost.historyRows = []
            nativeHost.incompatible = false
            nativeHost.lastError = ""
            nativeHost.presentation = {selectedDirection:"upstream",upstreamIdentity:"upstream/4/1"}
            nativeHost.upstreamState = {result:{run:"9007199254740993", iuc_performance_available:true}}
            // These are presentation selector fixtures. Scientific limits and results are tested in Rust.
            nativeHost.instrumentState = {status:"ready", run:"9007199254740993", session_token:"upstream/4/1",
                configuration_generation:"1", query_sequence:"7", snapshot:{kind:"iuc_performance", run_status:"Cancelled",
                iuc:13, profile_id:19, spacing_hz:50000, first_grant_id:"78", run_id:"21", legend:[],
                started_grants:3, completed_grants:2, observed_samples:10, observation_duration_ns:98,
                fec:{total_cw:2, clean_cw:0, ccw:1, ufec:1, iterations_histogram:[0,1,1], mean_iterations:1.5,
                    maximum_iterations:2, iteration_limit:2, at_iteration_limit:1, undetected_error_words:0},
                verification:{compared_source_bits:0,bit_errors:0,ber:null,unverified_source_bits:9,reference_recovered:false},
                viewport:{start:41,count:2,total:2048,first_hz:8100000,last_hz:8150000,frequencies:[8100000,8150000],
                    points:[null,null],reference:[28,null],spans:[
                      {first:41,last:41,allocation:"allocated",mer_state:"zero_error",group_index:0,pilot_pattern:1,loading:4,data_pairs:2,complementary_pairs:1},
                      {first:42,last:42,allocation:"excluded",mer_state:"no_observations",group_index:null,pilot_pattern:null,loading:null,data_pairs:0,complementary_pairs:0}]}}}
            popup = createTemporaryObject(factory, window)
            verify(popup !== null)
            verify(popup.openChecked())
            tryCompare(popup, "matched", true)
            tryCompare(popup, "opened", true)
            changes.clear()
        }
        function cleanup() { popup.close(); tryCompare(popup,"visible",false); popup = null }
        function test_retained_selection_uses_exact_ids_groups_and_resource_ownership() {
            const high = "9007199254740993"
            const later = "9007199254740994"
            nativeHost.historyRows = [comparisonFixture(high,50000),comparisonFixture(later,50000),comparisonFixture("4",25000)]
            nativeHost.upstreamState = {session:"4",result:null,history_count:3}
            popup.comparing = true
            const history = popup.historyView
            tryCompare(history,"active",true)
            compare(history.runs.length,2)
            compare(history.selected[0].run_token,high)
            compare(history.selected[1].run_token,later)
            compare(history.groups.join(","),"25000,50000")
            verify(history.hasMeasured && history.hasReference && history.hasFloors)
            compare(history.firstCurve.mer_db[1],null)
            compare(history.decimal(history.firstCurve.ber), "0")
            history.toggle(history.entries[0])
            compare(history.selected.length,1)
            compare(history.selected[0].run_token,later)
            history.load(25000,true)
            compare(history.selected.length,1)
            compare(history.selected[0].run_token,"4")
            nativeHost.incompatible = true
            history.load(50000,true)
            compare(history.runs.length,2)
            compare(history.plotRuns.length,0)
            verify(!history.hasFloors)
            verify(findChild(popup,"iucHistoryCompatibility").text.includes("Receiver configuration differs"))
            history.removeEntry(history.entries[0])
            compare(history.selected.length,1)
            compare(history.selected[0].run_token,later)
            history.clearHistory()
            compare(history.entries.length,0)
            compare(history.runs.length,0)
            compare(nativeHost.lastError,"")
        }
        function test_history_releases_on_tab_or_project_change() {
            nativeHost.historyRows = [comparisonFixture("1",50000)]
            nativeHost.upstreamState = {session:"4",history_count:1}
            popup.comparing = true
            compare(popup.historyView.entries.length,1)
            nativeHost.upstreamState = {session:"5",history_count:0}
            compare(popup.historyView.runs.length,0)
            nativeHost.presentation = {selectedDirection:"downstream"}
            tryCompare(popup,"visible",false)
            compare(popup.historyView.entries.length,0)
        }
        function test_mer_lines_use_only_adjacent_centers_and_isolated_bins() {
            const path = []
            const strokes = {
                moveTo: (x, y) => path.push(["move", x, y]),
                lineTo: (x, y) => path.push(["line", x, y])
            }
            const center = bin => bin + 0.5
            const edge = bin => bin
            const ordinate = mer => mer
            popup.carrierPlot.traceCarriers(strokes, [0, 30, null, 29, null, null, 32],
                                            center, edge, ordinate)
            compare(path, [["move", 0.5, 0], ["line", 1.5, 30],
                           ["move", 3, 29], ["line", 4, 29],
                           ["move", 6, 32], ["line", 7, 32]])
            path.length = 0
            popup.carrierPlot.traceCarriers(strokes, [null, Infinity, NaN], center, edge, ordinate)
            compare(path, [])
        }
        function test_scheduled_loading_steps_and_gaps() {
            const path = []
            const strokes = {
                moveTo: (x, y) => path.push(["move", x, y]),
                lineTo: (x, y) => path.push(["line", x, y])
            }
            const spans = [
                {first:40, last:43, allocation:"allocated", loading:8,shannon_db:24.0654},
                {first:44, last:45, allocation:"allocated", loading:4,shannon_db:11.7609},
                {first:46, last:47, allocation:"zero_loaded", loading:null},
                {first:48, last:48, allocation:"excluded", loading:null},
                {first:49, last:49, allocation:"unused", loading:null},
                {first:50, last:50, allocation:"unallocated", loading:null},
                {first:51, last:51, allocation:"allocated", loading:8,shannon_db:24.0654}
            ]
            popup.carrierPlot.traceLoading(strokes, spans, 40, i => i, db => db)
            compare(path, [["move", 0, 24.0654], ["line", 4, 24.0654], ["line", 4, 11.7609],
                           ["line", 6, 11.7609],
                           ["move", 11, 24.0654], ["line", 12, 24.0654]])
        }
        function test_context_and_original_carrier_inspection() {
            compare(popup.outcome, "Partial · Cancelled")
            compare(popup.ratio(popup.verification.ber), "N/A")
            compare(popup.carrierPlot.physicalIndex, 41)
            verify(popup.carrierPlot.measuredValue().includes("∞"))
            popup.carrierPlot.stepCarrier(1)
            compare(popup.carrierPlot.physicalIndex, 42)
            verify(popup.carrierPlot.measuredValue().includes("no eligible"))
            popup.requestRange(40, 3, true)
            compare(changes.count, 1)
            compare(Array.from(changes.signalArguments[0]), ["iuc_performance",{first:40,count:3,full_fft:true},
                {query_sequence:"7",session_token:"upstream/4/1",configuration_generation:"1",run:"9007199254740993"}])
            nativeHost.upstreamState = {result:{run:"9007199254740994",iuc_performance_available:true}}
            tryCompare(popup, "matched", false)
            popup.requestRange(40,3,true)
            compare(changes.count, 1)
            compare(Object.keys(popup.snapshot).length, 0)
        }
        function test_no_stale_presentation_after_project_or_direction_changes() {
            nativeHost.presentation = {selectedDirection:"upstream", upstreamIdentity:"upstream/5/1"}
            tryCompare(popup, "matched", false) // A reused numeric run token belongs to a different project.
            nativeHost.upstreamState = {result:null}
            tryCompare(popup, "matched", false)
            nativeHost.presentation = {selectedDirection:"downstream"}
            tryCompare(popup, "visible", false)
        }
        function test_dynamic_reference_carries_original_playback_symbol_and_distinct_measured_scope() {
            const value = JSON.parse(JSON.stringify(nativeHost.instrumentState))
            value.snapshot.rxmer_reference = {policy:"hold", time_varying:true, playback_symbol:0,
                source_ids:["9007199254740993"],contributors:[["9007199254740993",1]],provenance:"configured_fixture"}
            nativeHost.instrumentState = value
            tryCompare(popup, "matched", true)
            const control = findChild(popup, "iucPerformanceReference")
            compare(control.text, "Configured RxMER at playback symbol 0")
            verify(control.enabled)
            mouseClick(control)
            tryCompare(popup,"showReference",true)
            const inspection = findChild(popup, "iucPerformanceInspection").text
            verify(inspection.includes("Configured RxMER at playback symbol 0 28.00 dB"))
            verify(inspection.includes("Actual MER +∞ dB (zero error energy)"))
        }
        function test_decoder_panel_minimum_layout_both_themes() {
            for (const dark of [true,false]) {
                fixtureTheme.dark = dark
                popup.decoderDetails = false
                verify(popup.carrierPlot.visible)
                verify(popup.carrierPlot.height >= popup.minimumPlotHeight)
                const text = findChild(popup, "iucPerformanceRecovery")
                verify(text !== null)
                verify(text.y + text.height <= popup.contentItem.height)
                findChild(popup, "iucPerformanceDecoderDetails").clicked()
                verify(popup.decoderDetails)
                verify(!popup.carrierPlot.visible)
            }
        }
    }
}
