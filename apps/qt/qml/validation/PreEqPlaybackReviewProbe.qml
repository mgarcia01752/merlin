// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
import QtQuick
import "NativeReviewControls.js" as Actions

// Exercises the production picker, worker, configured-response instrument and Save As.
Timer {
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property bool july: scenario === "preeq-july"
    readonly property bool saveFirst: scenario === "preeq-november"
    readonly property int banks: july ? 3 : 6
    readonly property int deadlineMs: 90000
    property double since: Date.now()
    property string stage: "open"
    property int symbol: 0
    property string generation
    property bool capturedMagnitude: false
    property string firstCurve
    interval: 125
    repeat: true
    running: true

    function check(ok, reason) {
        if (!ok) throw new Error(reason)
    }
    function picker(action) {
        console.info("MERLIN_PREEQ_PICKER", action)
        check(mainWindow.routeFile(action === "save" ? "save" : "open", action === "save"), "File action refused")
    }
    function start() {
        check(host.runAction("start", "upstream", host.presentation.upstreamIdentity), "Start refused")
        stage = "running"
    }
    onTriggered: {
        try {
            check(Date.now() - since < deadlineMs, "Timeout in " + stage)
            if (!mainWindow.workbench || !mainWindow.runControls.contextCurrent) return
            host.poll()
            const state = host.upstreamState
            const view = host.upstreamView
            const popup = mainWindow.workbenchErrorPopup
            if (popup.visible && stage !== "rejected") throw new Error(popup.message)
            if (stage === "open") {
                mainWindow.width = 1600
                mainWindow.height = 900
                picker("open")
                stage = "loaded"
            } else if (stage === "loaded" && state.can_start && state.project?.status === "opened") {
                check(!state.busy && !state.has_result, "Open started execution")
                host.selectDirection("upstream")
                const rows = view.detailPresentation("preEqualization").rows || []
                const schedule = rows.filter(row => row.label.startsWith("Symbol "))
                check(schedule.length === banks && schedule.every((r,i) => r.label === "Symbol "+i && r.value === "Bank "+(i+1)), "Unexpected source order")
                const channel = view.detailPresentation("ucd").rows
                check(channel.some(r => r.label === "Spacing (Hz)" && r.value === "50000"), "Unexpected grid spacing")
                for (const [label,value] of [["Upstream channel ID","6"],["Carrier zero (Hz)","104800000"],["FFT bins","2048"]])
                    check(channel.some(row => row.label === label && row.value === value), "Wrong " + label)
                generation = String(state.generation)
                console.info("MERLIN_PREEQ_IDLE", JSON.stringify({schedule,channel}))
                theme.dark = !july
                if (scenario === "preeq-reopen") mainWindow.width = mainWindow.minimumWidth
                check(view.openSection("preEqualization"), "CM Pre-Eq block refused")
                stage = "correctionGraph"
            } else if (stage === "correctionGraph") {
                const popup = view.sectionDialogs.preEqualization
                if (!popup.canRequest) return
                check(!state.has_result && popup.banks.length === banks, "Idle bank inventory")
                if (scenario === "preeq-reopen") popup.width = Math.min(popup.width, 740)
                const wanted = july ? 2 : 1
                const selected = popup.banks[wanted]
                if (popup.snapshot.selected !== wanted) {
                    const list = Actions.popupItem(popup,"preEqBankList")
                    if (list.visible) Actions.click(list.itemAtIndex(wanted), "Bank")
                    else Actions.select(Actions.popupItem(popup,"preEqCompactBank"),wanted)
                    return
                }
                if (!capturedMagnitude) {
                    stage = "capturingMagnitude"
                    check(renderRoot.grabToImage(image => {
                        if (!image.saveToFile(png.replace("correction.png","cm-pre-eq-magnitude.png"))) { Qt.exit(1); return }
                        capturedMagnitude = true
                        stage = "correctionGraph"
                    }), "Magnitude screenshot failed")
                    return
                }
                if (popup.selection.metric !== "group_delay") {
                    Actions.select(Actions.popupItem(popup, "preEqMetric"), 1)
                    return
                }
                if (popup.compact) {
                    const selector = Actions.popupItem(popup,"preEqCompactBank")
                    check(selector.displayText === selected.label && selector.currentIndex === wanted,
                        "Compact selector does not identify the plotted bank")
                }
                check(popup.snapshot.viewport.axis_label === "Group delay (ns)", "Wrong GD units")
                check(popup.snapshot.viewport.points.some(p => p.value !== null && p.value !== 0), "Missing signed GD")
                console.info("MERLIN_PREEQ_DELAY",selected.label,popup.snapshot.viewport.count,popup.snapshot.viewport.axis_label)
                stage = "delayImage"
            } else if (stage === "delayImage") {
                stage = "capturingDelay"
                check(renderRoot.grabToImage(image => {
                    if (!image.saveToFile(png.replace("correction.png","cm-pre-eq-group-delay.png"))) { Qt.exit(1); return }
                    stage = "verifyZoom"
                }), "GD screenshot failed")
            } else if (stage === "verifyZoom") {
                const popup = view.sectionDialogs.preEqualization
                if (!popup.canRequest) return
                const plot = Actions.popupItem(popup, "preEqMeasurementPlot")
                if (popup.snapshot.viewport.count !== 128) {
                    plot.viewportRequested(74, 128)
                    return
                }
                if (popup.selection.plane !== "input") {
                    Actions.select(Actions.popupItem(popup,"preEqPlane"),1)
                    return
                }
                check(popup.snapshot.viewport.start === 74 && popup.snapshot.viewport.points.length === 128, "Source zoom mismatch")
                if (!popup.selection.details) {
                    Actions.click(Actions.popupItem(popup,"preEqDetailsButton"), "Correction details")
                    return
                }
                check(popup.snapshot.origin?.sha256?.length === 64, "Missing selected capture provenance")
                if (july) check(popup.snapshot.origin.captured_messages === 6, "Wrong ADJUST message count")
                popup.close()
                if (saveFirst) {
                    picker("mismatch")
                    stage = "rejected"
                } else start()
            } else if (stage === "rejected" && mainWindow.workbench.fileFeedbackPopup.visible) {
                const reason = mainWindow.workbench.fileMessage
                check(reason.includes("pre_eq.cm_mac") && reason.includes("2"), "Missing source diagnostic: "+reason)
                check(String(state.generation) === generation && state.can_start, "Rejected input replaced accepted state")
                console.info("MERLIN_PREEQ_REJECTED",reason)
                mainWindow.workbench.fileFeedbackPopup.close()
                start()
            } else if (stage === "running" && state.has_result && state.can_start) {
                console.info("MERLIN_PREEQ_RESULT", JSON.stringify(state.result))
                check(view.openInstrument("response","channel_c"), "Correction instrument unavailable")
                stage = "banks"
            } else if (stage === "banks") {
                const env = host.instrumentState
                const snap = env.snapshot
                if (env.status !== "ready" || !snap || snap.kind !== "response" || snap.metadata?.grant_symbol !== symbol) return
                check(Number(snap.metadata.pre_eq_generation) === symbol+1, "Unexpected effective bank")
                const dialog = Array.from(view.data).find(item => item.objectName === "upstreamResponseDialog")
                const selector = Actions.popupItem(dialog, "upstreamCorrectionBank")
                check(selector?.visible && selector.count === banks, "Missing user bank selector")
                if (selector.displayText !== "Bank "+(symbol+1)+" · symbol "+symbol) return
                const points = snap.viewport?.points
                check(points?.length > 0, "Empty correction plot")
                const curve = JSON.stringify(points.map(p => p.value))
                if (symbol === 0) firstCurve = curve
                if (symbol === 1) check(curve !== firstCurve, "Expected a changed correction")
                console.info("MERLIN_PREEQ_BANK",symbol,snap.metadata.pre_eq_generation,points.length)
                if (++symbol < banks) {
                    Actions.select(selector, symbol)
                } else stage = "image"
            } else if (stage === "image") {
                stage = "capturing"
                check(renderRoot.grabToImage(image => {
                    if (!image.saveToFile(png)) { Qt.exit(1); return }
                    stage = "savedImage"
                }), "Window capture failed")
            } else if (stage === "savedImage") {
                if (saveFirst) picker("save")
                stage = "finish"
            } else if (stage === "finish" && (!saveFirst || state.project?.status === "saved")) {
                stop()
                console.info("MERLIN_PREEQ_COMPLETE",scenario)
                Qt.exit(0)
            }
        } catch (error) {
            console.error("MERLIN_PREEQ_FAILURE",stage,String(error))
            stop()
            Qt.exit(1)
        }
    }
}
