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
    width: 1200; height: 750
    readonly property int fixtureBytes: 64 * 1024
    PresentationBudget { id: budget; maximumBytes: window.fixtureBytes; maximumEntries: 512 }
    Theme { id: palette; presentationBackendFactory: budget.createAdapter }
    OfdmaProfileView { id: view; width: window.availableWidth; theme: palette; profile: null }
    SignalSpy { id: inspection; target: view; signalName: "iucRequested" }
    SignalSpy { id: grid; target: view; signalName: "gridRequested" }

    TestCase {
        name: "OfdmaProfileLoading"
        when: windowShown

        // Exact public Simulation.inspect_profile projections of M4 saved workbench inputs.
        // The clean installed Python wheel inspected the two files linked in graphical-oracles.md.
        // Limit RF fixture data to real readings at group and mask boundaries.
        function fixture(name) {
            const records = {
                basic50: {"fft_bins":2048,"iuc":5,"selected_iuc":5,"advertised_iucs":[5,13],"default_modulation_index":4,"default_pilot_pattern":1,"spans":[{"first":0,"last":73,"role":"fixed_guard","source":"phy.fixed_fft_guard"},
                {"first":74,"last":153,"role":"eligible","source":"/channel"},
                {"first":154,"last":169,"role":"excluded","source":"/channel/excluded_bands/0"},
                {"first":170,"last":369,"role":"eligible","source":"/channel"},
                {"first":370,"last":385,"role":"unused","source":"/channel/unused_bands/0"},
                {"first":386,"last":553,"role":"eligible","source":"/channel"},
                {"first":554,"last":1973,"role":"out_of_span","source":"/channel"},
                {"first":1974,"last":2047,"role":"fixed_guard","source":"phy.fixed_fft_guard"}],"groups":[{"count":10,"first_minislot":0,"modulation_index":4,"physical_spans":[{"first":74,"last":153}],"pilot_pattern":1},
                {"count":10,"first_minislot":10,"modulation_index":6,"physical_spans":[{"first":170,"last":249}],"pilot_pattern":2},
                {"count":15,"first_minislot":20,"modulation_index":4,"physical_spans":[{"first":250,"last":369}],"pilot_pattern":1},
                {"count":11,"first_minislot":35,"modulation_index":8,"physical_spans":[{"first":386,"last":473}],"pilot_pattern":1},
                {"count":10,"first_minislot":46,"modulation_index":4,"physical_spans":[{"first":474,"last":553}],"pilot_pattern":1}],"overrides":[{"lower_frequency_hz":62800000,"modulation_index":6,"pilot_pattern":2,"source":"/iuc_profiles/0/frequency_overrides/0","upper_frequency_hz":66800000},
                {"lower_frequency_hz":73600000,"modulation_index":8,"pilot_pattern":1,"source":"/iuc_profiles/0/frequency_overrides/1","upper_frequency_hz":78000000}],"samples":{"0":54300000,"73":57950000,"74":58000000,"153":61950000,"154":62000000,"169":62750000,"170":62800000,"249":66750000,"250":66800000,"369":72750000,"370":72800000,"385":73550000,"386":73600000,"473":77950000,"474":78000000,"553":81950000,"554":82000000,"1973":152950000,"1974":153000000,"2047":156650000}},
                iuc13: {"fft_bins":2048,"iuc":13,"selected_iuc":5,"advertised_iucs":[5,13],"default_modulation_index":2,"default_pilot_pattern":1,"spans":[{"first":0,"last":73,"role":"fixed_guard","source":"phy.fixed_fft_guard"},
                {"first":74,"last":153,"role":"eligible","source":"/channel"},
                {"first":154,"last":169,"role":"excluded","source":"/channel/excluded_bands/0"},
                {"first":170,"last":369,"role":"eligible","source":"/channel"},
                {"first":370,"last":385,"role":"unused","source":"/channel/unused_bands/0"},
                {"first":386,"last":553,"role":"eligible","source":"/channel"},
                {"first":554,"last":1973,"role":"out_of_span","source":"/channel"},
                {"first":1974,"last":2047,"role":"fixed_guard","source":"phy.fixed_fft_guard"}],"groups":[{"count":56,"first_minislot":0,"modulation_index":2,"physical_spans":[{"first":74,"last":153},
                {"first":170,"last":369},
                {"first":386,"last":553}],"pilot_pattern":1}],"overrides":[],"samples":{"0":54300000,"73":57950000,"74":58000000,"153":61950000,"154":62000000,"169":62750000,"170":62800000,"369":72750000,"370":72800000,"385":73550000,"386":73600000,"553":81950000,"554":82000000,"1973":152950000,"1974":153000000,"2047":156650000}},
                canonical25: {"fft_bins":4096,"iuc":5,"selected_iuc":5,"advertised_iucs":[5,13],"default_modulation_index":null,"default_pilot_pattern":null,"spans":[{"first":0,"last":147,"role":"fixed_guard","source":"phy.fixed_fft_guard"},
                {"first":148,"last":255,"role":"excluded","source":"unknown_exclusion_provenance"},
                {"first":256,"last":383,"role":"eligible","source":"effective.profile"},
                {"first":384,"last":1055,"role":"unused","source":"effective_ucd.unused_bands"},
                {"first":1056,"last":3947,"role":"excluded","source":"unknown_exclusion_provenance"},
                {"first":3948,"last":4095,"role":"fixed_guard","source":"phy.fixed_fft_guard"}],"groups":[{"count":4,"first_minislot":0,"modulation_index":4,"physical_spans":[{"first":256,"last":319}],"pilot_pattern":8},
                {"count":2,"first_minislot":4,"modulation_index":0,"physical_spans":[{"first":320,"last":351}],"pilot_pattern":0},
                {"count":2,"first_minislot":6,"modulation_index":6,"physical_spans":[{"first":352,"last":383}],"pilot_pattern":8}],"overrides":null,"samples":{"0":0,"147":3675000,"148":3700000,"255":6375000,"256":6400000,"319":7975000,"320":8000000,"351":8775000,"352":8800000,"383":9575000,"384":9600000,"1055":26375000,"1056":26400000,"3947":98675000,"3948":98700000,"4095":102375000}}
            }
            const profile = records[name]
            profile.carrier_centers_hz = new Array(profile.fft_bins)
            for (const index in profile.samples)
                profile.carrier_centers_hz[Number(index)] = profile.samples[index]
            return profile
        }
        function install(name) {
            view.contextKey = name
            view.profile = fixture(name)
            tryVerify(() => !!view.currentGroup && view.visibleBins > 0)
        }
        function init() {
            palette.dark = true
            budget.maximumBytes = window.fixtureBytes
            view.interactive = true
            inspection.clear()
            grid.clear()
            install("basic50")
            tryVerify(() => view.labels.identity && view.labels.identity.includes("Viewing IUC 5"))
        }
        function test_mixed_qam_spans_and_source_overrides() {
            compare(view.fftBins, 2048)
            compare(view.firstBin, 74)
            compare(view.visibleBins, 480)
            compare(view.groups.length, 5)
            compare(view.groupAt(74), 0)
            compare(view.groupAt(154), -1)
            compare(view.groupAt(170), 1)
            compare(view.groupAt(370), -1)
            verify(view.inspectBin(386))
            compare(view.currentGroup.modulation_index, 8)
            compare(view.currentGroup.pilot_pattern, 1)
            tryVerify(() => view.labels.group.includes("256-QAM") && view.labels.span.includes("73.6 MHz"))
            verify(view.labels.defaultText.includes("16-QAM"))
            verify(view.labels.overrideText.includes("[62.8, 66.8) MHz"))
            view.selectedOverride = 1
            tryVerify(() => view.labels.overrideText.includes("[73.6, 78) MHz"))
            compare(view.labels.source, "/iuc_profiles/0/frequency_overrides/1")
        }
        function test_second_iuc_split_spans_and_passive_selection() {
            const choice = findChild(view, "ofcfgProfileIuc")
            choice.forceActiveFocus()
            keyClick(Qt.Key_Down)
            tryCompare(inspection, "count", 1)
            compare(inspection.signalArguments[0][0], 13)
            compare(view.profile.iuc, 5)
            tryCompare(choice, "currentIndex", 0)
            install("iuc13")
            tryVerify(() => view.labels.identity.includes("Scheduled IUC 5") && view.labels.identity.includes("Viewing IUC 13"))
            compare(view.groups.length, 1)
            compare(view.currentGroup.physical_spans.length, 3)
            compare(view.groupAt(154), -1)
            compare(view.groupAt(370), -1)
            verify(view.inspectBin(386))
            compare(view.selectedSpan, 2)
            tryVerify(() => view.labels.span.includes("Bin 386") && view.labels.group.includes("QPSK"))
            compare(view.gridAvailable, false)
            const action = findChild(view, "ofcfgProfileGrid")
            verify(!action.enabled)
            mouseClick(action)
            compare(grid.count, 0)
        }
        function test_zero_group_remains_selected_after_immediate_load_and_equivalent_poll() {
            view.contextKey = "canonical25"
            view.profile = fixture("canonical25")
            verify(view.selectGroup(1))
            // This arrives before the deferred identity projection from the initial Loader opening.
            view.profile = fixture("canonical25")
            tryVerify(() => view.labels.group.includes("Zero loading"))
            compare(view.selectedGroup, 1)
            compare(view.currentGroup.modulation_index, 0)
            compare(view.currentGroup.pilot_pattern, 0)
            verify(view.labels.span.includes("Bin 320") && view.labels.span.includes("Bin 351"))
            compare(view.profile.overrides, null)
            verify(view.labels.defaultText.includes("unavailable"))
            verify(view.labels.overrideText.includes("unavailable"))
            verify(view.gridAvailable)
            mouseClick(findChild(view, "ofcfgProfileGrid"))
            compare(grid.count, 1)
            compare(view.selectedGroup, 1)
        }
        function test_pointer_keyboard_hover_and_mask() {
            install("canonical25")
            tryCompare(view, "firstBin", 256)
            const nav = findChild(view, "ofcfgProfileNavigation")
            const toPixel = bin => nav.width * (bin - view.firstBin + 0.5) / view.visibleBins
            const centerY = nav.height / 2
            mouseMove(nav, toPixel(320), centerY)
            tryVerify(() => view.labels.hover.includes("Zero loading") && view.labels.hover.includes("Bin 320"))
            mouseClick(nav, toPixel(320), centerY)
            compare(view.currentGroup.modulation_index, 0)
            keyClick(Qt.Key_Right)
            compare(view.currentGroup.modulation_index, 6)
            keyClick(Qt.Key_Left)
            compare(view.currentGroup.modulation_index, 0)
            view.setWindow(320, 75)
            mouseMove(nav, toPixel(384), centerY)
            tryVerify(() => view.labels.hover.includes("Unused"))
            mouseClick(nav, toPixel(384), centerY)
            compare(view.currentGroup.modulation_index, 0)
        }
        function test_loading_and_hole_are_distinct_in_rendered_palettes_data() {
            return [{tag:"dark", dark:true}, {tag:"light", dark:false}]
        }
        function test_loading_and_hole_are_distinct_in_rendered_palettes(row) {
            palette.dark = row.dark
            const nav = findChild(view, "ofcfgProfileNavigation")
            function point(bin) {
                return nav.mapToItem(window, nav.width * (bin - view.firstBin + 0.5) / view.visibleBins, nav.height / 2)
            }
            const active = point(100)
            const excluded = point(160)
            const stronger = point(205)
            tryVerify(() => {
                const image = grabImage(window)
                return Qt.colorEqual(image.pixel(active.x, active.y), view.loadingColor(4))
                        && Qt.colorEqual(image.pixel(excluded.x, excluded.y), view.maskColor("excluded"))
                        && Qt.colorEqual(image.pixel(stronger.x, stronger.y), view.loadingColor(6))
            })
        }
        function test_admission_and_parent_busy_gate_backend_requests() {
            view.interactive = false
            verify(!findChild(view, "ofcfgProfileIuc").enabled)
            verify(!findChild(view, "ofcfgProfileGrid").enabled)
            view.interactive = true
            budget.maximumBytes = budget.bytes
            view.selectedOverride = 1
            tryCompare(view.coverage, "rejected", true)
            verify(!findChild(view, "ofcfgProfileGrid").enabled)
            budget.maximumBytes = window.fixtureBytes
            view.selectedOverride = 0
            tryCompare(view.coverage, "rejected", false)
            verify(findChild(view, "ofcfgProfileGrid").enabled)
        }
    }
}
