/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import "../components"

// The parent owns and admits the original DTO. Rust supplies normalized
// coordinates and all physical/reference metadata. No point array is copied.
Canvas {
    id: plot
    required property var theme
    required property var observation
    property string xCoordinate: "x"
    property string yCoordinate: "y"
    property bool receivedSamples: false
    property bool roleMarkers: true
    // Optional native series labels affect color only; default DS palette is unchanged.
    property var seriesColors: ({})
    property bool drawAxes: true
    property bool showAxesWithoutData: true
    property real plotInset: 20
    property int axisFontPixels: 12
    property real horizontalLabelInset: 0
    property real verticalLabelOffset: 0
    // Display-only navigation policy; these bounds do not constrain I/Q values.
    readonly property real minimumMagnification: 1
    readonly property real maximumMagnification: 16
    readonly property real zoomFactor: 2
    property real magnification: minimumMagnification
    property real panX: 0
    property real panY: 0
    property bool clipToPlot: false
    readonly property bool drawingClipped: clipToPlot || magnification !== minimumMagnification || panX !== 0 || panY !== 0
    readonly property real receivedPointRadius: 0.85
    readonly property real controlPointRadius: 3.5
    readonly property real fillerPointRadius: 3
    readonly property real squarePointHalfWidth: 2
    readonly property real axisLineWidth: 1
    readonly property real axisLabelOffset: 6
    readonly property real centerFraction: 0.5
    readonly property real plotEdge: Math.max(0, Math.min(width, height) - usableInset * 2)
    readonly property real plotLeft: (width - plotEdge) * centerFraction
    readonly property real plotTop: (height - plotEdge) * centerFraction
    readonly property var points: observation.points || []
    property int paintedPointCount: 0
    property int paintedDecisionSegments: 0
    readonly property var decisionGrids: observation.decision_grids || []
    property int gridIndex: 0
    readonly property real gridOpacity: theme.dark ? 0.33 : 0.36

    ComboBox {
        id: gridSelector
        objectName: "qamGridReference"
        visible: plot.analyzer && plot.decisionGrids.length > 1
        anchors.left: parent.left
        anchors.top: parent.top
        model: plot.decisionGrids
        textRole: "label"
        currentIndex: plot.gridIndex
        displayText: qsTr("Grid: %1").arg(currentText)
        Accessible.name: qsTr("Nominal decision grid reference")
        onActivated: index => plot.gridIndex = index
        z: 1
    }

    // Stage thumbnails and the reference overlay remain passive.
    property bool analyzer: false
    property bool gesturesEnabled: analyzer && points.length > 0
    property bool resetOnNewObservation: analyzer
    property bool showFitButton: analyzer
    property alias pointerName: pointer.objectName
    signal pointInspected(real x, real y)
    readonly property int tickIntervals: 4
    readonly property real tickGutter: 34
    readonly property real usableInset: analyzer ? Math.max(plotInset, tickGutter) : plotInset

    MouseArea {
        id: pointer
        anchors.fill: parent
        enabled: plot.gesturesEnabled
        preventStealing: true
        property point pressPixel
        property point previousPixel
        property bool dragging: false
        onPressed: function(mouse) {
            if (!plot.containsPlotPosition(mouse.x, mouse.y)) {
                mouse.accepted = false
                return
            }
            pressPixel = Qt.point(mouse.x, mouse.y)
            previousPixel = pressPixel
            dragging = false
        }
        onPositionChanged: function(mouse) {
            if (!pressed) return
            if (!dragging && Math.hypot(mouse.x - pressPixel.x, mouse.y - pressPixel.y) < Qt.styleHints.startDragDistance) return
            dragging = true
            plot.pan(mouse.x - previousPixel.x, mouse.y - previousPixel.y)
            previousPixel = Qt.point(mouse.x, mouse.y)
        }
        onReleased: function(mouse) {
            if (dragging) {
                plot.pan(mouse.x - previousPixel.x, mouse.y - previousPixel.y)
            } else {
                plot.pointInspected(mouse.x, mouse.y)
            }
        }
        onWheel: function(wheel) {
            const delta = wheel.angleDelta.y || wheel.pixelDelta.y
            wheel.accepted = delta !== 0 && plot.zoomAt(wheel.x, wheel.y, delta > 0 ? plot.zoomFactor : 1 / plot.zoomFactor)
        }
    }

    WorkbenchActionButton {
        visible: plot.showFitButton
        enabled: plot.gesturesEnabled
        anchors.right: parent.right
        anchors.top: parent.top
        theme: plot.theme
        text: qsTr("Reset Zoom")
        onClicked: plot.resetView()
    }

    /** Anchor a wheel step in the square viewport, excluding gutters. */
    function zoomAt(x, y, factor) {
        if (plotEdge <= 0 || !containsPlotPosition(x, y)) return false
        return zoom(factor, (x - plotLeft) / plotEdge, (y - plotTop) / plotEdge)
    }

    /** Return the unchanged downstream role palette; no role is inferred. */
    function roleColor(role) {
        if (role === "data") {
            return theme.qamData;
        }
        if (role === "ncp") {
            return theme.qamNcp;
        }
        if (role === "filler") {
            return theme.qamFiller;
        }
        if (role === "plc") {
            return theme.accent;
        }
        return theme.qamUnknown;
    }

    /** Map only backend-normalized coordinates into the current square pixels. */
    function pointPosition(point) {
        return screenPosition(point[xCoordinate], point[yCoordinate])
    }

    /** Project samples, boundaries and axes through one isotropic transform. */
    function screenPosition(x, y) {
        return Qt.point(plotLeft + ((x - centerFraction) * magnification + centerFraction + panX) * plotEdge,
                        plotTop + ((y - centerFraction) * magnification + centerFraction + panY) * plotEdge)
    }

    /** Draw finite segments in one clipped stroke behind the observations. */
    function drawDecisionGrid(context) {
        const segments = decisionGrids[gridIndex]?.segments || []
        if (segments.length === 0 || plotEdge <= 0) return
        context.save()
        context.beginPath()
        context.rect(plotLeft, plotTop, plotEdge, plotEdge)
        context.clip()
        context.beginPath()
        for (const segment of segments) {
            const a = screenPosition(segment[0], segment[1])
            const b = screenPosition(segment[2], segment[3])
            context.moveTo(a.x, a.y)
            context.lineTo(b.x, b.y)
        }
        context.strokeStyle = theme.muted
        context.globalAlpha = gridOpacity
        context.lineWidth = axisLineWidth
        context.stroke()
        context.restore()
        paintedDecisionSegments = segments.length
    }

    /** Test only the drawing rectangle, independent of physical signal units. */
    function containsPlotPosition(x, y) {
        return x >= plotLeft && x <= plotLeft + plotEdge && y >= plotTop && y <= plotTop + plotEdge;
    }

    /** Constrain display translation to the enlarged normalized screen rectangle. */
    function boundedPan(value, zoom, previous) {
        const extent = (zoom - minimumMagnification) * centerFraction;
        return Math.max(Math.min(-extent, previous), Math.min(Math.max(extent, previous), value));
    }

    /** Zoom already-normalized screen positions around a supplied plot fraction. */
    function zoom(factor, anchorX, anchorY) {
        if (!Number.isFinite(factor) || factor <= 0) {
            return false;
        }
        const horizontal = anchorX === undefined ? centerFraction : anchorX;
        const vertical = anchorY === undefined ? centerFraction : anchorY;
        if (!Number.isFinite(horizontal) || !Number.isFinite(vertical)) {
            return false;
        }
        const next = Math.max(minimumMagnification, Math.min(maximumMagnification, magnification * factor));
        if (next === minimumMagnification) {
            resetView()
            return true
        }
        const ratio = next / magnification;
        const x = (Math.max(0, Math.min(1, horizontal)) - centerFraction) * (1 - ratio) + panX * ratio;
        const y = (Math.max(0, Math.min(1, vertical)) - centerFraction) * (1 - ratio) + panY * ratio;
        const overlapLimit = (next + 1) * centerFraction;
        if (Math.abs(x) >= overlapLimit || Math.abs(y) >= overlapLimit) return false;
        magnification = next;
        panX = x;
        panY = y;
        return true;
    }

    /** Move the display by pixels without changing original point coordinates. */
    function pan(horizontalPixels, verticalPixels) {
        if (!Number.isFinite(horizontalPixels) || !Number.isFinite(verticalPixels) || plotEdge <= 0) {
            return false;
        }
        panX = boundedPan(panX + horizontalPixels / plotEdge, magnification, panX);
        panY = boundedPan(panY + verticalPixels / plotEdge, magnification, panY);
        return true;
    }

    /** Restore the exact original default display transform. */
    function resetView() {
        magnification = minimumMagnification;
        panX = 0;
        panY = 0;
    }

    /** Use standard 1/2/5 tick intervals anchored on the physical origin. */
    function tickStep(extent) {
        const target = extent * 2 / (magnification * tickIntervals)
        const decade = Math.pow(10, Math.floor(Math.log10(target)))
        const leading = target / decade
        return (leading >= 5 ? 5 : leading >= 2 ? 2 : 1) * decade
    }

    /** Physical tick coordinates for one axis, in ascending value order. */
    function axisTicks(extent, vertical) {
        const step = tickStep(extent)
        const radius = extent / magnification
        const center = (vertical ? panY : -panX) * radius / centerFraction
        const ticks = []
        for (let index = Math.ceil((center - radius) / step); index <= Math.floor((center + radius) / step); ++index)
            ticks.push(index === 0 ? 0 : index * step)
        return ticks
    }

    /** Place each I/Q tick at its actual physical coordinate. */
    function drawTicks(context) {
        const extent = observation.extent
        context.strokeStyle = theme.line
        context.strokeRect(plotLeft, plotTop, plotEdge, plotEdge)
        context.fillStyle = theme.muted
        context.font = axisFontPixels + "px sans-serif"
        if (Number.isFinite(extent) && extent > 0) {
            context.textAlign = "center"
            for (const i of axisTicks(extent, false)) {
                const p = screenPosition(centerFraction + i / extent * centerFraction, centerFraction)
                context.fillText(Number(i.toPrecision(4)).toString(), p.x, plotTop + plotEdge + axisFontPixels + 2)
            }
            context.textAlign = "right"
            for (const q of axisTicks(extent, true)) {
                const p = screenPosition(centerFraction, centerFraction - q / extent * centerFraction)
                context.fillText(Number(q.toPrecision(4)).toString(), plotLeft - axisLabelOffset, p.y + axisFontPixels / 3)
            }
        }
        context.textAlign = "center"
        context.fillText("I", width / 2, plotTop + plotEdge + axisFontPixels * 2 + 4)
        context.fillText("Q", plotLeft, plotTop - axisLabelOffset)
    }

    onAvailableChanged: if (available)
        requestPaint()
    onVisibleChanged: if (visible)
        requestPaint()
    onObservationChanged: {
        if (resetOnNewObservation) resetView()
        requestPaint()
    }
    onDecisionGridsChanged: { gridIndex = 0; requestPaint() }
    onGridIndexChanged: requestPaint()
    onXCoordinateChanged: requestPaint()
    onYCoordinateChanged: requestPaint()
    onReceivedSamplesChanged: requestPaint()
    onRoleMarkersChanged: requestPaint()
    onSeriesColorsChanged: requestPaint()
    onShowAxesWithoutDataChanged: requestPaint()
    onUsableInsetChanged: requestPaint()
    onDrawAxesChanged: requestPaint()
    onAxisFontPixelsChanged: requestPaint()
    onHorizontalLabelInsetChanged: requestPaint()
    onVerticalLabelOffsetChanged: requestPaint()
    onMagnificationChanged: requestPaint()
    onPanXChanged: requestPaint()
    onPanYChanged: requestPaint()
    onClipToPlotChanged: requestPaint()
    onWidthChanged: requestPaint()
    onHeightChanged: requestPaint()
    Connections {
        target: plot.theme
        function onDarkChanged() {
            plot.requestPaint();
        }
    }
    onPaint: {
        const context = getContext("2d");
        context.reset();
        paintedPointCount = 0;
        paintedDecisionSegments = 0;
        if (!showAxesWithoutData && !observation.available) {
            return;
        }
        drawDecisionGrid(context);
        if (drawingClipped) {
            context.save();
            context.beginPath();
            context.rect(plotLeft, plotTop, plotEdge, plotEdge);
            context.clip();
        }
        context.strokeStyle = theme.line;
        context.lineWidth = axisLineWidth;
        const centerX = plotLeft + plotEdge * (centerFraction + panX);
        const centerY = plotTop + plotEdge * (centerFraction + panY);
        if (drawAxes) {
            context.beginPath();
            context.moveTo(plotLeft, centerY);
            context.lineTo(plotLeft + plotEdge, centerY);
            context.moveTo(centerX, plotTop);
            context.lineTo(centerX, plotTop + plotEdge);
            context.stroke();
            if (!analyzer) {
                context.fillStyle = theme.muted;
                context.font = axisFontPixels + "px sans-serif";
                context.fillText("I", plotLeft + plotEdge - horizontalLabelInset, centerY - axisLabelOffset);
                context.fillText("Q", centerX + axisLabelOffset, plotTop + verticalLabelOffset);
            }
        }
        // Preserve downstream NCP visibility by painting its markers last.
        for (const controlPass of roleMarkers ? [false, true] : [false]) {
            for (const point of points) {
                if (roleMarkers && (point.role === "ncp") !== controlPass) {
                    continue;
                }
                const position = pointPosition(point);
                context.fillStyle = seriesColors[point.series] || (roleMarkers ? roleColor(point.role) : theme.accent);
                if (receivedSamples) {
                    context.beginPath();
                    context.arc(position.x, position.y, receivedPointRadius, 0, 2 * Math.PI);
                    context.fill();
                } else if (point.role === "ncp") {
                    context.beginPath();
                    context.arc(position.x, position.y, controlPointRadius, 0, 2 * Math.PI);
                    context.fill();
                } else if (point.role === "filler") {
                    context.beginPath();
                    context.moveTo(position.x, position.y - fillerPointRadius);
                    context.lineTo(position.x + fillerPointRadius, position.y);
                    context.lineTo(position.x, position.y + fillerPointRadius);
                    context.lineTo(position.x - fillerPointRadius, position.y);
                    context.closePath();
                    context.fill();
                } else {
                    context.fillRect(position.x - squarePointHalfWidth, position.y - squarePointHalfWidth, squarePointHalfWidth * 2, squarePointHalfWidth * 2);
                }
                paintedPointCount += 1;
            }
        }
        if (drawingClipped) {
            context.restore();
        }
        if (analyzer && plotEdge > 0) drawTicks(context);
    }
}
