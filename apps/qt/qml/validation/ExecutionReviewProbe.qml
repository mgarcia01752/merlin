/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

// Drive the production shell, native adapters and accepted project. Output is a real window grab.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property bool downstream: scenario.startsWith("downstream")
    readonly property string direction: downstream ? "downstream" : "upstream"
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int reviewDeadlineMs: 90000
    readonly property int reviewPollMs: 100
    readonly property int screenshotSettleMs: 250
    // Independent acceptance vector checked against both native reports.
    readonly property string inputBytes: "1500"
    readonly property string receiptBits: "12000"
    property double startedAt: Date.now()
    property double readyAt: 0
    property string stage: "load"
    interval: reviewPollMs
    repeat: true
    running: true

    onTriggered: {
        try {
            if (Date.now() - startedAt > reviewDeadlineMs)
                throw new Error("Timeout during " + stage + " (" + mainWindow.runControls.status
                                + ", compared " + JSON.stringify((mainWindow.runControls.executionEditor.snapshot.progress || {}).compared_bits) + ")")
            const controls = mainWindow.runControls
            const panel = controls.executionEditor
            if (stage === "load") {
                if (!host.selectDirection(direction) || !panel || panel.direction !== direction
                        || !panel.available || panel.busy || !controls.canStart) return
                theme.dark = !scenario.includes("light")
                mainWindow.width = scenario.includes("narrow") ? mainWindow.minimumWidth : desktopWidth
                mainWindow.height = scenario.includes("narrow") ? mainWindow.minimumHeight : desktopHeight
                panel.modeField.currentIndex = 1
                panel.modeField.activated(1)
                panel.amountInput.text = inputBytes
                panel.amountInput.textEdited()
                panel.unitField.currentIndex = 1
                panel.unitField.activated(1)
                panel.submit(true)
                stage = "plan"
            } else if (stage === "plan") {
                if (panel.snapshot.error) throw new Error(panel.snapshot.error)
                if (panel.blocksStart || panel.busy || !panel.snapshot.plans.length || !controls.canStart
                        || !controls.contextCurrent || !host.accepts(direction, controls.identity)) return
                if (panel.snapshot.plans[0].policy.requested_bits !== receiptBits)
                    throw new Error("Native planning lost the input quantity")
                controls.actionRequested("start", direction, controls.identity)
                if (host.presentation.feedbackIsError) throw new Error(host.presentation.feedbackMessage)
                stage = "run"
            } else if (stage === "run") {
                const result = panel.snapshot.progress
                if (panel.snapshot.error) throw new Error(panel.snapshot.error)
                if (controls.busy || !result || result.compared_bits !== receiptBits) return
                if (result.error_bits !== "0" || result.transmitted_bits !== receiptBits)
                    throw new Error("Actual run disagrees with the 1500-byte test input")
                readyAt = Date.now()
                stage = "capture"
            } else if (stage === "capture" && Date.now() - readyAt >= screenshotSettleMs) {
                stop()
                console.info("Execution review", JSON.stringify(panel.snapshot))
                if (!renderRoot.grabToImage(result => Qt.exit(result.saveToFile(png) ? 0 : 1)))
                    throw new Error("Qt could not grab the rendered window")
            }
        } catch (error) {
            stop()
            console.error("Execution review failed", String(error))
            Qt.exit(1)
        }
    }
}
