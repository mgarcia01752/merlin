/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/presentation"

ColumnLayout {
    id: view
    required property var theme
    required property var profile
    property var summary: null
    property string contextKey: ""
    property bool interactive: true
    signal iucRequested(int iuc)
    signal gridRequested()
    signal pilotRequested()
    readonly property var groups: profile && profile.groups ? profile.groups : []
    readonly property var spans: profile && profile.spans ? profile.spans : []
    readonly property var advertised: profile && profile.advertised_iucs ? profile.advertised_iucs : []
    readonly property int fftBins: profile ? profile.fft_bins : 0
    readonly property bool gridAvailable: interactive && !!profile && profile.iuc === profile.selected_iuc
            && (!summary || summary.selected_iuc === profile.iuc)
    property int selectedGroup: -1
    readonly property var currentGroup: selectedGroup >= 0 && selectedGroup < groups.length ? groups[selectedGroup] : null
    property int selectedSpan: 0
    property int selectedOverride: 0
    property int firstBin: 0
    property int visibleBins: 0
    property int hoveredBin: -1
    property string previousContext: ""
    readonly property int gap: 8
    readonly property int gutter: 12
    readonly property int overviewHeight: 14
    readonly property int detailHeight: 56
    readonly property int bandInset: 8
    readonly property int selectionStroke: 2
    readonly property int hzPerMHz: 1000000
    readonly property var labels: coverage.value || ({})
    property PresentationOwner coverage: PresentationOwner { theme: view.theme }
    spacing: gap
    Layout.fillWidth: true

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
    function maskLabel(span) {
        if (span.role === "excluded")
            return span.source === "unknown_exclusion_provenance" ? "Excluded · cause unknown" : "Excluded"
        switch (span.role) {
        case "unused": return "Unused"
        case "out_of_span": return "Outside channel"
        case "fixed_guard": return "FFT guard"
        case "unallocated": return "Unallocated"
        default: return span.role
        }
    }
    function maskColor(role) {
        switch (role) {
        case "excluded": return theme.statusError
        case "unused": return theme.statusAttention
        case "fixed_guard": return theme.muted
        case "out_of_span": return theme.line
        default: return theme.button
        }
    }
    function binLabel(bin) {
        const axis = profile && profile.carrier_centers_hz
        return axis && axis[bin] != null ? "Bin " + bin + " · " + axis[bin] / hzPerMHz + " MHz" : "Bin " + bin
    }
    function groupAt(bin) {
        // Native groups can have multiple disjoint spans. Keep every intervening hole.
        for (let index = 0; index < groups.length; index++) {
            for (const span of groups[index].physical_spans) {
                if (bin < span.first)
                    return -1
                if (bin <= span.last)
                    return index
            }
        }
        return -1
    }
    function selectGroup(index) {
        if (!Number.isInteger(index) || index < 0 || index >= groups.length)
            return false
        // A real click can occur before the deferred first projection after a Loader opens.
        if (previousContext !== contextKey || !visibleBins)
            fitGroups()
        previousContext = contextKey
        selectedGroup = index
        selectedSpan = 0
        return true
    }
    function inspectBin(bin) {
        const index = groupAt(bin)
        if (!selectGroup(index))
            return false
        selectedSpan = groups[index].physical_spans.findIndex(span => bin >= span.first && bin <= span.last)
        return true
    }
    function setWindow(first, count) {
        if (!count) {
            fitGroups()
            return
        }
        visibleBins = Math.max(1, Math.min(fftBins, count))
        firstBin = Math.min(Math.max(0, first), fftBins - visibleBins)
        hoveredBin = -1
    }
    function fitGroups() {
        const first = groups.length ? groups[0].physical_spans[0] : null
        const finalSpans = groups.length ? groups[groups.length - 1].physical_spans : []
        const last = finalSpans[finalSpans.length - 1]
        firstBin = first ? first.first : 0
        visibleBins = last ? last.last - firstBin + 1 : fftBins
    }
    function receiveProfile() {
        if (!contextKey || previousContext !== contextKey || selectedGroup < 0 || selectedGroup >= groups.length) {
            selectedGroup = groups.length ? 0 : -1
            selectedSpan = 0
            selectedOverride = 0
            hoveredBin = -1
            fitGroups()
        }
        previousContext = contextKey
        refresh()
    }
    function refresh() { overview.requestPaint(); detail.requestPaint(); Qt.callLater(updateLabels) }
    function updateLabels() {
        if (!visible || !profile) {
            coverage.clear()
            return
        }
        const group = currentGroup
        const extent = group ? group.physical_spans[selectedSpan] : null
        const overrides = profile.overrides
        const override = overrides && overrides[selectedOverride]
        const seen = new Set()
        const legend = []
        for (const entry of groups) {
            if (!seen.has(entry.modulation_index)) {
                seen.add(entry.modulation_index)
                legend.push({label: modulation(entry.modulation_index), loading: entry.modulation_index})
            }
        }
        for (const span of spans) {
            if (span.role === "eligible")
                continue
            const label = maskLabel(span)
            if (!seen.has(label)) {
                seen.add(label)
                legend.push({label: label, role: span.role})
            }
        }
        let hover = ""
        if (hoveredBin >= 0) {
            const index = groupAt(hoveredBin)
            const mask = spans.find(span => hoveredBin >= span.first && hoveredBin <= span.last)
            hover = binLabel(hoveredBin) + (index >= 0 ? " · " + modulation(groups[index].modulation_index)
                    + " · pilot pattern " + groups[index].pilot_pattern : mask ? " · " + maskLabel(mask) : "")
        }
        coverage.replace({
            identity: "Scheduled IUC " + profile.selected_iuc + "   ·   Viewing IUC " + profile.iuc,
            legend: legend, hover: hover,
            group: group ? "Group " + (selectedGroup + 1) + " / " + groups.length + "   ·   "
                    + modulation(group.modulation_index) + "   ·   Pilot pattern " + group.pilot_pattern : "",
            minislots: group ? "First minislot " + group.first_minislot + "   ·   " + group.count + " minislots" : "",
            span: extent ? "Span " + (selectedSpan + 1) + " / " + group.physical_spans.length + "   ·   "
                    + binLabel(extent.first) + " through " + binLabel(extent.last) : "",
            defaultText: profile.default_modulation_index == null ? "Recipe default unavailable." :
                    "Default " + modulation(profile.default_modulation_index) + "   ·   Pilot pattern " + profile.default_pilot_pattern,
            overrideText: overrides == null ? "Original frequency overrides unavailable." :
                    !override ? "No frequency overrides." : "Override " + (selectedOverride + 1) + " / " + overrides.length
                    + "   ·   [" + override.lower_frequency_hz / hzPerMHz + ", " + override.upper_frequency_hz / hzPerMHz
                    + ") MHz   ·   " + modulation(override.modulation_index) + "   ·   Pilot pattern " + override.pilot_pattern,
            source: override ? override.source : "",
            gridNote: profile.iuc === profile.selected_iuc ? "The scheduled grant supplies data, complementary and known-pilot cells."
                    : "Base-grant cells belong to scheduled IUC " + profile.selected_iuc + ".",
            extent: visibleBins > 0 ? binLabel(firstBin) + "   —   " + binLabel(firstBin + visibleBins - 1) : ""
        })
    }
    onProfileChanged: Qt.callLater(receiveProfile)
    onContextKeyChanged: Qt.callLater(receiveProfile)
    onSelectedGroupChanged: refresh()
    onSelectedSpanChanged: Qt.callLater(updateLabels)
    onSelectedOverrideChanged: Qt.callLater(updateLabels)
    onHoveredBinChanged: Qt.callLater(updateLabels)
    onVisibleChanged: refresh()
    onFirstBinChanged: refresh()
    onVisibleBinsChanged: refresh()
    Component.onCompleted: receiveProfile()
    Connections { target: view.theme; function onDarkChanged() { view.refresh() } }

    // Pixels are viewport coordinates. Spans, loading indices and pilot families come from Rust.
    function paintBand(canvas, start, count, inset, showSelection) {
        const ctx = canvas.getContext("2d")
        ctx.clearRect(0, 0, canvas.width, canvas.height)
        if (!count)
            return
        const height = canvas.height - inset * 2
        function segment(span, color, outline) {
            const first = Math.max(start, span.first)
            const end = Math.min(start + count, span.last + 1)
            if (end <= first)
                return
            const x = canvas.width * (first - start) / count
            const width = canvas.width * (end - first) / count
            ctx.fillStyle = color
            ctx.fillRect(x, inset, width, height)
            if (outline) {
                ctx.strokeStyle = theme.text
                ctx.lineWidth = selectionStroke
                ctx.strokeRect(x + selectionStroke / 2, inset + selectionStroke / 2,
                               Math.max(0, width - selectionStroke), height - selectionStroke)
            } else if (showSelection) {
                ctx.fillStyle = theme.background
                ctx.fillRect(x, inset, Math.min(1, width), height)
            }
        }
        for (const span of spans)
            segment(span, maskColor(span.role), false)
        for (let index = 0; index < groups.length; index++) {
            const group = groups[index]
            for (const span of group.physical_spans)
                segment(span, loadingColor(group.modulation_index), showSelection && index === selectedGroup)
        }
    }
    component Note: Label { color: view.theme.muted; wrapMode: Text.Wrap; textFormat: Text.PlainText }
    component Action: WorkbenchActionButton { theme: view.theme; compact: true }

    RowLayout {
        Layout.fillWidth: true; spacing: view.gutter
        Label { text: "Inspect IUC"; color: view.theme.text }
        ComboBox {
            id: iucChoice
            objectName: "ofcfgProfileIuc"
            Accessible.name: "Inspect an advertised IUC"
            model: view.advertised
            currentIndex: view.profile ? view.advertised.indexOf(view.profile.iuc) : -1
            enabled: view.interactive && !view.coverage.rejected && model.length > 0
            onActivated: function(index) {
                const requested = view.advertised[index]
                if (requested !== undefined) view.iucRequested(requested)
                currentIndex = Qt.binding(() => view.profile ? view.advertised.indexOf(view.profile.iuc) : -1)
            }
        }
        Note { text: view.labels.identity || ""; Layout.fillWidth: true }
    }
    Note { text: "Full FFT"; color: view.theme.text; font.bold: true }
    Canvas {
        id: overview
        Layout.fillWidth: true; Layout.preferredHeight: view.overviewHeight
        onPaint: view.paintBand(overview, 0, view.fftBins, 0, false)
    }
    RowLayout {
        Layout.fillWidth: true
        Note { text: "Modulation groups"; color: view.theme.text; font.bold: true }
        Item { Layout.fillWidth: true }
        Note { text: view.labels.extent || "" }
        Action { text: "Fit groups"; enabled: view.groups.length > 0; onClicked: view.fitGroups() }
    }
    Rectangle {
        Layout.fillWidth: true; Layout.preferredHeight: view.detailHeight
        color: view.theme.background; border.color: navigation.activeFocus ? view.theme.accent : view.theme.line
        Canvas { id: detail; anchors.fill: parent; onPaint: view.paintBand(detail, view.firstBin, view.visibleBins, view.bandInset, true) }
        ChartNavigation {
            id: navigation
            objectName: "ofcfgProfileNavigation"
            theme: view.theme; anchors.fill: parent; activeFocusOnTab: true
            viewport: ({total: view.fftBins, start: view.firstBin, count: view.visibleBins, points: view.groups})
            property bool rangeChanged: false
            onActivated: rangeChanged = false
            onRangeRequested: function(start, count) { rangeChanged = true; view.setWindow(start, count) }
            function bin(fraction) { return view.firstBin + Math.min(view.visibleBins - 1, Math.max(0, Math.floor(fraction * view.visibleBins))) }
            onClicked: function(mouse) { if (view.interactive && !rangeChanged) view.inspectBin(bin(fraction(mouse.x))) }
            onPointHovered: function(fraction) { view.hoveredBin = bin(fraction) }
            onExited: view.hoveredBin = -1
            Keys.onLeftPressed: view.selectGroup(view.selectedGroup - 1)
            Keys.onRightPressed: view.selectGroup(view.selectedGroup + 1)
            ToolTip.delay: view.theme.tooltipDelayMs
            ToolTip.visible: containsMouse && !pressed && view.hoveredBin >= 0 && !view.coverage.rejected
            ToolTip.text: view.labels.hover || ""
        }
    }
    Flow {
        Layout.fillWidth: true; spacing: view.gutter
        Repeater {
            model: view.labels.legend || []
            delegate: Row {
                required property var modelData
                spacing: view.gap / 2
                Rectangle {
                    width: view.gutter; height: width; radius: view.selectionStroke
                    anchors.verticalCenter: parent.verticalCenter
                    color: parent.modelData.loading !== undefined ? view.loadingColor(parent.modelData.loading) : view.maskColor(parent.modelData.role)
                    border.color: view.theme.muted
                }
                Note { text: parent.modelData.label }
            }
        }
    }
    RowLayout {
        Layout.fillWidth: true
        Note { text: view.labels.group || ""; color: view.theme.text; font.bold: true; Layout.fillWidth: true }
        Action { text: "Previous group"; enabled: view.selectedGroup > 0; onClicked: view.selectGroup(view.selectedGroup - 1) }
        Action { text: "Next group"; enabled: view.selectedGroup + 1 < view.groups.length; onClicked: view.selectGroup(view.selectedGroup + 1) }
    }
    Note { text: view.labels.minislots || ""; Layout.fillWidth: true }
    RowLayout {
        Layout.fillWidth: true
        Note { text: view.labels.span || ""; Layout.fillWidth: true }
        Action { text: "Previous span"; visible: !!view.currentGroup && view.currentGroup.physical_spans.length > 1; enabled: view.selectedSpan > 0; onClicked: view.selectedSpan-- }
        Action { text: "Next span"; visible: !!view.currentGroup && view.currentGroup.physical_spans.length > 1; enabled: !!view.currentGroup && view.selectedSpan + 1 < view.currentGroup.physical_spans.length; onClicked: view.selectedSpan++ }
    }
    Note { text: view.labels.defaultText || ""; color: view.theme.text; Layout.fillWidth: true }
    RowLayout {
        Layout.fillWidth: true
        Note { text: view.labels.overrideText || ""; Layout.fillWidth: true }
        Action { text: "Previous override"; visible: !!view.profile && !!view.profile.overrides && view.profile.overrides.length > 1; enabled: view.selectedOverride > 0; onClicked: view.selectedOverride-- }
        Action { text: "Next override"; visible: !!view.profile && !!view.profile.overrides && view.profile.overrides.length > 1; enabled: visible && view.selectedOverride + 1 < view.profile.overrides.length; onClicked: view.selectedOverride++ }
    }
    Note { visible: !!view.labels.source; text: view.labels.source || ""; Layout.fillWidth: true }
    RowLayout {
        Layout.fillWidth: true; spacing: view.gutter
        Action { text: "Pilot pattern"; enabled: view.interactive && !view.coverage.rejected; onClicked: view.pilotRequested() }
        Action { id: gridAction; objectName: "ofcfgProfileGrid"; text: "View scheduled cells"; enabled: view.gridAvailable && !view.coverage.rejected; onClicked: view.gridRequested() }
        Note { text: view.coverage.rejected ? view.coverage.message : view.labels.gridNote || ""; Layout.fillWidth: true }
    }
}
