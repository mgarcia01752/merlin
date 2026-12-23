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
    readonly property string overrideHelp: qsTr("Use a different modulation and pilot pattern for whole eligible minislots in part of this IUC’s frequency range.")
    readonly property string firstHelp: qsTr("First included carrier-center frequency.")
    readonly property string endHelp: qsTr("Exclusive upper frequency. Carrier centers below this value are included.")
    readonly property string modulationHelp: qsTr("Modulation used by this IUC for data cells in the selected minislots.")
    readonly property string patternHelp: qsTr("Pilot pattern used in the selected minislots. Choices depend on the channel spacing and configured pilot family.")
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
    function frequencyValue(picker, text) {
        const hz = picker.parse(text)
        // Keep malformed input distinguishable from an empty placeholder.
        return !overrides && hz === null && text.length ? text : hz
    }
    component HelpLabel: Label {
        required property string helpText
        color: bands.theme.text
        Accessible.description: helpText
        ToolTip.text: helpText
        ToolTip.delay: bands.theme.tooltipDelayMs
        ToolTip.visible: helpText.length > 0 && hover.hovered
        HoverHandler { id: hover }
    }
    component BoundEditor: TextField {
        property bool textChangedByUser: false
        signal commitText()
        Layout.fillWidth: true
        Layout.minimumWidth: 42
        selectByMouse: true
        hoverEnabled: true
        ToolTip.text: Accessible.description
        ToolTip.delay: bands.theme.tooltipDelayMs
        ToolTip.visible: hovered || (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason))
        onTextEdited: {
            textChangedByUser = true
            bands.editing()
        }
        onEditingFinished: {
            if (textChangedByUser) {
                textChangedByUser = false
                commitText()
            }
        }
    }
    component OverrideChoice: ComboBox {
        visible: bands.overrides
        hoverEnabled: true
        ToolTip.text: Accessible.description
        ToolTip.delay: bands.theme.tooltipDelayMs
        ToolTip.visible: hovered || visualFocus
    }
    WorkbenchDialog {
        id: help
        objectName: bands.overrides ? "minislotOverrideHelp" : ""
        title: bands.title
        theme: bands.theme
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(460, parent.width - 2 * padding)
        padding: theme.dialogFooterInset
        focus: true
        modal: true
        standardButtons: Dialog.Close
        contentItem: ColumnLayout {
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: bands.overrideHelp
                color: bands.theme.text
            }
            GridLayout {
                columns: 2
                columnSpacing: bands.theme.dialogFooterInset
                Label { text: qsTr("First"); color: bands.theme.muted }
                Label { text: bands.firstHelp; color: bands.theme.text; Layout.fillWidth: true; wrapMode: Text.WordWrap }
                Label { text: qsTr("End"); color: bands.theme.muted }
                Label { text: bands.endHelp; color: bands.theme.text; Layout.fillWidth: true; wrapMode: Text.WordWrap }
                Label { text: qsTr("Modulation"); color: bands.theme.muted }
                Label { text: bands.modulationHelp; color: bands.theme.text; Layout.fillWidth: true; wrapMode: Text.WordWrap }
                Label { text: qsTr("Pilot pattern"); color: bands.theme.muted }
                Label { text: bands.patternHelp; color: bands.theme.text; Layout.fillWidth: true; wrapMode: Text.WordWrap }
            }
            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                text: qsTr("Cover at least one whole eligible minislot. Overrides for this IUC cannot overlap. Other eligible minislots keep the profile defaults.")
                color: bands.theme.text
            }
        }
    }
    RowLayout {
        HelpLabel { text: bands.title; font.bold: true; helpText: bands.overrides ? bands.overrideHelp : "" }
        ContextHelpButton {
            objectName: bands.overrides ? "minislotOverrideHelpButton" : ""
            theme: bands.theme
            helpText: bands.overrideHelp
            Accessible.name: qsTr("Explain minislot overrides")
            visible: bands.overrides
            onClicked: help.openChecked()
        }
        Item { Layout.fillWidth: true }
        WorkbenchActionButton { theme: bands.theme; text: "Add"; Accessible.name: "Add " + bands.title
            Accessible.description: bands.overrides ? qsTr("Add a frequency override for the IUC being edited.") : ""
            ToolTip.text: Accessible.description
            ToolTip.visible: ToolTip.text.length > 0 && (hovered || visualFocus)
            onClicked: {
                const row = {lower_frequency_hz:null, upper_frequency_hz:null}
                if (bands.overrides) Object.assign(row, {modulation:null,pilot_pattern:null})
                bands.edited((bands.values || []).concat([row]))
            }
        }
    }
    Repeater {
        model: (bands.values || []).length
        RowLayout {
            id: record
            required property int index
            readonly property var row: bands.values[index]
            Layout.fillWidth: true
            HelpLabel { text: "First"; helpText: bands.firstHelp }
            BoundEditor { objectName: "firstFrequency"; Accessible.name: "First carrier center"; Accessible.description: bands.firstHelp
                text: typeof record.row?.lower_frequency_hz === "string" ? record.row.lower_frequency_hz : unit.display(record.row?.lower_frequency_hz)
                onCommitText: bands.replace(record.index, "lower_frequency_hz", bands.frequencyValue(unit, text)) }
            HelpLabel { text: "End"; helpText: bands.endHelp }
            BoundEditor { objectName: "endFrequency"; Accessible.name: "Exclusive upper carrier bound"; Accessible.description: bands.endHelp
                text: typeof record.row?.upper_frequency_hz === "string" ? record.row.upper_frequency_hz : unit.display(record.row?.upper_frequency_hz)
                onCommitText: bands.replace(record.index, "upper_frequency_hz", bands.frequencyValue(unit, text)) }
            FrequencyUnitPicker { id: unit; theme: bands.theme; parameter: bands.title }
            OverrideChoice { model: bands.modulations || []; Accessible.name: "Modulation"; Accessible.description: bands.modulationHelp
                currentIndex: model.indexOf(record.row?.modulation)
                onActivated: bands.replace(record.index,"modulation",currentText) }
            OverrideChoice { Layout.preferredWidth: 80; Accessible.name: "Pilot pattern"; Accessible.description: bands.patternHelp
                model: bands.patternChoices(record.row)
                currentIndex: model.indexOf(record.row?.pilot_pattern)
                onActivated: bands.replace(record.index,"pilot_pattern",model[currentIndex]) }
            WorkbenchActionButton { theme: bands.theme; text: "Remove"
                Accessible.description: bands.overrides ? qsTr("Remove this override and restore the IUC defaults in its range.") : ""
                ToolTip.text: Accessible.description
                ToolTip.visible: ToolTip.text.length > 0 && (hovered || visualFocus)
                onClicked: {
                    const rows = bands.values.slice()
                    rows.splice(record.index, 1)
                    bands.edited(rows)
                }
            }
        }
    }
}
