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
                        popup = measurement.designerPopup
                        popup.openChecked()
                    }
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
                        measurement.designerRequested()
                        popup = view.sectionDialogs.rxmerDesigner
                    }
                } else if (overview) {
                    view.openConfigurationWorkspace("overview")
                    popup = view.configurationWorkspace
                } else {
                    view.openSection(section)
                    popup = view.sectionDialogs[section]
                }
            }
        } else if (popup.opened && (designer ? (downstream ? popup.limitsAvailable : popup.fieldsAdmitted) : downstream ? popup.contextCurrent : overview ? popup.ready
                                   : popup.editable && popup.fields.length > 0)) {
            // Project Open can restore its saved palette after startup.
            if (theme.dark !== !scenario.includes("light")) {
                theme.dark = !scenario.includes("light")
                settled = 0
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
                    width: mainWindow.width, height: mainWindow.height, dialog: popup.title}))
                Qt.exit(0)
            })) fail("The Qt render target is unavailable")
        }
    }
}
