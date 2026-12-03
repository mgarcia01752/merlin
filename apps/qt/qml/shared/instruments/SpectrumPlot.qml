/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"

ColumnLayout {
    id: chart
    required property var theme
    property var viewport: ({points: [], x_ticks: [], y_ticks: []})
    // Preserve compact downstream ticks; upstream linear PSD and signed response
    // labels need more horizontal room without changing any original values.
    readonly property real verticalTitleWidth: 24
    readonly property real compactValueAxisWidth: 60
    readonly property real extendedValueAxisWidth: 104
    property real valueAxisWidth: compactValueAxisWidth
    property int selectedIndex: 0
    property bool zoomEnabled: false
    property string detailsText: ""
    property bool showDetails: true
    signal viewportRequested(int start, int count)
    readonly property var selectedPoint: viewport.points.length > 0 ? viewport.points[Math.max(0, Math.min(selectedIndex, viewport.points.length - 1))] : null
    readonly property real selectedFraction: selectedPoint ? selectedPoint.x : 0.5
    readonly property bool hasDensityScales: !!viewport.linear_y_ticks
    property bool linearScale: false
    readonly property bool showLinear: hasDensityScales && linearScale
    readonly property string axisTitle: showLinear ? viewport.linear_axis_label : viewport.axis_label || "Normalized power spectral density"
    readonly property string selectedReadout: selectedPoint ? (showLinear ? selectedPoint.linear_readout : selectedPoint.readout) || "" : ""
    function yValue(point) { return showLinear ? point.linear_y : point.y }
    function minimumValue(point) { return showLinear ? point.linear_minimum_y : point.minimum_y }
    onShowLinearChanged: plot.requestPaint()
    onViewportChanged: { selectedIndex = Math.max(0, Math.min(selectedIndex, viewport.points.length - 1)); plot.requestPaint() }
    onSelectedIndexChanged: plot.requestPaint()
    spacing: 6
    ButtonGroup { id: scaleGroup }
    RowLayout {
        Layout.fillWidth: true
        RadioButton {
            objectName: "spectrumDbmvScale"
            visible: chart.hasDensityScales
            text: qsTr("dBmV")
            ButtonGroup.group: scaleGroup
            checked: !chart.linearScale
            onClicked: chart.linearScale = false
        }
        RadioButton {
            objectName: "spectrumLinearScale"
            visible: chart.hasDensityScales
            text: qsTr("Linear")
            ButtonGroup.group: scaleGroup
            checked: chart.linearScale
            onClicked: chart.linearScale = true
        }
        Label {
            objectName: "spectrumValueAxis"
            Layout.fillWidth: true
            wrapMode: Text.WordWrap
            color: chart.theme.muted
            text: chart.hasDensityScales ? [chart.viewport.voltage_reference, chart.viewport.acquisition].filter(Boolean).join(" · ") : chart.axisTitle
        }
    }
    Rectangle {
        Layout.fillWidth: true; Layout.fillHeight: true
        color: theme.background; border.color: theme.line; radius: 4
        Canvas {
            id: plot
            objectName: "saCanvas"
            anchors.fill: parent
            readonly property real leftMargin: (chart.showLinear ? Math.max(chart.valueAxisWidth, chart.extendedValueAxisWidth) : chart.valueAxisWidth) + (chart.hasDensityScales ? chart.verticalTitleWidth : 0)
            readonly property real rightMargin: 20
            readonly property real topMargin: 20
            readonly property real bottomMargin: 40
            focus: true
            Accessible.role: Accessible.Graphic
            Accessible.name: chart.axisTitle
            Accessible.description: chart.selectedPoint ? chart.selectedReadout : "Generate or select a sample snapshot to display its spectrum."
            Keys.onLeftPressed: chart.selectedIndex = Math.max(0, chart.selectedIndex - 1)
            Keys.onRightPressed: chart.selectedIndex = Math.min(chart.viewport.points.length - 1, chart.selectedIndex + 1)
            onWidthChanged: requestPaint()
            onHeightChanged: requestPaint()
            Connections { target: chart.theme; function onDarkChanged() { plot.requestPaint() } }
            onPaint: {
                const ctx = getContext("2d")
                ctx.reset()
                const width = plot.width - leftMargin - rightMargin
                const height = plot.height - topMargin - bottomMargin
                if (width <= 0 || height <= 0) { return }
                ctx.font = "12px sans-serif"
                ctx.lineWidth = 1
                ctx.strokeStyle = chart.theme.line
                ctx.fillStyle = chart.theme.muted
                if (chart.hasDensityScales) {
                    ctx.save()
                    ctx.translate(chart.verticalTitleWidth / 2, topMargin + height / 2)
                    ctx.rotate(-Math.PI / 2)
                    ctx.textAlign = "center"
                    ctx.fillText(chart.axisTitle, 0, 0)
                    ctx.restore()
                }
                for (const tick of (chart.showLinear ? chart.viewport.linear_y_ticks : chart.viewport.y_ticks)) {
                    const y = topMargin + tick.y * height
                    ctx.beginPath(); ctx.moveTo(leftMargin, y); ctx.lineTo(leftMargin + width, y); ctx.stroke()
                    ctx.textAlign = "right"; ctx.fillText(tick.label, leftMargin - 9, y + 4)
                }
                for (const tick of chart.viewport.x_ticks) {
                    const x = leftMargin + tick.x * width
                    ctx.beginPath(); ctx.moveTo(x, topMargin); ctx.lineTo(x, topMargin + height); ctx.stroke()
                    ctx.textAlign = tick.x === 0 ? "left" : tick.x === 1 ? "right" : "center"
                    ctx.fillText(tick.label, x, topMargin + height + 22)
                }
                ctx.save()
                ctx.beginPath(); ctx.rect(leftMargin, topMargin, width, height); ctx.clip()
                for (const band of chart.viewport.bands || []) {
                    const left = leftMargin + band.first * width
                    const right = leftMargin + band.last * width
                    ctx.fillStyle = Qt.rgba(0.95, 0.74, 0.25, chart.theme.dark ? 0.18 : 0.13)
                    ctx.fillRect(left, topMargin, Math.max(1, right - left), height)
                    ctx.strokeStyle = chart.theme.statusAttention
                    ctx.beginPath(); ctx.moveTo(left, topMargin); ctx.lineTo(left, topMargin + height)
                    ctx.moveTo(right, topMargin); ctx.lineTo(right, topMargin + height); ctx.stroke()
                    ctx.fillStyle = chart.theme.statusAttention; ctx.textAlign = "left"
                    ctx.fillText(band.label, Math.min(left + 4, leftMargin + width - 28), topMargin + 14)
                }
                ctx.strokeStyle = chart.theme.accent
                ctx.globalAlpha = 0.3
                ctx.beginPath()
                for (const point of chart.viewport.points) {
                    if (chart.yValue(point) === null || chart.minimumValue(point) === null) { continue }
                    const x = leftMargin + point.x * width
                    ctx.moveTo(x, topMargin + chart.yValue(point) * height)
                    ctx.lineTo(x, topMargin + chart.minimumValue(point) * height)
                }
                ctx.stroke()
                ctx.globalAlpha = 1
                ctx.lineWidth = 1.2
                ctx.beginPath()
                let drawing = false
                for (let index = 0; index < chart.viewport.points.length; ++index) {
                    const point = chart.viewport.points[index]
                    if (chart.yValue(point) === null) { drawing = false; continue }
                    const x = leftMargin + point.x * width
                    const y = topMargin + chart.yValue(point) * height
                    if (!drawing || point.gap) { ctx.moveTo(x, y) } else { ctx.lineTo(x, y) }
                    drawing = true
                }
                ctx.stroke()
                if (chart.selectedPoint && chart.yValue(chart.selectedPoint) !== null) {
                    const x = leftMargin + chart.selectedPoint.x * width
                    const y = topMargin + chart.yValue(chart.selectedPoint) * height
                    ctx.strokeStyle = chart.theme.muted; ctx.lineWidth = 1
                    ctx.beginPath(); ctx.moveTo(x, topMargin); ctx.lineTo(x, topMargin + height); ctx.stroke()
                    ctx.fillStyle = chart.theme.accent
                    ctx.beginPath(); ctx.arc(x, y, 3, 0, Math.PI * 2); ctx.fill()
                }
                ctx.restore()
            }
            ChartNavigation {
                anchors.fill: parent
                theme: chart.theme; viewport: chart.viewport; zoomEnabled: chart.zoomEnabled
                leftMargin: plot.leftMargin; rightMargin: plot.rightMargin
                topMargin: plot.topMargin; bottomMargin: plot.bottomMargin
                onRangeRequested: function(start, count) { chart.viewportRequested(start, count) }
                onPointHovered: function(fraction) {
                    chart.selectedIndex = Math.round(fraction * Math.max(0, chart.viewport.points.length - 1))
                }
                Keys.onLeftPressed: chart.selectedIndex = Math.max(0, chart.selectedIndex - 1)
                Keys.onRightPressed: chart.selectedIndex = Math.min(chart.viewport.points.length - 1, chart.selectedIndex + 1)
            }
        }
        Label {
            anchors.centerIn: parent
            width: parent.width - 80
            wrapMode: Text.WordWrap
            horizontalAlignment: Text.AlignHCenter
            visible: chart.viewport.points.length === 0
            text: chart.viewport.error || "Generate or select samples to display the spectrum"
            color: theme.muted
        }
    }
    Label {
        visible: chart.hasDensityScales && chart.selectedReadout.length > 0
        text: chart.selectedReadout
        color: chart.theme.muted
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
    }
    Label { text: chart.viewport.frequency_label || "Baseband frequency offset (MHz)"; color: theme.muted; Layout.alignment: Qt.AlignHCenter }
    Rectangle {
        objectName: "saAcquisitionDetails"
        visible: chart.showDetails && chart.detailsText.length > 0
        Layout.fillWidth: true
        implicitHeight: metadata.implicitHeight + 16
        color: chart.theme.panel
        border.color: chart.theme.line
        radius: 6
        Label {
            id: metadata
            anchors.fill: parent
            anchors.margins: 8
            text: chart.detailsText
            textFormat: Text.PlainText
            color: chart.theme.accent
            font.pixelSize: 11
            wrapMode: Text.WordWrap
        }
    }
}
