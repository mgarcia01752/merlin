/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

// Drive the shipped selector and receiver in one native session per master project.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png

    readonly property var expectedIucs: [9, 10, 11, 12, 13]
    readonly property int spacingKhz: Number(scenario.split("-").pop())
    readonly property int targetIuc: expectedIucs[position]
    readonly property var controls: mainWindow.runControls
    readonly property var view: host.upstreamView
    readonly property var receiver: view ? view.sectionDialogs.receiver : null
    readonly property var instrument: view ? view.performanceInstrument : null
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int settleMs: 300
    readonly property int navigationDeadlineMs: 4 * 60 * 1000
    readonly property int runDeadlineMs: 30 * 60 * 1000

    property string stage: "clean"
    property int position: 0
    property bool reopened: false
    property string masterPath: ""
    property string savedPath: ""
    property string masterSession: ""
    property string oldGeneration: ""
    property double since: Date.now()
    property double runStarted: 0
    property double runCompleted: 0
    property bool sawBusySelector: false
    property bool capturePending: false
    property FullWidthProjectReview review: FullWidthProjectReview {
        host: probe.host
        mainWindow: probe.mainWindow
        scenario: "full-width-" + probe.spacingKhz + "k-" + String(probe.targetIuc).padStart(2, "0")
    }
    interval: review.guiPollMs
    repeat: true
    running: true

    function advance(next) {
        stage = next
        since = Date.now()
    }

    function item(root, name) {
        const pending = [root]
        while (pending.length) {
            const child = pending.pop()
            if (child && child.objectName === name) return child
            for (const descendant of (child && child.children) || []) pending.push(descendant)
        }
        return null
    }

    function click(root, name) {
        const button = item(root, name)
        review.require(button && button.visible && button.enabled, name + " unavailable")
        button.clicked()
    }

    function capture(suffix, next) {
        const destination = suffix ? png.replace(/\.png$/, "-" + suffix + ".png") : png
        capturePending = true
        review.require(renderRoot.grabToImage(result => {
            if (!result.saveToFile(destination)) {
                console.error("Cannot save rendered screenshot", destination)
                Qt.exit(1)
                return
            }
            console.info("MERLIN_IUC_SELECTION_IMAGE", JSON.stringify({path:destination, iuc:targetIuc,
                dark:theme.dark, width:mainWindow.width, height:mainWindow.height}))
            capturePending = false
            advance(next)
        }), "Could not capture the real window")
    }

    function choose(state, selector) {
        const inventory = state.transmit_iuc
        review.require(inventory && inventory.editable && selector && selector.visible && selector.enabled,
                       "transmit selector unavailable")
        const actual = inventory.choices.map(choice => Number(choice.iuc))
        review.require(JSON.stringify(actual) === JSON.stringify(expectedIucs)
                       && selector.count === actual.length, "advertised inventory changed")
        for (let index = 0; index < actual.length; index++) {
            const choice = inventory.choices[index]
            review.require(choice.available && choice.label && selector.textAt(index) === choice.label,
                           "unusable advertised IUC " + actual[index])
        }
        oldGeneration = String(state.generation)
        if (reopened) {
            review.require(Number(inventory.selected) === targetIuc && !state.has_result, "wrong reopened selection")
        } else {
            selector.forceActiveFocus()
            selector.activated(actual.indexOf(targetIuc))
        }
        advance("accepted")
    }

    onTriggered: {
        try {
            if (capturePending) return
            review.require(Date.now() - since < (stage === "running" ? runDeadlineMs : navigationDeadlineMs),
                           "timeout in " + stage + " for IUC " + targetIuc)
            host.poll()
            const state = host.upstreamState
            if (mainWindow.workbenchErrorPopup.visible) throw new Error(mainWindow.workbenchErrorPopup.message)
            if (state.error) throw new Error(state.error)
            if (state.project && state.project.status === "rejected") throw new Error("Project open rejected")
            const selector = item(controls, "upstreamTransmitIuc")
            if (stage === "clean") {
                if (!mainWindow.workbench || !controls.contextCurrent) return
                review.require(!state.has_result && !(state.project && state.project.path), "session was not clean")
                review.picker("open", "original")
                advance("opening")
            } else if (stage === "opening" || stage === "reopening") {
                if (!state.project || state.project.status !== "opened" || !state.can_start || !selector || !selector.enabled) return
                review.require(mainWindow.selectedDirection === "upstream", "master did not open upstream")
                if (reopened) {
                    review.require(state.project.path === savedPath && state.session !== masterSession, "reopen identity")
                } else {
                    masterPath = state.project.path
                    masterSession = state.session
                }
                advance("choose")
            } else if (stage === "choose") {
                choose(state, selector)
            } else if (stage === "accepted") {
                if (!state.can_start || !selector || !selector.enabled || !state.transmit_iuc
                    || Number(state.transmit_iuc.selected) !== targetIuc) return
                review.require(state.project.path === (reopened ? savedPath : masterPath), "unexpected file replacement")
                review.require(reopened || state.session === masterSession, "selection replaced project session")
                if (!reopened && position > 0) {
                    review.require(String(state.generation) !== oldGeneration, "selection reused configuration generation")
                }
                review.require(!state.result && !state.has_result && !state.progress && !instrument.matched,
                               "old run still exposed on new selection")
                review.require(selector.currentText === state.transmit_iuc.choices[position].label, "wrong visible selection")
                review.accepted = review.settings(state)
                if (!reopened && position > 0) {
                    review.require(review.accepted.plans.length === 1, "selection did not publish its grant preview")
                }
                review.progressPolls = 0
                review.lastLiveProgress = null
                // A reopened project must Start immediately. Other cases inspect the native Preview.
                if (reopened) {
                    advance("start")
                } else {
                    click(controls.executionEditor, "simulationPreview")
                    advance("preview")
                }
            } else if (stage === "preview") {
                const execution = JSON.parse(host.upstreamBackend.execution_status())
                if (execution.pending || !execution.plans.length || !state.can_start || !controls.canStart) return
                if (controls.executionEditor.detailsPopup.visible) controls.executionEditor.detailsPopup.close()
                if (position > 0) {
                    review.require(JSON.stringify(execution.plans) === JSON.stringify(review.accepted.plans),
                                   "explicit Preview differs from the automatic selection plan")
                }
                review.accepted.plans = execution.plans
                review.require(Number(execution.plans[0].policy.requested_bits) === review.requestedBits, "wrong preview policy")
                if (position === 0 || position === 1) {
                    theme.dark = position === 0
                    mainWindow.width = theme.dark ? desktopWidth : mainWindow.minimumWidth
                    mainWindow.height = theme.dark ? desktopHeight : mainWindow.minimumHeight
                    selector.popup.open()
                    advance("selectorImage")
                } else {
                    advance("start")
                }
            } else if (stage === "selectorImage" && Date.now() - since >= settleMs && selector.popup.opened) {
                capture(position === 0 ? "" : "light-compact", "closeSelector")
            } else if (stage === "closeSelector") {
                selector.popup.close()
                advance("start")
            } else if (stage === "start") {
                if (!state.can_start || !controls.canStart || !controls.contextCurrent) return
                console.info("MERLIN_IUC_SELECTION_START", JSON.stringify({iuc:targetIuc, reopened:reopened, session:state.session,
                    generation:state.generation, project:state.project.path, preview:review.accepted.plans}))
                sawBusySelector = false
                runStarted = Date.now()
                click(controls, "directionStart")
                advance("running")
            } else if (stage === "running") {
                review.observe(state)
                if (state.progress && state.busy) {
                    review.require(selector && !selector.enabled, "selection enabled during active simulation")
                    sawBusySelector = true
                }
                if (!state.result || state.busy || state.application_busy) return
                runCompleted = Date.now()
                review.require(sawBusySelector && state.result.iuc_performance_available, "no current live/terminal evidence")
                view.openSection("receiver")
                advance("receiver")
            } else if (stage === "receiver" && receiver.opened) {
                click(receiver.contentItem, "upstreamIucPerformanceOpen")
                advance("performance")
            } else if (stage === "performance" && instrument.opened && instrument.matched) {
                const s = instrument.snapshot
                // Application dispatch and scientific observation use independently allocated run IDs.
                review.require(instrument.envelope.run === state.result.run
                               && instrument.envelope.session_token === host.presentation.upstreamIdentity,
                               "receiver belongs to a different application session or dispatch")
                review.require(s.run_status === state.result.status && s.verification.bit_errors === state.result.bit_errors
                               && s.verification.compared_source_bits === state.result.bits_tested
                               && s.verification.ber === state.result.ber, "receiver/verification disagreement")
                console.info("MERLIN_IUC_SELECTION_IDENTITY", JSON.stringify({session:state.session, generation:state.generation,
                    run:s.run_id, application_run:state.result.run, instrument_generation:instrument.envelope.configuration_generation,
                    instrument_session:instrument.envelope.session_token, modulation:s.legend, wall_ms:runCompleted-runStarted,
                    reopened:reopened, selected_label:selector.currentText}))
                review.terminal(s, state)
                instrument.showReference = true
                advance("performanceImage")
            } else if (stage === "performanceImage" && Date.now() - since >= settleMs) {
                capture("iuc-" + targetIuc + (reopened ? "-reopened" : "") + "-performance", "next")
            } else if (stage === "next") {
                instrument.close()
                receiver.close()
                if (reopened) {
                    console.info("MERLIN_IUC_SELECTION_COMPLETE", savedPath)
                    stop()
                    Qt.exit(0)
                } else if (position + 1 < expectedIucs.length) {
                    position++
                    advance("choose")
                } else {
                    review.picker("save", "save-as")
                    advance("saving")
                }
            } else if (stage === "saving" && state.project.status === "saved") {
                savedPath = state.project.path
                review.require(savedPath !== masterPath, "Save As changed original project")
                reopened = true
                review.picker("open", "reopen")
                advance("reopening")
            }
        } catch (error) {
            stop()
            console.error("IUC selection review failed", scenario, stage, targetIuc, error)
            Qt.exit(1)
        }
    }
}
