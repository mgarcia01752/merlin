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
    }
    Component { id: factory; UpstreamIucPerformanceDialog { theme: fixtureTheme; host: nativeHost } }
    SignalSpy { id: changes; target: cases.popup; signalName: "instrumentRequested" }
    TestCase {
        id: cases
        name: "UpstreamIucPerformance"
        when: windowShown
        property var popup
        function init() {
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
