/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import QtTest
import "../fixtures"
import "../../qml/shared/theme"
import "../../qml/upstream"

Pane {
    id: window
    readonly property int screenshotWidth: 1600
    readonly property int screenshotHeight: 900
    readonly property int pageMargin: 40
    width: screenshotWidth
    height: screenshotHeight
    padding: pageMargin
    background: Rectangle { color: palette.background }
    PresentationBudget { id: budget; maximumBytes: 32 * 1024; maximumEntries: 256 }
    Theme { id: palette; presentationBackendFactory: budget.createAdapter }
    ColumnLayout {
        anchors.fill: parent
        spacing: window.pageMargin
        Label { text: "UCD frequency plan"; font.pixelSize: 28; font.bold: true; color: palette.text }
        OfdmaFrequencyView { id: view; theme: palette; profile: null }
        Item { Layout.fillHeight: true }
    }
    TestCase {
        name: "OfdmaFrequencyPlan"
        when: windowShown

        // Projection of installed native Simulation.inspect_profile(5), M4 basic-mixed examples.
        // Keep the actual span rows and sampled RF centers used below. No formula fills missing samples.
        // The typed-only profile comes from the literal_edge_pilots_zero... Rust vector and its public
        // Python equivalent in graphical-oracles.md. No aligned UCD or measured file exists for it.
        function nativeFixture(kind) {
            const fixtures = {
                mixed25: {"fft_bins":4096,"origin_source":"template.first_permitted_bin","spacing_hz":25000,"active_centers_hz":[58000000,81975000],"physical_edges_hz":[57987500,81987500],"spans":[{"first":0,"last":147,"role":"fixed_guard","source":"phy.fixed_fft_guard"},
                    {"first":148,"last":307,"role":"eligible","source":"/channel"},
                    {"first":308,"last":339,"role":"excluded","source":"/channel/excluded_bands/0"},
                    {"first":340,"last":739,"role":"eligible","source":"/channel"},
                    {"first":740,"last":771,"role":"unused","source":"/channel/unused_bands/0"},
                    {"first":772,"last":1107,"role":"eligible","source":"/channel"},
                    {"first":1108,"last":3947,"role":"out_of_span","source":"/channel"},
                    {"first":3948,"last":4095,"role":"fixed_guard","source":"phy.fixed_fft_guard"}],"samples":{"0":54300000,"1":54325000,"147":57975000,"148":58000000,"307":61975000,"308":62000000,"339":62775000,"340":62800000,"739":72775000,"740":72800000,"771":73575000,"772":73600000,"1107":81975000,"1108":82000000,"2048":105500000,"3947":152975000,"3948":153000000,"4095":156675000}},
                mixed50: {"fft_bins":2048,"origin_source":"template.first_permitted_bin","spacing_hz":50000,"active_centers_hz":[58000000,81950000],"physical_edges_hz":[57975000,81975000],"spans":[{"first":0,"last":73,"role":"fixed_guard","source":"phy.fixed_fft_guard"},
                    {"first":74,"last":153,"role":"eligible","source":"/channel"},
                    {"first":154,"last":169,"role":"excluded","source":"/channel/excluded_bands/0"},
                    {"first":170,"last":369,"role":"eligible","source":"/channel"},
                    {"first":370,"last":385,"role":"unused","source":"/channel/unused_bands/0"},
                    {"first":386,"last":553,"role":"eligible","source":"/channel"},
                    {"first":554,"last":1973,"role":"out_of_span","source":"/channel"},
                    {"first":1974,"last":2047,"role":"fixed_guard","source":"phy.fixed_fft_guard"}],"samples":{"0":54300000,"1":54350000,"73":57950000,"74":58000000,"153":61950000,"154":62000000,"169":62750000,"170":62800000,"369":72750000,"370":72800000,"385":73550000,"386":73600000,"553":81950000,"554":82000000,"1024":105500000,"1973":152950000,"1974":153000000,"2047":156650000}},
                typed: {"fft_bins":2048,"origin_source":"unknown","spacing_hz":50000,"active_centers_hz":null,"physical_edges_hz":null,"spans":[{"first":0,"last":98,"role":"unallocated","source":"typed.profile"},
                    {"first":99,"last":99,"role":"excluded","source":"unknown_exclusion_provenance"},
                    {"first":100,"last":131,"role":"eligible","source":"effective.profile"},
                    {"first":132,"last":2047,"role":"unallocated","source":"typed.profile"}],"samples":null}
            }
            const data = fixtures[kind]
            data.carrier_centers_hz = null
            if (data.samples) {
                const centers = new Array(data.fft_bins)
                for (const bin in data.samples)
                    centers[Number(bin)] = data.samples[bin]
                data.carrier_centers_hz = centers
            }
            return data
        }
        function init() {
            palette.dark = true
            view.summary = null
            view.contextKey = ""
            view.profile = nativeFixture("mixed50")
            tryCompare(view, "visibleBins", 2048)
            tryVerify(() => view.labels.edges && view.labels.edges.includes("57.975"))
        }
        function test_physical_boundaries_and_fit() {
            compare(view.firstBin, 0)
            compare(view.axisLabel(0), "Bin 0 · 54.3 MHz")
            compare(view.axisLabel(2047), "Bin 2047 · 156.65 MHz")
            compare(view.spanAt(73).role, "fixed_guard")
            compare(view.spanAt(74).role, "eligible")
            compare(view.spanAt(154).role, "excluded")
            compare(view.spanAt(370).role, "unused")
            compare(view.spanAt(554).role, "out_of_span")
            compare(view.spanAt(1974).role, "fixed_guard")
            view.fitChannel()
            compare(view.firstBin, 74)
            compare(view.visibleBins, 480)
            view.fit()
            view.selectBin(154)
            view.zoomAt(154, view.zoomInFactor)
            compare(view.visibleBins, 1024)
            compare(view.selectedBin, 154)
            view.pan(12)
            compare(view.spanAt(view.selectedBin).source, "/channel/excluded_bands/0")
            view.fit()
            compare(view.visibleBins, 2048)
            view.profile = nativeFixture("mixed25")
            tryCompare(view, "visibleBins", 4096)
            compare(view.selectedBin, -1)
            tryVerify(() => view.labels.edges.includes("57.9875") && view.labels.edges.includes("81.9875"))
            compare(view.axisLabel(148), "Bin 148 · 58 MHz")
            compare(view.spanAt(308).role, "excluded")
        }
        function test_fresh_equivalent_profile_keeps_view_and_selection_until_context_changes() {
            view.contextKey = "upstream/session-a/2/iuc-5"
            view.setWindow(140, 40)
            view.selectBin(154)
            view.profile = nativeFixture("mixed50")
            compare(view.selectedBin, 154)
            compare(view.firstBin, 140)
            compare(view.visibleBins, 40)
            view.contextKey = "upstream/session-b/2/iuc-5"
            compare(view.firstBin, 0)
            compare(view.visibleBins, 2048)
            compare(view.selectedBin, -1)
        }
        function test_actual_wheel_drag_keyboard_selection_and_original_hover() {
            const nav = findChild(view, "ofcfgFrequencyNavigation")
            const centerY = Math.round(nav.height / 2)
            mouseWheel(nav, nav.width / 2, centerY, 0, 120)
            tryVerify(() => view.visibleBins < view.binCount)
            const zoomed = view.visibleBins
            mouseDrag(nav, nav.width / 4, centerY, nav.width / 3, 0)
            tryVerify(() => view.visibleBins < zoomed)
            keyClick(Qt.Key_Home)
            tryCompare(view, "visibleBins", 2048)
            view.setWindow(150, 12)
            const holeX = nav.width * (154 - view.firstBin + 0.5) / view.visibleBins
            mouseMove(nav, holeX, centerY)
            tryCompare(view, "hoveredBin", 154)
            tryVerify(() => view.labels.hover.includes("62 MHz") && view.labels.hover.includes("Excluded"))
            mouseClick(nav, holeX, centerY)
            compare(view.selectedBin, 154)
            keyClick(Qt.Key_Left)
            compare(view.selectedBin, 153)
            keyClick(Qt.Key_Right)
            compare(view.selectedBin, 154)
            keyClick(Qt.Key_Plus)
            tryVerify(() => view.visibleBins < 12)
            keyClick(Qt.Key_Home)
            tryCompare(view, "firstBin", 0)
            compare(view.visibleBins, view.binCount)
        }
        function test_semantic_colors_and_lane_rendering_in_both_themes_data() {
            return [{tag:"dark", dark:true}, {tag:"light", dark:false}]
        }
        function test_semantic_colors_and_lane_rendering_in_both_themes(row) {
            palette.dark = row.dark
            view.setWindow(140, 40)
            const nav = findChild(view, "ofcfgFrequencyNavigation")
            waitForRendering(nav)
            const sampleY = view.bandTop + view.bandHeight / 2
            const activeX = Math.floor(nav.width * (150 - view.firstBin + 0.5) / view.visibleBins)
            const holeX = Math.floor(nav.width * (154 - view.firstBin + 0.5) / view.visibleBins)
            const active = nav.mapToItem(window, activeX, sampleY)
            const excluded = nav.mapToItem(window, holeX, sampleY)
            // The Canvas paint job and the scene graph can complete on different frames.
            tryVerify(() => {
                const image = grabImage(window)
                return Qt.colorEqual(image.pixel(active.x, active.y), view.roleColor("eligible"))
                        && Qt.colorEqual(image.pixel(excluded.x, excluded.y), view.roleColor("excluded"))
            })
        }
        function test_typed_unaligned_component_render() {
            view.profile = nativeFixture("typed")
            view.summary = {prefix:96, rolloff:32, symbols:6}
            view.setWindow(90, 50)
            view.selectBin(99)
            tryCompare(view, "selectedBin", 99)
            tryVerify(() => view.labels.selection && view.labels.selection.includes("Excluded · cause unknown"))
            compare(view.labels.edges, "Absolute RF alignment unavailable")
            verify(![view.labels.first, view.labels.middle, view.labels.last, view.labels.selection].some(text => text.includes("MHz")))
            compare(view.axisLabel(99), "Bin 99")
            compare(view.roleKey(view.spanAt(99)), "unknown_exclusion")
            waitForRendering(view)
            const image = grabImage(window)
            compare(image.width, window.screenshotWidth)
            compare(image.height, window.screenshotHeight)
            image.save("ofcfg-m6-typed-no-alignment.png")
        }
        function test_missing_input_clears_interactive_state() {
            view.selectBin(74)
            view.profile = null
            tryCompare(view, "binCount", 0)
            tryCompare(view, "visibleBins", 0)
            tryCompare(view.displayOwner, "value", null)
            compare(view.axisLabel(74), "")
        }
    }
}
