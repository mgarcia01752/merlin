// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/instruments"
import "../shared/presentation"

ScrollView {
    id: page
    required property var owner
    readonly property var theme: owner.theme
    property alias fields: editors.data
    readonly property var report: coverage.value
    readonly property var timing: report?.timing
    readonly property bool compact: availableWidth < 780
    readonly property bool active: owner.visible && owner.page === 2
    property PresentationOwner coverage: PresentationOwner { theme: page.theme }
    objectName: "wizardSymbolTiming"
    contentWidth: availableWidth
    clip: true
    Layout.fillWidth: true
    Layout.fillHeight: true

    function refresh() {
        if (!active) {
            coverage.clear()
            return
        }
        const checked = owner.checked
        const channel = owner.recipe?.channel
        if (!channel || !checked?.bandwidth_hz) {
            coverage.clear()
            return
        }
        const input = {
            spacing_khz:channel.subcarrier_spacing_khz,
            bandwidth_hz:checked.bandwidth_hz,
            prefix:channel.cyclic_prefix_samples ?? checked.prefix,
            rolloff:channel.rolloff_samples ?? checked.rolloff,
            symbols:channel.symbols_per_frame ?? checked.symbols,
            velocity_factor:velocity.acceptableInput && velocity.text.length ? Number(velocity.text) : null
        }
        let result = owner.call("symbol_timing", "", input)
        const error = result.error || ""
        if (error) {
            // A rejected edit must never be captioned as an admitted waveform.
            input.prefix = checked.prefix
            input.rolloff = checked.rolloff
            input.symbols = checked.symbols
            result = owner.call("symbol_timing", "", input)
        }
        coverage.replace({timing:result.window ? result : null, error:error, draft:owner.dirty && !error})
    }
    function schedule() { Qt.callLater(page.refresh) }
    function reset() {
        coverage.clear()
        velocity.text = "0.82"
    }
    onActiveChanged: schedule()
    Connections {
        target: page.owner
        function onCheckedChanged() { if (page.active) page.schedule() }
    }
    Component.onCompleted: {
        coverage.reserveTextFields([velocity])
        schedule()
    }
    function distance(feet) {
        return Number.isFinite(feet) ? qsTr("%1 ft").arg(feet.toFixed(1)) : "—"
    }
    function duration(samples, us) {
        return Number.isFinite(us) ? qsTr("%1 samples · %2 µs").arg(samples).arg(Number(us.toFixed(6))) : "—"
    }

    ColumnLayout {
        width: page.availableWidth
        height: Math.max(implicitHeight, page.availableHeight)
        spacing: 8
        GridLayout {
            Layout.fillWidth: true
            columns: page.compact ? 1 : 2
            columnSpacing: 14
            uniformCellWidths: true
            ColumnLayout {
                id: editors
                Layout.fillWidth: true
                Layout.alignment: Qt.AlignTop
                spacing: 5
            }
            Pane {
                Layout.fillWidth: true
                padding: 9
                background: Rectangle { radius: 5; color: page.theme.background; border.color: page.theme.line }
                contentItem: ColumnLayout {
                    spacing: 5
                    RowLayout {
                        Label { text: qsTr("Echo protection"); font.bold: true; color: page.theme.text; Layout.fillWidth: true }
                        Label { text: qsTr("Velocity factor"); color: page.theme.muted }
                        TextField {
                            id: velocity
                            objectName: "wizardTimingVelocity"
                            Accessible.name: qsTr("Cable velocity factor")
                            Layout.preferredWidth: 84
                            enabled: page.coverage.textAdmitted
                            text: "0.82"
                            placeholderText: qsTr("Unknown")
                            selectByMouse: true
                            maximumLength: 8
                            validator: DoubleValidator { bottom: 0; top: 1; decimals: 6; notation: DoubleValidator.StandardNotation; locale: "C" }
                            onTextEdited: page.schedule()
                        }
                    }
                    GridLayout {
                        columns: 3
                        Layout.fillWidth: true
                        uniformCellWidths: true
                        rowSpacing: 2
                        Repeater {
                            model: [qsTr("Flat guard"), qsTr("Extra cable path"), qsTr("Reflector distance")]
                            Label { required property string modelData; Layout.fillWidth: true; text: modelData; color: page.theme.muted }
                        }
                        Label {
                            objectName: "wizardTimingGuard"
                            text: Number.isFinite(page.timing?.guard_us) ? qsTr("%1 µs").arg(page.timing.guard_us) : "—"
                            color: page.theme.accent; font.bold: true; font.pixelSize: 16
                        }
                        Label { text: page.distance(page.timing?.extra_path_ft); color: page.theme.text; font.bold: true; font.pixelSize: 16 }
                        Label {
                            objectName: "wizardTimingReflector"
                            text: page.distance(page.timing?.reflector_ft)
                            color: page.theme.statusAttention; font.bold: true; font.pixelSize: 16
                        }
                    }
                    Label {
                        Layout.fillWidth: true
                        wrapMode: Text.WordWrap
                        text: !Number.isFinite(page.timing?.reflector_ft)
                            ? qsTr("Enter a velocity factor above 0 and at most 1 to estimate distance.")
                            : qsTr("A reflection travels out and back. Estimates assume uniform cable and zero timing margin.")
                        color: page.theme.muted
                        font.pixelSize: 11
                    }
                }
            }
        }
        Label {
            objectName: "wizardTimingNotice"
            Layout.fillWidth: true
            visible: !!text
            text: page.coverage.message || page.report?.error || ""
            color: page.theme.statusAttention
            wrapMode: Text.Wrap
        }
        Grid {
            id: summary
            Layout.fillWidth: true
            columns: page.compact ? 2 : 4
            columnSpacing: 12
            rowSpacing: 6
            Repeater {
                model: [
                    [qsTr("Cyclic prefix"),page.timing?.prefix_samples,page.timing?.window.prefix_us],
                    [qsTr("Roll-off"),page.timing?.roll_samples,page.timing?.window.roll_us],
                    [qsTr("Useful FFT"),page.timing?.fft_samples,page.timing?.window.fft_us],
                    [qsTr("Symbol period"),page.timing?.symbol_samples,page.timing?.window.symbol_us]
                ]
                Column {
                    id: metric
                    required property var modelData
                    required property int index
                    width: Math.floor((page.availableWidth - (summary.columns - 1) * summary.columnSpacing) / summary.columns)
                    spacing: 2
                    Label { text: metric.modelData[0]; color: page.theme.muted }
                    Label {
                        objectName: "wizardTimingMetric" + metric.index
                        width: metric.width
                        text: page.duration(metric.modelData[1],metric.modelData[2])
                        font.bold: true
                        color: page.theme.text
                        wrapMode: Text.WordWrap
                    }
                }
            }
        }
        SymbolTimingCharts {
            visible: !!page.timing
            theme: page.theme
            timing: page.timing || ({})
            wizardView: true
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.minimumHeight: 280
            spacing: 5
            overviewTitle: page.report?.draft ? qsTr("Draft · Two OFDMA symbols") : qsTr("Checked · Two OFDMA symbols")
            detailTitle: qsTr("Flat guard = prefix − roll-off    ·    %1").arg(page.duration(page.timing?.guard_samples, page.timing?.guard_us))
        }
    }
}
