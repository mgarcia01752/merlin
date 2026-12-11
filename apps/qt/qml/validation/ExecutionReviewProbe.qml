/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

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
    // The long native loop processes 100 MiB through the actual receiver on the development VM.
    readonly property bool hundredMiB: scenario.includes("100-mib")
    readonly property bool longPayload: hundredMiB || scenario.includes("1-mib")
    readonly property bool captureDetails: scenario.includes("details")
    readonly property int reviewDeadlineMs: longPayload && !liveFooter ? 60 * 60 * 1000 : 90000
    readonly property int reviewPollMs: 100
    readonly property int screenshotSettleMs: 250
    // Independent acceptance vector checked against both native reports.
    readonly property bool reviewRejection: scenario.includes("popup") || scenario.includes("retry")
    readonly property bool popupOnly: scenario.includes("popup")
    readonly property bool millionBitRun: reviewRejection && !downstream
    readonly property string reportedAmountBits: "1000000"
    // The paired 50 kHz project's seeded RxMER at IUC 9 yields 130 errors in
    // 1,500 bytes through the native API. All ideal reference runs expect zero.
    readonly property string expectedErrorBits: scenario === "upstream-paired-iuc9-details-dark" ? "130" : "0"
    // The largest unsigned bit count overflows the physical schedule in this configuration.
    readonly property string invalidAmount: downstream ? "0" : "18446744073709551615"
    readonly property string inputBytes: "1500"
    readonly property string longPayloadMiB: hundredMiB ? "100" : "1"
    readonly property string receiptBits: longPayload ? (hundredMiB ? "838860800" : "8388608") : millionBitRun ? reportedAmountBits : "12000"
    property double startedAt: Date.now()
    property double readyAt: 0
    property string stage: "load"
    readonly property bool liveDetails: scenario.includes("live-details")
    readonly property bool liveFooter: scenario.includes("live-footer")
    property string firstLiveCounter: ""
    property bool liveImageSaved: false
    property var txBlock: null
    property var rxBlock: null
    property bool sawTx: false
    property bool sawRx: false
    property Connections txObserver: Connections {
        target: probe.txBlock
        function onActivityLitChanged() { if (probe.txBlock.activityLit) probe.sawTx = true }
    }
    property Connections rxObserver: Connections {
        target: probe.rxBlock
        function onActivityLitChanged() { if (probe.rxBlock.activityLit) probe.sawRx = true }
    }
    onStageChanged: console.info("Execution review stage", scenario, stage)
    interval: reviewPollMs
    repeat: true
    running: true

    // The production shell polls and then admits text through Qt.callLater. The
    // two timers can share a tick, so verify counters at footer publication.
    property Connections footerPublication: Connections {
        target: probe.liveFooter ? probe.mainWindow.runControls.presentationCoverage : null
        function onValueChanged() { probe.observePublishedFooter() }
    }

    function observePublishedFooter() {
        if (stage !== "run") return
        const controls = mainWindow.runControls
        const held = controls.presentationCoverage.value
        if (!controls.busy || !held || !held.display.live || !held.display.elapsed) return
        const state = controls.currentState
        const counter = downstream ? state.completed_symbols : state.progress && state.progress.completed_grants
        const expected = downstream ? "Symbols: " + counter : "Grants: " + counter
        if (!counter || held.identity !== controls.identity || !held.display.status.includes(expected)
                || held.display.elapsed !== controls.elapsed) return
        if (!firstLiveCounter) {
            firstLiveCounter = String(counter)
        } else if (firstLiveCounter !== String(counter) && sawTx && sawRx) {
            console.info("Execution live footer", JSON.stringify(held.display))
            stage = "capture-footer"
        }
    }

    /** Exercise the same selectors and submission path as the main workbench. */
    function submitAmount(panel, value, unit) {
        if (!downstream) Actions.onlyIuc(mainWindow.runControls.setupPopup, host.upstreamState.transmit_iuc.selected)
        Actions.enterPayload(panel, value, unit)
        Actions.setupAction(mainWindow.runControls, "simulationApply")
    }

    onTriggered: {
        try {
            if (Date.now() - startedAt > reviewDeadlineMs)
                throw new Error("Timeout during " + stage + " (" + mainWindow.runControls.status
                                + ", compared " + JSON.stringify((mainWindow.runControls.executionEditor.snapshot.progress || {}).compared_bits) + ")")
            const controls = mainWindow.runControls
            const panel = controls.executionEditor
            if (scenario.startsWith("downstream-spectrum-")) {
                const wb = mainWindow.workbench
                const tx = wb && wb.transmitterPopup
                const sa = tx && tx.spectrumPopup
                if (stage === "load" && wb && controls.canStart) {
                    theme.dark = true
                    mainWindow.width = desktopWidth
                    mainWindow.height = desktopHeight
                    Actions.click(Actions.item(wb, "transmitterBlock"), "CMTS Transmitter")
                    stage = "tx-spectrum"
                } else if (stage === "tx-spectrum" && tx.opened) {
                    tx.openSpectrum(0)
                    stage = "trace"
                } else if (stage === "trace" && sa.opened && sa.viewport.linear_y_ticks) {
                    if (scenario.includes("mapped")) sa.selectFrequencyAxis(true)
                    if (scenario.includes("zoom")) {
                        const quarter = Math.floor(sa.viewport.total / 4)
                        sa.showView(quarter, quarter)
                    }
                    const linear = scenario.includes("linear")
                    const plot = Actions.popupItem(sa,"saSpectrumPlot")
                    if (!(Math.abs(sa.viewport.rbw_hz - 30000) < 0.01)) throw new Error("Wrong default downstream RBW")
                    if (scenario.includes("details")) {
                        Actions.item(plot, "spectrumRbw").activated(1)
                        if (!(Math.abs(sa.viewport.rbw_hz - 60000) < 0.01)) throw new Error("Downstream RBW did not change")
                    }
                    Actions.click(Actions.item(sa.footer,"saDetails"), "Details")
                    if (linear) Actions.click(Actions.popupItem(plot.detailsPopup, "spectrumLinearScale"), "Linear")
                    if (Actions.popupItem(plot.detailsPopup, "spectrumDbmvScale").checked === linear)
                        throw new Error("Wrong downstream scale")
                    if (scenario.includes("details")) {
                        Actions.popupItem(plot.detailsPopup, "spectrumWindow").activated(1)
                        if (!sa.viewport.summary.includes("Hamming")) throw new Error("Downstream window did not change")
                        Actions.popupItem(plot.detailsPopup,"spectrumWindow").activated(plot.windowKeys.indexOf("kaiser"))
                        const beta=Actions.popupItem(plot.detailsPopup,"spectrumKaiserBeta")
                        beta.text="12"
                        beta.editingFinished()
                        if (!sa.viewport.summary.includes("Kaiser") || !(sa.viewport.window_calibration.enbw_bins > 2))
                            throw new Error("Downstream Kaiser beta did not update the retained spectrum")
                    } else {
                        plot.detailsPopup.close()
                    }
                    console.info("MERLIN_DS_SPECTRUM", sa.viewport.voltage_reference, sa.viewport.count)
                    readyAt = Date.now()
                    stage = "spectrum-image"
                } else if (stage === "spectrum-image" && Date.now() - readyAt >= screenshotSettleMs) {
                    stop()
                    if (!renderRoot.grabToImage(result => Qt.exit(result.saveToFile(png) ? 0 : 1)))
                        throw new Error("Could not capture the downstream spectrum")
                }
                return
            }
            if (stage === "load" && scenario.includes("startup-footer")) {
                if (!host.selectDirection(direction) || controls.direction !== direction || !controls.contextCurrent) return
                const configured = !scenario.includes("empty")
                if (configured && !controls.canStart) return
                const setupButton = Actions.item(controls,"directionSimulationSetup")
                const planButton = Actions.item(controls,"directionPlanProgress")
                if (!setupButton?.visible || !planButton?.visible || setupButton.enabled !== configured
                        || planButton.enabled !== configured || controls.canStart !== configured)
                    throw new Error("Unexpected footer readiness for " + direction)
                theme.dark = !scenario.includes("light")
                mainWindow.width = scenario.includes("narrow") ? mainWindow.minimumWidth : desktopWidth
                mainWindow.height = scenario.includes("narrow") ? mainWindow.minimumHeight : desktopHeight
                if (scenario.includes("editor")) Actions.openSetup(controls)
                stage = "capture"
                readyAt = Date.now()
                return
            }
            if (stage === "load") {
                if (!host.selectDirection(direction) || !panel || panel.direction !== direction
                        || !panel.available || panel.busy || !controls.canStart) return
                theme.dark = !scenario.includes("light")
                mainWindow.width = scenario.includes("narrow") ? mainWindow.minimumWidth : desktopWidth
                mainWindow.height = scenario.includes("narrow") ? mainWindow.minimumHeight : desktopHeight
                if (!controls.setupPopup.opened) {
                    if (!controls.setupPopup.visible) Actions.openSetup(controls)
                    return
                }
                if (reviewRejection) {
                    submitAmount(panel, invalidAmount, "bits")
                    stage = "rejection"
                } else {
                    submitAmount(panel, longPayload ? longPayloadMiB : inputBytes, longPayload ? "MiB" : "bytes")
                    stage = "plan"
                }
            } else if (stage === "rejection") {
                const popup = mainWindow.workbenchErrorPopup
                if (!popup.visible || !popup.message) return
                if (panel.amountInput.text !== invalidAmount || (downstream && controls.canStart)
                        || (!downstream && !controls.setupPopup.opened))
                    throw new Error("The rejected draft was lost or enabled Start")
                console.info("Execution rejection", popup.message)
                readyAt = Date.now()
                if (popupOnly) {
                    stage = "capture"
                } else {
                    popup.close()
                    stage = "correct"
                }
            } else if (stage === "correct") {
                // Allow ordinary shell polling after dismissal before correcting the draft.
                if (Date.now() - readyAt < theme.sessionPollIntervalMs * 2) return
                if (mainWindow.workbenchErrorPopup.visible || panel.amountInput.text !== invalidAmount)
                    throw new Error("Polling repeated the error or replaced the draft")
                submitAmount(panel, millionBitRun ? reportedAmountBits : inputBytes,
                             millionBitRun ? "bits" : "bytes")
                stage = "plan"
            } else if (stage === "plan") {
                if (!panel.snapshot.pending && !panel.awaitingApply && panel.snapshot.error) throw new Error(panel.snapshot.error)
                if (panel.blocksStart || panel.busy || !panel.snapshot.plans?.length || !controls.canStart
                        || !controls.contextCurrent || !host.accepts(direction, controls.identity)) return
                if (panel.snapshot.plans[0].policy.requested_bits !== receiptBits)
                    throw new Error("Native planning lost the input quantity")
                if (scenario.includes("preview-details")) {
                    readyAt = Date.now()
                    stage = "capture"
                    Actions.openProgress(controls, !downstream)
                    return
                }
                if (liveFooter) {
                    const page = downstream ? mainWindow.tabs.downstreamItem : mainWindow.tabs.upstreamItem
                    txBlock = Actions.item(page, downstream ? "sourceBlock" : "upstreamSourceBlock")
                    rxBlock = Actions.item(page, downstream ? "verificationBlock" : "upstreamVerificationBlock")
                    if (!txBlock || !rxBlock || txBlock.activityLit || rxBlock.activityLit)
                        throw new Error("PRBS activity lights must be present and idle before Start")
                }
                controls.actionRequested("start", direction, controls.identity)
                if (host.presentation.feedbackIsError) throw new Error(host.presentation.feedbackMessage)
                stage = "run"
            } else if (stage === "run") {
                const result = panel.snapshot.progress
                if (!panel.snapshot.pending && !panel.awaitingApply && panel.snapshot.error) throw new Error(panel.snapshot.error)
                if (liveFooter) {
                    if (!controls.busy && result && result.requested_bits === receiptBits && result.compared_bits === receiptBits)
                        throw new Error("Run completed before two active footer updates were observed")
                    return
                }
                if (liveDetails && !liveImageSaved && controls.busy && result && Number(result.grants) > 0
                        && Number(result.transmitted_bits) < Number(receiptBits)) {
                    Actions.openProgress(controls, !downstream)
                    readyAt = Date.now()
                    stage = "live"
                    return
                }
                if (controls.busy || !result) return
                if (result.compared_bits !== receiptBits) {
                    if (result.requested_bits === receiptBits && !controls.currentState.preparing)
                        throw new Error("Run finished before full comparison: " + JSON.stringify(result))
                    return
                }
                if (result.error_bits !== expectedErrorBits || result.transmitted_bits !== receiptBits)
                    throw new Error("Expected " + receiptBits + " transmitted bits and " + expectedErrorBits
                                    + " errors, received " + JSON.stringify(result))
                if (liveDetails) {
                    if (!liveImageSaved) throw new Error("No actual in-progress result was captured")
                    console.info("Execution review", JSON.stringify(panel.snapshot))
                    stop()
                    Qt.exit(0)
                    return
                }
                if (panel.detailsPopup.visible) throw new Error("Apply or completion opened the results")
                if (captureDetails) {
                    console.info("Opening execution results", scenario)
                    Actions.openProgress(controls, !downstream)
                }
                readyAt = Date.now()
                stage = "capture"
            } else if (stage === "capture-footer") {
                if (!controls.busy || panel.detailsPopup.visible)
                    throw new Error("Live footer capture lost the active main window")
                stage = "saving-footer"
                if (!renderRoot.grabToImage(function(image) {
                    if (!image.saveToFile(png)) { Qt.exit(1); return }
                    controls.actionRequested("pause", direction, controls.identity)
                    stage = "pause-footer"
                })) throw new Error("Could not capture the running footer")
            } else if (stage === "pause-footer" && controls.paused) {
                const paused = controls.presentationCoverage.value.display
                if (!paused.status.includes("paused") || !paused.elapsed.length || !controls.liveProgress.length) return
                if (txBlock.activityLit || rxBlock.activityLit) throw new Error("Paused PRBS light remained active")
                console.info("Observed independent TX and RX activity before pause", sawTx, sawRx)
                console.info("Execution paused footer", JSON.stringify(paused))
                controls.actionRequested("stop", direction, controls.identity)
                stage = "terminal-footer"
            } else if (stage === "terminal-footer" && !controls.busy) {
                const terminal = controls.presentationCoverage.value.display
                if (terminal.status !== controls.status || terminal.elapsed.length || controls.liveProgress.length) return
                if (txBlock.activityLit || rxBlock.activityLit) throw new Error("Terminal PRBS light remained active")
                console.info("Execution terminal footer", JSON.stringify(terminal))
                stop()
                Qt.exit(0)
            } else if (stage === "live" && Date.now() - readyAt >= screenshotSettleMs) {
                if (!panel.detailsPopup.visible || !controls.busy)
                    throw new Error("Live Plan/progress dialog unavailable")
                console.info("Execution live progress", JSON.stringify(panel.snapshot.progress))
                stage = "saving-live"
                if (!panel.detailsPopup.contentItem.parent.grabToImage(function(result) {
                    liveImageSaved = result.saveToFile(png)
                    panel.detailsPopup.close()
                    stage = "run"
                })) throw new Error("Could not render the live Plan/progress dialog")
            } else if (stage === "capture" && Date.now() - readyAt >= screenshotSettleMs) {
                if (scenario.includes("startup-footer")) {
                    const narrow = scenario.includes("narrow")
                    const plan = Actions.item(controls, "directionPlanProgress")
                    const configure = Actions.item(controls, "directionConfigure")
                    const planAboveActions = plan.y + plan.height <= configure.y
                    if (controls.compactFooter !== narrow || planAboveActions !== narrow)
                        throw new Error("Unexpected footer row placement at width " + mainWindow.width)
                }
                stop()
                console.info("Execution review", JSON.stringify(panel.snapshot))
                const surface = captureDetails ? panel.detailsPopup.contentItem.parent : renderRoot
                if (!surface.grabToImage(result => Qt.exit(result.saveToFile(png) ? 0 : 1)))
                    throw new Error("Qt could not grab the rendered window")
            }
        } catch (error) {
            stop()
            console.error("Execution review failed", String(error))
            Qt.exit(1)
        }
    }
}
