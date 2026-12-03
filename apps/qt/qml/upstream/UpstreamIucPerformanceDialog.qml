/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/instruments"
import "../shared/presentation"

WorkbenchDialog {
    id: dialog
    required property var host
    signal instrumentRequested(string kind, var selection, var context)
    readonly property var incoming: host && host.instrumentState ? host.instrumentState : ({})
    readonly property var runResult: host && host.upstreamState ? host.upstreamState.result : null
    readonly property var envelope: coverage.value || ({})
    readonly property bool matched: directionCurrent && !!host && !!host.presentation
        && host.presentation.upstreamIdentity === envelope.session_token && !!runResult && runResult.iuc_performance_available === true
        && incoming.status === "ready" && incoming === envelope && envelope.run === runResult.run
        && !!envelope.snapshot && envelope.snapshot.kind === "iuc_performance"
    readonly property var snapshot: matched ? envelope.snapshot : ({})
    readonly property var viewport: snapshot.viewport || {start:0, count:0, total:0, points:[], spans:[], reference:[]}
    readonly property var referenceSource: snapshot.rxmer_reference || null
    readonly property bool dynamicReference: !!referenceSource && referenceSource.time_varying === true
    readonly property string referenceCaption: dynamicReference
        ? "Configured RxMER at playback symbol " + referenceSource.playback_symbol : "Configured RxMER reference"
    readonly property var fec: snapshot.fec || ({})
    readonly property var verification: snapshot.verification || ({})
    readonly property bool partial: matched && snapshot.run_status !== "Completed"
    readonly property string outcome: !matched ? "Waiting for receiver observations" : partial
        ? "Partial · " + snapshot.run_status : "Completed"
    readonly property bool directionCurrent: !host || !host.presentation || host.presentation.selectedDirection === "upstream"
    readonly property int hzPerKhz: 1000
    readonly property int outerMargin: 16
    readonly property int preferredWidth: 1140
    readonly property int preferredHeight: 720
    readonly property int gutter: 10
    readonly property int titleSize: 20
    readonly property int metricColumns: 6
    readonly property int metricSize: 19
    readonly property int noteSize: 12
    readonly property int minimumPlotHeight: 140
    property bool decoderDetails: false
    property bool showReference: false
    property bool comparing: false
    readonly property alias historyView: history
    readonly property alias carrierPlot: chart
    property PresentationOwner coverage: PresentationOwner { theme: dialog.theme }

    function adopt() {
        if (visible && incoming.snapshot && incoming.snapshot.kind === "iuc_performance"
            && incoming.status === "ready" && coverage.value !== incoming) coverage.replace(incoming)
    }
    function requestRange(first, count, full) {
        if (!matched) return
        instrumentRequested("iuc_performance", {first:first, count:count, full_fft:full},
            {query_sequence:envelope.query_sequence, session_token:envelope.session_token,
             configuration_generation:envelope.configuration_generation, run:envelope.run})
    }
    function display(value) { return value === null || value === undefined ? "N/A" : String(value) }
    function ratio(value) { return value === null || value === undefined ? "N/A" : Number(value).toPrecision(3) }
    function iterationSummary() {
        const histogram = fec.iterations_histogram || []
        return histogram.map((count, index) => count ? index + " iter × " + count : "").filter(Boolean).join("  ·  ")
    }
    component Note: Label {
        color: dialog.theme.muted
        textFormat: Text.PlainText
        font.pixelSize: dialog.noteSize
        wrapMode: Text.Wrap
    }
    component Metric: Column {
        property string caption: ""
        property string number: ""
        property color ink: dialog.theme.text
        width: (parent.width - (dialog.metricColumns - 1) * dialog.gutter) / dialog.metricColumns
        spacing: 1
        Note { text: parent.caption }
        Label { text: parent.number; color: parent.ink; font.pixelSize: dialog.metricSize; font.bold: true }
    }
    onIncomingChanged: adopt()
    onOpened: adopt()
    onClosed: { comparing = false; coverage.clear(); decoderDetails = false; showReference = false }
    onDirectionCurrentChanged: if (!directionCurrent && visible) close()
    Component.onDestruction: coverage.clear()
    title: "Upstream IUC Performance"
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent ? parent.width - outerMargin * 2 : preferredWidth)
    height: Math.min(preferredHeight, parent ? parent.height - outerMargin * 2 : preferredHeight)
    modal: true
    focus: true
    standardButtons: Dialog.Close
    closePolicy: Popup.CloseOnEscape
    OfdmaLoadingPalette { id: loadingColors; theme: dialog.theme }
    contentItem: ColumnLayout {
        spacing: dialog.gutter
        RowLayout {
            Layout.fillWidth: true
            Label {
                objectName: "iucPerformanceHeading"
                text: dialog.comparing ? "Compare IUCs" : dialog.matched ? "IUC " + dialog.snapshot.iuc + "  ·  " + dialog.snapshot.spacing_hz / dialog.hzPerKhz + " kHz" : "CMTS receiver"
                color: dialog.theme.text
                font.pixelSize: dialog.titleSize
                font.bold: true
            }
            Item { Layout.fillWidth: true }
            Label { visible: !dialog.comparing; text: dialog.outcome; color: dialog.partial ? dialog.theme.statusAttention : dialog.theme.accent; font.bold: true }
            WorkbenchActionButton {
                objectName: "iucPerformanceCompare"
                text: dialog.comparing ? "Current run" : "Compare IUCs"
                compact: true
                theme: dialog.theme
                enabled: dialog.comparing ? !!dialog.runResult : Number(dialog.host?.upstreamState?.history_count || 0) > 0
                onClicked: dialog.comparing = !dialog.comparing
            }
        }
        IucHistoryComparison {
            id: history
            visible: dialog.comparing
            active: dialog.visible && dialog.comparing && dialog.directionCurrent
            Layout.fillWidth: true
            Layout.fillHeight: true
            host: dialog.host
            theme: dialog.theme
        }
        Note {
            Layout.fillWidth: true
            visible: !dialog.comparing && dialog.matched
            text: (dialog.snapshot.upstream_channel_id == null ? "Baseband · Channel ID unavailable" : "Channel " + dialog.snapshot.upstream_channel_id)
                + "  ·  Run " + dialog.snapshot.run_id + "  ·  Session " + dialog.envelope.session_token
                + "  ·  Configuration " + dialog.envelope.configuration_generation + "  ·  Profile " + dialog.snapshot.profile_id
                + "  ·  First grant " + dialog.snapshot.first_grant_id + "  ·  Completed grants "
                + dialog.snapshot.completed_grants + " / " + dialog.snapshot.started_grants + " started"
                + "  ·  Observation " + dialog.display(dialog.snapshot.observation_duration_ns) + " ns"
        }
        Note {
            Layout.fillWidth: true
            visible: !dialog.comparing && !dialog.matched
            text: dialog.coverage.rejected ? dialog.coverage.message : dialog.incoming.reason || "Current receiver observations are unavailable."
        }
        ColumnLayout {
            visible: !dialog.comparing && dialog.matched
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: dialog.gutter
            Row {
                Layout.fillWidth: true
                spacing: dialog.gutter
                Metric { caption: "TotalCW"; number: dialog.display(dialog.fec.total_cw) }
                Metric { caption: "CleanCW"; number: dialog.display(dialog.fec.clean_cw) }
                Metric { caption: "CCW"; number: dialog.display(dialog.fec.ccw) }
                Metric { caption: "UFEC"; number: dialog.display(dialog.fec.ufec); ink: dialog.fec.ufec ? dialog.theme.statusError : dialog.theme.text }
                Metric { caption: "Post-FEC BER"; number: dialog.ratio(dialog.verification.ber) }
                Metric { caption: "Compared bits"; number: dialog.display(dialog.verification.compared_source_bits) }
            }
            Rectangle { Layout.fillWidth: true; height: 1; color: dialog.theme.line }
            RowLayout {
                Layout.fillWidth: true
                Label { text: dialog.decoderDetails ? "LDPC and source verification" : "Receiver MER (dB)"; color: dialog.theme.text; font.bold: true }
                Item { Layout.fillWidth: true }
                WorkbenchActionButton {
                    compact: true; theme: dialog.theme
                    text: "Scheduled span"; visible: !dialog.decoderDetails
                    onClicked: dialog.requestRange(0, 0, false)
                }
                WorkbenchActionButton {
                    compact: true; theme: dialog.theme
                    text: "Full FFT"; visible: !dialog.decoderDetails
                    onClicked: dialog.requestRange(0, 0, true)
                }
                WorkbenchActionButton {
                    objectName: "iucPerformanceDecoderDetails"
                    compact: true; theme: dialog.theme
                    text: dialog.decoderDetails ? "Carrier performance" : "Decoder details"
                    onClicked: dialog.decoderDetails = !dialog.decoderDetails
                }
            }
            RowLayout {
                visible: !dialog.decoderDetails
                Rectangle { width: dialog.gutter * 2; height: 3; color: dialog.theme.accent }
                Note { text: "Actual · reference-aided, equalized data and complementary cells"; color: dialog.theme.text }
                CheckBox {
                    checked: dialog.showReference
                    objectName: "iucPerformanceReference"
                    text: dialog.referenceCaption
                    enabled: dialog.viewport.reference.length > 0
                    onToggled: dialog.showReference = checked
                    palette.windowText: dialog.theme.txScatteredPilot
                }
                Note {
                    visible: !dialog.viewport.reference.length
                    text: "Unavailable"
                }
            }
            Note {
                visible: !dialog.decoderDetails && dialog.showReference && !!dialog.snapshot.rxmer_reference
                Layout.fillWidth: true
                text: {
                    const ref = dialog.snapshot.rxmer_reference
                    if (!ref) return ""
                    const provenance = "Configured reference  ·  " + ref.provenance.replace(/_/g, " ")
                        + "  ·  " + ref.policy + "  ·  Source IDs " + ref.source_ids.join(", ")
                    if (!dialog.dynamicReference) return provenance
                    const weights = ref.contributors.map(pair => pair[0] + " × " + pair[1]).join(", ")
                    return provenance + "  ·  Grant-relative symbol " + ref.playback_symbol + "  ·  Source × power weight  " + weights
                }
            }
            IucPerformancePlot {
                id: chart
                visible: !dialog.decoderDetails
                Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumHeight: dialog.minimumPlotHeight
                theme: dialog.theme
                viewport: dialog.viewport
                loadingPalette: loadingColors
                showReference: dialog.showReference
                onRangeRequested: (first, count) => dialog.requestRange(first, count, true)
            }
            Flow {
                visible: !dialog.decoderDetails
                Layout.fillWidth: true
                spacing: dialog.gutter
                Note { text: "IUC loading"; font.bold: true; color: dialog.theme.text }
                Repeater {
                    model: dialog.snapshot.legend || []
                    delegate: Row {
                        required property var modelData
                        spacing: 3
                        Rectangle { width: dialog.gutter; height: dialog.gutter; anchors.verticalCenter: parent.verticalCenter; color: chart.carrierColor(parent.modelData) }
                        Note { text: chart.loadingLabel(parent.modelData) }
                    }
                }
            }
            Note {
                visible: !dialog.decoderDetails && !!chart.selectedSpan
                objectName: "iucPerformanceInspection"
                Layout.fillWidth: true
                color: dialog.theme.text
                text: {
                    const span = chart.selectedSpan
                    if (!span) return ""
                    const reference = dialog.viewport.reference[chart.selected]
                    return "Carrier " + chart.physicalIndex + "  ·  " + chart.mhz(dialog.viewport.frequencies[chart.selected]) + " MHz"
                        + "  ·  " + chart.loadingLabel(span) + "  ·  Group " + dialog.display(span.group_index)
                        + "  ·  Pilot pattern " + dialog.display(span.pilot_pattern) + "  ·  Actual MER " + chart.measuredValue()
                        + (dialog.showReference ? "  ·  " + (dialog.dynamicReference ? dialog.referenceCaption : "Configured")
                            + " " + (reference == null ? "N/A" : reference.toFixed(2) + " dB") : "")
                        + "\nFirst-symbol role " + String(span.role_first_symbol || "unavailable").replace(/_/g, " ")
                        + "  ·  Data observations " + span.data_pairs + "  ·  Complementary observations " + span.complementary_pairs
                }
            }
            CountBarChart {
                visible: dialog.decoderDetails
                Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumHeight: dialog.minimumPlotHeight
                theme: dialog.theme
                heading: "Completed codewords by LDPC iteration count"
                chart: dialog.snapshot.iteration_chart || ({points:[]})
                categoryAxisLabel: "Iterations"
                emptyText: "No completed decoder decisions"
            }
            Note {
                visible: dialog.decoderDetails; Layout.fillWidth: true
                text: "Mean iterations " + dialog.ratio(dialog.fec.mean_iterations) + "  ·  Maximum " + dialog.display(dialog.fec.maximum_iterations)
                    + "  ·  At limit " + dialog.display(dialog.fec.at_iteration_limit) + " (limit " + dialog.display(dialog.fec.iteration_limit) + ")"
                    + "  ·  Invalid information fill " + dialog.display(dialog.fec.fill_invalid_words)
                    + "\nPre-FEC BER N/A (no independent pre-decoder comparison)  ·  Observed distribution  " + (dialog.iterationSummary() || "N/A")
            }
            Rectangle { Layout.fillWidth: true; height: 1; color: dialog.theme.line }
            Note {
                objectName: "iucPerformanceRecovery"
                Layout.fillWidth: true
                text: "Transmitted source bits " + dialog.display(dialog.snapshot.transmitted_source_bits)
                    + "  ·  Bit errors " + dialog.display(dialog.verification.bit_errors)
                    + "  ·  Unverified bits " + dialog.display(dialog.verification.unverified_source_bits)
                    + "  ·  Undetected error words " + dialog.display(dialog.fec.undetected_error_words)
                    + "  ·  " + (dialog.verification.reference_recovered ? "Source recovery verified" : "Full source recovery unverified")
            }
        }
        Item { Layout.fillHeight: true; visible: !dialog.comparing && !dialog.matched }
    }
}
