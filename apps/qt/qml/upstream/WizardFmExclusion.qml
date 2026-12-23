// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"

ColumnLayout {
    id: fm
    required property var theme
    required property var preview
    required property var spacingKhz
    readonly property bool active: toggle.checked
    property var guardHz: 0
    readonly property var plan: preview?.plan
    signal edited()
    Layout.fillWidth: true

    function reset() {
        toggle.checked = false
        guardHz = 0
        units.currentIndex = units.model.indexOf("kHz")
        guard.text = "0"
    }
    function range(hz) {
        return hz.map(value => value / 1000000).join("–") + " MHz"
    }

    CheckBox {
        id: toggle
        objectName: "wizardFmToggle"
        text: qsTr("Exclude FM broadcast band (88–108 MHz)")
        onToggled: fm.edited()
    }
    RowLayout {
        visible: fm.active
        Layout.fillWidth: true
        Label { text: qsTr("Guard per edge"); color: fm.theme.text }
        TextField {
            id: guard
            objectName: "wizardFmGuard"
            text: "0"
            Layout.fillWidth: true
            selectByMouse: true
            Accessible.name: qsTr("FM guard per edge")
            Accessible.description: qsTr("Extra protection below 88 MHz and above 108 MHz. MERLIN rounds outward to whole minislots.")
            hoverEnabled: true
            ToolTip.text: Accessible.description
            ToolTip.delay: fm.theme.tooltipDelayMs
            ToolTip.visible: hovered || (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason))
            onTextEdited: {
                fm.guardHz = units.parse(text)
                fm.edited()
            }
        }
        FrequencyUnitPicker {
            id: units
            objectName: "wizardFmUnits"
            theme: fm.theme
            parameter: qsTr("FM guard")
            initialUnit: "kHz"
            onActivated: guard.text = display(fm.guardHz)
        }
        Label {
            color: fm.theme.muted
            text: {
                if (fm.guardHz === null || !fm.spacingKhz) return ""
                const bins = fm.guardHz / (fm.spacingKhz * 1000)
                return bins === 1 ? qsTr("1 bin per edge") : qsTr("%1 bins per edge").arg(bins)
            }
        }
    }
    Label {
        Layout.fillWidth: true
        visible: fm.active && !fm.plan
        wrapMode: Text.Wrap
        color: fm.theme.text
        text: fm.preview?.error || qsTr("The guarded FM band is outside this channel.")
    }
    GridLayout {
        visible: fm.active && !!fm.plan
        Layout.fillWidth: true
        columns: width >= 760 ? 4 : 2
        columnSpacing: 16
        Label { text: qsTr("Requested band"); color: fm.theme.muted }
        Label { Layout.fillWidth: true; text: fm.plan ? fm.range(fm.plan.requested_hz) : ""; color: fm.theme.text }
        Label { text: qsTr("Excluded edges"); color: fm.theme.muted }
        Label { Layout.fillWidth: true; text: fm.plan ? fm.range(fm.plan.edges_hz) : ""; color: fm.theme.text }
        Label { text: qsTr("Excluded carriers"); color: fm.theme.muted }
        Label { Layout.fillWidth: true; text: fm.plan?.excluded_carriers ?? ""; color: fm.theme.text }
        Label { text: qsTr("Remaining minislots"); color: fm.theme.muted }
        Label { Layout.fillWidth: true; text: fm.plan?.remaining_minislots ?? ""; color: fm.theme.text }
    }
    Label {
        visible: fm.active && !!fm.plan
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: fm.theme.accent
        text: fm.plan ? qsTr("Auto FM    ·    First %1 MHz    ·    End %2 MHz (exclusive)")
            .arg(fm.plan.centers_hz[0] / 1000000).arg(fm.plan.centers_hz[1] / 1000000) : ""
    }
}
