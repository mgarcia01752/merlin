// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../presentation"

ColumnLayout {
    id: controls
    objectName: "loadingOverlayControls"
    required property var theme
    required property string heading
    required property string prefix
    property var inventory: null
    property bool imported: false
    readonly property bool showOriginal: original.checked
    readonly property bool showDesigned: designed.checked
    readonly property var profiles: inventory?.profiles || []
    readonly property var preferences: preferenceOwner.value || ({})
    PresentationOwner { id: preferenceOwner; theme: controls.theme; initialValue: ({}) }
    function selected(id) {
        return preferences[id] ?? (id === inventory?.selected)
    }
    function toggle(id, enabled) {
        const next = Object.assign({}, preferences)
        next[id] = enabled
        preferenceOwner.replace(next)
    }
    function traceColor(id) {
        const palette = theme.dark ? ["#ffd166","#7cb7ff","#c998ff","#ff80bb","#94d566"] : ["#895700","#2563b9","#8544bb","#b82c68","#387620"]
        return palette[id % palette.length]
    }
    spacing: 0
    RowLayout {
        CheckBox { id: original; text: controls.imported ? "Original RxMER" : "Baseline"; checked: true }
        CheckBox { id: designed; text: "Designed RxMER"; checked: true }
    }
    Label {
        Layout.fillWidth: true; elide: Text.ElideRight; color: controls.theme.muted
        text: controls.profiles.length ? controls.heading : controls.inventory?.diagnostic || "Configure the CMTS to enable modulation overlays."
        wrapMode: Text.WordWrap
    }
    ListView {
        id: selector
        visible: count > 0; Layout.fillWidth: true
        Layout.preferredHeight: visible ? original.implicitHeight + (contentWidth > width ? bar.implicitHeight : 0) : 0
        orientation: ListView.Horizontal; clip: true; model: controls.profiles
        ScrollBar.horizontal: ScrollBar { id: bar; policy: selector.contentWidth > selector.width ? ScrollBar.AlwaysOn : ScrollBar.AlwaysOff }
        delegate: CheckBox {
            required property var modelData
            objectName: "loadingOverlayCheck" + modelData.id
            text: controls.prefix + " " + modelData.id
            palette.windowText: controls.traceColor(modelData.id)
            palette.buttonText: controls.traceColor(modelData.id)
            checked: controls.selected(modelData.id)
            onClicked: controls.toggle(modelData.id, checked)
        }
    }
}
