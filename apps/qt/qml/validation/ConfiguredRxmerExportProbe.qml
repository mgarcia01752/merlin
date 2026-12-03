/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

// Drive the shipped viewer and its native file choosers before any simulation is started.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property var view: host.upstreamView
    readonly property var viewer: view?.sectionDialogs.rxmer
    readonly property var designer: view?.sectionDialogs.rxmerDesigner
    readonly property var controls: mainWindow.runControls
    readonly property var setup: controls.setupPopup
    readonly property var exportButton: Actions.popupItem(viewer, "upstreamRxmerExportPnm")
    readonly property bool compact: !scenario.endsWith("-25")
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int stepDeadlineMs: 60 * 1000
    readonly property int renderSettleMs: 250
    property string stage: "initial"
    property double since: Date.now()
    property bool capturing: false
    property string beforeExport: ""
    property string exportTag: ""
    property string afterExport: ""
    property string afterOpen: ""
    property string generation: ""
    interval: 50
    repeat: true
    running: true

    function check(ok, text) {
        if (!ok) throw new Error(text)
    }
    function advance(step) {
        stage = step
        since = Date.now()
    }
    function witness(state) {
        return JSON.stringify([state.session, state.generation, state.project.path, state.project.dirty,
            state.transmit_iuc.selected, JSON.parse(host.upstreamBackend.execution_status()).policy, state.has_result])
    }
    function picture(label, next) {
        capturing = true
        const path = label ? png.replace(/\.png$/, "-" + label + ".png") : png
        check(renderRoot.grabToImage(result => {
            if (!result.saveToFile(path)) { console.error("Image save failed", path); Qt.exit(1); return }
            capturing = false
            advance(next)
        }), "Could not capture the native desktop")
    }
    function workbenchFile(action, tag, next) {
        console.info("MERLIN_RXMER_FILE", tag)
        check(mainWindow.routeFile(action, action === "save"), "Workbench file command rejected: " + tag)
        advance(next)
    }
    function openViewer(next) {
        afterOpen = next
        view.openSection("rxmer")
        advance("viewer")
    }
    function exportFile(tag, next) {
        beforeExport = witness(host.upstreamState)
        exportTag = tag
        afterExport = next
        console.info("MERLIN_RXMER_FILE", tag)
        Actions.click(exportButton, "Export PNM Binary")
        advance(tag === "cancel" ? "cancelled" : "feedback")
    }

    onTriggered: {
        try {
            if (capturing) return
            check(Date.now() - since < stepDeadlineMs, "Timeout at " + stage + " (" + exportTag + ")")
            host.poll()
            const state = host.upstreamState
            check(!state.has_result && !state.progress, "Export started a simulation")
            if (mainWindow.workbenchErrorPopup.visible) throw new Error(mainWindow.workbenchErrorPopup.message)
            if (stage === "initial") {
                if (!host.selectDirection("upstream") || !mainWindow.workbench || controls.direction !== "upstream") return
                theme.dark = !compact
                mainWindow.width = compact ? mainWindow.minimumWidth : desktopWidth
                mainWindow.height = compact ? mainWindow.minimumHeight : desktopHeight
                workbenchFile("open", "master", "loaded")
            } else if (stage === "loaded" && state.project.status === "opened") {
                openViewer("graph")
            } else if (stage === "viewer" && viewer.opened && viewer.canRequest && exportButton?.enabled) {
                check(viewer.viewport.points.length > 0, "Configured graph is empty")
                advance(afterOpen)
            } else if (stage === "graph" && Date.now() - since > renderSettleMs) {
                picture("", "cancel")
            } else if (stage === "cancel") {
                exportFile("cancel","original")
            } else if (stage === "cancelled" && Date.now() - since > renderSettleMs && exportButton.enabled) {
                check(!viewer.exportFeedback.visible && beforeExport === witness(state), "Cancellation changed state")
                advance(afterExport)
            } else if (stage === "original") {
                exportFile("original","collision")
            } else if (stage === "collision") {
                exportFile("collision","setup")
            } else if (stage === "feedback" && viewer.exportFeedback.opened) {
                const message = viewer.exportFeedback.message
                check(message.length > 0 && beforeExport === witness(state), "Export altered accepted state")
                console.info("MERLIN_RXMER_FEEDBACK", JSON.stringify({tag:exportTag,message:message}))
                if (exportTag === "original" || exportTag === "collision") picture(exportTag,"dismiss")
                else advance("dismiss")
            } else if (stage === "dismiss") {
                viewer.exportFeedback.close()
                advance(afterExport)
            } else if (stage === "setup" && !viewer.exportFeedback.visible) {
                viewer.close()
                Actions.openSetup(controls)
                advance("setupEdit")
            } else if (stage === "setupEdit" && setup.opened) {
                const selector = Actions.popupItem(setup, "upstreamTransmitIuc")
                Actions.select(selector, selector.indexOfValue(13))
                Actions.enterPayload(controls.executionEditor, 512, "kib")
                Actions.setupAction(controls,"simulationApply")
                advance("setupAccepted")
            } else if (stage === "setupAccepted" && !setup.visible && state.transmit_iuc.selected === 13) {
                check(JSON.parse(host.upstreamBackend.execution_status()).policy.requested_bits === "4194304",
                      "New payload was not accepted")
                openViewer("changed")
            } else if (stage === "changed") {
                exportFile("changed","save")
            } else if (stage === "save") {
                viewer.close()
                workbenchFile("save","save","saved")
            } else if (stage === "saved" && state.project.status === "saved") {
                workbenchFile("open","reopen","reopened")
            } else if (stage === "reopened" && state.project.status === "opened") {
                openViewer("restored")
            } else if (stage === "restored") {
                exportFile("restored","edit")
            } else if (stage === "edit") {
                generation = String(state.generation)
                Actions.click(Actions.popupItem(viewer,"upstreamRxmerDesignerOpen"),"Designer")
                advance("design")
            } else if (stage === "design" && designer.opened && designer.previewCurrent) {
                const tilt = Actions.popupItem(designer,"usDesignerTilt")
                check(!tilt.checked && tilt.enabled, "Loaded-source baseline unexpectedly has a tilt recipe")
                tilt.checked = true
                tilt.toggled()
                advance("applyDesign")
            } else if (stage === "applyDesign" && designer.previewCurrent && Date.now() - since > renderSettleMs) {
                const apply = Actions.popupItem(designer,"usDesignerApply")
                if (!apply.enabled) return
                Actions.click(apply,"Apply Designer")
                advance("editedSession")
            } else if (stage === "editedSession" && !designer.visible && String(state.generation) !== generation) {
                openViewer("edited")
            } else if (stage === "edited") {
                exportFile("edited","saveEdited")
            } else if (stage === "saveEdited") {
                viewer.close()
                workbenchFile("save","save-edited","savedEdited")
            } else if (stage === "savedEdited" && state.project.status === "saved") {
                workbenchFile("open","reopen-edited","reopenedEdited")
            } else if (stage === "reopenedEdited" && state.project.status === "opened") {
                openViewer("derived")
            } else if (stage === "derived") {
                exportFile("derived","done")
            } else if (stage === "done") {
                console.info("MERLIN_RXMER_COMPLETE",scenario)
                stop()
                Qt.exit(0)
            }
        } catch (error) {
            stop()
            console.error("Configured RxMER export review failed",stage,exportTag,String(error))
            Qt.exit(1)
        }
    }
}
