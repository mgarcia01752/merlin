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
    // Optional workspace observation provides native waveform timing.
    property var summary: null
    // The parent supplies the opaque native session/generation plus the inspected IUC.
    property string contextKey: ""
    property string previousContext: ""
    property int previousBins: 0
    property int selectedBin: -1
    property int firstBin: 0
    property int visibleBins: 0
    property int hoveredBin: -1
    readonly property int binCount: profile ? profile.fft_bins : 0
    readonly property var spans: profile && profile.spans ? profile.spans : []
    readonly property var centers: profile ? profile.carrier_centers_hz : null
    readonly property var labels: displayOwner.value || ({})
    readonly property int zoomInFactor: 2
    readonly property int hzPerMHz: 1000000
    readonly property int plotHeight: 84
    readonly property int overviewHeight: 12
    readonly property int bandHeight: 32
    readonly property int bandTop: 14
    readonly property int lineWidth: 2
    readonly property int compactGap: 8
    readonly property int panDivisor: 4
    readonly property var roleDefinitions: [
        {role:"eligible", label:"Eligible"}, {role:"fixed_guard", label:"FFT guard"},
        {role:"excluded", label:"Excluded"}, {role:"unknown_exclusion", label:"Excluded · cause unknown"},
        {role:"unused", label:"Unused"}, {role:"out_of_span", label:"Outside channel"},
        {role:"unallocated", label:"Unallocated"}
    ]
    property PresentationOwner displayOwner: PresentationOwner { theme: view.theme }
    spacing: compactGap
    Layout.fillWidth: true

    function fit() { setWindow(0, binCount) }
    function fitChannel() {
        const bounds = profile ? profile.active_centers_hz : null
        if (!bounds || !centers)
            return
        // Match the public extent against the public axis, including edge unused bands.
        const first = centers.indexOf(bounds[0])
        const last = centers.indexOf(bounds[1])
        if (first >= 0 && last >= first)
            setWindow(first, last - first + 1)
    }
    function setWindow(start, count) {
        const length = Math.max(0, Math.min(binCount, Math.round(count) || binCount))
        const first = Math.max(0, Math.min(binCount - length, Math.round(start)))
        firstBin = first
        visibleBins = length
        hoveredBin = -1
    }
    function pan(deltaBins) { setWindow(firstBin + deltaBins, visibleBins) }
    function zoomAt(bin, factor) {
        if (!visibleBins || !(factor > 0))
            return
        const count = Math.min(binCount, Math.max(1, Math.round(visibleBins / factor)))
        const ratio = visibleBins > 1 ? Math.max(0, Math.min(1, (bin - firstBin) / (visibleBins - 1))) : 0
        setWindow(bin - ratio * (count - 1), count)
    }
    function selectBin(bin) {
        if (!binCount)
            return
        selectedBin = Math.min(binCount - 1, Math.max(0, Math.round(bin)))
        if (selectedBin < firstBin)
            setWindow(selectedBin, visibleBins)
        else if (selectedBin >= firstBin + visibleBins)
            setWindow(selectedBin - visibleBins + 1, visibleBins)
    }
    function binAt(fraction) {
        return visibleBins ? firstBin + Math.min(visibleBins - 1, Math.max(0, Math.floor(fraction * visibleBins))) : -1
    }
    function spanAt(bin) {
        let low = 0
        let high = spans.length - 1
        while (low <= high) {
            const index = Math.floor((low + high) / 2)
            const span = spans[index]
            if (bin < span.first)
                high = index - 1
            else if (bin > span.last)
                low = index + 1
            else
                return span
        }
        return null
    }
    function roleKey(span) {
        return span && span.role === "excluded" && span.source === "unknown_exclusion_provenance"
                ? "unknown_exclusion" : span ? span.role : ""
    }
    function roleColor(key) {
        switch (key) {
        case "eligible": return theme.accent
        case "fixed_guard": return theme.muted
        case "excluded": return theme.statusError
        case "unknown_exclusion": return theme.txScatteredPilot
        case "unused": return theme.statusAttention
        case "out_of_span": return theme.line
        case "unallocated": return theme.txPlc
        default: return theme.button
        }
    }
    function axisLabel(bin) {
        if (bin < 0 || bin >= binCount)
            return ""
        const frequency = centers ? centers[bin] : null
        return frequency == null ? "Bin " + bin : "Bin " + bin + " · " + (frequency / hzPerMHz) + " MHz"
    }
    function reading(bin) {
        const span = spanAt(bin)
        if (!span)
            return ""
        const role = roleDefinitions.find(item => item.role === roleKey(span))
        return axisLabel(bin) + "   ·   " + (role ? role.label : span.role)
                + "   ·   bins " + span.first + "–" + span.last + "   ·   " + span.source
    }
    function pairMHz(values) {
        return values ? values[0] / hzPerMHz + "–" + values[1] / hzPerMHz + " MHz" : ""
    }
    function updateLabels() {
        if (!visible || !binCount) {
            displayOwner.clear()
            return
        }
        const timing = summary ? "   ·   Prefix " + summary.prefix + " samples   ·   Rolloff " + summary.rolloff
                                    + " samples   ·   " + summary.symbols + " symbols/frame" : ""
        displayOwner.replace({
            geometry: binCount + " FFT bins   ·   " + profile.spacing_hz + " Hz spacing" + timing,
            edges: profile.physical_edges_hz ? "Physical channel edges " + pairMHz(profile.physical_edges_hz)
                                               : "Absolute RF alignment unavailable",
            active: profile.active_centers_hz ? "Active centers " + pairMHz(profile.active_centers_hz) : "",
            first: axisLabel(firstBin), middle: axisLabel(binAt(0.5)), last: axisLabel(firstBin + visibleBins - 1),
            selection: reading(selectedBin), hover: reading(hoveredBin)
        })
    }
    function refresh() { Qt.callLater(updateLabels); channel.requestPaint(); overview.requestPaint() }
    function receiveProfile() {
        const size = profile ? profile.fft_bins : 0
        if (!contextKey || previousContext !== contextKey || previousBins !== size) {
            selectedBin = -1
            hoveredBin = -1
            firstBin = 0
            visibleBins = size
        }
        previousContext = contextKey
        previousBins = size
        refresh()
    }
    onProfileChanged: receiveProfile()
    onContextKeyChanged: receiveProfile()
    onVisibleChanged: refresh()
    onSummaryChanged: Qt.callLater(updateLabels)
    onSelectedBinChanged: refresh()
    onFirstBinChanged: refresh()
    onVisibleBinsChanged: refresh()
    onHoveredBinChanged: Qt.callLater(updateLabels)
    Component.onCompleted: { fit(); refresh() }
    Connections {
        target: view.theme
        function onDarkChanged() { channel.requestPaint(); overview.requestPaint() }
    }

    // Rendering transforms only original bin coordinates to viewport pixels.
    function paintSpans(context, first, count, width, top, height) {
        if (count <= 0)
            return
        for (const span of spans) {
            if (span.first >= first + count)
                break
            const start = Math.max(first, span.first)
            const end = Math.min(first + count, span.last + 1)
            if (end <= start)
                continue
            const left = width * (start - first) / count
            context.fillStyle = roleColor(roleKey(span))
            context.fillRect(left, top, width * (end - start) / count, height)
        }
    }
    component Note: Label {
        color: view.theme.muted
        textFormat: Text.PlainText
        wrapMode: Text.Wrap
    }
    component ControlButton: WorkbenchActionButton { theme: view.theme; compact: true }

    Note { Layout.fillWidth: true; text: view.labels.geometry || ""; color: view.theme.text }
    Flow {
        Layout.fillWidth: true; spacing: view.compactGap * 2
        Note { text: view.labels.edges || "" }
        Note { text: view.labels.active || ""; visible: text.length > 0 }
    }
    // The thin navigator always retains the whole FFT, even after zooming.
    Canvas {
        id: overview
        objectName: "ofcfgFrequencyOverview"
        Layout.fillWidth: true; Layout.preferredHeight: view.overviewHeight
        onPaint: {
            const ctx = getContext("2d")
            ctx.clearRect(0, 0, width, height)
            view.paintSpans(ctx, 0, view.binCount, width, 0, height)
            if (view.binCount && view.visibleBins < view.binCount) {
                ctx.strokeStyle = view.theme.text
                ctx.lineWidth = view.lineWidth
                ctx.strokeRect(width * view.firstBin / view.binCount, view.lineWidth / 2,
                               width * view.visibleBins / view.binCount, height - view.lineWidth)
            }
        }
    }
    Rectangle {
        id: plot
        Layout.fillWidth: true; Layout.preferredHeight: view.plotHeight
        color: view.theme.background
        border.color: navigation.activeFocus ? view.theme.accent : view.theme.line
        Canvas {
            id: channel
            anchors.fill: parent
            onPaint: {
                const ctx = getContext("2d")
                ctx.clearRect(0, 0, width, height)
                view.paintSpans(ctx, view.firstBin, view.visibleBins, width, view.bandTop, view.bandHeight)
                if (view.selectedBin >= view.firstBin && view.selectedBin < view.firstBin + view.visibleBins) {
                    const x = width * (view.selectedBin - view.firstBin + 0.5) / view.visibleBins
                    ctx.fillStyle = view.theme.text
                    ctx.fillRect(x - view.lineWidth / 2, view.bandTop - view.lineWidth, view.lineWidth,
                                 view.bandHeight + 2 * view.lineWidth)
                }
            }
        }
        ChartNavigation {
            id: navigation
            objectName: "ofcfgFrequencyNavigation"
            anchors.fill: parent
            theme: view.theme
            activeFocusOnTab: true
            viewport: ({start: view.firstBin, count: view.visibleBins, total: view.binCount, points: view.spans})
            property bool rangeChangedSincePress: false
            onActivated: rangeChangedSincePress = false
            onRangeRequested: function(start, count) {
                rangeChangedSincePress = true
                view.setWindow(start, count)
            }
            onPointHovered: function(fraction) { view.hoveredBin = view.binAt(fraction) }
            onExited: view.hoveredBin = -1
            onClicked: function(mouse) { if (!rangeChangedSincePress) view.selectBin(view.binAt(fraction(mouse.x))) }
            Keys.onLeftPressed: view.selectBin(view.selectedBin < 0 ? view.firstBin : view.selectedBin - 1)
            Keys.onRightPressed: view.selectBin(view.selectedBin < 0 ? view.firstBin : view.selectedBin + 1)
            ToolTip.delay: view.theme.tooltipDelayMs
            ToolTip.visible: containsMouse && !pressed && view.hoveredBin >= 0 && !view.displayOwner.rejected
            ToolTip.text: view.labels.hover || ""
        }
        RowLayout {
            anchors { left: parent.left; right: parent.right; bottom: parent.bottom; margins: view.compactGap }
            spacing: view.compactGap
            Note { text: view.labels.first || ""; Layout.fillWidth: true; horizontalAlignment: Text.AlignLeft }
            Note { text: view.labels.middle || ""; Layout.fillWidth: true; horizontalAlignment: Text.AlignHCenter }
            Note { text: view.labels.last || ""; Layout.fillWidth: true; horizontalAlignment: Text.AlignRight }
        }
    }
    Flow {
        Layout.fillWidth: true
        spacing: view.compactGap * 2
        Repeater {
            model: view.roleDefinitions
            delegate: Row {
                required property var modelData
                visible: view.spans.some(span => view.roleKey(span) === modelData.role)
                spacing: view.compactGap / 2
                Rectangle {
                    anchors.verticalCenter: parent.verticalCenter
                    width: view.overviewHeight; height: width; radius: view.lineWidth
                    color: view.roleColor(parent.modelData.role)
                    border.color: view.theme.muted
                }
                Note { text: parent.modelData.label; color: view.theme.text }
            }
        }
    }
    Flow {
        Layout.fillWidth: true
        spacing: view.compactGap
        enabled: view.binCount > 0
        ControlButton { text: "Full FFT"; onClicked: view.fit() }
        ControlButton { text: "Fit channel"; enabled: !!view.centers && !!view.profile.active_centers_hz; onClicked: view.fitChannel() }
        ControlButton { text: "Zoom in"; onClicked: view.zoomAt(view.selectedBin >= 0 ? view.selectedBin : view.binAt(0.5), view.zoomInFactor) }
        ControlButton { text: "Zoom out"; onClicked: view.zoomAt(view.binAt(0.5), 1 / view.zoomInFactor) }
        ControlButton { text: "Pan left"; enabled: view.firstBin > 0; onClicked: view.pan(-Math.max(1, Math.round(view.visibleBins / view.panDivisor))) }
        ControlButton { text: "Pan right"; enabled: view.firstBin + view.visibleBins < view.binCount; onClicked: view.pan(Math.max(1, Math.round(view.visibleBins / view.panDivisor))) }
    }
    Note {
        objectName: "ofcfgFrequencySelection"
        Layout.fillWidth: true
        color: view.theme.text
        text: view.displayOwner.rejected ? view.displayOwner.message : view.labels.selection
                || (view.binCount ? "Select a carrier to inspect its source." : "Load an upstream configuration to inspect its frequency plan.")
    }
}
