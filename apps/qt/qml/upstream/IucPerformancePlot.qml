/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import "../shared/components"

// One pixel transform serves the native MER series and scheduled IUC loading line.
Item {
    id: plot
    required property var theme
    required property var viewport
    required property var loadingPalette
    property bool showReference: false
    // Additional lines have the same original RF grid, admitted by the Rust comparison.
    property var comparisonRuns: []
    property var comparisonColor: null
    readonly property bool comparing: comparisonRuns.length > 0
    readonly property int referenceDashPixels: 5
    property int inspected: -1
    signal rangeRequested(int first, int count)
    readonly property int selected: Math.max(0, Math.min(viewport.count - 1, inspected))
    readonly property int physicalIndex: viewport.start + selected
    readonly property var selectedSpan: (viewport.spans || []).find(span =>
        physicalIndex >= span.first && physicalIndex <= span.last) || null
    readonly property int hzPerMhz: 1000000
    readonly property int leftInset: 56
    readonly property int rightInset: comparing ? 20 : 42
    readonly property int maximumLoading: loadingPalette.modulationLabels.length - 1
    readonly property int loadingTickStep: 4
    readonly property int loadingLineWidth: 2
    readonly property int topInset: 25
    readonly property int bottomInset: 45
    readonly property int axisGap: 7
    readonly property int tickIntervals: 4
    readonly property int labelSize: 12
    readonly property int tickLabelBaselineOffset: 2
    readonly property int flatAxisPaddingDb: 1
    readonly property int zeroErrorLineHeight: 3
    readonly property string missingReason: {
        const spans = viewport.spans || []
        if (!spans.length) return ""
        if (spans.some(span => span.mer_state === "finite" || span.mer_state === "zero_error")) return ""
        if (spans.every(span => span.mer_state === "tap_disabled")) return "N/A · Equalized observations were disabled for this run"
        if (spans.some(span => span.mer_state === "energy_overflow")) return "N/A · Accumulated receiver energy exceeds numeric range"
        return "N/A · No eligible equalized measurement in this carrier span"
    }

    // Use the original inclusive carrier spans. Join only adjacent scheduled cells.
    function traceLoading(ctx, spans, firstCarrier, edge, y) {
        let previousLast = null
        let previousLoading = null
        for (const span of spans) {
            const loading = span.allocation === "zero_loaded" ? 0 : span.loading
            if ((span.allocation !== "allocated" && span.allocation !== "zero_loaded")
                    || !Number.isFinite(loading)) continue
            const start = edge(span.first - firstCarrier)
            const level = y(loading)
            if (previousLast === null || span.first !== previousLast + 1)
                ctx.moveTo(start, level)
            else if (loading !== previousLoading)
                ctx.lineTo(start, level)
            ctx.lineTo(edge(span.last - firstCarrier + 1), level)
            previousLast = span.last
            previousLoading = loading
        }
    }
    function loadingLabel(span) {
        if (!span) return "N/A"
        return span.allocation === "allocated" ? loadingPalette.modulation(span.loading)
            : String(span.allocation).replace(/_/g, " ")
    }
    function measuredValue() {
        if (!selectedSpan) return "N/A"
        switch (selectedSpan.mer_state) {
        case "finite": return Number(viewport.points[selected]).toFixed(2) + " dB"
        case "zero_error": return "+∞ dB (zero error energy)"
        case "tap_disabled": return "N/A (equalized tap disabled)"
        case "energy_overflow": return "N/A (accumulated energy exceeds numeric range)"
        case "no_reference_energy": return "N/A (zero reference energy)"
        default: return "N/A (no eligible observations)"
        }
    }
    function mhz(frequency) {
        if (frequency === null || frequency === undefined) return "N/A"
        return (frequency / hzPerMhz).toLocaleString(Qt.locale(), "f", 3)
    }
    function stepCarrier(step) {
        inspected = Math.min(viewport.count - 1, Math.max(0, selected + step))
    }
    // Stroke adjacent finite carrier centers. A lone sample spans only its own bin.
    function traceCarriers(ctx, values, x, edge, y) {
        let start = -1
        for (let index = 0; index <= values.length; index++) {
            const valid = index < values.length && Number.isFinite(values[index])
                && (!comparing || viewport.frequencies[index] != null)
            if (!valid) {
                if (start >= 0 && index === start + 1) {
                    ctx.moveTo(edge(start), y(values[start]))
                    ctx.lineTo(edge(index), y(values[start]))
                }
                start = -1
            } else if (start < 0) {
                start = index
            } else {
                if (index === start + 1) ctx.moveTo(x(start), y(values[start]))
                ctx.lineTo(x(index), y(values[index]))
            }
        }
    }
    onViewportChanged: {
        const spans = viewport.spans || []
        const observed = spans.find(span => span.mer_state === "finite" || span.mer_state === "zero_error")
        inspected = observed ? observed.first - viewport.start : 0
        canvas.requestPaint()
    }
    onComparisonRunsChanged: canvas.requestPaint()
    onShowReferenceChanged: canvas.requestPaint()
    onSelectedChanged: canvas.requestPaint()

    Canvas {
        id: canvas
        anchors.fill: parent
        onWidthChanged: requestPaint()
        onHeightChanged: requestPaint()
        Connections { target: plot.theme; function onDarkChanged() { canvas.requestPaint() } }
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            const v = plot.viewport
            if (!v || !v.count || !v.points) return
            const left = plot.leftInset, right = width - plot.rightInset
            const top = plot.topInset, bottom = height - plot.bottomInset
            if (right <= left || bottom <= top) return
            const x = index => left + (index + 0.5) * (right - left) / v.count
            const edge = index => left + index * (right - left) / v.count
            let low = Infinity, high = -Infinity
            const extent = values => {
                for (const value of values) {
                    if (value !== null && Number.isFinite(value)) {
                        low = Math.min(low, value)
                        high = Math.max(high, value)
                    }
                }
            }
            if (plot.comparing) {
                for (const run of plot.comparisonRuns) extent(run.mer_db)
            } else {
                extent(v.points)
            }
            if (plot.showReference) extent(v.reference)
            const finite = Number.isFinite(low)
            if (finite && high === low) {
                low -= plot.flatAxisPaddingDb
                high += plot.flatAxisPaddingDb
            }
            const y = value => bottom - (value - low) / (high - low) * (bottom - top)
            ctx.font = plot.labelSize + "px sans-serif"
            for (let tick = 0; tick <= plot.tickIntervals; tick++) {
                const f = tick / plot.tickIntervals, tickY = bottom - f * (bottom - top)
                ctx.fillStyle = plot.theme.line
                ctx.fillRect(left, tickY, right - left, 1)
                ctx.textAlign = "right"
                ctx.fillStyle = plot.theme.muted
                if (finite) ctx.fillText((low + f * (high - low)).toFixed(1), left - plot.axisGap, tickY + plot.tickLabelBaselineOffset)
                const index = Math.round(f * (v.count - 1))
                ctx.textAlign = tick === 0 ? "left" : tick === plot.tickIntervals ? "right" : "center"
                ctx.fillText(v.first_hz == null ? String(v.start + index) : plot.mhz(v.frequencies[index]), x(index), bottom + plot.axisGap + plot.labelSize)
            }
            ctx.textAlign = "center"
            ctx.fillText(v.first_hz == null ? "Physical carrier index" : "Carrier center frequency (MHz)",
                (left + right) / 2, height - plot.axisGap)
            if (v.spans.some(span => span.mer_state === "zero_error") ||
                    plot.comparisonRuns.some(run => (run.zero_error_hz || []).length > 0)) {
                ctx.textAlign = "right"
                ctx.fillText("+∞", left - plot.axisGap, top - plot.labelSize)
            }
            function drawSeries(values, color) {
                ctx.strokeStyle = color
                ctx.beginPath()
                plot.traceCarriers(ctx, values, x, edge, y)
                ctx.stroke()
            }
            if (plot.comparing) {
                for (const run of plot.comparisonRuns) {
                    const ink = plot.comparisonColor(run)
                    drawSeries(run.mer_db, ink)
                    ctx.fillStyle = ink
                    const zeroFrequencies = new Set(run.zero_error_hz || [])
                    if (zeroFrequencies.size) {
                        for (let index = 0; index < v.count; index++) {
                            if (zeroFrequencies.has(v.frequencies[index])) {
                                ctx.fillRect(edge(index), top - plot.labelSize - plot.zeroErrorLineHeight,
                                             edge(index + 1) - edge(index), plot.zeroErrorLineHeight)
                            }
                        }
                    }
                }
                if (plot.showReference) {
                    ctx.setLineDash([plot.referenceDashPixels, plot.referenceDashPixels])
                    drawSeries(v.reference, plot.theme.muted)
                    ctx.setLineDash([])
                }
            } else {
                if (plot.showReference) drawSeries(v.reference, plot.theme.txScatteredPilot)
                drawSeries(v.points, plot.theme.accent)
            }
            if (!plot.comparing) {
                const loadingY = bits => bottom - (bits / plot.maximumLoading) * (bottom - top)
                ctx.textAlign = "left"
                ctx.fillStyle = plot.theme.txPlc
                for (let bits = 0; bits <= plot.maximumLoading; bits += plot.loadingTickStep)
                    ctx.fillText(String(bits), right + plot.axisGap, loadingY(bits) + plot.tickLabelBaselineOffset)
                ctx.strokeStyle = plot.theme.txPlc
                ctx.lineWidth = plot.loadingLineWidth
                ctx.beginPath()
                plot.traceLoading(ctx, v.spans, v.start, edge, loadingY)
                ctx.stroke()
            }
            for (const span of v.spans) {
                const begin = edge(span.first - v.start), end = edge(span.last - v.start + 1)
                if (span.mer_state === "zero_error") {
                    ctx.fillStyle = plot.theme.accent
                    ctx.fillRect(begin, top - plot.labelSize - plot.zeroErrorLineHeight, end - begin, plot.zeroErrorLineHeight)
                }
            }
            if (!plot.comparing) {
                ctx.fillStyle = plot.theme.muted
                ctx.fillRect(x(plot.selected), top, 1, bottom - top)
            }
            if (plot.missingReason) {
                ctx.textAlign = "center"
                const cx = (left + right) / 2, cy = (top + bottom) / 2
                const messageWidth = ctx.measureText(plot.missingReason).width + plot.axisGap * 2
                ctx.fillStyle = plot.theme.background
                ctx.fillRect(cx - messageWidth / 2, cy - plot.labelSize, messageWidth, plot.labelSize + plot.axisGap)
                ctx.fillStyle = plot.theme.muted
                ctx.fillText(plot.missingReason, cx, cy)
            }
        }
    }
    ChartNavigation {
        id: navigation
        anchors.fill: parent
        theme: plot.theme
        viewport: plot.viewport
        leftMargin: plot.leftInset
        rightMargin: plot.rightInset
        topMargin: plot.topInset
        bottomMargin: plot.bottomInset
        visible: !plot.comparing
        activeFocusOnTab: visible
        Accessible.name: "Receiver MER and IUC modulation loading"
        Accessible.description: "Point or use Left and Right to inspect carriers. Drag to zoom, Home for full FFT."
        onRangeRequested: (first, count) => plot.rangeRequested(first, count)
        onPointHovered: fraction => { plot.inspected = Math.round(fraction * (plot.viewport.count - 1)) }
        Keys.onLeftPressed: plot.stepCarrier(-1)
        Keys.onRightPressed: plot.stepCarrier(1)
    }
}
