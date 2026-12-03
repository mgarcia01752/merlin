/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

// Drive the shipped selector and receiver in one native session per master project.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png

    readonly property bool compareHistory: scenario.includes("-history-")
    readonly property var history: instrument?.historyView
    readonly property var viewer: view?.sectionDialogs.rxmer
    readonly property var designer: view?.sectionDialogs.rxmerDesigner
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
    property var draftPlan: null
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
            Actions.setupAction(controls, "simulationSetupCancel")
            advance("accepted")
            return
        }
        if (Number(inventory.selected) !== targetIuc) Actions.select(selector, actual.indexOf(targetIuc))
        Actions.setupAction(controls, "simulationPreview")
        advance("preview")
    }

    onTriggered: {
        try {
            if (capturePending) return
            review.require(Date.now() - since < (stage === "running" || stage === "negativeRun" ? runDeadlineMs : navigationDeadlineMs),
                           "timeout in " + stage + " for IUC " + targetIuc)
            host.poll()
            const state = host.upstreamState
            if (mainWindow.workbenchErrorPopup.visible) throw new Error(mainWindow.workbenchErrorPopup.message)
            if (state.error) throw new Error(state.error)
            if (state.project && state.project.status === "rejected") throw new Error("Project open rejected")
            const setup = controls.setupPopup
            const selector = Actions.popupItem(setup, "upstreamTransmitIuc")
            if (stage === "clean") {
                if (!mainWindow.workbench || !controls.contextCurrent) return
                review.require(!state.has_result && !(state.project && state.project.path), "session was not clean")
                review.picker("open", "original")
                advance("opening")
            } else if (stage === "opening" || stage === "reopening") {
                if (!state.project || state.project.status !== "opened" || !state.can_start) return
                review.require(mainWindow.selectedDirection === "upstream", "master did not open upstream")
                if (reopened) {
                    if (compareHistory) review.require(state.history_count === 0, "Project replacement retained history")
                    review.require(state.project.path === savedPath && state.session !== masterSession, "reopen identity")
                } else {
                    masterPath = state.project.path
                    masterSession = state.session
                }
                advance("choose")
            } else if (stage === "choose") {
                if (!setup.visible) {
                    if (!reopened && position < 2) {
                        theme.dark = position === 0
                        mainWindow.width = theme.dark ? desktopWidth : mainWindow.minimumWidth
                        mainWindow.height = theme.dark ? desktopHeight : mainWindow.minimumHeight
                    }
                    Actions.openSetup(controls)
                } else if (setup.opened) {
                    choose(state, selector)
                }
            } else if (stage === "preview") {
                if (setup.pending || !setup.draftPlan) return
                draftPlan = setup.draftPlan
                review.require(Number(draftPlan.policy.requested_bits) === review.requestedBits, "wrong preview policy")
                if (position === 0 || position === 1) {
                    selector.popup.open()
                    advance("selectorImage")
                } else {
                    advance("applyDraft")
                }
            } else if (stage === "selectorImage" && Date.now() - since >= settleMs && selector.popup.opened) {
                capture(position === 0 ? "" : "light-compact", "closeSelector")
            } else if (stage === "closeSelector") {
                selector.popup.close()
                advance("applyDraft")
            } else if (stage === "applyDraft") {
                const changed = Number(state.transmit_iuc.selected) !== targetIuc
                Actions.setupAction(controls, changed ? "simulationApply" : "simulationSetupCancel")
                advance("accepted")
            } else if (stage === "accepted") {
                if (setup.visible || !state.can_start || !state.transmit_iuc
                    || Number(state.transmit_iuc.selected) !== targetIuc) return
                review.require(state.project.path === (reopened ? savedPath : masterPath), "unexpected file replacement")
                review.require(reopened || state.session === masterSession, "selection replaced project session")
                if (!reopened && position > 0) {
                    review.require(String(state.generation) !== oldGeneration, "selection reused configuration generation")
                }
                review.require(!state.result && !state.has_result && !state.progress && !instrument.matched,
                               "old run still exposed on new selection")
                review.accepted = review.settings(state)
                if (!reopened && position > 0) {
                    review.require(JSON.stringify(review.accepted.plans) === JSON.stringify([draftPlan]),
                                   "accepted grant preview differs from the draft")
                } else if (!reopened) {
                    review.accepted.plans = [draftPlan]
                }
                review.progressPolls = 0
                review.lastLiveProgress = null
                advance("start")
            } else if (stage === "start") {
                if (!state.can_start || !controls.canStart || !controls.contextCurrent) return
                console.info("MERLIN_IUC_SELECTION_START", JSON.stringify({iuc:targetIuc, reopened:reopened, session:state.session,
                    generation:state.generation, project:state.project.path, preview:review.accepted.plans}))
                sawBusySelector = false
                runStarted = Date.now()
                Actions.click(Actions.item(controls, "directionStart"), "Start")
                advance("running")
            } else if (stage === "running") {
                review.observe(state)
                if (state.progress && state.busy) {
                    review.require(!state.transmit_iuc.editable, "selection enabled during active simulation")
                    sawBusySelector = true
                }
                if (!state.result || state.busy || state.application_busy) return
                runCompleted = Date.now()
                review.require(sawBusySelector && state.result.iuc_performance_available, "no current live/terminal evidence")
                view.openSection("receiver")
                advance("receiver")
            } else if (stage === "receiver" && receiver.opened) {
                Actions.click(Actions.popupItem(receiver, "upstreamIucPerformanceOpen"), "IUC Performance")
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
                    reopened:reopened, selected_label:state.transmit_iuc.choices[position].label}))
                review.terminal(s, state)
                instrument.showReference = true
                advance("performanceImage")
            } else if (stage === "performanceImage" && Date.now() - since >= settleMs) {
                capture("iuc-" + targetIuc + (reopened ? "-reopened" : "") + "-performance",
                    compareHistory && !reopened && position === expectedIucs.length - 1 ? "historyOpen" : "next")
            } else if (stage === "historyOpen") {
                Actions.click(Actions.popupItem(instrument, "iucPerformanceCompare"), "Compare IUCs")
                advance("historyRender")
            } else if (stage === "historyRender" && history.active && history.runs.length === expectedIucs.length) {
                review.require(history.hasMeasured && history.hasReference
                    && ["compatible", "qualified"].includes(history.result.classification), "No admitted historical overlay")
                review.require(history.entries.every((row, index) => row.iuc === expectedIucs[index]), "Historical run identity was lost")
                for (const row of history.runs) console.info("MERLIN_IUC_HISTORY_ROW", JSON.stringify(row))
                console.info("MERLIN_IUC_HISTORY_SCOPE",JSON.stringify({classification:history.result.classification,reasons:history.result.reasons}))
                history.showReference = true
                theme.dark = true
                mainWindow.width = desktopWidth
                mainWindow.height = desktopHeight
                advance("darkComparison")
            } else if (stage === "darkComparison" && Date.now() - since >= settleMs) {
                capture("comparison-dark", "compactComparison")
            } else if (stage === "compactComparison") {
                theme.dark = false
                mainWindow.width = mainWindow.minimumWidth
                mainWindow.height = mainWindow.minimumHeight
                advance("compactImage")
            } else if (stage === "compactImage" && Date.now() - since >= settleMs) {
                capture("comparison-light-compact", "next")
            } else if (stage === "next") {
                instrument.close()
                receiver.close()
                if (reopened && compareHistory) {
                    review.require(state.history_count === 1, "Reopened project history contains an old result")
                    // Modify only the separate negative-control run, after all five accepted comparisons and reopen.
                    oldGeneration = String(state.generation)
                    view.openSection("rxmer")
                    advance("editReference")
                } else if (reopened) {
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
            } else if (stage === "editReference" && viewer.opened && viewer.canRequest) {
                const button = Actions.popupItem(viewer,"upstreamRxmerDesignerOpen")
                if (!button?.enabled) return
                Actions.click(button,"RxMER Designer")
                advance("designReference")
            } else if (stage === "designReference" && designer.opened && designer.previewCurrent) {
                const tilt = Actions.popupItem(designer,"usDesignerTilt")
                review.require(!tilt.checked && tilt.enabled, "Missing editable loaded RxMER")
                tilt.checked = true
                tilt.toggled()
                advance("applyReference")
            } else if (stage === "applyReference" && designer.previewCurrent && Date.now() - since > settleMs) {
                const apply = Actions.popupItem(designer,"usDesignerApply")
                if (!apply?.enabled) return
                Actions.click(apply,"Apply Designer")
                advance("closeReference")
            } else if (stage === "closeReference" && !designer.visible && String(state.generation) !== oldGeneration) {
                if (viewer.visible) viewer.close()
                advance("negativeStart")
            } else if (stage === "negativeStart" && !viewer.visible && state.can_start) {
                const start = Actions.item(controls, "directionStart")
                if (!start?.visible || !start.enabled) return
                review.require(state.history_count === 1 && !state.has_result, "Reference edit destroyed history or reused active report")
                Actions.click(start, "Start negative control")
                advance("negativeRun")
            } else if (stage === "negativeRun" && state.result && !state.busy && state.history_count === 2) {
                view.openSection("receiver")
                advance("negativeReceiver")
            } else if (stage === "negativeReceiver" && receiver.opened) {
                Actions.click(Actions.popupItem(receiver, "upstreamIucPerformanceOpen"), "IUC Performance")
                advance("negativePerformance")
            } else if (stage === "negativePerformance" && instrument.opened && instrument.matched) {
                Actions.click(Actions.popupItem(instrument, "iucPerformanceCompare"), "Compare IUCs")
                advance("negativeCompare")
            } else if (stage === "negativeCompare" && history.active && history.runs.length === 2 && Date.now() - since >= settleMs) {
                review.require(history.result.classification === "incompatible" && history.result.reasons.length > 0
                    && history.plotRuns.length === 0, "Changed RxMER incorrectly overlaid")
                console.info("MERLIN_IUC_HISTORY_INCOMPATIBLE",JSON.stringify({classification:history.result.classification,
                    reasons:history.result.reasons, session:state.session, runs:history.entries}))
                capture("comparison-incompatible", "finished")
            } else if (stage === "finished") {
                console.info("MERLIN_IUC_SELECTION_COMPLETE", savedPath)
                stop()
                Qt.exit(0)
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
