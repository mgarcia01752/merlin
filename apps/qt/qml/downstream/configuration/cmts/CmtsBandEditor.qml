/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../../shared/components"

ColumnLayout {
    id: editor
    required property var theme
    required property var records
    required property real firstHz
    required property real spacingHz
    property var modulations: []
    property bool individual: false
    readonly property bool interval: !individual && !mixed
    readonly property bool mixed: modulations.length > 0
    signal editSkip(int index)
    signal changed(var values)
    function update(index, key, value) {
        const rows = records.slice();
        if (individual)
            rows[index] = value;
        else {
            let record = Object.assign({}, rows[index]);
            if (mixed && (key === "start_hz" || key === "end_hz"))
                record.band = Object.assign({}, record.band, {
                    [key]: value
                });
            else
                record[key] = value;
            rows[index] = record;
        }
        changed(rows);
    }
    RowLayout {
        Label {
            visible: editor.mixed
            Layout.fillWidth: true
            color: theme.muted
            text: qsTr("First center     End, exclusive")
            ToolTip.text: qsTr("Include the first carrier center and stop before the end frequency.")
            ToolTip.visible: frequencyHover.hovered
            ToolTip.delay: editor.theme.tooltipDelayMs
            HoverHandler { id: frequencyHover }
        }
        Label {
            visible: editor.mixed
            color: theme.muted
            text: qsTr("Modulation  /  Label")
            ToolTip.text: qsTr("Select the data modulation for this span and optionally name it.")
            ToolTip.visible: modulationHover.hovered
            ToolTip.delay: editor.theme.tooltipDelayMs
            HoverHandler { id: modulationHover }
        }
        Label {
            visible: editor.individual
            Layout.fillWidth: true
            color: editor.theme.text
            text: qsTr("Individual excluded carriers")
        }
        Item { visible: editor.interval; Layout.fillWidth: true }
        FrequencyUnitPicker { visible: editor.mixed; theme: editor.theme; id: bandUnit; parameter: qsTr("Carrier frequencies") }
        WorkbenchActionButton {
            theme: editor.theme
            objectName: "cmtsAddRecord"
            text: editor.mixed ? qsTr("Add span") : qsTr("Add")
            onClicked: {
                const band = {
                    start_hz: editor.firstHz,
                    end_hz: editor.firstHz + editor.spacingHz
                };
                const row = editor.individual ? editor.firstHz : editor.mixed ? {
                    band: band,
                    modulation: editor.modulations[0],
                    label: ""
                } : band;
                editor.changed(editor.records.concat([row]));
            }
        }
    }
    Repeater {
        model: editor.records.length
        RowLayout {
            id: row
            required property int index
            readonly property var record: editor.records[index]
            readonly property var band: editor.mixed ? record.band : record
            objectName: "cmtsBandRow" + index
            readonly property var unitPicker: editor.mixed ? bandUnit : rowUnit
            Label {
                visible: !editor.mixed
                text: editor.individual ? qsTr("Carrier center") : qsTr("First center")
                color: editor.theme.text
                ToolTip.text: first.Accessible.description
                ToolTip.visible: firstHover.hovered
                ToolTip.delay: editor.theme.tooltipDelayMs
                HoverHandler { id: firstHover }
            }
            TextField {
                id: first
                Layout.fillWidth: true
                Layout.minimumWidth: 70
                Accessible.name: qsTr("First carrier center in %1").arg(row.unitPicker.currentText)
                Accessible.description: editor.individual ? qsTr("Exclude the carrier at this frequency.") : qsTr("The first carrier center is included in this allocation.")
                ToolTip.text: Accessible.description
                ToolTip.visible: hovered || (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason))
                ToolTip.delay: editor.theme.tooltipDelayMs
                Binding {
                    target: first
                    property: "text"
                    when: !first.activeFocus
                    value: row.unitPicker.display(editor.individual ? row.record : row.band.start_hz)
                    restoreMode: Binding.RestoreNone
                }
                onTextEdited: editor.update(row.index, "start_hz", row.unitPicker.parse(text))
            }
            Label {
                visible: editor.interval
                text: qsTr("End, exclusive")
                color: editor.theme.text
                ToolTip.text: last.Accessible.description
                ToolTip.visible: lastHover.hovered
                ToolTip.delay: editor.theme.tooltipDelayMs
                HoverHandler { id: lastHover }
            }
            TextField {
                id: last
                visible: !editor.individual
                Layout.fillWidth: true
                Layout.minimumWidth: 70
                Accessible.name: qsTr("Exclusive end in %1").arg(row.unitPicker.currentText)
                Accessible.description: qsTr("The carrier at this end frequency is outside the span.")
                ToolTip.text: Accessible.description
                ToolTip.visible: hovered || (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason))
                ToolTip.delay: editor.theme.tooltipDelayMs
                Binding {
                    target: last
                    property: "text"
                    when: !last.activeFocus
                    value: editor.individual ? "" : row.unitPicker.display(row.band.end_hz)
                    restoreMode: Binding.RestoreNone
                }
                onTextEdited: editor.update(row.index, "end_hz", row.unitPicker.parse(text))
            }
            FrequencyUnitPicker {
                id: rowUnit
                theme: editor.theme
                visible: !editor.mixed
                parameter: editor.individual ? qsTr("Carrier center") : qsTr("Exclusion band frequencies")
            }
            ComboBox {
                objectName: "cmtsSpanModulation"
                visible: editor.mixed
                model: editor.modulations.concat([qsTr("Skip modulation")])
                Accessible.name: qsTr("Span modulation")
                Accessible.description: qsTr("QAM loading for eligible data carriers within this span.")
                ToolTip.text: Accessible.description
                ToolTip.visible: hovered || visualFocus
                ToolTip.delay: editor.theme.tooltipDelayMs
                currentIndex: row.record.skip_modulation ? editor.modulations.length : model.indexOf(row.record.modulation)
                onActivated: index => {
                    if (index === editor.modulations.length) {
                        currentIndex = Qt.binding(() => row.record.skip_modulation ? editor.modulations.length : model.indexOf(row.record.modulation));
                        editor.editSkip(row.index);
                    } else {
                        const rows = editor.records.slice();
                        rows[row.index] = Object.assign({}, row.record, {modulation: model[index]});
                        delete rows[row.index].skip_modulation;
                        editor.changed(rows);
                    }
                }
            }
            TextField {
                visible: editor.mixed
                Layout.fillWidth: true
                placeholderText: qsTr("Optional label")
                Accessible.description: qsTr("A display name to identify this frequency span.")
                ToolTip.text: Accessible.description
                ToolTip.visible: hovered || (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason))
                ToolTip.delay: editor.theme.tooltipDelayMs
                text: row.record.label || ""
                onTextEdited: editor.update(row.index, "label", text)
            }
            WorkbenchActionButton {
                theme: editor.theme
                text: qsTr("Remove")
                onClicked: editor.changed(editor.records.filter((_, i) => i !== row.index))
            }
        }
    }
}
