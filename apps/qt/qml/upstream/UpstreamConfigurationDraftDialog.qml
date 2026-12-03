/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/theme"
import "../shared/presentation"

// Upstream configuration windows share this presentation-only draft form.
// The host retains/merges the complete scientific document and admits all edits.
WorkbenchDialog {
    id: dialog
    required property var host
    required property string sectionId
    required property var approvedFields
    property var presentation: ({})
    property var stages: []
    // A direction-specific section can supply its complete scalar grid. Its
    // actual numeric TextField must join the same reservation as generic fields.
    property Component sectionEditor
    readonly property Item sectionEditorItem: sectionLoader.item
    property string purpose: ""
    property string referencePlane: ""
    property string captureFamily: ""
    property bool channelPreview: false
    property bool previewCurrent: false
    property bool responseInspection: false
    signal responseRequested()
    property Component receiverInstrumentAction
    property bool fecInspection: false
    signal fecRequested()
    signal captureRequested(string family)
    signal draftRequested(string sectionId)
    signal draftApplyRequested(string sectionId, string token, var values)
    signal draftCancelled(string token)
    signal configurationLoadRequested
    readonly property var hostState: host && host.draftState ? host.draftState : ({})
    property PresentationOwner draftCoverage: PresentationOwner {
        id: draftOwner
        theme: dialog.theme
    }
    property PresentationOwner observationCoverage: PresentationOwner {
        id: observationOwner
        theme: dialog.theme
    }
    property PresentationOwner editorTextCoverage: PresentationOwner {
        id: textOwner
        theme: dialog.theme
    }
    readonly property var draft: draftOwner.value || ({})
    readonly property string token: draft.token || ""
    readonly property string baseSession: draft.baseSession || ""
    readonly property string baseGeneration: draft.baseGeneration || ""
    readonly property var fields: draft.fields || []
    readonly property var originalValues: draft.originalValues || ({})
    readonly property var changes: draft.changes || ({})
    readonly property var displayedPresentation: observationOwner.value ? observationOwner.value.presentation : ({})
    readonly property var displayedRows: observationOwner.value ? observationOwner.value.rows : []
    readonly property bool presentationRejected: draftOwner.rejected || observationOwner.rejected || textOwner.rejected
    property bool draftReady: false
    property bool valuesLoaded: false
    property bool submitting: false
    property bool cancellationRequested: false
    property bool cancellationSent: false
    property bool terminalReceived: false
    property bool textCapacityCurrent: false
    readonly property bool textAdmitted: textCapacityCurrent && textOwner.textAdmitted
    readonly property bool matchingState: matchesEnvelope()
    readonly property bool pending: submitting || cancellationRequested || (matchingState && hostState.pending === true)
    readonly property bool editable: valuesLoaded && textAdmitted && !draftOwner.rejected && matchingState && !pending && (hostState.outcome === "editing" || hostState.outcome === "previewed" || hostState.outcome === "rejected")
    readonly property bool configurationBusy: host && host.upstreamState ? host.upstreamState.busy === true || host.upstreamState.application_busy === true : false
    readonly property bool canLoadConfiguration: !pending && hostState.pending !== true && !configurationBusy
    readonly property bool canApply: editable && hostState.can_apply === true && Object.keys(changes).length > 0
    readonly property string diagnostic: draft.diagnostic || ""
    readonly property string admissionMessage: presentationRejected || (valuesLoaded && !textAdmitted) ? "Presentation limits reached; previous view preserved." : ""
    property real preferredDialogWidth: 700
    readonly property real preferredDialogHeight: 650
    readonly property real windowMargin: 24
    readonly property real sectionSpacing: 16
    readonly property real fieldSpacing: 6
    readonly property real headerSpacing: 8
    readonly property real headerInset: 6
    readonly property real captionFontPixels: 12
    readonly property real panelRadius: 8
    readonly property real closeButtonWidth: 36
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredDialogWidth, parent ? parent.width - windowMargin * 2 : preferredDialogWidth)
    height: Math.min(preferredDialogHeight, parent ? parent.height - windowMargin * 2 : preferredDialogHeight)
    modal: true
    focus: true
    closePolicy: Popup.NoAutoClose

    /**
     * Identify a fresh host draft using exact strings, never numeric conversion.
     * @returns Whether the host supplied a new envelope for this opened section.
     */
    function newEnvelope() {
        return hostState.section === sectionId && typeof hostState.token === "string" && hostState.token.length > 0 && hostState.token !== draft.previousToken && typeof hostState.baseSession === "string" && hostState.baseSession.length > 0 && typeof hostState.baseGeneration === "string" && hostState.baseGeneration.length > 0;
    }

    /**
     * Check identity directly before consuming a response or enabling an edit.
     * @returns Exact token, section and base equality without binding-order races.
     */
    function matchesEnvelope() {
        return token.length > 0 && hostState.section === sectionId && hostState.token === token && hostState.baseSession === baseSession && hostState.baseGeneration === baseGeneration;
    }

    /**
     * Compare presentation values without parsing, sorting or normalization.
     * @param left Original or changed string/selection.
     * @param right Original or changed string/selection.
     * @returns Exact scalar or ordered-array equality.
     */
    function sameValue(left, right) {
        if (Array.isArray(left) && Array.isArray(right)) {
            return left.length === right.length && left.every((value, index) => value === right[index]);
        }
        return left === right;
    }

    /**
     * Read one guarded value without modifying the host snapshot.
     * @param key Opaque adapter field key.
     * @returns Local change or the original supplied value.
     */
    function valueFor(key) {
        return Object.prototype.hasOwnProperty.call(changes, key) ? changes[key] : originalValues[key];
    }

    /**
     * Require authoritative metadata before enabling a control.
     * @param field Whitelisted host descriptor; limits remain host-owned.
     * @returns Whether exact string values and finite transport bounds exist.
     */
    function fieldAvailable(field) {
        if (!editable || field.editable !== true) {
            return false;
        }
        if (field.kind === "integer" || field.kind === "decimal") {
            return Number.isInteger(field.max_length) && field.max_length > 0 && typeof originalValues[field.key] === "string";
        }
        if (field.kind === "fir") return Array.isArray(originalValues[field.key]);
        if (!Array.isArray(field.choices) || field.choices.length === 0 || !field.choices.every(choice => typeof choice.value === "string")) {
            return false;
        }
        if (field.kind === "selection") {
            return Number.isInteger(field.max_items) && field.max_items > 0 && Array.isArray(originalValues[field.key]) && originalValues[field.key].every(value => typeof value === "string");
        }
        return field.kind === "choice" && typeof originalValues[field.key] === "string";
    }

    /**
     * Pre-admit the coherent changed-value bundle before publishing a user edit.
     * @param field Host descriptor with its original opaque destination key.
     * @param value Exact string or ordered string array.
     * @returns False retains the previous draft and freezes Apply on rejection.
     */
    function changeField(field, value) {
        if (!fieldAvailable(field)) {
            return false;
        }
        previewCurrent = false;
        const changed = Object.assign({}, changes);
        if (sameValue(value, originalValues[field.key])) {
            delete changed[field.key];
        } else {
            changed[field.key] = Array.isArray(value) ? value.slice() : value;
        }
        return draftOwner.replace(Object.assign({}, draft, {
            changes: changed
        }));
    }

    /**
     * Change an explicit choice without deriving allocation or physical geometry.
     * @param field Host selection descriptor and selection-count policy.
     * @param value Reported choice string.
     * @param selected Whether the user checked this option.
     * @returns Whether the guarded ordered selection was published.
     */
    function selectValue(field, value, selected) {
        if (!fieldAvailable(field)) {
            return false;
        }
        const values = valueFor(field.key).slice();
        const index = values.indexOf(value);
        if (selected && index < 0 && values.length < field.max_items) {
            values.push(value);
        } else if (!selected && index >= 0) {
            values.splice(index, 1);
        }
        return changeField(field, values);
    }

    /**
     * Reserve one complement for all actual descriptor-bound integer/decimal TextFields.
     * No field references survive this call. A rejected new capacity keeps all
     * new fields blank, even if an older reservation remains until disposal.
     * @returns True only after every existing numeric-text editor has text coverage.
     */
    function refreshTextAdmission() {
        if (!draftReady || !valuesLoaded) {
            textCapacityCurrent = false;
            return false;
        }
        const editors = [];
        if (sectionEditor) {
            if (!sectionEditorItem || !sectionEditorItem.textInput) {
                textCapacityCurrent = false;
                return false;
            }
            editors.push(sectionEditorItem.textInput);
        }
        for (let index = 0; index < fieldRepeater.count; index++) {
            const row = fieldRepeater.itemAt(index);
            if (!row || !row.collectTextEditors(editors)) {
                textCapacityCurrent = false;
                return false;
            }
        }
        textCapacityCurrent = textOwner.reserveTextFields(editors);
        return textCapacityCurrent;
    }

    /**
     * Guard accepted display aliases together with independently derived labels.
     * Closed and never-opened dialogs do not copy incoming observation data.
     * @returns False preserves the prior admitted observation display.
     */
    function adoptPresentation() {
        if (!draftReady || !visible) {
            return false;
        }
        const rows = (presentation.rows || []).map(row => row.label + ": " + row.value);
        return observationOwner.replace({
            presentation: presentation,
            rows: rows
        });
    }

    /**
     * Consume only this draft's envelope. Admission precedes persistent copies;
     * terminal control transitions still complete if optional diagnostics reject.
     */
    function receiveState() {
        if (!draftReady || !visible || !draftOwner.value) {
            return;
        }
        if (!token.length && newEnvelope() && hostState.outcome === "editing") {
            if (!draftOwner.replace(Object.assign({}, draft, {
                token: hostState.token,
                baseSession: hostState.baseSession,
                baseGeneration: hostState.baseGeneration
            }))) {
                return;
            }
        }
        if (!matchesEnvelope()) {
            return;
        }
        const candidate = Object.assign({}, draft);
        let loadingValues = false;
        if (!valuesLoaded && !hostState.pending && hostState.outcome === "editing") {
            const supplied = hostState.options && Array.isArray(hostState.options.fields) ? hostState.options.fields : [];
            candidate.fields = supplied.filter(field => field && approvedFields.indexOf(field.field) >= 0 && typeof field.key === "string" && field.key.length > 0).map(field => {
                const descriptor = Object.assign({}, field, {
                    editorObjectName: "draftField_" + field.key
                });
                if (Array.isArray(field.choices)) {
                    descriptor.choices = field.choices.map(choice => Object.assign({}, choice, {
                            selectionObjectName: "draftSelection_" + field.key + "_" + choice.value
                        }));
                }
                return descriptor;
            });
            candidate.numericChoices = (hostState.options || ({})).numeric_choices || {};
            candidate.gridRows = [];
            let firstScalar = true;
            let firstRecord = true;
            for (let index = 0; index < candidate.fields.length; ++index) {
                const field = candidate.fields[index];
                const last = candidate.gridRows[candidate.gridRows.length - 1];
                if (field.record && last && last.record && last.record.iuc === field.record.iuc && last.record.group === field.record.group) {
                    last.indices.push(index);
                } else if (field.record) {
                    candidate.gridRows.push({record: field.record, indices: [index], recordHeader: firstRecord});
                    firstRecord = false;
                } else {
                    const preset = field.field === "selected_preset";
                    candidate.gridRows.push({indices: [index], scalarHeader: !preset && firstScalar});
                    if (!preset) firstScalar = false;
                }
            }
            if (sectionEditor) {
                candidate.readOnlyValues = (hostState.options || {}).read_only_values || {};
            }
            candidate.originalValues = {};
            for (const field of candidate.fields) {
                if (Object.prototype.hasOwnProperty.call(hostState.values || ({}), field.key)) {
                    const value = hostState.values[field.key];
                    candidate.originalValues[field.key] = Array.isArray(value) ? value.slice() : value;
                }
            }
            loadingValues = true;
        }
        candidate.diagnostic = hostState.error || (hostState.outcome === "stale" ? "The accepted configuration changed. Close and reopen this draft." : hostState.outcome === "rejected" ? "The draft was rejected. Review the supplied settings." : "");
        if (loadingValues || candidate.diagnostic !== draft.diagnostic) {
            if (draftOwner.replace(candidate) && loadingValues) {
                valuesLoaded = true;
                refreshTextAdmission();
            }
        }
        receiveControl(hostState);
    }

    /**
     * Consume only exact-token/base control flags from a transient native poll.
     * No incoming strings, fields or diagnostics survive this call. This path
     * remains live when the outer host cannot admit a replacement presentation.
     * @param state Native control envelope, or the already admitted host state.
     */
    function receiveControl(state) {
        if (!visible || !token.length || state.section !== sectionId || state.token !== token
                || state.baseSession !== baseSession || state.baseGeneration !== baseGeneration
                || state.pending !== false) {
            return;
        }
        if (state.outcome === "accepted" || state.outcome === "cancelled") {
            terminalReceived = true;
            submitting = false;
            if (state.outcome === "accepted") {
                dialog.accept();
            } else {
                dialog.reject();
            }
        } else if (state.outcome === "previewed" && submitting) {
            previewCurrent = true;
            submitting = false;
        } else if (state.outcome === "rejected" || state.outcome === "stale") {
            submitting = false;
            if (cancellationRequested) {
                terminalReceived = true;
                dialog.reject();
            }
        }
    }

    /**
     * Submit changed strings only, then wait for exact-token native adoption.
     * A queued return never establishes accepted scientific configuration.
     */
    function applyDraft() {
        if (!canApply) {
            return;
        }
        submitting = true;
        previewCurrent = false;
        draftApplyRequested(sectionId, token, Object.assign({}, changes));
    }

    /**
     * Request native configuration acquisition without changing this draft.
     * The host owns its OS picker, bounded read and actual acceptance/refresh.
     */
    function loadConfiguration() {
        if (canLoadConfiguration) {
            configurationLoadRequested();
        }
    }

    /**
     * Request cancellation once for this token; never call global Stop.
     * If local identity admission failed, a fresh matching host token is used
     * only during this call so closing cannot abandon that native draft owner.
     */
    function requestCancellation() {
        const target = token.length ? token : draftOwner.value && newEnvelope() ? hostState.token : "";
        if (target.length && !cancellationSent && !terminalReceived) {
            cancellationSent = true;
            draftCancelled(target);
        }
    }

    /**
     * Discard idle edits, or wait for targeted pending suppression acknowledgement.
     */
    function cancelDraft() {
        receiveState();
        if (!visible || terminalReceived || cancellationRequested) {
            return;
        }
        const mustWait = pending;
        cancellationRequested = mustWait;
        requestCancellation();
        if (!mustWait) {
            dialog.reject();
        }
    }

    onHostStateChanged: receiveState()
    onPresentationChanged: adoptPresentation()
    onAboutToShow: {
        valuesLoaded = false;
        textCapacityCurrent = false;
        submitting = false;
        previewCurrent = false;
        cancellationRequested = false;
        cancellationSent = false;
        terminalReceived = false;
        if (draftOwner.replace({
            previousToken: typeof hostState.token === "string" ? hostState.token : "",
            token: "",
            baseSession: "",
            baseGeneration: "",
            fields: [],
            originalValues: {},
            changes: {},
            diagnostic: ""
        })) {
            draftRequested(sectionId);
        }
    }
    onOpened: {
        adoptPresentation();
        receiveState();
    }
    onClosed: {
        requestCancellation();
        valuesLoaded = false;
        textCapacityCurrent = false;
        submitting = false;
        previewCurrent = false;
        cancellationRequested = false;
        draftOwner.clear();
        observationOwner.clear();
    }
    Component.onCompleted: draftReady = true
    Component.onDestruction: {
        requestCancellation();
        draftReady = false;
        if (draftOwner) {
            draftOwner.clear();
        }
        if (observationOwner) {
            observationOwner.clear();
        }
    }
    property ThemePalette dialogPalette: ThemePalette {
        targetControl: dialog
        theme: dialog.theme
    }
    property Shortcut cancelShortcut: Shortcut {
        sequence: "Escape"
        enabled: dialog.visible
        onActivated: dialog.cancelDraft()
    }
    background: Rectangle {
        color: dialog.theme.panel
        border.color: dialog.theme.line
        radius: dialog.panelRadius
    }
    // The shared header's immediate reject cannot wait for pending suppression.
    header: RowLayout {
        spacing: dialog.headerSpacing
        Label {
            Layout.fillWidth: true
            Layout.margins: dialog.headerInset
            text: dialog.title
            color: dialog.theme.text
            font.bold: true
            elide: Text.ElideRight
        }
        WorkbenchActionButton {
            objectName: "popupCloseButton"
            theme: dialog.theme
            compact: true
            Layout.preferredWidth: dialog.closeButtonWidth
            text: "×"
            Accessible.name: "Close " + dialog.title
            ToolTip.visible: hovered
            ToolTip.text: "Close"
            onClicked: dialog.cancelDraft()
        }
    }
    component FieldEditor: Loader {
        id: fieldEditor
        required property var field
        readonly property var fixedNumbers: (dialog.draft.numericChoices || ({}))[field.field] || null
        readonly property bool needsText: !fixedNumbers && (field.kind === "integer" || field.kind === "decimal")
        readonly property bool textReady: !needsText || status === Loader.Ready
        onTextReadyChanged: Qt.callLater(dialog.refreshTextAdmission)
        onActiveFocusChanged: {
            if (!activeFocus || !item) return
            const flickable = scroller.contentItem
            const top = mapToItem(flickable.contentItem, 0, 0).y
            if (top < flickable.contentY)
                flickable.contentY = top
            else if (top + height > flickable.contentY + flickable.height)
                flickable.contentY = top + height - flickable.height
        }
        sourceComponent: fieldEditor.field.kind === "fir" ? firEditor : fixedNumbers ? fixedNumericEditor : fieldEditor.field.kind === "choice" ? choiceEditor : (fieldEditor.field.kind === "integer" || fieldEditor.field.kind === "decimal") ? numericEditor : fieldEditor.field.kind === "selection" ? selectionEditor : unavailableEditor
        Component {
            id: firEditor
            ChannelFirEditor {
                form: dialog
                descriptor: fieldEditor.field
                onEditorsChanged: Qt.callLater(dialog.refreshTextAdmission)
            }
        }
        Component {
            id: fixedNumericEditor
            ComboBox {
                objectName: fieldEditor.field.editorObjectName || ""
                Accessible.name: fieldEditor.field.label
                model: fieldEditor.fixedNumbers || []
                currentIndex: model.findIndex(value => String(value) === dialog.valueFor(fieldEditor.field.key))
                enabled: dialog.editable && dialog.fieldAvailable(fieldEditor.field)
                onActivated: index => {
                    if (!dialog.changeField(fieldEditor.field, String(model[index])))
                        currentIndex = model.findIndex(value => String(value) === dialog.valueFor(fieldEditor.field.key))
                }
            }
        }
        Component {
            id: choiceEditor
            ComboBox {
                objectName: fieldEditor.field.editorObjectName || ""
                model: Array.isArray(fieldEditor.field.choices) ? fieldEditor.field.choices : []
                textRole: "label"
                enabled: dialog.editable && dialog.fieldAvailable(fieldEditor.field)
                currentIndex: (fieldEditor.field.choices || []).findIndex(choice => choice.value === dialog.valueFor(fieldEditor.field.key))
                Accessible.name: fieldEditor.field.label || fieldEditor.field.field
                onActivated: function (index) {
                    if (!dialog.changeField(fieldEditor.field, fieldEditor.field.choices[index].value)) {
                        currentIndex = fieldEditor.field.choices.findIndex(choice => choice.value === dialog.valueFor(fieldEditor.field.key));
                    }
                }
            }
        }
        Component {
            id: numericEditor
            TextField {
                id: numericField
                readonly property bool textAdmitted: dialog.textAdmitted
                Component.onCompleted: Qt.callLater(dialog.refreshTextAdmission)
                objectName: fieldEditor.field.editorObjectName || ""
                text: textAdmitted && typeof dialog.valueFor(fieldEditor.field.key) === "string" ? dialog.valueFor(fieldEditor.field.key) : ""
                enabled: dialog.editable && dialog.fieldAvailable(fieldEditor.field)
                maximumLength: Number.isInteger(fieldEditor.field.max_length) && fieldEditor.field.max_length > 0 ? fieldEditor.field.max_length : 0
                selectByMouse: true
                Accessible.name: fieldEditor.field.label || fieldEditor.field.field
                onTextEdited: {
                    if (!dialog.changeField(fieldEditor.field, text)) {
                        text = dialog.valueFor(fieldEditor.field.key) || "";
                    }
                }
            }
        }
        Component {
            id: selectionEditor
            ColumnLayout {
                spacing: dialog.fieldSpacing
                Repeater {
                    model: Array.isArray(fieldEditor.field.choices) ? fieldEditor.field.choices : []
                    CheckBox {
                        id: option
                        required property var modelData
                        objectName: modelData.selectionObjectName
                        Layout.fillWidth: true
                        text: modelData.label
                        checked: Array.isArray(dialog.valueFor(fieldEditor.field.key)) && dialog.valueFor(fieldEditor.field.key).indexOf(modelData.value) >= 0
                        enabled: dialog.editable && dialog.fieldAvailable(fieldEditor.field) && (checked || dialog.valueFor(fieldEditor.field.key).length < fieldEditor.field.max_items)
                        onToggled: {
                            if (!dialog.selectValue(fieldEditor.field, modelData.value, checked)) {
                                checked = Array.isArray(dialog.valueFor(fieldEditor.field.key)) && dialog.valueFor(fieldEditor.field.key).indexOf(modelData.value) >= 0;
                            }
                        }
                    }
                }
            }
        }
        Component {
            id: unavailableEditor
            Label {
                text: "Editor metadata unavailable."
                color: dialog.theme.muted
            }
        }
    }

    contentItem: ScrollView {
        id: scroller
        clip: true
        contentWidth: availableWidth
        ColumnLayout {
            width: scroller.availableWidth
            spacing: dialog.sectionSpacing
            Label {
                Layout.fillWidth: true
                text: dialog.purpose
                color: dialog.theme.text
                wrapMode: Text.WordWrap
            }
            Label {
                objectName: "upstreamReferencePlane"
                Layout.fillWidth: true
                text: dialog.referencePlane
                color: dialog.theme.accent
                font.pixelSize: dialog.captionFontPixels
                wrapMode: Text.WordWrap
            }
            Loader {
                active: !!dialog.receiverInstrumentAction
                visible: active
                sourceComponent: dialog.receiverInstrumentAction
            }
            Label {
                Layout.fillWidth: true
                visible: dialog.stages.length > 0
                text: "Processing path"
                color: dialog.theme.text
                font.bold: true
            }
            Repeater {
                model: dialog.stages
                Label {
                    required property string modelData
                    Layout.fillWidth: true
                    text: modelData
                    textFormat: Text.PlainText
                    color: dialog.theme.muted
                    wrapMode: Text.WordWrap
                }
            }
            ColumnLayout {
                Layout.fillWidth: true
                spacing: 0
                ConfigurationHeader {
                    visible: sectionLoader.active
                    theme: dialog.theme
                }
                Loader {
                    id: sectionLoader
                    active: !!dialog.sectionEditor && dialog.valuesLoaded
                    visible: active
                    Layout.fillWidth: true
                    sourceComponent: dialog.sectionEditor
                    onLoaded: Qt.callLater(dialog.refreshTextAdmission)
                }
                Repeater {
                    id: fieldRepeater
                    model: dialog.sectionEditor ? [] : dialog.draft.gridRows || []
                    onItemAdded: Qt.callLater(dialog.refreshTextAdmission)
                    onItemRemoved: Qt.callLater(dialog.refreshTextAdmission)
                    ColumnLayout {
                        id: gridLine
                        required property var modelData
                        readonly property bool record: modelData.record !== undefined
                        Layout.fillWidth: true
                        spacing: 0
                        function collectTextEditors(editors) {
                            if (record) {
                                for (let i = 0; i < modelData.indices.length; ++i) {
                                    const cell = recordFields.itemAt(i)
                                    if (!cell || !cell.textReady) return false
                                    if (cell.needsText) editors.push(cell.item)
                                }
                            } else {
                                if (!scalar.item || !scalar.item.textReady) return false
                                if (scalar.item.field.kind === "fir") {
                                    return scalar.item.item && scalar.item.item.collectEditors(editors)
                                }
                                if (scalar.item.needsText) editors.push(scalar.item.item)
                            }
                            return true
                        }
                        ConfigurationHeader {
                            visible: gridLine.modelData.scalarHeader === true
                            theme: dialog.theme
                        }
                        ConfigurationRow {
                            visible: !gridLine.record
                            Layout.fillWidth: true
                            theme: dialog.theme
                            parameter: scalar.item ? scalar.item.field.label || scalar.item.field.field || "" : ""
                            unit: scalar.item ? scalar.item.field.unit || "" : ""
                            Loader {
                                id: scalar
                                active: !gridLine.record
                                sourceComponent: FieldEditor {
                                    field: dialog.fields[gridLine.modelData.indices[0]] || ({})
                                }
                            }
                        }
                        Label {
                            visible: scalar.item && !!scalar.item.field.help
                            text: scalar.item ? scalar.item.field.help || "" : ""
                            color: dialog.theme.muted
                            Layout.fillWidth: true
                            wrapMode: Text.Wrap
                        }
                        RowLayout {
                            visible: gridLine.modelData.recordHeader === true
                            Layout.fillWidth: true
                            spacing: dialog.fieldSpacing
                            Repeater {
                                model: gridLine.modelData.recordHeader ? ["Burst profile / group", "Modulation index", "Pilot pattern", "Additional minislots"] : []
                                Label {
                                    required property string modelData
                                    Layout.fillWidth: true
                                    Layout.preferredWidth: 1
                                    text: modelData
                                    wrapMode: Text.Wrap
                                    color: dialog.theme.text
                                    font.bold: true
                                    padding: dialog.fieldSpacing
                                    background: Rectangle { color: dialog.theme.button; border.color: dialog.theme.line }
                                }
                            }
                        }
                        RowLayout {
                            visible: gridLine.record
                            Layout.fillWidth: true
                            spacing: dialog.fieldSpacing
                            Label {
                                Layout.fillWidth: true
                                Layout.preferredWidth: 1
                                text: gridLine.record ? "IUC " + gridLine.modelData.record.iuc + " · Group " + (gridLine.modelData.record.group + 1) : ""
                                wrapMode: Text.Wrap
                                color: dialog.theme.text
                            }
                            Repeater {
                                id: recordFields
                                model: gridLine.record ? gridLine.modelData.indices : []
                                FieldEditor {
                                    required property int modelData
                                    field: dialog.fields[modelData] || ({})
                                    Layout.fillWidth: true
                                    Layout.preferredWidth: 1
                                }
                            }
                        }
                    }
                }
            }
            Label {
                objectName: "upstreamObservationSummary"
                Layout.fillWidth: true
                text: dialog.displayedPresentation.summary || "Unavailable. Configure this direction to obtain accepted state and observations."
                textFormat: Text.PlainText
                color: dialog.theme.muted
                wrapMode: Text.WordWrap
            }
            Repeater {
                model: dialog.sectionEditor || (dialog.sectionId === "ucd" && dialog.fields.length) ? [] : dialog.displayedRows
                Label {
                    required property var modelData
                    Layout.fillWidth: true
                    text: modelData
                    textFormat: Text.PlainText
                    color: dialog.theme.muted
                    wrapMode: Text.WrapAnywhere
                }
            }
            Label {
                objectName: "upstreamDraftStatus"
                Layout.fillWidth: true
                text: dialog.cancellationRequested ? "Waiting for draft cancellation." : dialog.pending ? "Waiting for configuration admission." : !dialog.valuesLoaded ? "Editable draft unavailable. Waiting for the configuration adapter." : dialog.fields.length === 0 ? "Editable fields are unavailable for this configuration." : dialog.previewCurrent ? "Preview validated. Apply to adopt the displayed channel." : "Apply adopts these draft changes."
                color: dialog.theme.muted
                wrapMode: Text.WordWrap
            }
            Label {
                objectName: "upstreamDraftAdmissionError"
                Layout.fillWidth: true
                visible: text.length > 0
                text: dialog.admissionMessage
                textFormat: Text.PlainText
                color: dialog.theme.statusError
                wrapMode: Text.WrapAnywhere
            }
            Label {
                objectName: "upstreamDraftError"
                Layout.fillWidth: true
                visible: text.length > 0
                text: dialog.channelPreview ? "" : dialog.diagnostic
                textFormat: Text.PlainText
                color: dialog.theme.statusError
                wrapMode: Text.WrapAnywhere
            }
        }
    }
    footer: ApplyCancelFooter {
        theme: dialog.theme
        applyObjectName: "upstreamDraftApply"
        cancelObjectName: "upstreamDraftCancel"
        applyEnabled: dialog.canApply
        onApplied: dialog.applyDraft()
        onCancelled: dialog.cancelDraft()
        Label {
            visible: dialog.channelPreview && dialog.previewCurrent
            text: "Preview validated"
            color: dialog.theme.accent
        }
        WorkbenchActionButton {
            objectName: "upstreamChannelPreview"
            theme: dialog.theme
            text: "Preview"
            visible: dialog.channelPreview
            enabled: dialog.canApply
            onClicked: {
                dialog.submitting = true
                if (!dialog.host.previewChannel(dialog.token, dialog.changes))
                    dialog.submitting = false
            }
        }
        WorkbenchActionButton {
            objectName: "upstreamFecInspect"
            theme: dialog.theme
            text: "Inspect FEC / LLR"
            visible: dialog.fecInspection
            enabled: dialog.canLoadConfiguration
            onClicked: {
                dialog.cancelDraft();
                dialog.fecRequested();
            }
        }
        WorkbenchActionButton {
            objectName: "upstreamResponseInspect"
            theme: dialog.theme
            text: "Inspect Response"
            visible: dialog.responseInspection
            enabled: dialog.canLoadConfiguration
            onClicked: {
                dialog.cancelDraft();
                dialog.responseRequested();
            }
        }
        WorkbenchActionButton {
            objectName: "upstreamCaptureInspect"
            theme: dialog.theme
            text: "View Capture"
            visible: dialog.captureFamily.length > 0
            enabled: dialog.canLoadConfiguration
            onClicked: {
                dialog.cancelDraft();
                dialog.captureRequested(dialog.captureFamily);
            }
        }
        WorkbenchActionButton {
            objectName: "upstreamConfigurationLoad"
            theme: dialog.theme
            text: dialog.channelPreview && dialog.hostState.options?.read_only ? "Replace measured plan…" : "Load Configuration"
            enabled: dialog.canLoadConfiguration
            onClicked: dialog.loadConfiguration()
        }
    }
}
