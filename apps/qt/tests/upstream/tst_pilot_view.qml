/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtTest
import "../../qml/shared/theme"
import "../../qml/upstream"

Item {
    id: window
    width: 960; height: 640
    Theme { id: colors }
    OfdmaPilotView {
        id: instrument
        width: window.width; height: window.height
        theme: colors
        workspaceSnapshot: null
        interactive: true
    }
    SignalSpy { id: requests; target: instrument; signalName: "projectionRequested" }
    TestCase {
        name: "UpstreamPilotPatternView"
        when: windowShown
        function sample(mode, iuc) {
            // Literal transport fixture. Scientific oracles are run against the native projection.
            return {selected_iuc:5, viewed_iuc:iuc, profile:{fft_bins:2048, advertised_iucs:[5,13],
                groups:[{pilot_pattern:1,physical_spans:[{first:74,last:81}]}]},
                pilot:{iuc:iuc,mode:mode,first_symbol:0,symbol_count:1,frame_symbols:6,frame_index:0,grant_frames:2,
                    first_carrier:74,carrier_count:1,fft_samples:2048,spacing_hz:50000,bin_width:1,
                    allocation_first_carrier:74,allocation_last_carrier:81,absolute_frame:null,
                    cells:[{frame_symbol:0,physical_carrier:74,carrier_count:1,counts:{known_pilot:1},
                        detail:{role:"known_pilot",minislot_index:0,modulation_group:0,frequency_hz:null,pilot_pattern:1}}]}}
        }
        function init() { instrument.workspaceSnapshot=sample("configured",13); requests.clear() }
        function test_full_channel_and_exact_minislot_fit_together() {
            const value = sample("configured",13)
            const exact = Object.assign({},value.pilot)
            value.pilot_detail = exact
            value.pilot_detail_minislot = 0
            value.pilot_minislot_count = 1
            value.pilot = Object.assign({},exact,{first_carrier:0,carrier_count:2048,
                                                   symbol_count:6,bin_width:64})
            instrument.workspaceSnapshot = value
            // Reserve space for the real workspace navigation and footer at 960 × 640.
            window.width = 904
            window.height = 432
            waitForRendering(instrument)
            const overview = findChild(instrument,"pilotPatternCanvas")
            const minislot = findChild(instrument,"pilotMinislotChart")
            const readout = findChild(instrument,"pilotInspection")
            for (const item of [overview,minislot,readout]) {
                verify(item.visible && item.width > 0 && item.height > 0)
                const corner = item.mapToItem(instrument,0,0)
                verify(corner.x >= 0 && corner.y >= 0)
                verify(corner.x + item.width <= instrument.width + 1)
                verify(corner.y + item.height <= instrument.height + 1)
            }
            verify(minislot.cellSize > 0)
            verify(overview.mapToItem(instrument,overview.width,0).x <= minislot.mapToItem(instrument,0,0).x)
            window.width = 960
            window.height = 640
        }
        function test_real_identities_and_unavailable_metadata() {
            verify(instrument.ready)
            verify(!instrument.grantAvailable)
            const reading=instrument.inspection(0)
            verify(reading.includes("IUC 13") && reading.includes("Carrier 74"))
            verify(reading.includes("Known pilot") && reading.includes("RF unavailable") && reading.includes("Grant —"))
            instrument.selectedIndex=0
            instrument.workspaceSnapshot=sample("configured",13)
            compare(instrument.selectedIndex,0)
            instrument.workspaceSnapshot=sample("scheduled",5)
            compare(instrument.selectedIndex,-1)
            verify(instrument.grantAvailable && instrument.scheduled)
        }
        function test_aggregate_inspection_has_counts_without_cell_claim() {
            const value=sample("configured",5)
            value.pilot.carrier_count=4
            value.pilot.bin_width=4
            value.pilot.cells=[{frame_symbol:0,physical_carrier:74,carrier_count:4,detail:null,counts:{known_pilot:1,data:3}}]
            instrument.workspaceSnapshot=value
            const reading=instrument.inspection(0)
            verify(reading.includes("Carriers 74–77") && reading.includes("Known pilot 1") && reading.includes("Data 3"))
            verify(!reading.includes("Minislot"))
        }
        function test_physical_hole_has_no_logical_minislot() {
            const value = sample("configured",13)
            value.pilot_detail = value.pilot
            value.pilot_detail_minislot = null
            value.pilot_minislot_count = 2
            value.pilot_detail.cells[0].detail.minislot_index = null
            value.pilot_detail.cells[0].detail.role = "unused"
            instrument.workspaceSnapshot = value
            const selector = findChild(instrument,"pilotMinislotSelector")
            compare(selector.displayText,"—")
            compare(instrument.inspectingHole,true)
            verify(instrument.inspection(0,instrument.detailGrid).includes("Minislot —"))
            selector.forceActiveFocus()
            keyClick(Qt.Key_Up)
            tryCompare(requests,"count",1)
            compare(requests.signalArguments[0][1].detail_minislot,0)
        }
        function test_pointer_hover_selection_and_keyboard_fit() {
            const plot = findChild(instrument,"pilotPatternCanvas")
            verify(plot)
            const x = instrument.chartLeft + plot.plotWidth / 2
            const y = instrument.chartTop + plot.plotHeight / 2
            mouseMove(plot,x,y)
            tryCompare(instrument,"hoverIndex",0)
            mouseClick(plot,x,y)
            compare(instrument.selectedIndex,0)
            compare(requests.signalArguments[0][1].detail_carrier,74)
            requests.clear()
            keyClick(Qt.Key_Home)
            tryCompare(requests,"count",1)
            compare(requests.signalArguments[0][1].carrier_count,2048)
            mouseWheel(plot,x,y,0,-120)
            tryCompare(requests,"count",2)
            compare(requests.signalArguments[1][1].carrier_count,2)
        }
        function test_navigate_using_original_physical_viewport() {
            verify(instrument.fitAllocation())
            let args=requests.signalArguments[0]
            compare(args[0],13); compare(args[1].first_carrier,74); compare(args[1].carrier_count,8)
            verify(instrument.fitChannel())
            compare(requests.signalArguments[1][1].carrier_count,2048)
            verify(instrument.reset(13,"configured"))
            compare(requests.signalArguments[2][1].frame_index,0)
            instrument.interactive=false
            verify(!instrument.fitAllocation())
            instrument.interactive=true
        }
    }
}
