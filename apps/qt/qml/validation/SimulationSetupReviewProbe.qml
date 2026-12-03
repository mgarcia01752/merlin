/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

// Exercise the dialog through real footer controls, the native file picker and receiver.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property var controls: mainWindow.runControls
    readonly property var setup: controls.setupPopup
    readonly property var editor: controls.executionEditor
    readonly property var selector: Actions.popupItem(setup, "upstreamTransmitIuc")
    readonly property var button: Actions.item(controls, "directionSimulationSetup")
    readonly property var view: host.upstreamView
    readonly property var receiver: view ? view.sectionDialogs.receiver : null
    readonly property var instrument: view ? view.performanceInstrument : null
    readonly property int spacingKhz: Number(scenario.split("-").pop())
    readonly property int originalIuc: 9
    readonly property int cleanIuc: 13
    readonly property int originalBits: 8 * 1024 * 1024
    // Half the master payload, large enough to observe independent advances in live progress.
    readonly property int payloadKib: 512
    readonly property int payloadBits: payloadKib * 1024 * 8
    readonly property string invalidBits: "18446744073709551615"
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int settleMs: 180
    readonly property int stepDeadlineMs: 90 * 1000
    property string stage: "clean"
    property double since: Date.now()
    property bool capturing: false
    property var original: null
    property var accepted: null
    property var planned: null
    property var savedRun: null
    property string firstLiveCount: ""
    property bool reopened: false
    interval: 40
    repeat: true
    running: true

    function check(ok, detail) {
        if (!ok) throw new Error(detail)
    }
    function next(value) {
        stage = value
        since = Date.now()
    }
    function filePicker(action, tag) {
        console.info("MERLIN_FULL_WIDTH_PICKER", tag)
        check(mainWindow.routeFile(action, action === "save"), "File action refused: " + action)
    }
    function keyboard(key) {
        console.info("MERLIN_SETUP_KEY", JSON.stringify({title:mainWindow.title, key:key}))
    }
    function intent(state) {
        const model = JSON.parse(host.upstreamBackend.execution_status())
        return {session:state.session, generation:state.generation, iuc:state.transmit_iuc.selected,
            policy:model.policy, plans:model.plans, dirty:state.project.dirty,
            run:state.result ? state.result.run : null}
    }
    function stable(expected, state) {
        const observed = intent(state)
        check(JSON.stringify(observed) === JSON.stringify(expected),
              "accepted state changed: " + JSON.stringify(observed))
    }
    function visiblePolicy(iuc, value, unit) {
        check(selector && Number(selector.currentValue) === iuc, "incorrect displayed IUC")
        check(editor.modeField.currentText === "Payload" && editor.amountInput.text === String(value)
              && editor.unitField.currentText.toLowerCase() === unit.toLowerCase(), "wrong displayed policy: "
              + editor.modeField.currentText + " / " + editor.amountInput.text + " / " + editor.unitField.currentText)
    }
    function edit(bits, unit) {
        Actions.select(selector, selector.indexOfValue(cleanIuc))
        Actions.enterPayload(editor, bits, unit)
    }
    function readOnly(state) {
        check(setup.readOnly && !selector.enabled && !editor.modeField.enabled && !editor.amountInput.enabled
              && !editor.unitField.enabled && !Actions.popupItem(setup, "simulationApply").enabled,
              "busy setup exposed an editor")
        visiblePolicy(cleanIuc, payloadKib, "KiB")
        check(state.generation === accepted.generation && state.session === accepted.session,
              "active setup changed the running configuration")
    }
    function image(suffix, following) {
        capturing = true
        const path = suffix ? png.replace(/\.png$/, "-" + suffix + ".png") : png
        check(renderRoot.grabToImage(result => {
            if (!result.saveToFile(path)) {
                console.error("Simulation Setup screenshot failed", path)
                Qt.exit(1)
                return
            }
            console.info("MERLIN_SETUP_IMAGE", JSON.stringify({path:path, dark:theme.dark,
                width:mainWindow.width, height:mainWindow.height}))
            capturing = false
            next(following)
        }), "could not capture the native window")
    }
    function start(state) {
        check(!setup.visible && controls.canStart && !state.result, "Start unavailable or stale results present")
        Actions.click(Actions.item(controls, "directionStart"), "Start")
        next(reopened ? "complete" : "running")
    }

    onTriggered: {
        try {
            if (capturing) return
            check(Date.now() - since < stepDeadlineMs, "timeout, native status " + controls.status)
            host.poll()
            const state = host.upstreamState
            if (mainWindow.workbenchErrorPopup.visible && stage !== "rejecting")
                throw new Error(mainWindow.workbenchErrorPopup.message)
            if (stage === "clean") {
                if (!host.selectDirection("upstream") || !mainWindow.workbench || !controls.contextCurrent
                    || controls.direction !== "upstream" || !button || !button.visible) return
                check(!state.configured && !state.project.has_workbench && !button.enabled && !controls.canStart,
                      "fresh upstream enabled setup or Start")
                check(mainWindow.routeFile("new", false), "File New refused")
                next("created")
            } else if (stage === "created") {
                if (state.project.status !== "created" || !button.enabled) return
                check(state.project.has_workbench && !state.configured && !controls.canStart, "unconfigured New state")
                Actions.openSetup(controls)
                next("unconfigured")
            } else if (stage === "unconfigured" && setup.opened) {
                check(!Actions.popupItem(setup,"simulationApply").enabled && !controls.canStart,
                      "unconfigured project allowed Apply or Start")
                Actions.setupAction(controls, "simulationSetupCancel")
                filePicker("open", "original")
                next("opened")
            } else if (stage === "opened" && state.project.status === "opened" && controls.canStart && button.enabled) {
                original = intent(state)
                check(original.iuc === originalIuc && Number(original.policy.requested_bits) === originalBits
                      && !original.dirty, "master did not restore selection and 1 MiB")
                theme.dark = true
                mainWindow.width = desktopWidth
                mainWindow.height = desktopHeight
                button.forceActiveFocus()
                keyboard("space")
                next("keyboardOpen")
            } else if (stage === "keyboardOpen" && setup.opened && Date.now() - since >= settleMs) {
                visiblePolicy(originalIuc, 1, "MiB")
                check(selector.count === 5, "master profile inventory")
                check(!Array.from(controls.children).some(child => child.objectName === "upstreamTransmitIuc"), "inline IUC remains")
                image("", "tab")
            } else if (stage === "tab") {
                selector.forceActiveFocus()
                keyboard("Tab")
                next("tabbed")
            } else if (stage === "tabbed" && !selector.activeFocus) {
                check(mainWindow.activeFocusItem !== null && setup.opened, "keyboard navigation lost focus")
                edit(invalidBits, "bits")
                Actions.setupAction(controls, "simulationApply")
                next("rejecting")
            } else if (stage === "rejecting" && mainWindow.workbenchErrorPopup.visible) {
                stable(original, state)
                console.info("MERLIN_SETUP_REJECTION", mainWindow.workbenchErrorPopup.message)
                mainWindow.workbenchErrorPopup.close()
                Actions.enterPayload(editor, payloadKib, "kib")
                Actions.setupAction(controls, "simulationPreview")
                next("preview")
            } else if (stage === "preview" && !setup.pending && setup.draftPlan) {
                stable(original, state)
                planned = setup.draftPlan
                check(Number(planned.policy.requested_bits) === payloadBits && Number(planned.grants) > 0,
                      "incorrect preview")
                theme.dark = false
                mainWindow.width = mainWindow.minimumWidth
                mainWindow.height = mainWindow.minimumHeight
                next("previewImage")
            } else if (stage === "previewImage" && Date.now() - since >= settleMs) {
                image("light-compact-preview", "cancel")
            } else if (stage === "cancel") {
                Actions.setupAction(controls, "simulationSetupCancel")
                next("cancelled")
            } else if (stage === "cancelled" && !setup.visible) {
                stable(original, state)
                Actions.openSetup(controls)
                next("apply")
            } else if (stage === "apply" && setup.opened) {
                visiblePolicy(originalIuc, 1, "MiB")
                edit(payloadKib, "kib")
                Actions.setupAction(controls, "simulationApply")
                next("applied")
            } else if (stage === "applied") {
                if (setup.visible || state.busy || !controls.canStart) return
                accepted = intent(state)
                check(accepted.iuc === cleanIuc && Number(accepted.policy.requested_bits) === payloadBits
                      && accepted.session === original.session && Number(accepted.generation) === Number(original.generation) + 1
                      && accepted.dirty && !state.progress && accepted.run === null, "pair not committed in one idle generation")
                check(JSON.stringify(accepted.plans) === JSON.stringify([planned]), "published plan differs from Preview")
                console.info("MERLIN_SETUP_ACCEPTED", JSON.stringify({original:original, accepted:accepted, preview:planned}))
                next("start")
            } else if (stage === "start" || stage === "restart") {
                // Shell ownership and text admission settle asynchronously after Apply or Open.
                const startButton = Actions.item(controls, "directionStart")
                if (!setup.visible && controls.contextCurrent && startButton?.enabled) start(state)
            } else if (stage === "running" && state.progress && state.progress.status === "Running") {
                Actions.openSetup(controls)
                next("inspectRunning")
            } else if (stage === "inspectRunning" && setup.opened) {
                readOnly(state)
                Actions.setupAction(controls, "simulationSetupCancel")
                Actions.openProgress(controls, true)
                next("live")
            } else if (stage === "live" && editor.detailsPopup.opened && editor.detailsPopup.snapshot.progress) {
                const counter = String(editor.detailsPopup.snapshot.progress.transmitted_bits)
                if (firstLiveCount === "") firstLiveCount = counter
                if (Number(counter) > Number(firstLiveCount)) {
                    console.info("MERLIN_SETUP_LIVE", JSON.stringify({first:firstLiveCount, next:counter, run:state.progress.run}))
                    editor.detailsPopup.close()
                    Actions.click(Actions.item(controls, "directionPause"), "Pause")
                    next("paused")
                }
            } else if (stage === "paused" && controls.paused) {
                Actions.openSetup(controls)
                next("inspectPaused")
            } else if (stage === "inspectPaused" && setup.opened) {
                readOnly(state)
                image("paused-inspection", "resume")
            } else if (stage === "resume") {
                Actions.setupAction(controls, "simulationSetupCancel")
                Actions.click(Actions.item(controls, "directionPause"), "Resume")
                next("complete")
            } else if (stage === "complete" && state.result && !state.busy && !state.application_busy) {
                check(state.result.status === "Completed" && state.result.iuc_performance_available, "missing completed receiver observation")
                view.openSection("receiver")
                next("receiver")
            } else if (stage === "receiver" && receiver.opened) {
                Actions.click(Actions.popupItem(receiver, "upstreamIucPerformanceOpen"), "IUC Performance")
                next("instrument")
            } else if (stage === "instrument" && instrument.matched && instrument.opened) {
                const s = instrument.snapshot
                const progress = JSON.parse(host.upstreamBackend.execution_status()).progress
                check(s.iuc === cleanIuc && s.spacing_hz === spacingKhz * 1000 && s.run_status === "Completed"
                      && instrument.envelope.run === state.result.run && instrument.envelope.session_token === host.presentation.upstreamIdentity,
                      "receiver identity, modulation owner or completion mismatch")
                check(s.verification.compared_source_bits === state.result.bits_tested && state.result.bits_tested === payloadBits
                      && s.verification.bit_errors === state.result.bit_errors && s.verification.ber === state.result.ber
                      && Number(progress.transmitted_bits) === payloadBits, "meaningful source comparison mismatch")
                instrument.showReference = true
                console.info("MERLIN_SETUP_RECEIVER", JSON.stringify({app_session:state.session, app_generation:state.generation,
                    app_run:state.result.run, scientific_run:s.run_id, spacing_hz:s.spacing_hz, iuc:s.iuc, reopened:reopened,
                    status:s.run_status, loading:s.legend, fec:s.fec, verification:s.verification, progress:progress,
                    reference:s.rxmer_reference, actual_mer:s.viewport.points, reference_db:s.viewport.reference}))
                if (reopened) {
                    check(savedRun.app_session !== state.session && savedRun.scientific_run !== s.run_id, "reopen reused completed run")
                    console.info("MERLIN_SETUP_COMPLETE", state.project.path)
                    stop()
                    Qt.exit(0)
                } else {
                    savedRun = {app_session:state.session, scientific_run:s.run_id}
                    next("receiverImage")
                }
            } else if (stage === "receiverImage" && Date.now() - since >= settleMs) {
                image("receiver", "save")
            } else if (stage === "save") {
                instrument.close()
                receiver.close()
                filePicker("save", "save-as")
                next("saved")
            } else if (stage === "saved" && state.project.status === "saved") {
                filePicker("open", "reopen")
                next("reopening")
            } else if (stage === "reopening" && state.project.status === "opened" && controls.canStart) {
                check(String(state.session) !== original.session && !state.has_result, "reopen exposed stale results")
                Actions.openSetup(controls)
                next("restored")
            } else if (stage === "restored" && setup.opened) {
                visiblePolicy(cleanIuc, payloadKib, "KiB")
                check(!state.project.dirty, "reopen marked the workbench dirty")
                Actions.setupAction(controls, "simulationSetupCancel")
                reopened = true
                next("restart")
            }
        } catch (error) {
            stop()
            console.error("Simulation Setup review failed", scenario, stage, error)
            Qt.exit(1)
        }
    }
}
