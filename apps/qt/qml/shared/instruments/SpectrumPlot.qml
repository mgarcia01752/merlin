/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../components"
import "../presentation/ReportFields.js" as ReportFields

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
    property var metadata: ({})
    component DetailRow: ConfigurationRow {
        id: field
        required property string displayValue
        theme: chart.theme
        Label {
            text: field.displayValue
            textFormat: Text.PlainText
            wrapMode: Text.Wrap
            verticalAlignment: Text.AlignVCenter
            color: chart.theme.text
        }
    }
    property bool adjustableRbw: false
    property bool rbwControlEnabled: true
    readonly property int defaultRbwHz: 30000
    readonly property int hertzPerKilohertz: 1000
    property int requestedRbwHz: defaultRbwHz
    property int requestedWindow: 0
    property var windowCatalog: ({})
    readonly property var windowNames: (windowCatalog.choices || []).map(choice => choice.label)
    readonly property var windowKeys: (windowCatalog.choices || []).map(choice => choice.value)
    readonly property real defaultKaiserBeta: windowCatalog.default_beta || 0
    property var betaOverride: null
    readonly property real requestedBeta: betaOverride === null ? defaultKaiserBeta : betaOverride
    function settings(hz, index) {
        const value = {window: windowKeys[index] || "hann", rbw_hz: hz}
        if (value.window === "kaiser") value.window_parameters = {beta: requestedBeta}
        return value
    }
    function restoreSettings(value) {
        requestedWindow = Math.max(0,windowKeys.indexOf(value.window || "hann"))
        requestedRbwHz = value.rbw_hz || defaultRbwHz
        betaOverride = value.window_parameters ? value.window_parameters.beta : null
    }
    signal rbwRequested(int hz, int windowIndex)
    property WorkbenchDialog detailsPopup: WorkbenchDialog {
        id: details
        objectName: "spectrumDetailsPopup"
        theme: chart.theme
        title: qsTr("Spectrum details")
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(760, parent ? parent.width - 32 : 760)
        height: Math.min(contentColumn.implicitHeight + header.implicitHeight + footer.implicitHeight + 40,
                         parent ? parent.height - 32 : 600)
        modal: true
        focus: true
        standardButtons: Dialog.Close
        contentItem: ScrollView {
            id: detailsScroll
            clip: true
            contentWidth: availableWidth
            ColumnLayout {
                id: contentColumn
                width: detailsScroll.availableWidth
                ConfigurationHeader { theme: chart.theme }
                ConfigurationRow {
                    theme: chart.theme
                    parameter: qsTr("Window function")
                    visible: chart.adjustableRbw
                    ComboBox {
                        objectName: "spectrumWindow"
                        model: chart.windowNames
                        currentIndex: chart.requestedWindow
                        onActivated: function(index) { chart.rbwRequested(chart.requestedRbwHz,index) }
                    }
                }
                ConfigurationRow {
                    theme: chart.theme
                    parameter: qsTr("Kaiser beta (β)")
                    visible: chart.adjustableRbw && chart.windowKeys[chart.requestedWindow] === "kaiser"
                    TextField {
                        objectName: "spectrumKaiserBeta"
                        text: String(chart.requestedBeta)
                        validator: DoubleValidator { bottom: 0; top: chart.windowCatalog.maximum_beta || 0; locale: "C"; notation: DoubleValidator.StandardNotation }
                        onEditingFinished: {
                            if (acceptableInput && Number(text) !== chart.requestedBeta) {
                                chart.betaOverride = Number(text)
                                chart.rbwRequested(chart.requestedRbwHz,chart.requestedWindow)
                            }
                            text = Qt.binding(function(){ return String(chart.requestedBeta) })
                        }
                    }
                }
                ConfigurationRow {
                    theme: chart.theme
                    parameter: qsTr("Display scale")
                    visible: chart.hasDensityScales
                    RowLayout {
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
                    }
                }
                DetailRow {
                    parameter: qsTr("Voltage reference")
                    visible: !!displayValue
                    displayValue: chart.viewport.voltage_reference || ""
                }
                DetailRow {
                    parameter: qsTr("Acquisition")
                    visible: !!displayValue && chart.metadata.fft_len === undefined
                    displayValue: chart.viewport.acquisition || ""
                }
                DetailRow {
                    parameter: qsTr("Observation")
                    visible: !!displayValue && chart.metadata.reference_plane !== displayValue
                    displayValue: chart.detailsText
                }
                Repeater {
                    model: chart.viewport.window_calibration ? [
                        ["Coherent gain", "coherent_gain", ""], ["Window power gain", "window_power_gain", ""],
                        ["Amplitude correction", "amplitude_correction_factor", ""], ["Power normalization", "power_normalization_factor", ""],
                        ["ENBW (unpadded)", "enbw_bins", "bins"], ["Effective noise bandwidth", "effective_noise_bandwidth_hz", "Hz"],
                        ["FFT bin spacing", "fft_bin_spacing_hz", "Hz"], ["Unpadded bin spacing", "unpadded_bin_spacing_hz", "Hz"]
                    ] : []
                    DetailRow {
                        required property var modelData
                        readonly property var reading: chart.viewport.window_calibration?.[modelData[1]]
                        objectName: modelData[1]
                        parameter: modelData[0]
                        displayValue: reading == null ? qsTr("Unavailable") : String(Number(reading.toPrecision(7)))
                        unit: modelData[2]
                    }
                }
                Repeater {
                    model: Object.entries(chart.metadata).filter(([key]) =>
                        !(key === "bin_spacing_hz" && chart.viewport.window_calibration?.fft_bin_spacing_hz != null))
                    DetailRow {
                        required property var modelData
                        readonly property string key: modelData[0]
                        objectName: key
                        readonly property bool frequency: key.endsWith("_hz")
                        readonly property var reading: modelData[1]
                        parameter: ReportFields.label(frequency ? key.slice(0, -3) : key)
                        unit: frequency ? "Hz" : ""
                        displayValue: frequency && typeof reading === "number" ? String(Number(reading.toPrecision(9))) : ReportFields.describe(reading)
                    }
                }
            }
        }
    }
    onVisibleChanged: if (!visible && details.visible) details.close()
    Label {
        visible: !chart.hasDensityScales && !chart.adjustableRbw && !!chart.viewport.axis_label
        text: chart.axisTitle
        color: chart.theme.muted
    }
    RowLayout {
        visible: chart.adjustableRbw || chart.viewport.rbw_hz > 0
        Label {
            visible: chart.adjustableRbw
            text: qsTr("Resolution bandwidth (RBW)")
            color: chart.theme.text
        }
        ComboBox {
            objectName: "spectrumRbw"
            visible: chart.adjustableRbw
            enabled: chart.rbwControlEnabled
            Accessible.name: qsTr("Resolution bandwidth in kilohertz")
            model: [30, 60, 120]
            displayText: qsTr("%1 kHz").arg(currentText)
            currentIndex: model.indexOf(chart.requestedRbwHz / chart.hertzPerKilohertz)
            onActivated: function(index) { chart.rbwRequested(model[index] * chart.hertzPerKilohertz, chart.requestedWindow) }
        }
        Label {
            visible: chart.viewport.rbw_hz > 0
            text: visible ? qsTr("Achieved: %1 kHz").arg(Number((chart.viewport.rbw_hz / chart.hertzPerKilohertz).toFixed(3))) : ""
            color: chart.theme.muted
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
