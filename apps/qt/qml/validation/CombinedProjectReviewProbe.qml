/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

// Drives the same native chooser, Start, Simulation Setup and receiver actions as the desktop.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property bool initial: scenario === "combined-initial"
    readonly property bool alternate: scenario === "combined-alternate"
    readonly property var controls: mainWindow.runControls
    readonly property var receiver: host.upstreamView?.sectionDialogs.receiver
    readonly property var instrument: host.upstreamView?.performanceInstrument
    readonly property int targetIuc: initial || alternate ? 9 : 13
    readonly property int fullPayloadBits: 1024 * 1024 * 8
    readonly property int exampleDownstreamBits: 1500 * 8
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int navigationDeadlineMs: 120000
    readonly property int executionDeadlineMs: 30 * 60 * 1000
    property string stage: "open"
    property double since: Date.now()
    property var downResult
    property string downSession
    property double settleMs: 350
    interval: 150
    running: true
    repeat: true

    function advance(value) {
        stage = value
        since = Date.now()
        console.info("MERLIN_COMBINED_STAGE", value)
    }
    function require(condition, message) {
        if (!condition) throw new Error(message)
    }
    function capture(direction, next) {
        advance("capturing")
        const path = direction === "downstream" ? png : png.replace(/\.png$/, "-upstream.png")
        require(renderRoot.grabToImage(result => {
            if (!result.saveToFile(path)) { console.error("Screenshot failed",path); Qt.exit(1); return }
            advance(next)
        }), "Cannot capture native window")
    }
    function start(direction) {
        if (mainWindow.selectedDirection !== direction || !controls.contextCurrent || !controls.canStart) return false
        const button = Actions.item(controls, "directionStart")
        if (!button?.visible || !button.enabled) return false
        Actions.click(button, "Start")
        return true
    }
    onTriggered: {
        try {
            require(Date.now() - since < (stage.endsWith("Run") ? executionDeadlineMs : navigationDeadlineMs), "Timeout in " + stage)
            if (!mainWindow.workbench || !controls.contextCurrent) return
            if (mainWindow.workbenchErrorPopup.visible) throw new Error(mainWindow.workbenchErrorPopup.message)
            host.poll()
            const us = host.upstreamState
            const setup = controls.setupPopup
            if (stage === "open") {

                console.info("MERLIN_COMBINED_PICKER", "open")
                require(mainWindow.routeFile("open",false), "File Open was refused")
                advance("loaded")
            } else if (stage === "loaded" && mainWindow.combinedAttached && us.can_start) {
                theme.dark = initial
                mainWindow.width = initial ? desktopWidth : mainWindow.minimumWidth
                mainWindow.height = initial ? desktopHeight : mainWindow.minimumHeight
                const ds = JSON.parse(host.downstreamBackend.poll())
                require(!us.has_result && !ds.result && !us.history_count, "Previous results survived Open")
                require(us.transmit_iuc.selected === targetIuc, "Wrong saved IUC")
                downSession = host.presentation.downstreamIdentity
                host.selectDirection("downstream")
                advance("dsStart")
            } else if (stage === "dsStart" && start("downstream")) {
                advance("dsRun")
            } else if (stage === "dsRun") {
                const ds = JSON.parse(host.downstreamBackend.poll())
                if (ds.busy || !ds.result) return
                downResult = ds.result
                require(alternate ? downResult.bits_tested > 0 : downResult.bits_tested === exampleDownstreamBits, "Wrong DS receiver total")
                console.info("MERLIN_COMBINED_DS", JSON.stringify({bits:downResult.bits_tested,errors:downResult.bit_errors,session:downSession,run:downResult.run}))
                host.downstreamView.pollRun()
                host.downstreamView.verificationPopup.openChecked()
                advance("dsImage")
            } else if (stage === "dsImage" && host.downstreamView.verificationPopup.opened && Date.now()-since > settleMs) {
                capture("downstream","switch")
            } else if (stage === "switch") {
                host.downstreamView.verificationPopup.close()
                host.selectDirection("upstream")
                advance("usStart")
            } else if (stage === "usStart" && Actions.readyForScheduledIuc(controls, us) && start("upstream")) {
                advance("usRun")
            } else if (stage === "usRun" && us.result && !us.busy && !us.application_busy) {
                host.upstreamView.openSection("receiver")
                advance("receiver")
            } else if (stage === "receiver" && receiver.opened) {
                Actions.click(Actions.popupItem(receiver,"upstreamIucPerformanceOpen"),"IUC Performance")
                advance("instrument")
            } else if (stage === "instrument" && instrument.opened && instrument.matched && Date.now()-since > settleMs) {
                const s = instrument.snapshot
                console.info("MERLIN_COMBINED_OBSERVED", JSON.stringify({iuc:s.iuc, bits:s.verification.compared_source_bits, errors:s.verification.bit_errors, reference:!!s.rxmer_reference, status:s.run_status, ufec:s.fec.ufec}))
                require(s.iuc === targetIuc && s.verification.compared_source_bits === fullPayloadBits && s.rxmer_reference, "Wrong scientific result")
                require(instrument.envelope.run === us.result.run && instrument.envelope.session_token === host.presentation.upstreamIdentity, "Stale instrument")
                console.info("MERLIN_COMBINED_US", JSON.stringify({iuc:s.iuc,bits:s.verification.compared_source_bits,errors:s.verification.bit_errors,ufec:s.fec.ufec,spacing:s.spacing_hz,session:instrument.envelope.session_token,run:us.result.run}))
                capture("upstream","afterResults")
            } else if (stage === "afterResults") {
                instrument.close()
                receiver.close()
                advance(initial ? "setup" : "finish")
            } else if (stage === "setup") {
                Actions.openSetup(controls)
                advance("choices")
            } else if (stage === "choices" && setup.opened) {
                const selector = Actions.popupItem(setup,"upstreamTransmitIuc")
                if (!selector?.enabled) return
                Actions.onlyIuc(setup, 13)
                Actions.setupAction(controls,"simulationPreview")
                advance("preview")
            } else if (stage === "preview" && setup.draftPlan && !setup.pending) {
                Actions.setupAction(controls,"simulationApply")
                advance("saveAs")
            } else if (stage === "saveAs" && !setup.visible && us.transmit_iuc.selected === 13) {
                require(host.presentation.downstreamIdentity === downSession && JSON.parse(host.downstreamBackend.poll()).result.bits_tested === downResult.bits_tested, "Upstream edit changed DS")
                console.info("MERLIN_COMBINED_PICKER","save")
                require(mainWindow.routeFile("save",true),"Save As was refused")
                advance("save")
            } else if (stage === "save" && !mainWindow.combinedSaving) {
                require(mainWindow.routeFile("save",false),"Save was refused")
                advance("finish")
            } else if (stage === "finish" && !mainWindow.combinedSaving) {
                stop()
                console.info("MERLIN_COMBINED_COMPLETE",scenario)
                // The single-IUC selection dirties only the isolated alternate review.
                if (alternate) Qt.exit(0)
                else mainWindow.close()
            }
        } catch (error) {
            stop()
            console.error("Combined project review failed", stage, error)
            Qt.exit(1)
        }
    }
}
