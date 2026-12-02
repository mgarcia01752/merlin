/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick

QtObject {
    required property var theme
    // Display labels for the supported native loading indices. Native metadata owns every decision.
    readonly property var modulationLabels: ["Zero loading", "", "QPSK", "8-QAM", "16-QAM", "32-QAM",
        "64-QAM", "128-QAM", "256-QAM", "512-QAM", "1024-QAM", "2048-QAM", "4096-QAM"]
    readonly property var darkModulationColors: ["#bca8d9", "", "#7cdbaa", "#b3c772", "#47cfc1", "#83d8df",
        "#6baaff", "#a4a3f4", "#f6c36f", "#ef9d70", "#e996b9", "#a6c7e7", "#e0d6a4"]
    readonly property var lightModulationColors: ["#78638e", "", "#26794c", "#6b7724", "#008078", "#3b8493",
        "#3166b0", "#6f60ad", "#a76d17", "#aa5929", "#a24e71", "#597a99", "#817338"]
    function modulation(index) { return modulationLabels[index] || "Loading index " + index }
    function loadingColor(index) {
        return (theme.dark ? darkModulationColors : lightModulationColors)[index] || theme.muted
    }
}
