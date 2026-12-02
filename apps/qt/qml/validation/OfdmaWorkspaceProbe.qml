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
            console.info("OFCFG review", JSON.stringify({scenario:scenario,
                width:mainWindow.width,height:mainWindow.height,
                scheduled:workspace.snapshot.selected_iuc,viewed:workspace.viewed,
                input:workspace.snapshot.metadata.input_mode,generation:acceptedGeneration}))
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
            mainWindow.width = scenario === "narrow" ? narrowWidth : desktopWidth
            mainWindow.height = scenario === "narrow" ? narrowHeight : desktopHeight
            theme.dark = !scenario.includes("light")
            phase++
        } else if (phase === 1 && host.upstreamState.configured && !host.upstreamState.preparing) {
            host.selectDirection("upstream")
            acceptedGeneration = String(host.upstreamState.generation)
            if (host.upstreamView && host.upstreamView.openConfigurationWorkspace(scenario.startsWith("ucd") ? "ucd" : "overview"))
                phase++
        } else if (phase === 2 && workspace && workspace.ready) {
            if (scenario === "ucd-detail") {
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
            if (scenario === "invalid" && !host.upstreamState.error) return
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
            capture()
        }
    }
}
