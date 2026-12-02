/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

// Drive the installed application components and record the actual rendered window.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    property int polls: 0
    property int phase: 0
    property int gridStep: 0
    readonly property bool profileCase: scenario.startsWith("profile")
    readonly property bool pilotCase: scenario.startsWith("pilot-")
    readonly property bool mapCase: scenario.startsWith("map")
    readonly property bool scheduleCase: scenario.startsWith("map-schedule")
    readonly property bool inspectAlternate: scenario === "map-schedule-profile-light"
    readonly property bool cellCase: scenario === "profile-cells"
    // Literal independent expectations for the shipped 25 kHz zero-loading example.
    // Original full-width 85.600 MHz carrier centers and unboosted saved pilot selections.
    readonly property var fullWidthAnchors: ({
        2048: {first:76, pattern:1},
        4096: {first:152, pattern:8}
    })
    readonly property int firstZeroExampleCarrier: 256
    readonly property int zeroExampleCarrierCount: 129
    readonly property int complementarySymbol: 3
    property string acceptedGeneration: ""
    readonly property int observationIntervalMs: 100
    readonly property int maximumPolls: 300
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int narrowWidth: 1000
    readonly property int narrowHeight: 700
    readonly property var workspace: host.upstreamView ? host.upstreamView.configurationWorkspace : null
    interval: observationIntervalMs
    running: true
    repeat: true
    function fail(message) { stop(); console.error("OFCFG review failed", scenario, message); Qt.exit(1) }
    function capture() {
        stop()
        if (!renderRoot.grabToImage(function(result) {
            if (!result.saveToFile(png)) {
                fail("PNG could not be written")
                return
            }
            const gridView = mapCase && !scheduleCase ? workspace.grantView : cellCase ? host.upstreamView.scheduledGridView : null
            const inspected = gridView ? gridView.inspectedCell : null
            const selectedGroup = workspace.profileView ? workspace.profileView.currentGroup : null
            if (pilotCase) {
                const v = workspace.pilotView
                console.info("Pilot review", JSON.stringify({scenario:scenario,mode:v.grid.mode,iuc:v.viewedIuc,
                    firstCarrier:v.grid.first_carrier,carrierCount:v.grid.carrier_count,binWidth:v.grid.bin_width,
                    exact:v.inspection(v.detailIndex,v.detailGrid),width:mainWindow.width,height:mainWindow.height}))
            }
            console.info("OFCFG review", JSON.stringify({scenario:scenario,
                width:mainWindow.width,height:mainWindow.height,
                scheduled:workspace.snapshot.selected_iuc,viewed:workspace.viewed,
                input:workspace.snapshot.metadata.input_mode,generation:acceptedGeneration,
                group:selectedGroup ? selectedGroup.first_minislot : null,
                baseGrantBits:gridView && gridView.grid ? gridView.grid.grant_bits : null,
                frameBits:gridView && gridView.grid ? gridView.grid.frame_bits : null,
                repetitions:workspace.snapshot.repetitions,
                plannedGrants:workspace.snapshot.schedule.plan ? workspace.snapshot.schedule.plan.grants : null,
                scheduleRows:workspace.snapshot.schedule.profiles,
                cell:inspected ? {symbol:inspected.frame_symbol,bin:inspected.physical_carrier,role:inspected.role,bits:inspected.cell_loading} : null}))
            Qt.exit(0)
        }))
            fail("Window could not be rendered")
    }
    onTriggered: {
        if (++polls > maximumPolls) {
            fail("Timed out in phase " + phase + " with " + host.upstreamState.error)
            return
        }
        if (phase === 0) {
            mainWindow.width = (scenario === "narrow" || scenario.includes("-narrow")) ? narrowWidth : desktopWidth
            mainWindow.height = (scenario === "narrow" || scenario.includes("-narrow")) ? narrowHeight : desktopHeight
            if (scenario.includes("-minimum")) {
                mainWindow.width = mainWindow.minimumWidth
                mainWindow.height = mainWindow.minimumHeight
            }
            theme.dark = !scenario.includes("light")
            phase++
        } else if (phase === 1 && host.upstreamState.configured && !host.upstreamState.preparing) {
            host.selectDirection("upstream")
            acceptedGeneration = String(host.upstreamState.generation)
            if (host.upstreamView && host.upstreamView.openConfigurationWorkspace(pilotCase ? "pilots" : scenario.startsWith("ucd") ? "ucd" : profileCase ? "profiles" : mapCase ? "grants" : "overview"))
                phase++
        } else if (phase === 2 && workspace && workspace.ready) {
            if (pilotCase) {
                const v = workspace.pilotView
                if (!v || !v.ready) return
                // Full FFT and full frame stay visible while the second exact viewport moves.
                if (v.grid.first_carrier !== 0 || v.grid.carrier_count !== v.grid.fft_samples ||
                        v.grid.symbol_count !== v.grid.frame_symbols) { fail("Opening did not fit the channel and frame"); return }
                if (scenario.includes("full-width")) {
                    const anchor = fullWidthAnchors[v.grid.fft_samples]
                    const mode = scenario.includes("scheduled") ? "scheduled" : "configured"
                    if (!anchor || !v.request(v.viewedIuc, mode, 0, 0, 0, 0, 0, {detail_carrier:anchor.first})) {
                        fail("Full-width allocation detail refused")
                        return
                    }
                } else if (scenario.includes("unscheduled")) {
                    v.request(13, "configured", 0, 0, 0, 0, 0, {detail_carrier:74})
                } else if (scenario.includes("scheduled")) {
                    v.request(v.viewedIuc, "scheduled", 0, 0, 1, 0, 0, {detail_carrier:firstZeroExampleCarrier})
                } else if (scenario.includes("masks")) {
                    v.inspectDetail({detail_carrier:370})
                } else if (scenario.includes("mixed")) {
                    v.inspectDetail({detail_carrier:174})
                } else {
                    v.inspectDetail({detail_carrier:320})
                }
            } else if (scheduleCase) {
                if (workspace.grantDetail || workspace.grantView) { fail("Cell detail opened by default"); return }
                if (inspectAlternate) {
                    const other = workspace.snapshot.schedule.profiles.find(row => !row.scheduled)
                    if (!other || !workspace.inspectGrantProfile(other.iuc)) { fail("Advertised profile unavailable"); return }
                }
            } else if (mapCase) {
                workspace.grantDetail = true
            } else if (scenario === "profile-alt") {
                const other = workspace.profile.advertised_iucs.find(value => value !== workspace.snapshot.selected_iuc)
                if (other == null || !workspace.query({iuc:other})) { fail("Second advertised IUC unavailable"); return }
            } else if (scenario === "profile-zero-light") {
                if (!workspace.profileView) return
                const index = workspace.profile.groups.findIndex(group => group.modulation_index === 0)
                if (index < 0) { fail("Expected an actual zero-loaded group"); return }
                workspace.profileView.selectGroup(index)
            } else if (cellCase) {
                workspace.scheduledGridRequested()
            } else if (scenario === "ucd-detail") {
                const chart = workspace.frequencyView
                if (!chart) return
                const hole = workspace.profile.spans.find(span => span.role === "excluded")
                if (!hole) { fail("The inspection input has no physical exclusion"); return }
                chart.selectBin(hole.first)
                chart.zoomAt(hole.first, chart.zoomInFactor)
            } else if (scenario === "invalid") {
                const error = host.upstreamBackend.apply('{"format":"merlin.ofdma","schema_version":1}')
                if (error) { fail(error); return }
            } else if (scenario === "advanced") {
                workspace.advanced = true
                workspace.query({iuc:workspace.viewed,canonical_page:0})
            }
            phase++
        } else if (phase === 3 && workspace && !host.upstreamState.preparing) {
            if (String(host.upstreamState.generation) !== acceptedGeneration) { fail("Passive query changed the accepted generation"); return }
            if (pilotCase) {
                const v = workspace.pilotView
                if (!v || !v.ready) return
                const d = v.detailGrid
                if (!d || !v.grid || v.grid.first_carrier !== 0 || v.grid.carrier_count !== v.grid.fft_samples ||
                        d.bin_width !== 1 || d.symbol_count !== v.grid.frame_symbols) return
                let bin, symbol, role, pattern
                if (scenario.includes("full-width")) {
                    const anchor = fullWidthAnchors[v.grid.fft_samples]
                    const mode = scenario.includes("scheduled") ? "scheduled" : "configured"
                    if (v.grid.mode !== mode || d.first_carrier !== anchor.first) return
                    if (v.grid.iuc !== workspace.snapshot.selected_iuc || v.grid.allocation_first_carrier !== anchor.first) {
                        fail("Scheduled IUC or first physical allocation differs from the file")
                        return
                    }
                    bin = anchor.first
                    symbol = 0
                    role = "known_pilot"
                    pattern = anchor.pattern
                } else if (scenario.includes("unscheduled")) {
                    if (v.grid.iuc !== 13 || v.grid.mode !== "configured") return
                    bin=74; symbol=0; role="known_pilot"; pattern=1
                    if (v.grid.grant_id != null || v.grantAvailable) { fail("Unscheduled IUC acquired a grant"); return }
                } else if (scenario.includes("scheduled")) {
                    if (v.grid.mode !== "scheduled" || v.grid.frame_index !== 1) return
                    bin=256; symbol=3; role="complementary"; pattern=8
                } else if (scenario.includes("masks")) {
                    if (d.first_carrier!==370) return
                    if (!v.grid.cells.some(c => c.counts.unused) || !v.grid.cells.some(c => c.counts.excluded)) {
                        fail("Missing channel mask categories"); return
                    }
                    bin=370; symbol=0; role="unused"; pattern=null
                } else if (scenario.includes("mixed")) {
                    if (d.first_carrier!==170) return
                    bin=174; symbol=2; role="known_pilot"; pattern=2
                } else {
                    if (d.first_carrier!==320) return
                    bin=320; symbol=0; role="zero_loaded"; pattern=0
                }
                const i=d.cells.findIndex(c=>c.physical_carrier===bin && c.frame_symbol===symbol)
                if (i<0 || d.cells[i].detail.role!==role || d.cells[i].detail.pilot_pattern!==pattern) {
                    fail("Exact cell disagrees with the independent input and figure"); return
                }
                v.detailIndex=i
            }
            if (scenario === "invalid" && !host.upstreamState.error) return
            if (scenario === "profile-alt" && workspace.viewed === workspace.snapshot.selected_iuc) return
            if (scenario === "profile-zero-light" && (!workspace.profileView.currentGroup || workspace.profileView.currentGroup.modulation_index !== 0)) {
                fail("The zero group selection did not survive the poll"); return
            }
            if (inspectAlternate && (!workspace.showingProfiles || workspace.viewed === workspace.snapshot.selected_iuc)) return
            if (mapCase && !scheduleCase && scenario !== "map-cell-light") {
                const view = workspace.grantView
                if (!view || !view.actionsEnabled) return
                if (view.grid.iuc !== workspace.snapshot.selected_iuc) { fail("Mismatched grant IUC"); return }
            }
            if (cellCase || scenario === "map-cell-light") {
                const detail = scenario === "map-cell-light"
                const view = detail ? workspace.grantView : host.upstreamView.scheduledGridView
                if (!view || !view.actionsEnabled) return
                if (!gridStep) {
                    if (!view.requestWindow(detail ? complementarySymbol : 0, detail ? 1 : view.grid.frame_symbols,
                                            firstZeroExampleCarrier, detail ? 1 : zeroExampleCarrierCount, detail ? 1 : 0)) {
                        fail("Native resource viewport was rejected"); return
                    }
                    gridStep++
                    return
                }
                if (view.grid.first_carrier !== firstZeroExampleCarrier) return
                const cell = view.grid.cells.find(c => c.frame_symbol === complementarySymbol && c.physical_carrier === firstZeroExampleCarrier)
                if (!cell || cell.role !== "complementary") { fail("Expected the original complementary cell"); return }
                if (detail && (view.grid.frame_bits !== 2558 || view.grid.grant_bits !== 5116
                    || cell.grant_symbol !== 9 || String(cell.prefix_start_sample) !== "38592"
                    || String(cell.useful_start_sample) !== "38784" || cell.cell_loading !== 1)) {
                    fail("Grant timing or capacity disagrees with the independent 25 kHz fixture"); return
                }
                const rect = view.cellRectangle(cell)
                view.inspectAt(rect.x + rect.width/2, rect.y + rect.height/2)
            }
            if (scenario === "advanced" && (!workspace.snapshot || !workspace.snapshot.canonical)) return
            if (scenario === "ucd-detail") {
                const chart = workspace.frequencyView
                const hole = workspace.profile.spans.find(span => span.role === "excluded")
                if (!chart || chart.selectedBin !== hole.first || chart.visibleBins >= workspace.profile.fft_bins) {
                    fail("Selection or viewport changed during a passive poll")
                    return
                }
            }
            phase++
        } else if (phase === 4) {
            if (pilotCase && (!workspace.pilotView || !workspace.pilotView.inspection(workspace.pilotView.detailIndex,workspace.pilotView.detailGrid))) {
                fail("Pilot inspection was lost after a passive refresh")
                return
            }
            capture()
        }
    }
}
