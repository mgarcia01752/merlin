/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"

ColumnLayout {
    id: grid
    required property var form
    required property var descriptor
    readonly property var parts: form.valueFor(descriptor.key) || []
    readonly property int partsPerTap: 2
    readonly property int count: parts.length / partsPerTap
    readonly property bool writable: form.fieldAvailable(descriptor)
    signal editorsChanged()

    function collectEditors(editors) {
        for (let index = 0; index < rows.count; ++index) {
            const row = rows.itemAt(index)
            if (!row) return false
            editors.push(row.realInput, row.imagInput)
        }
        return true
    }
    function setPart(index, text) {
        const next = parts.slice()
        next[index] = text
        return form.changeField(descriptor, next)
    }
    RowLayout {
        Label { text: "Tap"; color: grid.form.theme.muted }
        Label { Layout.fillWidth: true; text: "Real"; color: grid.form.theme.muted }
        Label { Layout.fillWidth: true; text: "Imaginary"; color: grid.form.theme.muted }
    }
    component Coefficient: TextField {
        required property int part
        Layout.fillWidth: true
        Layout.minimumWidth: 0
        selectByMouse: true
        maximumLength: grid.descriptor.max_length
        readOnly: !grid.writable
        text: grid.form.textAdmitted ? grid.parts[part] || "" : ""
        onTextEdited: if (!grid.setPart(part, text)) text = grid.parts[part] || ""
    }
    Repeater {
        id: rows
        model: grid.count
        onItemAdded: grid.editorsChanged()
        onItemRemoved: grid.editorsChanged()
        RowLayout {
            id: row
            required property int index
            readonly property alias realInput: re
            readonly property alias imagInput: im
            Label { text: row.index; color: grid.form.theme.text }
            Coefficient { id: re; part: row.index * grid.partsPerTap; Accessible.name: "Tap " + row.index + " real" }
            Coefficient { id: im; part: re.part + 1; Accessible.name: "Tap " + row.index + " imaginary" }
            ToolButton {
                text: "−"
                Accessible.name: "Remove tap " + row.index
                visible: grid.descriptor.editable
                enabled: grid.writable && grid.count > 1
                onClicked: {
                    const next = grid.parts.slice()
                    next.splice(re.part, grid.partsPerTap)
                    grid.form.changeField(grid.descriptor, next)
                }
            }
        }
    }
    WorkbenchActionButton {
        theme: grid.form.theme
        text: "Add tap"
        visible: grid.descriptor.editable
        enabled: grid.writable && grid.count < grid.descriptor.max_items
        onClicked: grid.form.changeField(grid.descriptor, grid.parts.concat(["0", "0"]))
    }
}
