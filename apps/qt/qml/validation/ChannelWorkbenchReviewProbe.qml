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
    readonly property bool output: target.startsWith("output-")
    readonly property bool response: ["physical", "correction", "composite"].includes(target)
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int deadlineMs: 90000
    property double started: Date.now()
    property string step: "load"
    property string originalGeneration: ""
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
            return
        }
        stop()
        if (!renderRoot.grabToImage(image => {
            if (!image.saveToFile(png)) { Qt.exit(1); return }
            console.info("MERLIN_CHANNEL_CAPTURE", target, png, host.upstreamState.generation)
            Qt.exit(0)
        })) Qt.exit(1)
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
                if (observed || target === "no-run") {
                    click(graph, output ? "usChannelOutput" : "usChannelInput")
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
                const qam = target.endsWith("-qam")
                click(chooser, qam ? "channelQam" : "channelSpectrum")
                instrument = Array.from(view.data).find(item => item.objectName === (qam ? "upstreamQamDialog" : "upstreamSpectrumDialog"))
                step = "observation"
            } else if (step === "observation" && instrument?.displayable) {
                if (response) {
                    const expected = {physical:"physical_channel", correction:"cm_pre_eq", composite:"composite"}
                    check(instrument.selection.source === expected[target], "Wrong configured response")
                } else {
                    const allowed = target.endsWith("-qam") ? [output ? "RxFft" : "TxPreEq"]
                        : output ? ["RxInput", "ChannelOutput"] : ["TxOutput", "ChannelInput"]
                    check(allowed.includes(instrument.selection.tap), "Wrong retained tap")
                }
                check(state.generation === originalGeneration, "Inspection changed the generation")
                capture()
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
