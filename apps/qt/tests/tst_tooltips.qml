/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "fixtures"
import "../qml/downstream/configuration/cmts"
import "../qml/shared/theme"
import "../qml/shared/components"

Pane {
    id: window
    width: 640; height: 360; visible: true
    PresentationBudget {
        id: presentationBudget
        // Independent capacities for existing presentation-only fixture graphs.
        maximumBytes: 10000000
        maximumEntries: 100000
        maximumViews: 96
        maximumOpen: 12
    }
    Theme { presentationBackendFactory: presentationBudget.createAdapter; id: theme }
    WorkbenchActionButton {
        id: action
        theme: theme
        x: 20; y: 20
        text: "Hover help"
        ToolTip.text: "Shared action help"
        ToolTip.visible: hovered || visualFocus
    }
    ContextualStatus {
        id: status
        theme: theme
        x: 20; y: 160
        text: "Context help"
        diagnostic: ({code: "test", tooltip: "Shared status help"})
    }
    ConfigurationRow {
        id: frequency
        theme: theme
        x: 20; y: 90; width: 520
        parameter: "Physical carrier zero"
        parameterHelp: "Center frequency of FFT bin zero."
        unitEditor: FrequencyUnitPicker { id: units; theme: windowTheme; parameter: frequency.parameter }
        Label { text: units.display(410987500) }
    }
    Component {
        id: individualCarrierEditor
        CmtsBandEditor {
            theme: window.windowTheme
            individual: true
            records: []
            firstHz: 410987500
            spacingHz: 25000
            onChanged: values => records = values
        }
    }
    readonly property var windowTheme: theme
    TestCase {
        name: "TooltipTiming"
        when: windowShown
        function cleanup() {
            mouseMove(window, 600, 320)
            wait(100)
        }
        function checkDelay(item, tip) {
            mouseMove(item, 10, 10)
            mouseClick(item, 10, 10)
            wait(250)
            verify(!tip.visible, "Tooltip must not appear immediately")
            mouseMove(window, 600, 320)
            wait(1000)
            verify(!tip.visible, "Leaving cancels pending help")
            mouseMove(item, 10, 10)
            wait(700)
            verify(!tip.visible, "Tooltip must wait one second")
            tryCompare(tip, "visible", true, 1000)
            mouseMove(window, 600, 320)
            tryCompare(tip, "visible", false, 500)
        }
        function test_attached_shared_button() {
            compare(theme.tooltipDelayMs, 1000)
            compare(action.ToolTip.delay, theme.tooltipDelayMs)
            checkDelay(action, action.ToolTip.toolTip)
        }
        function test_frequency_units_preserve_exact_carrier_center() {
            const centerHz = 410987500
            for (const [unit, expected] of [["Hz", "410987500"], ["kHz", "410987.5"], ["MHz", "410.9875"]]) {
                units.currentIndex = units.find(unit)
                compare(units.display(centerHz), expected)
                compare(units.parse(expected), centerHz)
                compare(units.parse("0.0000001"), null)
            }
            compare(units.parse(""), null)
            compare(units.parse("410.9875000"), centerHz)
        }
        function test_individual_carriers_have_independent_inline_units() {
            const editor = createTemporaryObject(individualCarrierEditor, window.contentItem, {width: 580})
            verify(editor)
            verify(!findChild(editor, "cmtsBandRow0"))
            const add = findChild(editor, "cmtsAddRecord")
            mouseClick(add)
            const first = findChild(editor, "cmtsBandRow0")
            verify(first)
            compare(first.unitPicker.parent, first)
            compare(first.unitPicker.currentText, "MHz")
            mouseClick(add)
            const second = findChild(editor, "cmtsBandRow1")
            verify(second)
            compare(second.unitPicker.parent, second)
            compare(second.unitPicker.currentText, "MHz")
            const firstUnits = findChild(editor, "cmtsBandRow0").unitPicker
            firstUnits.currentIndex = firstUnits.find("kHz")
            compare(second.unitPicker.currentText, "MHz")
            compare(firstUnits.display(editor.records[0]), "410987.5")
            compare(editor.records[1], editor.firstHz)
        }
        function test_parameter_label_hover() {
            const label = findChild(frequency, "parameterHelpLabel")
            verify(label)
            compare(label.ToolTip.text, frequency.parameterHelp)
            compare(label.ToolTip.delay, theme.tooltipDelayMs)
            checkDelay(label, label.ToolTip.toolTip)
        }
        function test_explicit_context_help() {
            const tip=findChild(status, "contextualStatusTooltip")
            compare(tip.delay, theme.tooltipDelayMs)
            checkDelay(status, tip)
        }
    }
}
