/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

// Explicit review mode. Drive a real loaded project's receiver and read native results.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    // Independent anchors in examples/cli/upstream/us-synthetic-playback.json.
    readonly property int playbackFixtureCarrier: 128
    readonly property real playbackFixtureFirstDb: 35
    readonly property real playbackToleranceDb: 1e-9
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int deadlineMs: 90000
    readonly property int settleMs: 200
    readonly property int pollMs: 40
    readonly property var view: host.upstreamView
    readonly property var receiver: view ? view.sectionDialogs.receiver : null
    readonly property var popup: view ? view.performanceInstrument : null
    property string stage: "load"
    property double started: Date.now()
    property double settled: 0
    property bool stopped: false
    interval: pollMs
    repeat: true
    running: true

    function expect(value, reason) {
        if (!value) throw new Error(reason)
    }
    function action() {
        const pending = [receiver.contentItem]
        while (pending.length) {
            const item = pending.pop()
            if (item.objectName === "upstreamIucPerformanceOpen") return item
            for (const child of item.children || []) pending.push(child)
        }
        return null
    }
    function capture(info) {
        stop()
        expect(renderRoot.grabToImage(result => {
            if (!result.saveToFile(png)) { console.error("IUC Performance PNG save failed"); Qt.exit(1); return }
            console.info("IUC Performance review", JSON.stringify(info))
            Qt.exit(0)
        }), "Could not capture the actual window")
    }
    onTriggered: {
        try {
            expect(Date.now() - started < deadlineMs, "Timeout in " + stage + " (" + host.upstreamState.error + ")")
            host.poll()
            const state = host.upstreamState
            if (stage === "load") {
                if (!view || !state.can_start) return
                mainWindow.width = scenario.includes("minimum") ? mainWindow.minimumWidth : desktopWidth
                mainWindow.height = scenario.includes("minimum") ? mainWindow.minimumHeight : desktopHeight
                theme.dark = !scenario.includes("light")
                expect(host.selectDirection("upstream"), "Upstream selection refused")
                if (scenario.includes("disabled")) {
                    view.openSection("receiver")
                    stage = "receiver"
                } else {
                    expect(host.runAction("start", "upstream", host.presentation.upstreamIdentity), "Start refused")
                    stage = "run"
                }
            } else if (stage === "run") {
                if (scenario.includes("partial") && !stopped && state.progress && state.progress.completed_grants > 0) {
                    expect(host.runAction("stop", "upstream", host.presentation.upstreamIdentity), "Stop refused")
                    stopped = true
                }
                if (!state.result || state.busy || state.application_busy) return
                expect(state.result.iuc_performance_available, "Real run has no applicable observations")
                view.openSection("receiver")
                stage = "receiver"
            } else if (stage === "receiver") {
                if (!receiver.opened || !receiver.editable) return
                const entry = action()
                expect(entry && entry.visible, "Missing CMTS Receiver instrument")
                expect(entry.enabled === !scenario.includes("disabled"), "Unexpected result gate")
                if (scenario.includes("entry") || scenario.includes("disabled")) stage = "captureEntry"
                else { entry.clicked(); stage = "instrument" }
                settled = Date.now()
            } else if (stage === "captureEntry" && Date.now() - settled > settleMs) {
                capture({scenario:scenario, enabled:action().enabled, native:state.result})
            } else if (stage === "instrument" && popup.opened && popup.matched) {
                const s = popup.snapshot, f = s.fec, v = s.verification
                expect(s.upstream_channel_id != null, "The saved UCD lost its channel ID")
                expect(f.total_cw === f.clean_cw + f.ccw + f.ufec, "FEC partition")
                expect(v.bit_errors === state.result.bit_errors && v.compared_source_bits === state.result.bits_tested
                       && v.ber === state.result.ber && s.run_status === state.result.status, "Native report differs from UI")
                if (scenario.includes("alternate-iuc")) expect(s.iuc === 13, "Expected the second scheduled IUC from this fixture")
                if (scenario.includes("failure")) expect(f.ufec > 0, "Fixture produced no decoder failures")
                if (scenario.includes("partial")) expect(stopped && popup.partial && f.total_cw > 0, "No usable stopped prefix")
                if (scenario.includes("fec-only")) expect(f.total_cw > 0 && popup.carrierPlot.missingReason.length, "Expected unavailable actual MER")
                if (scenario.includes("reference")) {
                    expect(s.viewport.reference.some(value => value !== null), "Unavailable configured reference")
                    if (scenario.includes("dynamic-reference")) {
                        expect(s.rxmer_reference.time_varying && s.rxmer_reference.playback_symbol === 0,
                            "Missing native physical grant-relative playback symbol")
                        expect(Math.abs(s.viewport.reference[playbackFixtureCarrier - s.viewport.start]
                            - playbackFixtureFirstDb) < playbackToleranceDb, "Rendered reference differs from the original symbol-zero source")
                        expect(s.rxmer_reference.contributors.length > 0 && popup.referenceCaption.endsWith("symbol 0"),
                            "Missing native contributor or physical-symbol caption")
                    }
                    popup.showReference = true
                }
                if (scenario.includes("mixed")) expect(s.legend.filter(value => value.allocation === "allocated").length > 1, "Expected mixed scheduled loading")
                if (scenario.includes("decoder")) popup.decoderDetails = true
                settled = Date.now()
                stage = "capture"
            } else if (stage === "capture" && Date.now() - settled > settleMs) {
                const s = popup.snapshot
                capture({scenario:scenario, width:mainWindow.width, height:mainWindow.height,
                    run:s.run_id, generation:popup.envelope.configuration_generation, status:s.run_status,
                    iuc:s.iuc, channel:s.upstream_channel_id, spacing:s.spacing_hz, firstGrant:s.first_grant_id, started:s.started_grants,
                    completed:s.completed_grants, fec:s.fec, compared:s.verification.compared_source_bits,
                    errors:s.verification.bit_errors, ber:s.verification.ber, legend:s.legend,
                    first:s.viewport.start, count:s.viewport.count, inspected:popup.carrierPlot.measuredValue(),
                    reference:s.rxmer_reference, configuredAtCarrier:s.viewport.reference[popup.carrierPlot.selected]})
            }
        } catch (error) { stop(); console.error("IUC Performance review failed", scenario, stage, error); Qt.exit(1) }
    }
}
