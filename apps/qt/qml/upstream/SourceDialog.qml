/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "../shared/components"

UpstreamConfigurationDraftDialog {
    id: dialog
    readonly property var seedField: fields.find(field => field.field === "source_seed")
    readonly property var measuredSeed: (draft.readOnlyValues || {}).source_seed
    readonly property Item prbsSeedInput: sectionEditorItem ? sectionEditorItem.textInput : null
    readonly property bool prbsSeedReady: !!sectionEditorItem && sectionEditorItem.hasSeed
    sectionEditor: Prbs15Editor {
        theme: dialog.theme
        seedValue: dialog.seedField ? dialog.valueFor(dialog.seedField.key) : dialog.measuredSeed
        textAdmitted: dialog.matchingState && dialog.textAdmitted
        readOnly: !dialog.seedField
        inputAvailable: readOnly ? typeof dialog.measuredSeed === "string" : dialog.fieldAvailable(dialog.seedField)
        maximumLength: {
            if (!dialog.seedField) return (dialog.measuredSeed || "").length
            const limit = dialog.seedField.max_length
            return Number.isInteger(limit) && limit > 0 ? limit : 0
        }
        inputName: dialog.seedField ? dialog.seedField.editorObjectName : "measuredPrbsSeed"
        onSeedEdited: value => {
            if (!dialog.seedField || !dialog.changeField(dialog.seedField, value)) restoreSeed()
        }
    }
    sectionId: "source"
    approvedFields: ["source_seed"]
    title: "PRBS-TX"
    purpose: "Inspect the accepted source supplied to the CM transmitter."
    referencePlane: "PRBS-TX is a separate source block. Source identity and generation belong to the direction session."
    stages: []
}
