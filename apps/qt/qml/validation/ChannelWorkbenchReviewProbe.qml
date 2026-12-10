/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "NativeReviewControls.js" as Actions

// Opens genuine controls against the project passed to --workbench.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property string target: scenario.slice("channel-wb-".length)
    readonly property var view: host.upstreamView
    readonly property var graph: view?.sectionDialogs.channel
    readonly property var editor: view?.configurationEditor("channel")
    readonly property bool observed: /^(input|output)-/.test(target)
    readonly property bool equalizedQam: target === "output-qam-equalized" || target.startsWith("output-qam-iuc")
    readonly property bool output: target.startsWith("output-")
    readonly property bool response: ["physical", "correction", "composite"].includes(target)
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    // Original native measurement at this desktop size on e110ca26.
    readonly property real originalPlotEdge: 240
    readonly property real requiredAreaRatio: 2
    readonly property int paintSettleMs: 350
    property double captureSince: 0
    readonly property int deadlineMs: 90000
    property double started: Date.now()
    property string step: "load"
    property string originalGeneration: ""
    readonly property bool downstream: target.startsWith("downstream")
    readonly property bool gesture: ["input-qam-zoom", "input-qam-pan", "input-qam-reset"].includes(target)
    property var originalContext
    property point zoomPan
    property var instrument
    interval: 100
    running: true
    repeat: true

    function check(test, message) {
        if (!test) throw new Error(message)
    }
    function click(popup, name) {
        Actions.click(Actions.popupItem(popup, name), name)
    }
    function capture() {
        if (step !== "paint") {
            step = "paint"
            captureSince = Date.now()
            return
        }
        if (Date.now() - captureSince < paintSettleMs) return
        if (!downstream && target.includes("-qam") && instrument?.displayable) {
            const plot = Actions.popupItem(instrument, "upstreamQamActualPlot")
            check(plot.paintedDecisionSegments > 0, "Missing native upstream decision grid")
            if (plot.magnification === plot.minimumMagnification)
                check(plot.panX === 0 && plot.panY === 0, "Fitted origin displaced")
            const topLeft = plot.mapToItem(renderRoot, plot.plotLeft, plot.plotTop)
            check(Math.abs(topLeft.x + plot.plotEdge / 2 - renderRoot.width / 2) <= 1, "Square is off-center in dialog")
            check(topLeft.x >= 0 && topLeft.y >= 0 && topLeft.x + plot.plotEdge <= renderRoot.width
                && topLeft.y + plot.plotEdge <= renderRoot.height, "Clipped constellation")
            if (mainWindow.width === desktopWidth) {
                check(plot.plotEdge ** 2 >= requiredAreaRatio * originalPlotEdge ** 2, "Insufficient plotting area")
            }
            console.info("MERLIN_QAM_VIEW", mainWindow.width, mainWindow.height, plot.plotEdge, plot.magnification, plot.panX, plot.panY, plot.points.length)
        }
        stop()
        if (!renderRoot.grabToImage(image => {
            if (!image.saveToFile(png)) { Qt.exit(1); return }
            console.info("MERLIN_CHANNEL_CAPTURE", target, png, host.upstreamState.generation)
            Qt.exit(0)
        })) Qt.exit(1)
    }
    function requestPointer(action, item, x, y) {
        const screen = item.mapToGlobal(x, y)
        console.info("MERLIN_QAM_POINTER", action, Math.round(screen.x), Math.round(screen.y))
    }
    function downstreamReview() {
        const ds = host.downstreamView
        if (step === "load" && ds?.hasProject && !ds.loadingProject) {
            check(host.selectDirection("downstream"), "Cannot select downstream")
            theme.dark = !target.endsWith("-light")
            mainWindow.width = desktopWidth
            mainWindow.height = desktopHeight
            if (target.startsWith("downstream-designer")) {
                check(ds.responsePopup.openChecked(),"DS estimate viewer unavailable")
                step = "designerEntry"
            } else if (target === "downstream") {
                check(ds.channelPopup.openChecked(), "DS channel unavailable")
                step = "dsGraph"
            } else if (JSON.parse(host.downstreamBackend.poll()).can_start) {
                check(host.runAction("start", "downstream", host.presentation.downstreamIdentity), "DS Start refused")
                step = "dsRun"
            }
        } else if (step === "designerEntry" && ds.responsePopup.opened) {
            click(ds.responsePopup,"responseDesignOpen")
            instrument=ds.responseDesignerPopup
            step="designerPreset"
        } else if (step === "designerPreset" && instrument?.ready) {
            if (target.endsWith("-reopen")) {
                check(instrument.recipe.preset==="short" && instrument.report.diagnostics.taps===103,
                    "Saved designer settings were lost")
                console.info("MERLIN_DESIGNER_REOPEN",instrument.report.diagnostics.taps)
                capture()
                return
            }
            Actions.select(Actions.popupItem(instrument,"channelDesignPreset"),1)
            if (!theme.dark) Actions.select(Actions.popupItem(instrument,"channelDesignMetric"),3)
            step="designerCheck"
        } else if (step === "designerCheck" && instrument?.ready) {
            check(instrument.report.diagnostics.taps===103,"Unexpected realized short echo")
            check(instrument.report.frequency.points.length>0,"Missing transfer curve")
            if (target.endsWith("-save")) {
                click(instrument,"channelDesignApply")
                check(!instrument.warning.visible,"Design apply failed: "+instrument.warning.message)
                ds.responsePopup.close()
                ds.pollRun()
                check(ds.runState.options.channel_filter.mode==="designed","Missing accepted filter")
                check(ds.saveProject(false,true),"Native save refused")
                step="designerSaved"
                return
            }
            console.info("MERLIN_DESIGNER",instrument.recipe.preset,instrument.report.diagnostics.taps)
            capture()
        } else if (step==="designerSaved" && !ds.loadingProject) {
            capture()
        } else if (step === "dsGraph" && ds.channelPopup.opened) {
            capture()
        } else if (step === "dsRun") {
            const state = JSON.parse(host.downstreamBackend.poll())
            if (state.busy || !state.result) return
            ds.pollRun()
            check(ds.receiverPopup.openChecked(), "DS receiver unavailable")
            ds.receiverPopup.openQam(0, 2)
            instrument = ds.receiverPopup.qamPopup
            step = "dsQam"
        } else if (step === "dsQam" && instrument.opened) {
            const plot = Actions.popupItem(instrument, "receiverRawScatter")
            if (!plot?.paintedPointCount) return
            check(plot.observation.available && plot.observation.extent > 0, "Missing DS receiver extent")
            check(plot.paintedDecisionSegments > 0, "Missing native downstream decision grid")
            console.info("MERLIN_DS_QAM", plot.plotEdge, plot.paintedPointCount)
            capture()
        }
    }
    onTriggered: {
        try {
            host.poll()
            const state = host.upstreamState
            if (Date.now() - started > deadlineMs)
                throw new Error("Timed out in " + step + ": " + (instrument?.statusText || state.error || ""))
            if (mainWindow.workbenchErrorPopup.visible && target !== "rejected")
                throw new Error(mainWindow.workbenchErrorPopup.message)
            if (step === "paint") { capture(); return }
            if (downstream) { downstreamReview(); return }
            if (step === "load" && graph && state.can_start && state.project?.status === "opened") {
                host.selectDirection("upstream")
                originalGeneration = state.generation
                theme.dark = !target.includes("light")
                mainWindow.width = theme.dark ? desktopWidth : mainWindow.minimumWidth
                mainWindow.height = theme.dark ? desktopHeight : mainWindow.minimumHeight
                if (observed) {
                    check(host.runAction("start", "upstream", host.presentation.upstreamIdentity), "Start refused")
                    step = "run"
                } else {
                    check(view.openSection("channel"), "Channel workbench refused")
                    step = "graph"
                }
            } else if (step === "run" && state.has_result && state.can_start) {
                check(state.result.bits_tested > 0, "Expected independently compared bits")
                check(view.openSection("channel"), "Channel workbench refused")
                step = "graph"
            } else if (step === "graph" && graph.opened) {
                if (equalizedQam) {
                    check(view.openInstrument("qam", "rx_equalized"), "Equalized observation unavailable")
                    instrument = Array.from(view.data).find(item => item.objectName === "upstreamQamDialog")
                    step = "observation"
                } else if (observed || target === "no-run") {
                    click(graph, output ? "usOutputTap" : "usInputTap")
                    step = "chooser"
                } else if (response) {
                    click(graph, target === "physical" ? "usChannelResponse" : target === "composite" ? "usChannelComposite" : "usChannelCorrection")
                    instrument = Array.from(view.data).find(item => item.objectName === "upstreamResponseDialog")
                    step = "observation"
                } else if (["model", "measured-model", "preview", "applied", "rejected"].includes(target)) {
                    click(graph, "usChannelModel")
                    step = "editor"
                } else {
                    check(graph.captured === target.startsWith("measured"), "Wrong plan mode")
                    capture()
                }
            } else if (step === "chooser" && graph.instrumentChooser.opened) {
                const chooser = graph.instrumentChooser
                check(chooser.output === output && chooser.available === observed, "Wrong instrument availability")
                if (target.endsWith("-chooser") || !observed) { capture(); return }
                const qam = target.includes("-qam")
                click(chooser, qam ? "channelQam" : "channelSpectrum")
                instrument = Array.from(view.data).find(item => item.objectName === (qam ? "upstreamQamDialog" : "upstreamSpectrumDialog"))
                step = "observation"
            } else if (step === "observation" && instrument?.displayable) {
                if (response) {
                    const expected = {physical:"physical_channel", correction:"cm_pre_eq", composite:"composite"}
                    check(instrument.selection.source === expected[target], "Wrong configured response")
                } else {
                    const allowed = equalizedQam ? ["RxEqualized"] : target.includes("-qam") ? [output ? "RxFft" : "TxPreEq"]
                        : output ? ["RxInput", "ChannelOutput"] : ["TxOutput", "ChannelInput"]
                    check(allowed.includes(instrument.selection.tap), "Wrong retained tap")
                    if (equalizedQam) {
                        check(instrument.receivedConstellation && instrument.snapshot.scatter.references.length > 0, "Missing canonical reference")
                        if (target === "output-qam-iuc11")
                            check(Number(instrument.snapshot.metadata.iuc) === 11, "Incorrect IUC for cross-QAM review")
                        const reading = Actions.popupItem(instrument, "upstreamQamMer")
                        check(reading.visible && reading.text === instrument.snapshot.mer_text
                            && reading.text.includes(" dB") && reading.text.includes("RMS EVM") && reading.text.includes("%")
                            && instrument.snapshot.metadata.matched_tx_reference.matched.pairs > 0, "Missing matched MER in QAM analyzer")
                        if (target.startsWith("output-qam-iuc12"))
                            check(instrument.snapshot.metadata.iuc === 12 && instrument.selection.loading === 8, "Expected IUC 12 / 256-QAM")
                        console.info("MERLIN_AVG_MER", reading.text)
                        console.info("MERLIN_RX_QAM", instrument.snapshot.metadata.iuc, instrument.selection.loading)
                    }
                }
                check(state.generation === originalGeneration, "Inspection changed the generation")
                if (gesture) {
                    const plot = Actions.popupItem(instrument, "upstreamQamActualPlot")
                    originalContext = JSON.stringify([instrument.context(), state.project, instrument.snapshot.scatter])
                    requestPointer("wheel", plot, plot.plotLeft + plot.plotEdge * 0.35, plot.plotTop + plot.plotEdge * 0.6)
                    step = "zoom"
                } else capture()
            } else if (["zoom", "pan", "reset"].includes(step)) {
                const plot = Actions.popupItem(instrument, "upstreamQamActualPlot")
                check(originalContext === JSON.stringify([instrument.context(), state.project, instrument.snapshot.scatter]), "Gesture changed original data or project")
                if (step === "zoom" && plot.magnification > 1) {
                    if (target.endsWith("zoom")) { capture(); return }
                    zoomPan = Qt.point(plot.panX, plot.panY)
                    requestPointer("drag", plot, plot.width / 2, plot.height / 2)
                    step = "pan"
                } else if (step === "pan" && plot.panX !== zoomPan.x && plot.panY !== zoomPan.y) {
                    if (target.endsWith("pan")) { capture(); return }
                    const reset = Actions.popupItem(instrument, "upstreamQamReset")
                    requestPointer("click", reset, reset.width / 2, reset.height / 2)
                    step = "reset"
                } else if (step === "reset" && plot.magnification === 1 && plot.panX === 0 && plot.panY === 0) capture()
            } else if (step === "editor" && editor.opened && editor.valuesLoaded && editor.textAdmitted) {
                if (target.endsWith("model")) {
                    check(editor.fields.some(field => field.field === "fir_taps"), "Missing FIR")
                    check(editor.fields.every(field => field.editable === !graph.captured), "Incorrect editability")
                    capture()
                } else {
                    const field = editor.fields.find(field => field.field === "delay_samples")
                    const control = Actions.popupItem(editor, field.editorObjectName)
                    control.text = target === "rejected" ? "4097" : "1"
                    control.textEdited()
                    click(editor, target === "preview" ? "upstreamChannelPreview" : "upstreamDraftApply")
                    step = "result"
                }
            } else if (step === "result") {
                if (target === "applied" && !editor.visible && state.generation !== originalGeneration) capture()
                if (target === "rejected" && mainWindow.workbenchErrorPopup.visible && state.generation === originalGeneration) capture()
                if (target === "preview" && editor.previewCurrent && state.generation === originalGeneration) capture()
            }
        } catch (error) {
            console.error("Channel workbench review", target, step, error)
            stop()
            Qt.exit(1)
        }
    }
}
