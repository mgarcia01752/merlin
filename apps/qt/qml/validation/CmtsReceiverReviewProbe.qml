/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

// Native checkpoint over an opened full-width project. Every instrument reads the same run.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property var view: host.upstreamView
    readonly property var receiver: view ? view.sectionDialogs.receiver : null
    readonly property bool missingHistory: scenario.endsWith("-no-history")
    readonly property bool partial: scenario.endsWith("-partial")
    readonly property bool highOrder: scenario.includes("-25k-09")
    readonly property int expectedIuc: highOrder ? 9 : 13
    readonly property int expectedLoading: highOrder ? 11 : 4
    readonly property int expectedSpacingHz: highOrder ? 25000 : 50000
    // Independent full-width fixture anchors in profile-performance/full-width-results.json.
    readonly property int carrierZeroHz: 81800000
    readonly property int requestedBits: 8 * 1024 * 1024
    readonly property int reviewWindowWidth: 1177
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int pollMs: 100
    readonly property int settleMs: 250
    readonly property int instrumentLimitMs: 60000
    readonly property int deadlineMs: 45 * 60 * 1000
    readonly property var instruments: [
        ["rx_input", "upstreamSpectrumDialog"],
        ["rx_fft", "upstreamQamDialog"],
        ["rx_estimate", "upstreamResponseDialog"],
        ["rx_equalized", "upstreamQamDialog"],
        ["rx_soft", "upstreamFecDialog"],
        ["fec", "upstreamFecDialog"],
        ["iuc_performance", ""]
    ]
    property string phase: "load"
    property string terminalSession: ""
    property string terminalRun: ""
    property double started: Date.now()
    property double settled: 0
    property int instrumentIndex: 0
    property bool stopRequested: false
    property bool capturePending: false
    // Review one interior half-band viewport and restore the native Full setting.
    property int zoomFirst: 0
    property int zoomCount: 0
    property var pathTotals: ({})
    readonly property var destination: instruments[instrumentIndex]
    property var instrument: null
    interval: pollMs
    repeat: true
    running: true

    function check(condition, reason) {
        if (!condition) throw new Error(reason)
    }

    function fail(error) {
        stop()
        console.error("CMTS receiver review failed", scenario, phase, destination[0], error)
        Qt.exit(1)
    }

    function checkSingleRow() {
        let previous = null
        for (let index = 0; index < receiver.stageRepeater.count; ++index) {
            const chip = receiver.stageRepeater.itemAt(index).stageButton
            const pos = chip.mapToItem(receiver.contentItem, 0, 0)
            check(chip.width > 0 && pos.x >= 0 && pos.x + chip.width <= receiver.contentItem.width,
                  "Receiver stage outside the viewport: " + chip.text)
            if (previous) check(pos.y === previous.y && pos.x + chip.width < previous.x,
                                "Receiver path must advance to the left on the same row")
            previous = pos
        }
    }

    function readyForImage() {
        return Date.now() - settled >= settleMs
    }

    function snapshot(label, next) {
        capturePending = true
        const filename = label ? png.slice(0, -4) + "-" + label + ".png" : png
        check(renderRoot.grabToImage(result => {
            try {
                check(result.saveToFile(filename), "Could not write " + filename)
                console.info("MERLIN_CMTS_RX_PNG", filename)
                next()
            } catch (error) {
                fail(error)
            }
            capturePending = false
        }), "Could not capture the native window")
    }

    function checkPath(state) {
        const path = receiver.observation
        check(path.kind === "rx_path" && receiver.stagesByPlane.length === 9, "Receiver path or stages missing")
        check(Number(path.iuc) === expectedIuc, "Wrong transmitted IUC")
        check(Number(path.counts.compared_bits) === state.result.bits_tested
              && Number(path.counts.bit_errors) === state.result.bit_errors && path.ber === state.result.ber,
              "Recovery counters differ from independent verification")
        check(state.result.status === (partial ? "Cancelled" : "Completed"), "Wrong run outcome")
        check(partial ? stopRequested && state.result.bits_tested > 0 && state.result.bits_tested < requestedBits
                      : state.result.bits_tested === requestedBits, "Wrong source coverage")
        for (const key of ["RxInput", "RxFft", "RxEstimate", "RxEqualized", "RxSoft"]) {
            const retained = path.plots[key] && path.plots[key].points.length > 0
            check(!!retained === !missingHistory, "Unexpected retained " + key + " thumbnail")
        }
        for (const key of ["RxLdpc", "RxRecovery"])
            check(path.plots[key] && path.plots[key].points.length > 0, "Missing native " + key + " summary")
        pathTotals = {total:Number(path.counts.total_cw), clean:Number(path.counts.clean_cw), ccw:Number(path.counts.ccw),
                      ufec:Number(path.counts.ufec), bits:state.result.bits_tested, errors:state.result.bit_errors}
        console.info("MERLIN_CMTS_RX_PATH", JSON.stringify({scenario:scenario, session:state.session,
            run:state.result.run, status:state.result.status, iuc:path.iuc, ber:path.ber, totals:pathTotals}))
    }

    function checkInstrument(s) {
        const name = destination[0]
        let record = {}
        if (name === "rx_input") {
            const points = s.viewport.points
            check(s.selection.tap === "RxInput" && s.viewport.frequency_label.includes("MHz"), "Wrong spectrum plane or axis")
            check(points.length > 1 && s.metadata.analysis_window === "Hann" && s.metadata.requested_rbw_hz === 30000 && Math.abs(s.viewport.rbw_hz - 30000) < 0.01 && points[0].frequency_hz === carrierZeroHz + points[0].bin * s.metadata.bin_spacing_hz
                  && points[points.length - 1].frequency_hz > carrierZeroHz
                  && points.some(p => p.power_per_hz > 0), "Missing physical RF spectrum")
            record = {bins:s.metadata.fft_len, units:s.metadata.units, first:points[0], last:points[points.length - 1]}
        } else if (name === "rx_fft") {
            const point = s.scatter.points[0].detail
            check(s.selection.tap === "RxFft" && point.frequency_hz === carrierZeroHz + point.carrier * expectedSpacingHz,
                "Incorrect received FFT carrier coordinate")
            record = point
        } else if (name === "rx_estimate") {
            const point = s.viewport.points.find(sample => !sample.gap && sample.detail.value !== null)
            check(s.selection.source === "received_estimate" && point, "Missing actual pilot estimate")
            check(point.detail.rf_frequency_hz === carrierZeroHz + point.detail.physical_carrier * expectedSpacingHz,
                "Incorrect physical estimate coordinate")
            record = point.detail
        } else if (name === "rx_equalized") {
            check(s.selection.tap === "RxEqualized" && s.selection.mode === "constellation"
                && s.selection.loading === expectedLoading && s.scatter.references.length && s.scatter.points.length,
                "Wrong equalized selection or empty native reference")
            record = {metadata:s.metadata, observed:s.scatter.points.length, references:s.scatter.references.length}
        } else if (name === "rx_soft" || name === "fec") {
            check(s.selection.mode === (name === "fec" ? "words" : "soft_cells")
                  && s.table.rows.length > 0, "No actual soft decision or decoder word")
            record = {headings:s.table.headings, first:s.table.rows[0], total:s.page.total}
        } else {
            const f = s.fec, v = s.verification
            check(s.iuc === expectedIuc && s.spacing_hz === expectedSpacingHz && f.total_cw === pathTotals.total
                && f.ufec === pathTotals.ufec && f.ccw === pathTotals.ccw && f.clean_cw === pathTotals.clean
                && v.compared_source_bits === pathTotals.bits && v.bit_errors === pathTotals.errors,
                "Path totals differ from native IUC Performance")
            check(highOrder ? f.ufec > 0 && v.bit_errors > 0 : v.bit_errors === 0,
                  "Fixture did not exercise its expected decoding outcome")
            record = {iuc:s.iuc, fec:f, verification:v}
        }
        console.info("MERLIN_CMTS_RX_INSTRUMENT", name, JSON.stringify(record))
    }

    function afterInstrumentImage() {
        const s = instrument.snapshot
        if (!missingHistory && destination[0] === "rx_input") {
            const plot = Actions.popupItem(instrument, "upstreamSpectrumPlot")
            check(plot.hasDensityScales && !plot.showLinear && plot.axisTitle === "PSD (dBmV/Hz)", "Missing default dBmV spectrum")
            Actions.click(Actions.item(instrument.footer, "upstreamSpectrumDetails"), "Details")
            check(plot.detailsPopup.visible, "Spectrum Details did not open")
            settled = Date.now()
            phase = "spectrumDetailsImage"
        } else if (destination[0] === "rx_estimate") {
            const choices = instrument.choices.metrics
            check(instrument.editChoice("metric", choices, instrument.choiceIndex(choices, "phase"))
                  && instrument.requestViewport(s.viewport.start, s.viewport.count), "Estimate phase refused")
            phase = "estimatePhase"
        } else if (destination[0] === "rx_soft") {
            const index = instrument.choices.modes.findIndex(mode => mode.value === "soft_word")
            check(instrument.requestMode(index), "Decoder input refused")
            phase = "decoderInput"
        } else {
            advance()
        }
    }

    function advance() {
        instrument.close()
        if (missingHistory || instrumentIndex + 1 === instruments.length) {
            receiver.close()
            phase = "replacement"
            console.info("MERLIN_CMTS_RX_PICKER")
            check(mainWindow.routeFile("open", false), "File/Open refused after instrument inspection")
        } else {
            instrumentIndex++
            phase = "next"
        }
    }

    onTriggered: {
        if (capturePending) return
        try {
            host.poll()
            const state = host.upstreamState
            check(Date.now() - started < deadlineMs, "Time limit exceeded")
            if (state.error || mainWindow.workbenchErrorPopup.visible) throw new Error(state.error || mainWindow.workbenchErrorPopup.message)
            if (["zoom", "fullSpan", "estimatePhase", "decoderInput"].includes(phase))
                check(Date.now() - settled < instrumentLimitMs, "Timed out on instrument navigation")
            if (phase === "load" && receiver && state.can_start && state.project && state.project.status === "opened") {
                check(host.selectDirection("upstream"), "Could not switch to upstream")
                mainWindow.width = reviewWindowWidth
                mainWindow.height = desktopHeight
                theme.dark = true
                check(view.openSection("receiver"), "Could not open before Start")
                phase = "empty"
            } else if (phase === "empty" && receiver.opened) {
                check(!receiver.currentPath && !state.has_result, "Unrun project has stale observations")
                settled = Date.now()
                phase = "emptyImage"
            } else if (phase === "emptyImage" && readyForImage()) {
                checkSingleRow()
                snapshot("before-start", () => {
                    receiver.close()
                    mainWindow.width = desktopWidth
                    phase = "selectRun"
                })
            } else if (phase === "selectRun" && Actions.readyForScheduledIuc(mainWindow.runControls, state)) {
                check(host.runAction("start", "upstream", host.presentation.upstreamIdentity), "Start refused")
                phase = "run"
            } else if (phase === "run") {
                if (partial && !stopRequested && state.progress && Number(state.progress.completed_grants) > 0) {
                    check(host.runAction("stop", "upstream", host.presentation.upstreamIdentity), "Stop refused")
                    stopRequested = true
                }
                if (!state.has_result || !state.can_start) return
                terminalSession = state.session
                terminalRun = state.result.run
                check(view.openSection("receiver"), "Could not open completed receiver")
                phase = "path"
            } else if (phase === "path" && receiver.opened && receiver.currentPath) {
                checkPath(state)
                settled = Date.now()
                phase = "desktop"
            } else if (phase === "desktop" && readyForImage()) {
                snapshot("", () => {
                    theme.dark = false
                    mainWindow.width = mainWindow.minimumWidth
                    mainWindow.height = mainWindow.minimumHeight
                    settled = Date.now()
                    phase = "compact"
                })
            } else if (phase === "compact" && readyForImage()) {
                checkSingleRow()
                snapshot("light-compact", () => {
                    mainWindow.width = desktopWidth
                    mainWindow.height = desktopHeight
                    theme.dark = !highOrder
                    phase = "next"
                })
            } else if (phase === "next") {
                if (!receiver.visible) {
                    check(view.openSection("receiver"), "Could not return to receiver")
                    return
                }
                if (!receiver.opened || !receiver.currentPath) return
                // The compiled dialog inventory is static; resolve it only when opening the stage.
                instrument = destination[1] ? Array.from(view.data).find(item => item.objectName === destination[1])
                                            : view.performanceInstrument
                check(instrument, "Missing native instrument window " + destination[0])
                settled = Date.now()
                receiver.openDestination(destination[0])
                phase = "instrument"
            } else if (phase === "instrument") {
                check(Date.now() - settled < instrumentLimitMs, "Timeout awaiting instrument: " + host.instrumentState.reason)
                if (host.instrumentState.status === "error") throw new Error(host.instrumentState.reason)
                if (!instrument || !instrument.opened) return
                if (!(instrument.displayable || instrument.matched || instrument.actionsEnabled)) return
                const s = instrument.snapshot
                if (!s || !s.kind) return
                if (missingHistory) {
                    check(s.kind === "spectrum" && s.selection.tap === "RxInput" && s.status === "unavailable"
                          && s.message.length > 0 && !instrument.displayable, "Unretained RX waveform has no reason")
                    console.info("MERLIN_CMTS_RX_MISSING", s.message)
                } else {
                    check(s.status === "ready", s.message)
                    checkInstrument(s)
                }
                check(host.instrumentState.run === terminalRun && host.upstreamState.session === terminalSession,
                      "Instrument changed the run or session")
                settled = Date.now()
                phase = "instrumentImage"
            } else if (phase === "instrumentImage" && readyForImage()) {
                snapshot(destination[0], afterInstrumentImage)
            } else if (phase === "spectrumDetailsImage" && readyForImage()) {
                snapshot("rx_input-details", function() {
                    const plot = Actions.popupItem(instrument, "upstreamSpectrumPlot")
                    Actions.click(Actions.popupItem(plot.detailsPopup, "spectrumLinearScale"), "Linear spectrum")
                    check(plot.showLinear && plot.axisTitle === "PSD (mV²/Hz)", "Linear spectrum did not switch")
                    plot.detailsPopup.close()
                    settled = Date.now()
                    phase = "linearSpectrumImage"
                })
            } else if (phase === "linearSpectrumImage" && readyForImage()) {
                snapshot("rx_input-linear", function() {
                    const plot = Actions.popupItem(instrument, "upstreamSpectrumPlot")
                    Actions.click(Actions.item(instrument.footer, "upstreamSpectrumDetails"), "Details")
                    Actions.click(Actions.popupItem(plot.detailsPopup, "spectrumDbmvScale"), "dBmV spectrum")
                    plot.detailsPopup.close()
                    const total = instrument.snapshot.viewport.total
                    zoomCount = Math.floor(total / 2)
                    zoomFirst = Math.floor(zoomCount / 2)
                    check(instrument.requestViewport(zoomFirst, zoomCount), "RX Spectrum zoom refused")
                    phase = "zoom"
                })
            } else if (phase === "zoom" && instrument.displayable && instrument.snapshot.viewport.start === zoomFirst) {
                const viewport = instrument.snapshot.viewport
                check(viewport.count === zoomCount && viewport.points[0].frequency_hz ===
                        carrierZeroHz + viewport.points[0].bin * instrument.snapshot.metadata.bin_spacing_hz,
                    "Zoom lost its physical RF origin")
                check(instrument.requestViewport(0, 0), "Could not restore the full spectrum")
                phase = "fullSpan"
            } else if (phase === "fullSpan" && instrument.displayable && instrument.snapshot.viewport.start === 0) {
                check(instrument.snapshot.viewport.count === instrument.snapshot.viewport.total, "Incomplete restored spectrum")
                const plot = Actions.popupItem(instrument, "upstreamSpectrumPlot")
                Actions.item(plot,"spectrumRbw").activated(1)
                phase = "changedSpectrumRbw"
            } else if (phase === "changedSpectrumRbw" && instrument.displayable && instrument.snapshot.metadata.requested_rbw_hz === 60000) {
                check(Math.abs(instrument.snapshot.viewport.rbw_hz - 60000) < 0.01, "RBW did not change")
                const plot = Actions.popupItem(instrument,"upstreamSpectrumPlot")
                Actions.click(Actions.item(instrument.footer, "upstreamSpectrumDetails"), "Details")
                Actions.popupItem(plot.detailsPopup,"spectrumWindow").activated(1)
                phase = "changedSpectrumWindow"
            } else if (phase === "changedSpectrumWindow" && instrument.displayable && instrument.snapshot.metadata.analysis_window === "Hamming") {
                const plot = Actions.popupItem(instrument,"upstreamSpectrumPlot")
                Actions.popupItem(plot.detailsPopup,"spectrumWindow").activated(plot.windowKeys.indexOf("kaiser"))
                phase="changedKaiser"
            } else if (phase==="changedKaiser" && instrument.displayable && instrument.snapshot.metadata.analysis_window==="Kaiser") {
                const plot = Actions.popupItem(instrument,"upstreamSpectrumPlot")
                const beta=Actions.popupItem(plot.detailsPopup,"spectrumKaiserBeta")
                beta.text="12"
                beta.editingFinished()
                phase="changedBeta"
            } else if (phase==="changedBeta" && instrument.displayable && instrument.snapshot.viewport.window_calibration.enbw_bins > 2) {
                phase="kaiserImage"
                settled=Date.now()
            } else if (phase==="kaiserImage" && readyForImage()) {
                snapshot("rx_input-kaiser", function() {
                    Actions.popupItem(instrument,"upstreamSpectrumPlot").detailsPopup.close()
                    advance()
                })
            } else if (phase === "estimatePhase" && instrument.displayable && instrument.snapshot.selection.metric === "phase") {
                check(instrument.snapshot.viewport.points.some(p => !p.gap && Number.isFinite(p.detail.phase_radians)),
                    "Pilot estimate phase absent")
                advance()
            } else if (phase === "decoderInput" && instrument.actionsEnabled && instrument.snapshot.selection.mode === "soft_word") {
                check(instrument.snapshot.data.input_llrs.length > 0 && instrument.snapshot.data.input_llrs.every(Number.isFinite),
                    "Actual LDPC input missing")
                advance()
            } else if (phase === "replacement" && mainWindow.projectDirtyDialog.opened && mainWindow.projectDirtyDialog.decisionPending) {
                const prompt=mainWindow.projectDirtyDialog
                check(prompt.contextCurrent && prompt.action==="open" && prompt.direction==="upstream","Unexpected dirty project decision")
                Actions.click(Actions.item(prompt.footer,"projectDirtyDiscard"),"Discard review-only analyzer edits")
            } else if (phase === "replacement" && state.session !== terminalSession && state.project.status === "opened") {
                check(!state.result && !state.has_result && !state.progress && !receiver.currentPath,
                    "Previous receiver observations survived replacement")
                check(view.openSection("receiver"), "Replacement receiver unavailable")
                phase = "reopened"
            } else if (phase === "reopened" && receiver.opened) {
                check(!receiver.currentPath && !receiver.performanceReady, "Old result available in replacement")
                console.info("MERLIN_CMTS_RX_COMPLETE", scenario, state.project.path)
                stop()
                Qt.exit(0)
            }
        } catch (error) {
            fail(error)
        }
    }
}
