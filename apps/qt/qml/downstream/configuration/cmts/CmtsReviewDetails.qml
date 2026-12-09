/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../../shared/components"

WorkbenchDialog {
    id: details
    required property var owner
    title: qsTr("CMTS configuration details")
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(800, parent.width - 32)
    height: Math.min(680, parent.height - 32)
    padding: 16
    modal: true
    focus: true
    standardButtons: Dialog.Close
    background: Rectangle { color: details.theme.panel; border.color: details.theme.line }
    function setting(label, value, key) {
        return [label, value + "  ·  " + details.owner.origin(key)];
    }
    function band(interval) {
        return details.owner.mhz(interval.start_hz) + " – " + details.owner.mhz(interval.end_hz);
    }
    contentItem: ScrollView {
        id: scroll
        clip: true
        contentWidth: availableWidth
        Loader {
            width: scroll.availableWidth
            active: details.visible
            sourceComponent: ColumnLayout {
                spacing: 18
                ReviewGroup {
                    theme: details.theme
                    heading: qsTr("Carrier allocation")
                    rows: [
                        [qsTr("FFT size"), details.owner.coordinates.fft + qsTr(" bins")],
                        [qsTr("Active carrier centers"), details.owner.mhz(details.owner.coordinates.lower_hz) + " – " + details.owner.mhz(details.owner.coordinates.upper_hz)],
                        [qsTr("Active envelope edges"), (details.owner.coordinates.band_edges_hz || []).map(hz => details.owner.mhz(hz)).join(" – ")],
                        [qsTr("Active carriers"), details.owner.coordinates.grid?.sample_count],
                        [qsTr("Static data eligible"), details.owner.mhz(details.owner.layoutResult.data_hz)],
                        [qsTr("Excluded carriers"), details.owner.layoutResult.excluded],
                        [qsTr("Additional continuous pilots"), details.owner.layoutResult.additional_pilots]
                    ]
                }
                ReviewGroup {
                    theme: details.theme
                    heading: qsTr("Configuration sources")
                    rows: [
                        details.setting(qsTr("CM MAC address"), (details.owner.design.mac_address || []).map(n => n.toString(16).padStart(2, "0")).join(":"), "mac_address"),
                        details.setting(qsTr("Profile timestamp (UTC seconds)"), details.owner.design.epoch, "epoch"),
                        details.setting(qsTr("Channel ID"), details.owner.design.channel_id, "channel_id"),
                        details.setting(qsTr("Physical carrier zero"), details.owner.mhz(details.owner.design.zero_hz), "zero_hz"),
                        details.setting(qsTr("Occupied bandwidth"), details.owner.mhz(details.owner.settings.occupied_bandwidth_hz), "occupied_bandwidth_hz"),
                        details.setting(qsTr("Carrier spacing"), Number(details.owner.settings.subcarrier_spacing) / 1000 + " kHz", "subcarrier_spacing"),
                        details.setting(qsTr("PLC reference"), details.owner.design.plc_reference === "group_center" ? qsTr("Group center") : qsTr("First carrier"), "plc_reference"),
                        [qsTr("PLC placement"), details.owner.design.plc_hz === null ? qsTr("Suggested") : qsTr("Explicit")],
                        details.setting(qsTr("Cyclic prefix"), details.owner.settings.cyclic_prefix_samples + qsTr(" samples"), "cyclic_prefix_samples"),
                        details.setting(qsTr("Roll-off"), details.owner.settings.roll_off_samples + qsTr(" samples"), "roll_off_samples"),
                        details.setting(qsTr("Interleaver depth"), details.owner.settings.time_interleaver_depth + qsTr(" branches"), "time_interleaver_depth"),
                        details.setting(qsTr("Base modulation"), details.owner.modulationName(details.owner.design.base), "base"),
                        details.setting(qsTr("Profile ID"), details.owner.design.profile_id, "profile_id")
                    ]
                }
                ReviewGroup {
                    theme: details.theme
                    heading: qsTr("Profiles on this channel")
                    rows: [details.owner.currentProfile()].concat(details.owner.design.other_profiles || [])
                        .sort((a, b) => a.profile_id - b.profile_id)
                        .map(p => [qsTr("Profile %1").arg(p.profile_id),
                            details.owner.modulationName(p.base) + "  ·  " +
                            (p.spans.length ? qsTr("Frequency spans (%1)").arg(p.spans.length) : qsTr("Uniform"))])
                }
                ReviewGroup {
                    theme: details.theme
                    heading: qsTr("Exclusion bands")
                    visible: rows.length > 0
                    rows: (details.owner.design.exclusions || []).map((span, i) => [qsTr("Band %1").arg(i + 1), details.band(span)])
                }
                Label {
                    visible: !!details.owner.design.excluded_centers_hz?.length
                    Layout.fillWidth: true
                    color: details.theme.text
                    wrapMode: Text.Wrap
                    text: qsTr("Individual excluded centers (MHz)") + "\n" + (details.owner.design.excluded_centers_hz || []).map(f => f / details.owner.hzPerMHz).join(", ")
                }
                ReviewGroup {
                    theme: details.theme
                    heading: qsTr("Modulation override bands")
                    visible: rows.length > 0
                    rows: (details.owner.design.spans || []).map(span => [span.label || qsTr("Modulation span"), details.band(span.band) + "  ·  " + details.owner.modulationName(span.modulation)])
                }
                Label {
                    Layout.fillWidth: true
                    color: details.theme.muted
                    wrapMode: Text.Wrap
                    text: qsTr("Apply accepts the channel and profile. Source, receiver and measurement readiness are checked separately.")
                }
            }
        }
    }
}
