/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

// Explicit visual acceptance mode. Drive the actual public workbench controls
// and compare the rendered cells with a fresh snapshot from their native owner.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property bool downstream: scenario.startsWith("downstream-")
    readonly property string direction: downstream ? "downstream" : "upstream"
    readonly property bool transmitter: scenario.includes("-tx-")
    readonly property bool fileSource: transmitter && downstream && scenario.includes("-file-")
    readonly property bool seedRoundtrip: transmitter && scenario.includes("-save")
    // Independent edit anchors for the shipped workbenches, distinct from their accepted seeds.
    readonly property string editedSeed: downstream ? "1777" : "2777"
    property string originalSeed: ""
    readonly property bool emptyReport: scenario.includes("-empty-")
    readonly property bool partial: scenario.includes("-cancel-")
    readonly property var view: downstream ? host.downstreamView : host.upstreamView
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int pollIntervalMs: 60
    readonly property int deadlineMs: 90000
    readonly property int settleMs: 180
    readonly property int traversalLimit: 8192
    property string stage: "load"
    property double startedAt: Date.now()
    property double openedAt: 0
    property string otherIdentity: ""
    property var popup: null
    property bool stopSent: false
    interval: pollIntervalMs
    running: true
    repeat: true

    function require(condition, message) {
        if (!condition) throw new Error(message)
    }

    function control(root, name) {
        const pending = [root]
        let visits = 0
        while (pending.length && ++visits <= traversalLimit) {
            const item = pending.pop()
            if (item.objectName === name) return item
            for (const child of item.children || []) pending.push(child)
        }
        return null
    }

    function nativeState() {
        return JSON.parse((downstream ? host.downstreamBackend : host.upstreamBackend).poll())
    }

    function activeIdentity() {
        return downstream ? host.presentation.downstreamIdentity : host.presentation.upstreamIdentity
    }

    function openDialog() {
        if (downstream) {
            popup = transmitter ? view.sourcePopup : view.verificationPopup
            popup.openChecked()
        } else {
            const section = transmitter ? "source" : "verification"
            view.openSection(section)
            popup = view.sectionDialogs[section]
        }
        openedAt = Date.now()
        stage = "capture"
    }

    function editSeed() {
        const field = popup.prbsSeedInput
        require(field.enabled && !field.readOnly && typeof field.textEdited === "function",
                "Source editor is read-only for the edit fixture")
        field.forceActiveFocus(Qt.TabFocusReason)
        // Use the text control's editing API. Assigning text here would replace
        // the live QML binding and make a reopened dialog retain the probe value.
        field.remove(0, field.length)
        field.insert(0, editedSeed)
        field.textEdited()
    }

    function activateFooter(name) {
        const button = control(popup.footer, name)
        require(button && button.enabled, "Unavailable footer action " + name)
        button.clicked()
    }

    // Exercise real Cancel, re-open, Apply and native Save As in an opt-in run.
    // The normal native chooser owns the destination. This probe has no file-write shortcut.
    function advanceSeedRoundtrip() {
        if (stage === "capture" && popup.opened && popup.prbsSeedReady) {
            originalSeed = popup.prbsSeedInput.text
            require(originalSeed.length && originalSeed !== editedSeed, "Edit fixture needs a distinct seed")
            editSeed()
            activateFooter(downstream ? "sourceCancel" : "upstreamDraftCancel")
            stage = "cancelled"
        } else if (stage === "cancelled" && !popup.visible) {
            openDialog()
            stage = "apply"
        } else if (stage === "apply" && popup.opened && popup.prbsSeedReady) {
            require(popup.prbsSeedInput.text === originalSeed, "Cancel reopened with seed "
                    + popup.prbsSeedInput.text + " (expected " + originalSeed + ")")
            editSeed()
            activateFooter(downstream ? "sourceApply" : "upstreamDraftApply")
            stage = "applied"
        } else if (stage === "applied" && !popup.visible) {
            console.info("PRBS Save As picker", direction)
            mainWindow.routeFile("save", true)
            stage = "saving"
        } else if (stage === "saving") {
            const saved = downstream ? !view.loadingProject && view.loadState.saved
                                     : host.upstreamState.project && host.upstreamState.project.status === "saved"
            if (!saved) return
            openDialog()
            stage = "saved"
        } else if (stage === "saved" && popup.opened && popup.prbsSeedReady) {
            require(popup.prbsSeedInput.text === editedSeed, "Save As did not preserve the accepted seed")
            capture(nativeState())
        }
    }

    function checkCounter(name, expected) {
        const field = control(popup.contentItem, name)
        require(field && field.visible, "Missing visible cell " + name)
        if (expected === null || expected === undefined) {
            require(emptyReport && field.text === "—", "Expected an unavailable " + name)
            return field.text
        }
        require(Number.isSafeInteger(expected) && /^\d[\d,.\s]*$/.test(field.text)
                && Number.fromLocaleString(Qt.locale(), field.text) === expected,
                name + " shows " + field.text + ", expected native " + expected)
        return field.text
    }

    function capture(state) {
        const details = {scenario:scenario, direction:direction, title:popup.title, dark:theme.dark,
                         width:mainWindow.width, height:mainWindow.height}
        if (fileSource) {
            require(popup.fileMode && popup.fileInfo.selected, "Missing accepted exact-byte file")
            details.file = popup.fileInfo
            details.fill = popup.draft.append
            details.fillSeed = popup.draft.fill_seed
            details.targetBits = popup.draft.target_bits
        } else if (transmitter) {
            const input = popup.prbsSeedInput
            require(input && input.visible && input.text.length, "Missing accepted seed in shared editor")
            details.seed = input.text
            details.editable = input.enabled && !input.readOnly
        } else {
            const result = state.result || {}
            require(emptyReport === !state.result, "Unexpected report presence")
            details.bits = checkCounter("prbsComparedBits", result.bits_tested)
            details.errors = checkCounter("prbsBitErrors", result.bit_errors)
            const ber = control(popup.contentItem, "prbsBer")
            require(ber && ber.visible, "Missing BER cell")
            details.ber = ber.text
            details.native = {status:result.status, bits:result.bits_tested, errors:result.bit_errors,
                              ber:result.ber, verified:result.reference_recovered}
            if (!result.bits_tested) {
                require(/unavailable|—/i.test(ber.text), "Zero comparison displayed a numeric BER")
            } else {
                // The displayed ratio has finite significant digits; screenshots use real fixtures.
                const shown = Number.fromLocaleString(Qt.locale(), ber.text)
                require(Number.isFinite(shown) && shown.toPrecision(3) === result.ber.toPrecision(3),
                        "Displayed BER " + ber.text + " disagrees with native " + result.ber)
            }
            if (partial) {
                require(stopSent && /cancel/i.test(result.status), "Expected an actual cancelled report")
                if (scenario.includes("-progress-")) require(result.bits_tested > 0, "Missing compared prefix")
            }
        }
        const metadata = JSON.parse(host.backend.state())
        require(otherIdentity === (downstream ? metadata.upstreamIdentity : metadata.downstreamIdentity),
                "The other direction changed during this action")
        stop()
        require(renderRoot.grabToImage(result => {
            if (!result.saveToFile(png)) { console.error("Could not save PRBS PNG"); Qt.exit(1); return }
            console.info("PRBS review", JSON.stringify(details))
            if (!transmitter && scenario.includes("-details-")) {
                const action = control(popup.footer, "prbsReportDetails")
                if (!action?.enabled) { console.error("Report details unavailable"); Qt.exit(1); return }
                stage = "report-details"
                action.clicked()
                start()
            } else if (!transmitter && !emptyReport && !partial) {
                const fec = control(popup.contentItem, downstream ? "verificationFecOpen" : "upstreamDetailFecInspect")
                if (!fec || !fec.enabled) { console.error("FEC action unavailable"); Qt.exit(1); return }
                stage = "fec"
                fec.clicked()
                start()
            } else {
                Qt.exit(0)
            }
        }), "Could not capture the rendered window")
    }

    onTriggered: {
        try {
            require(Date.now() - startedAt <= deadlineMs, "Timed out in " + stage)
            if (stage === "load") {
                if (!view || (downstream ? !view.hasProject || view.loadingProject :
                              !host.upstreamState.configured || host.upstreamState.preparing)) return
                require(host.selectDirection(direction), "Could not select direction")
                mainWindow.width = scenario.includes("-narrow") ? mainWindow.minimumWidth : desktopWidth
                mainWindow.height = scenario.includes("-narrow") ? mainWindow.minimumHeight : desktopHeight
                theme.dark = !scenario.includes("-light")
                const metadata = JSON.parse(host.backend.state())
                otherIdentity = downstream ? metadata.upstreamIdentity : metadata.downstreamIdentity
                if (transmitter || emptyReport) {
                    openDialog()
                } else {
                    if (!nativeState().can_start) return
                    require(host.runAction("start", direction, activeIdentity()), "Real Start was refused")
                    stage = "run"
                }
            } else if (stage === "run") {
                const state = nativeState()
                const stopReady = !scenario.includes("-progress-") || (state.progress && state.progress.compared_bits > 0)
                if (partial && state.busy && stopReady && !stopSent) {
                    require(host.runAction("stop", direction, activeIdentity()), "Real Stop was refused")
                    stopSent = true
                }
                if (!state.busy && state.result) {
                    host.poll()
                    if (downstream) view.pollRun()
                    openDialog()
                }
            } else if (stage === "report-details") {
                const details = popup.detailsPopup
                if (!details.opened) return
                const sourceReport = downstream ? JSON.parse(popup.diagnosticsBackend.fec()).verification_charts
                                                : host.upstreamState.execution_view.verification
                require(details.rows.length > 0 && JSON.stringify(details.rows) === JSON.stringify(sourceReport.rows),
                        "Detail rows differ from the native verification report")
                stop()
                const path = png.replace(/\.png$/, "-details.png")
                require(renderRoot.grabToImage(result => Qt.exit(result.saveToFile(path) ? 0 : 1)),
                        "Could not capture report details")
            } else if (stage === "fec") {
                const destination = downstream ? view.receiverPopup.fecPopup.opened :
                                    host.instrumentState.snapshot && host.instrumentState.snapshot.kind === "fec"
                if (destination) { stop(); console.info("PRBS FEC navigation", direction); Qt.exit(0) }
            } else if (seedRoundtrip) {
                advanceSeedRoundtrip()
            } else if (popup && popup.opened && (!transmitter || (fileSource ? popup.contextCurrent : popup.prbsSeedReady))
                       && Date.now() - openedAt >= settleMs) {
                capture(nativeState())
            }
        } catch (error) {
            stop()
            console.error("PRBS review failed", scenario, stage, error)
            Qt.exit(1)
        }
    }
}
