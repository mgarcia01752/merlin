// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"

// Edit original Basic intervals. The native builder resolves physical minislots and validates overlaps.
ColumnLayout {
    id: bands
    required property var theme
    required property var values
    required property string title
    property bool overrides: false
    property var patternChoices: () => []
    property var modulations: []
    signal edited(var records)
    signal editing()
    Layout.fillWidth: true
    function replace(index, key, value) {
        const rows = values.slice()
        rows[index] = Object.assign({}, rows[index], {[key]: value})
        if (key === "modulation") {
            if (value === "zero") rows[index].pilot_pattern = 0
            else if (rows[index].pilot_pattern === 0) rows[index].pilot_pattern = null
        }
        edited(rows)
    }
    RowLayout {
        Label { text: bands.title; color: bands.theme.text; font.bold: true; Layout.fillWidth: true }
        WorkbenchActionButton { theme: bands.theme; text: "Add"; Accessible.name: "Add " + bands.title; onClicked: {
            const row = {lower_frequency_hz:null, upper_frequency_hz:null}
            if (bands.overrides) Object.assign(row, {modulation:null,pilot_pattern:null})
            bands.edited((bands.values || []).concat([row]))
        } }
    }
    Repeater {
        model: (bands.values || []).length
        RowLayout {
            id: record
            required property int index
            readonly property var row: bands.values[index]
            Layout.fillWidth: true
            Label { text: "First"; color: bands.theme.text }
            TextField { Layout.fillWidth: true; Layout.minimumWidth: 42; selectByMouse: true; Accessible.name: "First carrier center"
                text: unit.display(record.row?.lower_frequency_hz)
                onTextEdited: bands.editing()
                onEditingFinished: bands.replace(record.index, "lower_frequency_hz", unit.parse(text)) }
            Label { text: "End"; color: bands.theme.text }
            TextField { Layout.fillWidth: true; Layout.minimumWidth: 42; selectByMouse: true; Accessible.name: "Exclusive upper carrier bound"
                text: unit.display(record.row?.upper_frequency_hz)
                onTextEdited: bands.editing()
                onEditingFinished: bands.replace(record.index, "upper_frequency_hz", unit.parse(text)) }
            FrequencyUnitPicker { id: unit; theme: bands.theme; parameter: bands.title }
            ComboBox { visible: bands.overrides; model: bands.modulations || []; Accessible.name: "Modulation"
                currentIndex: model.indexOf(record.row?.modulation)
                onActivated: bands.replace(record.index,"modulation",currentText) }
            ComboBox { visible: bands.overrides; Layout.preferredWidth: 80; Accessible.name: "Pilot pattern"
                model: bands.patternChoices(record.row)
                currentIndex: model.indexOf(record.row?.pilot_pattern)
                onActivated: bands.replace(record.index,"pilot_pattern",model[currentIndex]) }
            WorkbenchActionButton { theme: bands.theme; text: "Remove"; onClicked: {
                const rows = bands.values.slice(); rows.splice(record.index,1); bands.edited(rows)
            } }
        }
    }
}
