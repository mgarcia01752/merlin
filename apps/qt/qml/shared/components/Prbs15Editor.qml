/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// The direction's source owner supplies the seed and validates edits. The
// sequence metadata describes the common Rust PRBS15 recurrence.
ColumnLayout {
    id: editor
    required property var theme
    required property var seedValue
    required property bool textAdmitted
    required property bool inputAvailable
    readonly property bool hasSeed: textAdmitted && seedValue !== undefined && seedValue !== null
    property alias textInput: input
    property alias readOnly: input.readOnly
    property alias inputName: input.objectName
    property alias maximumLength: input.maximumLength
    signal seedEdited(string value)
    signal seedFocused
    spacing: 0

    /**
     * Display the admitted value without manufacturing an unconfigured seed.
     * @returns The current source draft or read-only accepted value.
     */
    function displaySeed() {
        return hasSeed ? String(seedValue) : ""
    }

    /**
     * Restore the binding when the direction owner rejects an edit.
     */
    function restoreSeed() {
        input.text = Qt.binding(editor.displaySeed)
    }

    ConfigurationRow {
        theme: editor.theme
        parameter: "Seed"
        TextField {
            id: input
            text: editor.displaySeed()
            enabled: editor.inputAvailable && editor.textAdmitted
            inputMethodHints: Qt.ImhDigitsOnly
            selectByMouse: true
            Accessible.name: "PRBS15 seed, 1 through 32767"
            onTextEdited: editor.seedEdited(text)
            onActiveFocusChanged: if (activeFocus) editor.seedFocused()
        }
    }
    ConfigurationRow {
        theme: editor.theme
        visible: editor.hasSeed
        parameter: "Polynomial"
        Label { text: "x¹⁵ + x¹⁴ + 1"; color: editor.theme.text }
    }
    ConfigurationRow {
        theme: editor.theme
        visible: editor.hasSeed
        parameter: "Sequence period"
        unit: "bits"
        Label { text: "32,767"; color: editor.theme.text }
    }
    ConfigurationRow {
        theme: editor.theme
        visible: editor.hasSeed
        parameter: "Bit order"
        Label { text: "Least significant bit first"; color: editor.theme.text; wrapMode: Text.Wrap }
    }
    ConfigurationRow {
        theme: editor.theme
        visible: editor.hasSeed
        parameter: "Operation"
        Label { text: "Continuous for the run"; color: editor.theme.text; wrapMode: Text.Wrap }
    }
}
