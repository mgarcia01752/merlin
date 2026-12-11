/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

// Capture the installed workbench widgets after their native project data has arrived.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var theme
    required property var renderRoot
    required property string scenario
    required property string png
    readonly property bool downstream: scenario.startsWith("grid-downstream")
    readonly property bool designer: scenario.includes("-designer-")
    readonly property bool rxmerInput: scenario.includes("-rxmer-input-")
    readonly property bool emptyInput: rxmerInput && scenario.includes("-empty-")
    property bool overlayReviewed: false
    property bool effectsRequested: false
    property var initialSpan: null
    property bool resetRequested: false
    readonly property bool overview: scenario.startsWith("grid-basic")
    readonly property string section: scenario.startsWith("grid-profiles") ? "profiles" : "ucd"
    readonly property int desktopWidth: 1600
    readonly property int desktopHeight: 900
    readonly property int deadlinePolls: 300
    readonly property int layoutSettlePolls: 3
    property int polls: 0
    property int settled: 0
    property var popup: null
    property var measurement: null
    interval: 100
    running: true
    repeat: true

    function fail(message) {
        stop()
        console.error("Configuration grid review failed", scenario, message)
        Qt.exit(1)
    }

    function namedChild(item, name) {
        if (!item) return null
        if (item.objectName === name) return item
        for (const child of item.children || []) {
            const found = namedChild(child, name)
            if (found) return found
        }
        return null
    }

    function rxmerReady() {
        if (downstream) {
            const viewer = namedChild(popup.contentItem, "sharedMeasurementViewer")
            return popup.draftSynchronized && viewer && viewer.contextCurrent
                && viewer.viewport.points.length > 0
        }
        if (!popup.matched || !popup.snapshot) return false
        return emptyInput ? popup.snapshot.available === false
            : popup.snapshot.available && popup.snapshot.viewport.points.length > 0
    }

    onTriggered: {
        if (++polls === 1) {
            mainWindow.width = scenario.includes("narrow") ? mainWindow.minimumWidth : desktopWidth
            mainWindow.height = scenario.includes("narrow") ? mainWindow.minimumHeight : desktopHeight
            theme.dark = !scenario.includes("light")
        } else if (polls > deadlinePolls) {
            fail("Timed out waiting for the configured dialog")
        } else if (!popup) {
            if (downstream) {
                const view = host.downstreamView
                if (!view || !view.hasProject || view.loadingProject) return
                theme.dark = !scenario.includes("light")
                host.selectDirection("downstream")
                if (designer) {
                    if (!measurement) {
                        measurement = view.rxmerPopup
                        measurement.openChecked()
                    } else if (measurement.opened && measurement.draftSynchronized) {
                        const button = namedChild(measurement.contentItem, "rxmerDesignerOpen")
                        if (!button || !button.enabled) return
                        button.click()
                        popup = measurement.designerPopup
                    }
                } else if (rxmerInput) {
                    popup = view.rxmerPopup
                    popup.openChecked()
                } else {
                    view.configureProject()
                    popup = view.configurationPopup
                }
            } else {
                const view = host.upstreamView
                if (!view || !host.upstreamState.configured || host.upstreamState.preparing) return
                host.selectDirection("upstream")
                if (designer) {
                    if (!measurement) {
                        view.openSection("rxmer")
                        measurement = view.sectionDialogs.rxmer
                    } else if (measurement.opened) {
                        const button = namedChild(measurement.contentItem, "upstreamRxmerDesignerOpen")
                        if (!button || !button.enabled) return
                        button.click()
                        popup = view.sectionDialogs.rxmerDesigner
                    }
                } else if (rxmerInput) {
                    view.openSection("rxmer")
                    popup = view.sectionDialogs.rxmer
                } else if (overview) {
                    view.openConfigurationWorkspace("overview")
                    popup = view.configurationWorkspace
                } else {
                    view.openConfigurationEditor(section)
                    popup = view.configurationEditor(section)
                }
            }
        } else if (popup.opened && designer && !downstream && popup.previewCurrent) {
            // Inspect the same admitted native plot that the Designer actually displays.
            const plot = popup.visiblePlot
            if (!plot || !plot.points.length) return
            if ((scenario.includes("-effects-") || scenario.includes("-variation-")) && !effectsRequested) {
                effectsRequested = true
                const enabledEffects = scenario.includes("-variation-") ? ["usDesignerRandom"] : popup.loadedSource ? ["usDesignerTilt"] : ["usDesignerRandom", "usDesignerTilt"]
                for (const name of enabledEffects) {
                    const effect = namedChild(popup.contentItem, name)
                    if (!effect || !effect.enabled) { fail("Effect control unavailable: " + name); return }
                    if (!effect.checked) effect.click()
                }
                return
            }
            if (effectsRequested && !plot.points.some((row, index) => {
                const baseline = plot.comparison[index]
                return baseline && !row.gap && !baseline.gap && row.rxmer_db !== baseline.rxmer_db
            })) {
                fail("Enabled effects produced no visible change from the native baseline")
                return
            }
            if (scenario.includes("-reset-")) {
                if (!initialSpan) {
                    initialSpan = {count: plot.count, first: plot.points[0].physical_carrier}
                    const chart = namedChild(popup.contentItem, "usDesignerPlot")
                    chart.viewportRequested(1, Math.floor(plot.count / 2))
                    return
                }
                if (!resetRequested) {
                    if (plot.count >= initialSpan.count) return
                    resetRequested = true
                    namedChild(popup.contentItem, "usDesignerFullSpan").click()
                    return
                }
                if (plot.count !== initialSpan.count || plot.points[0].physical_carrier !== initialSpan.first) return
            }
            captureCurrent()
        } else if (popup.opened && (rxmerInput ? rxmerReady() : designer ? (downstream && popup.limitsAvailable) : downstream ? popup.contextCurrent : overview ? popup.ready
                                   : popup.editable && popup.fields.length > 0)) {
            captureCurrent()
        }
    }

    function captureCurrent() {
        // Project Open can restore its saved palette after startup.
        if (theme.dark !== !scenario.includes("light")) {
            theme.dark = !scenario.includes("light")
            settled = 0
            return
        }
        if (designer && scenario.includes("-overlay-") && !overlayReviewed) {
            const controls = namedChild(popup.contentItem, "loadingOverlayControls")
            if (!controls) return
            if (downstream && scenario.includes("-synthetic-")) {
                const source = namedChild(popup.contentItem, "designerSource")
                source.currentIndex = 1
                popup.refresh()
            }
            if (scenario.includes("-multi-")) {
                if (controls.profiles.length < 2) { fail("Expected multiple configured profiles"); return }
                for (const row of controls.profiles) controls.toggle(row.id, true)
            }
            if (downstream && scenario.includes("-skip-zoom-")) {
                // Find the first actual adjacent loading transition in the selected profile.
                const inventory = controls.inventory
                const bins = controls.profiles.find(row => row.id === inventory.selected).bins
                const first = Array.from(bins).findIndex((mark, index) => index > 0
                    && inventory.categories[mark]?.bits && inventory.categories[bins[index-1]]?.bits
                    && mark !== bins[index-1])
                if (first < 0) { fail("No mixed loading transition found"); return }
                const reviewCarrierCount = 20
                popup.setWindow(Math.max(0, first - Math.floor(reviewCarrierCount/2)), reviewCarrierCount)
            }
            const selected = controls.profiles.filter(row => controls.selected(row.id)).map(row => row.id)
            if (!selected.length && !scenario.includes("-standalone-")) { fail("No configured overlay visible"); return }
            console.info("Designer overlay review", JSON.stringify({selected:selected, advertised:controls.profiles.length,
                original:controls.showOriginal, designed:controls.showDesigned, imported:controls.imported}))
            overlayReviewed = true
            return
        }
        if (++settled < layoutSettlePolls) return
        stop()
        if (!renderRoot.grabToImage(result => {
            if (!result.saveToFile(png)) {
                fail("Could not save native window capture")
                return
            }
            console.info("OFCFG review", JSON.stringify({scenario: scenario, dark: theme.dark,
                width: mainWindow.width, height: mainWindow.height, dialog: popup.title,
                available: rxmerInput && !downstream ? popup.snapshot.available : undefined,
                firstCarrier: rxmerInput && !downstream && !emptyInput ? popup.snapshot.viewport.points[0].physical_carrier : undefined,
                loadedSource: designer && !downstream ? popup.loadedSourceId : undefined,
                designerFirst: designer && !downstream ? popup.preview.plot.points[0].physical_carrier : undefined,
                designerLast: designer && !downstream ? popup.preview.plot.points[popup.preview.plot.points.length-1].physical_carrier : undefined,
                designerCount: designer && !downstream ? popup.preview.plot.count : undefined,
                designerAxis: designer && !downstream ? popup.preview.plot.frequency_label : undefined,
                count: rxmerInput && !downstream && !emptyInput ? popup.snapshot.viewport.count : undefined,
                sources: rxmerInput && !downstream && !emptyInput ? popup.snapshot.sources.length : undefined}))
            Qt.exit(0)
        })) fail("The Qt render target is unavailable")
    }
}
