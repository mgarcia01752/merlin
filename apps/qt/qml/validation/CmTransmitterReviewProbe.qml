/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

// Explicit desktop checkpoint over an actual opened upstream project and retained run.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int deadlineMs: 90000
    readonly property int uiPollMs: 80
    readonly property int layoutSettleMs: 250
    readonly property var workbench: host.upstreamView
    readonly property var popup: workbench ? workbench.sectionDialogs.transmitter : null
    property string phase: "load"
    property double started: Date.now()
    property double settled: 0
    interval: uiPollMs
    repeat: true
    running: true

    function check(condition, message) {
        if (!condition) throw new Error(message)
    }

    function capture() {
        stop()
        check(renderRoot.grabToImage(result => {
            if (!result.saveToFile(png)) { console.error("CM TX capture failed", png); Qt.exit(1); return }
            console.info("CM transmitter review", scenario, png, host.upstreamState.result.run)
            Qt.exit(0)
        }), "Could not capture the native application")
    }

    onTriggered: {
        try {
            host.poll()
            const state = host.upstreamState
            check(Date.now() - started < deadlineMs, "Timed out during " + phase)
            if (state.error) throw new Error(state.error)
            if (phase === "load" && workbench && state.can_start) {
                check(host.selectDirection("upstream"), "Direction unavailable")
                mainWindow.width = scenario.includes("narrow") ? mainWindow.minimumWidth : desktopWidth
                mainWindow.height = scenario.includes("narrow") ? mainWindow.minimumHeight : desktopHeight
                theme.dark = !scenario.includes("light")
                if (!Actions.readyForScheduledIuc(mainWindow.runControls, state)) return
                check(host.runAction("start", "upstream", host.presentation.upstreamIdentity), "Start failed")
                phase = "run"
            } else if (phase === "run" && state.has_result && state.can_start) {
                check(workbench.openSection("transmitter"), "CM transmitter could not open")
                phase = "path"
            } else if (phase === "path" && popup.opened && popup.currentPath) {
                const plots = popup.observation.plots
                check(plots.TxGrid.points.length && plots.TxPreEq.points.length && plots.TxOutput.points.length,
                    "Expected saved-project transmitter taps unavailable")
                check(!plots.TxUseful, "Unexpected useful-IFFT capture in this example")
                if (scenario.includes("-qam") || scenario.includes("-spectrum")) {
                    popup.openDestination(scenario.includes("-qam") ? "tx_grid" : "tx_output")
                    phase = "instrument"
                } else {
                    popup.selectedStage = popup.stagesByPlane.findIndex(stage => stage.tap === "TxGrid")
                    settled = Date.now()
                    phase = "capture"
                }
            } else if (phase === "instrument" && host.instrumentState.status === "ready") {
                const snapshot = host.instrumentState.snapshot
                const qam = scenario.includes("-qam")
                if (snapshot.kind !== (qam ? "qam" : "spectrum")) return
                check(snapshot.status === "ready" && snapshot.selection.tap === (qam ? "TxGrid" : "TxOutput"),
                    "Transmitter instrument selected an incorrect or unavailable plane")
                check(qam ? snapshot.scatter.points.length : snapshot.viewport.points.length, "Empty instrument")
                settled = Date.now()
                phase = "capture"
            } else if (phase === "capture" && Date.now() - settled >= layoutSettleMs) {
                capture()
            }
        } catch (error) {
            stop()
            console.error("CM transmitter review", scenario, phase, error)
            Qt.exit(1)
        }
    }
}
