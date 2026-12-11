// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import "../shared/presentation/ReportFields.js" as ReportFields
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"

ScrollView {
    id: review
    required property var theme
    required property var snapshot
    required property string regionName
    required property var regionEdges
    required property var recipe
    readonly property var profile: snapshot?.profile
    readonly property var metrics: snapshot?.performance
    readonly property var plan: snapshot?.schedule?.plan
    readonly property bool compact: availableWidth < 950
    contentWidth: availableWidth
    clip: true
    OfdmaLoadingPalette { id: loadingLabels; theme: review.theme }
    function closeDetails() { details.close() }
    function mhz(value) { return value == null ? "Unavailable" : Number(value) / 1000000 + " MHz" }
    function duration(ns) {
        if (ns == null) return "Unavailable"
        if (Number(ns) >= 1000000000) return (Number(ns) / 1000000000).toFixed(3) + " s"
        return Number(ns) >= 1000000 ? (Number(ns) / 1000000).toFixed(3) + " ms" : (Number(ns) / 1000).toFixed(3) + " µs"
    }
    function rate(bps) {
        if (bps == null) return "Unavailable"
        const units = ["bit/s", "kbit/s", "Mbit/s", "Gbit/s"]
        let index = 0
        while (bps >= 1000 && index < units.length - 1) { bps /= 1000; ++index }
        return bps.toFixed(2) + " " + units[index]
    }
    component Caption: Label { Layout.fillWidth: true; color: review.theme.text; wrapMode: Text.Wrap }
    component Heading: Caption { color: review.theme.accent; font.bold: true }
    readonly property int cellInset: 5
    function samples(value) { return value == null ? "—" : value + " samples" }

    component SummaryGrid: GridLayout {
        id: summary
        required property var fields
        Layout.fillWidth: true
        columns: 2
        uniformCellWidths: true
        columnSpacing: 1
        rowSpacing: 1
        Repeater {
            model: summary.fields
            delegate: Control {
                id: field
                required property var modelData
                Layout.fillWidth: true
                Layout.minimumWidth: 0
                Layout.fillHeight: true
                padding: review.cellInset
                ToolTip.visible: fieldHelp.hovered && !!modelData[2]
                ToolTip.text: modelData[2] || ""
                ToolTip.delay: review.theme.tooltipDelayMs
                HoverHandler { id: fieldHelp; enabled: !!field.modelData[2] }
                background: Rectangle { color: review.theme.panel; border.color: review.theme.line }
                contentItem: ColumnLayout {
                    spacing: 0
                    Caption { text: field.modelData[0]; color: review.theme.muted }
                    Caption { text: String(field.modelData[1] ?? "—") }
                }
            }
        }
    }

    component AllocationRow: RowLayout {
        id: allocationRow
        required property var values
        property bool heading: false
        // Reserve less width for the numeric IUC identifier.
        readonly property var columnWeights: [1, 2, 3, 2]
        Layout.fillWidth: true
        spacing: 1
        Repeater {
            model: allocationRow.values
            Label {
                required property int index
                required property var modelData
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumWidth: 0
                Layout.preferredWidth: allocationRow.columnWeights[index]
                text: String(modelData)
                textFormat: Text.PlainText
                wrapMode: Text.Wrap
                padding: review.cellInset
                verticalAlignment: Text.AlignVCenter
                font.bold: allocationRow.heading
                color: review.theme.text
                background: Rectangle {
                    color: allocationRow.heading ? review.theme.button : review.theme.panel
                    border.color: review.theme.line
                }
            }
        }
    }
    GridLayout {
        width: review.availableWidth
        columns: review.compact ? 1 : 2
        columnSpacing: 20
        rowSpacing: 14
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            Heading { text: "Channel configuration" }
            SummaryGrid {
                fields: [
                ["Operating region", review.regionName || "—"],
                ["Encompassed bandwidth", review.mhz(review.snapshot?.bandwidth_hz)],
                ["Subcarrier spacing", review.profile?.spacing_hz == null ? "—" : (review.profile.spacing_hz / 1000) + " kHz"],
                ["Symbols per frame", review.snapshot?.symbols ?? "—"],
                ["Cyclic prefix", review.samples(review.snapshot?.prefix)],
                ["Roll-off", review.samples(review.snapshot?.rolloff)],
                ["Physical channel", review.snapshot?.channel_input || "—"],
                ["CM pre-equalization", review.snapshot?.correction_input || "—"]
            ]
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            Heading { text: "Upstream frequency plan" }
            Canvas {
                id: band
                Layout.fillWidth: true; Layout.preferredHeight: 32
                readonly property var allocation: review.profile
                readonly property var edges: review.regionEdges || allocation?.physical_edges_hz
                readonly property bool darkTheme: review.theme.dark
                onDarkThemeChanged: requestPaint()
                onAllocationChanged: requestPaint()
                onEdgesChanged: requestPaint()
                onWidthChanged: requestPaint()
                onPaint: {
                    const ctx = getContext("2d")
                    ctx.clearRect(0,0,width,height)
                    if (!edges || !allocation?.spans) return
                    ctx.fillStyle = review.theme.line; ctx.fillRect(0,0,width,height)
                    const axis = allocation.carrier_centers_hz, spacing = allocation.spacing_hz
                    for (const span of allocation.spans) {
                        if (!["eligible","unused","excluded"].includes(span.role)) continue
                        const x = (axis[span.first] - spacing / 2 - edges[0]) / (edges[1] - edges[0]) * width
                        const extent = (span.last - span.first + 1) * spacing / (edges[1] - edges[0]) * width
                        ctx.fillStyle = span.role === "eligible" ? review.theme.accent :
                                        span.role === "unused" ? review.theme.statusAttention : review.theme.statusError
                        ctx.fillRect(x,0,extent,height)
                    }
                }
            }
            Caption { text: "Teal · eligible     Amber · unused     Red · excluded" }
            SummaryGrid {
                fields: [
                    ["Operating region span", band.edges?.map(review.mhz).join(" – ") || "Unspecified"],
                    ["Active carrier centers", review.profile?.active_centers_hz?.map(review.mhz).join(" – ")],
                    ["Physical edges", review.profile?.physical_edges_hz?.map(review.mhz).join(" – ")]
                ]
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            Heading { text: "IUC allocation" }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 1
                AllocationRow {
                    heading: true
                    values: ["IUC", "Status", "Modulation", "Pilot patterns"]
                }
                Repeater {
                    model: review.metrics?.profiles || []
                    AllocationRow {
                        required property var modelData
                        values: [modelData.iuc, modelData.iuc === review.snapshot?.selected_iuc ? "Scheduled" :
                                 review.profile?.assigned_iucs?.includes(modelData.iuc) ? "Assigned" : "Advertised",
                                 modelData.loadings.map(bits => loadingLabels.modulation(bits)).join(" / ") || "—",
                                 modelData.patterns.join(", ") || "—"]
                    }
                }
                Caption { visible: !review.metrics?.profiles?.length; text: "No checked IUC profiles." }
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            Heading { text: "Estimated PHY payload throughput" }
            SummaryGrid {
                objectName: "estimatedThroughputGrid"
                fields: [
                    ["Payload rate", review.rate(review.metrics?.payload_bps),
                     "Planned meaningful bits divided by scheduled TX sample duration, including guards and the burst tail."],
                    ["Gross coded rate", review.rate(review.metrics?.coded_bps)],
                    ["Planned source bits", review.metrics?.source_bits],
                    ["Available capacity (bits)", review.plan?.capacity_bits],
                    ["LDPC codewords", review.plan?.codewords],
                    ["Scheduled duration", review.duration(review.plan?.duration_ns)]
                ].concat(review.metrics?.inter_grant_idle_ns ? [["Rate including grant gaps", review.rate(review.metrics.elapsed_bps)]] : [])
            }
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            Heading { text: "Synthetic grant timeline" }
            SummaryGrid {
                fields: [
                    ["Grants", review.plan?.grants], ["Scheduled IUC", review.snapshot?.selected_iuc],
                    ["Frames per grant", review.snapshot?.frames], ["Total frames", review.plan?.frames],
                    ["Grant duration", review.duration(review.metrics?.grant_ns)], ["Frame duration", review.duration(review.metrics?.frame_ns)]
                ].concat(review.metrics?.inter_grant_idle_ns ? [["Receiver drain between grants", review.duration(review.metrics.inter_grant_idle_ns)]] : [])
            }
            RowLayout {
                Layout.fillWidth: true
                Repeater {
                    model: review.metrics?.grant_samples ? review.metrics.timeline : []
                    Rectangle { id: group; required property var modelData
                        Layout.fillWidth: true; Layout.preferredHeight: 36
                        border.color: review.theme.line; color: review.theme.line
                        readonly property real samples: review.metrics?.grant_samples || 0
                        function atSample(sample) { return samples ? width * sample / samples : 0 }
                        Repeater {
                            model: group.samples ? group.modelData.frame_ids : []
                            Rectangle {
                                required property string modelData; required property int index
                                x: group.atSample((review.metrics?.leading || 0) + index * (review.metrics?.frame_samples || 0))
                                width: group.atSample(review.metrics?.frame_samples || 0); height: group.height
                                color: review.theme.accentSoft; border.color: review.theme.accent
                                Label { anchors.centerIn: parent; text: modelData; visible: parent.width > implicitWidth + 4; color: review.theme.text }
                            }
                        }
                        ToolTip.visible: grantHover.hovered
                        ToolTip.text: "Grant " + modelData.grant + " · starts at " + review.duration(modelData.start_ns) + " · first frame " + modelData.frame_ids[0] + " · " + review.duration(review.metrics?.grant_ns)
                        HoverHandler { id: grantHover }
                    }
                }
            }
            Caption { visible: Number(review.snapshot?.frames) > (review.metrics?.timeline?.[0]?.frame_ids?.length || 0) && !!review.metrics?.grant_samples
                text: "First " + (review.metrics?.timeline?.[0]?.frame_ids?.length ?? 0) + " frame IDs shown per grant" }
            Caption { visible: !review.metrics?.grant_samples; text: "No emitted frame interval in the checked plan" }
            Caption { visible: !!review.metrics?.grant_samples; text: "Frame IDs in transmission order · first " + (review.metrics?.timeline?.length ?? "—") + " grants shown" }
        }
        ColumnLayout {
            Layout.fillWidth: true
            Layout.alignment: Qt.AlignTop
            Heading { text: (review.snapshot?.pilot_detail?.mode === "scheduled" ? "Scheduled" : "Configured") + " minislot · IUC " + (review.snapshot?.viewed_iuc ?? "—") }
            PilotMinislotChart { id: resourceCells; onInspected: index => selectedIndex = index; theme: review.theme; grid: review.snapshot?.pilot_detail || null; Layout.fillWidth: true; Layout.preferredHeight: 165 }
            Caption { text: resourceCells.selectedCell ? qsTr("Carrier %1 · symbol %2 · %3").arg(resourceCells.selectedCell.physical_carrier).arg(resourceCells.selectedCell.frame_symbol).arg(resourceCells.selectedCell.detail.role.replace(/_/g," ")) : "Select a cell to inspect its role before CM pre-equalization." }
        }
        WorkbenchActionButton { objectName: "wizardDetails"; theme: review.theme; text: "Advanced details"; onClicked: details.openChecked() }
        Caption { text: "Checked candidate ready to apply"; color: review.theme.accent }
    }
    WorkbenchDialog {
        id: details; objectName: "wizardDetailsDialog"; theme: review.theme; title: "Advanced details"
        parent: Overlay.overlay; anchors.centerIn: parent; modal: true; width: Math.min(700,parent.width-32)
        standardButtons: Dialog.Close
        height: Math.min(560,parent.height-40)
        contentItem: ColumnLayout {
            ComboBox {
                id: category; Layout.fillWidth: true
                Accessible.name: "Engineering details"
                model: ["Identity and validation", "Frequency allocation", "Profiles and scheduling", "Inputs and receiver"]
            }
            ScrollView {
                Layout.fillWidth: true; Layout.fillHeight: true
                contentWidth: availableWidth; clip: true
                TextArea {
                    readOnly: true; selectByMouse: true; wrapMode: TextEdit.WrapAnywhere
                    color: review.theme.text; textFormat: TextEdit.PlainText
                    text: details.visible ? details.describe(category.currentIndex) : ""
                }
            }
        }
        function describe(index) {
            const s = review.snapshot, p = review.profile, m = review.metrics, r = review.recipe
            if (!s || !p || !m || !r) return "No checked candidate."
            const pretty = ReportFields.describe

            switch (index) {
            case 0:
                return ["Native admission passed", "Source: " + r.format + " · schema " + r.schema_version,
                    "Template: " + s.template, "Original Basic SHA-256: " + s.origin_sha256,
                    "Generated: " + m.details.format + " · schema " + m.details.version,
                    "Preset: " + m.details.preset].join("\n\n")
            case 1:
                return ["FFT: " + p.fft_bins + " bins · carrier zero " + p.origin_hz + " Hz",
                    "Requested center bounds (upper exclusive): " + p.requested_centers_hz.join(" – ") + " Hz",
                    "Active centers: " + p.active_centers_hz.join(" – ") + " Hz",
                    "Physical edges: " + p.physical_edges_hz.join(" – ") + " Hz",
                    "Carrier roles (inclusive):\n" + (p.spans || []).map(span => span.role + " · bins " + span.first + "–" + span.last).join("\n"),
                    "Excluded bands: " + pretty(r.channel.excluded_bands || []),
                    "Unused bands: " + pretty(r.channel.unused_bands || [])].join("\n\n")
            case 2:
                return ["Advertised IUCs: " + p.advertised_iucs.join(", "), "Assigned: " + p.assigned_iucs.join(", "),
                    "Scheduled: " + s.selected_iuc, "Grant " + s.grant_id + " · first frame " + s.first_frame + " · epoch sample " + s.epoch_sample,
                    "TX samples: " + m.tx_samples + " · receiver support: " + m.rx_samples,
                    "Eligible minislots: " + p.eligible_minislots, "Loading and pilots: " + pretty(r.iuc_profiles),
                    "Execution settings: " + pretty(s.options)].join("\n\n")
            default:
                return [s.channel_input, s.correction_input,
                    "UCD: Generated from the validated Basic recipe",
                    "CMTS RxMER: " + (m.details.rxmer ? "Configured" : "No configured impairment"),
                    "CM Pre-Eq updates: " + (m.details.pre_eq_updates ? "Configured" : "None"),
                    "Retained measurement files: " + (s.measurement_inventory?.length ? pretty(s.measurement_inventory) : "None"),
                    "Receiver: " + pretty(m.details.receiver),
                    "Observation policy: " + pretty(s.receiver_observations)].join("\n\n")
            }
        }
    }
}
