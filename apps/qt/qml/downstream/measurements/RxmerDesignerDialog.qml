/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import "../../shared/instruments"
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"
WorkbenchDialog {
    id: dialog
    required property var backend
    property var parentOptions: ({})
    readonly property var information: presentation.value ? presentation.value.information : ({})
    property var stagedAdopter: null
    property string stagedAdoptionMessage: ""
    property bool stagedAdoptionRejected: false
    property bool exportOpenRejected: false
    readonly property string actionLimitMessage: "Presentation limits reached; previous view preserved."
    readonly property int firstPreviewCapture: 1
    readonly property int fullSpanStart: 0
    readonly property int fullSpanCount: 0

    // Scientific domains come from the same public Rust owner that admits recipes.
    readonly property var domainLimits: information.limits || ({})
    readonly property bool limitsAvailable: !!information.limits
    readonly property bool editorTextAdmitted: presentation.textAdmitted && tiltScope.textAdmitted
        && rippleScope.textAdmitted && notchScope.textAdmitted && editScope.textAdmitted
    readonly property int maximumCaptures: Number.isInteger(domainLimits.maximum_captures) ? domainLimits.maximum_captures : 0

    // Existing UI increment, independent of the backend standard-deviation domain.
    readonly property real randomDeviationStepDb: 0.5
    readonly property real tiltStepDb: 1
    readonly property real rippleDepthStepDb: 1
    readonly property real rippleSpacingStepMhz: 1
    readonly property real notchCenterStepMhz: 1
    readonly property real notchWidthStepMhz: 1
    readonly property real notchDepthStepDb: 1
    readonly property real notchEdgeStepMhz: 1

    // Presentation unit conversion only; Rust still admits every frequency edit.
    readonly property int hertzPerMegahertz: 1000000

    // Independent existing example scenarios for a new flat sequence/effect.
    // They populate editable presets, not backend defaults or scientific limits.
    readonly property int exampleFlatCaptureCount: 50
    readonly property real exampleFlatBaselineDb: 48
    readonly property real exampleRandomStandardDeviationDb: 1.5
    readonly property int exampleRandomSeed: 41
    readonly property real exampleTiltDb: -4
    readonly property real exampleRippleDepthDb: 2
    readonly property int exampleRippleSpacingHz: 20000000
    readonly property real exampleEchoDistanceMetres: 6.37
    readonly property real exampleVelocityFactor: 0.85
    readonly property int exampleNotchBandwidthHz: 10000000
    readonly property real exampleNotchDepthDb: 18
    readonly property int exampleNotchEdgeHz: 1000000
    readonly property real exampleEditValueDb: 30
    readonly property var viewport: presentation.value ? presentation.value.viewport : ({})
    property int viewStart: 0
    property int viewCount: 0
    readonly property var valueEdits: presentation.value ? presentation.value.valueEdits : []
    property int selectedEdit: -1
    readonly property int twoPaneWidth: 760
    property bool initializing: false
    property bool working: false
    readonly property string errorMessage: presentation.value ? presentation.value.errorMessage : ""
    readonly property var diagnostic: presentation.value ? presentation.value.diagnostic : null
    property PresentationOwner presentationCoverage: PresentationOwner {
        id: presentation
        theme: dialog.theme
        initialValue: ({information: {}, viewport: {}, valueEdits: [], errorMessage: "", diagnostic: null,display:{sources:["Imported captures","New flat sequence"],captures:"0 captures",edits:[]}})
    }
    property PresentationOwner progressCoverage: PresentationOwner {id:progressLabels;theme:dialog.theme}
    /** Admit display-only progress; worker flags remain live if details reject. */
    function refreshProgressLabels() {
        return progressLabels.replace({preview:"Preview capture "+Math.round(preview.value)+" / "+captureCount,
            progress:"Designing captures: "+completed+" / "+captureCount})
    }
    onCaptureCountChanged: if (progressLabels) {Qt.callLater(dialog.refreshProgressLabels)}
    onCompletedChanged: if (progressLabels) {Qt.callLater(dialog.refreshProgressLabels)}
    Component.onCompleted: {Qt.callLater(dialog.admitTextFields);Qt.callLater(dialog.refreshProgressLabels)}
    Component.onDestruction: {
        if (presentation) {
            presentation.clear()
        }
    }
    function admitTextFields() {
        return presentation.reserveTextFields([count, baseline, randomDeviation, randomSeed, tiltDb,
            rippleDb, spacing, distance, vf, center, bandwidth, depth, edge, editFirst, editLast, editDb])
            && tiltScope.reserveText() && rippleScope.reserveText() && notchScope.reserveText() && editScope.reserveText()
    }
    signal contextHelpRequested(string code)
    property int completed: 0
    property int captureCount: source.currentIndex === 0 ? (information.imported_count || 1) : Number(count.text)
    signal staged(var metadata)
    title: "RxMER Designer"
    objectName: "rxmerDesignerDialog"
    parent:Overlay.overlay;anchors.centerIn:parent;modal:true
    width:Math.min(1240,parent ? parent.width-30:1240)
    height:Math.min(820,parent ? parent.height-30:820)
    function recipe() {
        return {random_variation:source.currentIndex === 1 && randomVariation.checked ? {standard_deviation_db:randomDeviation.text.trim().length ? Number(randomDeviation.text):NaN,seed:randomSeed.text.trim().length ? Number(randomSeed.text):NaN} : null,tilt:tilt.checked ? {scope:tiltScope.value(),tilt_db:Number(tiltDb.text)} : null,
            ripple:ripple.checked ? {scope:rippleScope.value(),peak_to_peak_db:Number(rippleDb.text),spacing:distanceMode.checked ? {mode:"echo_distance",distance_metres:Number(distance.text),velocity_factor:Number(vf.text)} : {mode:"frequency",spacing_hz:Math.round(Number(spacing.text)*dialog.hertzPerMegahertz)}} : null,
            notch:notch.checked ? {scope:notchScope.value(),center_hz:Math.round(Number(center.text)*dialog.hertzPerMegahertz),bandwidth_hz:Math.round(Number(bandwidth.text)*dialog.hertzPerMegahertz),depth_db:Number(depth.text),edge_hz:Math.round(Number(edge.text)*dialog.hertzPerMegahertz)} : null,edits:valueEdits.map(editValue)}
    }
    function canStepTilt(delta) {
        const value=Number(tiltDb.text)
        return limitsAvailable && tilt.checked && tiltDb.text.trim().length>0 && Number.isFinite(value) && value>=-domainLimits.maximum_absolute_tilt_db && value<=domainLimits.maximum_absolute_tilt_db && value+delta>=-domainLimits.maximum_absolute_tilt_db && value+delta<=domainLimits.maximum_absolute_tilt_db
    }
    function stepTilt(delta) {
        if (canStepTilt(delta)) {tiltDb.text=String(Number(tiltDb.text)+delta);refresh()}
    }
    // Mirrors the existing positive u32-Hz input domain for button guards only.
    readonly property real maximumFrequencyHz: 4294967295
    function canStepRipple(field,delta) {
        const value=Number(field.text), next=value+delta
        if (!limitsAvailable || !ripple.checked || field.text.trim().length===0 || !Number.isFinite(value) || !Number.isFinite(next)) {return false}
        if (field===rippleDb) {return value>=0 && value<=domainLimits.maximum_ripple_peak_to_peak_db && next>=0 && next<=domainLimits.maximum_ripple_peak_to_peak_db}
        return !distanceMode.checked && Math.round(value*dialog.hertzPerMegahertz)>=1 && Math.round(value*dialog.hertzPerMegahertz)<=maximumFrequencyHz
            && Math.round(next*dialog.hertzPerMegahertz)>=1 && Math.round(next*dialog.hertzPerMegahertz)<=maximumFrequencyHz
    }
    function stepRipple(field,delta) {
        if (canStepRipple(field,delta)) {field.text=String(Number(field.text)+delta);refresh()}
    }
    function canStepNotch(field,delta) {
        const value=Number(field.text), next=value+delta
        if (!limitsAvailable || !notch.checked || field.text.trim().length===0 || !Number.isFinite(value) || !Number.isFinite(next)) {return false}
        if (field===depth) {return value>=0 && value<=domainLimits.maximum_notch_depth_db && next>=0 && next<=domainLimits.maximum_notch_depth_db}
        const centerHz=Math.round(Number(center.text)*dialog.hertzPerMegahertz), widthHz=Math.round(Number(bandwidth.text)*dialog.hertzPerMegahertz), edgeHz=Math.round(Number(edge.text)*dialog.hertzPerMegahertz)
        function valid(centerValue,widthValue,edgeValue) {
            return Number.isFinite(centerValue) && Number.isFinite(widthValue) && Number.isFinite(edgeValue)
                && centerValue>=0 && centerValue<=maximumFrequencyHz && widthValue>=1 && widthValue<=maximumFrequencyHz
                && edgeValue>=0 && edgeValue<=widthValue/2
                && centerValue-widthValue/2>=information.first_hz && centerValue+widthValue/2<=information.last_hz
        }
        if (center.text.trim().length===0 || bandwidth.text.trim().length===0 || edge.text.trim().length===0 || !valid(centerHz,widthHz,edgeHz)) {return false}
        return valid(field===center ? Math.round(next*dialog.hertzPerMegahertz):centerHz,
            field===bandwidth ? Math.round(next*dialog.hertzPerMegahertz):widthHz,field===edge ? Math.round(next*dialog.hertzPerMegahertz):edgeHz)
    }
    function stepNotch(field,delta) {
        if (canStepNotch(field,delta)) {field.text=String(Number(field.text)+delta);refresh()}
    }
    component StepButtons: ColumnLayout {
        id:stepper
        required property var theme
        required property string namePrefix
        required property string increaseDescription
        required property string decreaseDescription
        property bool canIncrease: false
        property bool canDecrease: false
        signal increaseRequested()
        signal decreaseRequested()
        spacing:2
        Layout.alignment:Qt.AlignVCenter
        WorkbenchActionButton {
            theme:stepper.theme;objectName:stepper.namePrefix+"Up";text:"▴";compact:true
            implicitWidth:26;implicitHeight:14;padding:0;font.pixelSize:10
            enabled:stepper.canIncrease;onClicked:stepper.increaseRequested()
            Accessible.name:stepper.increaseDescription
            ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus;ToolTip.text:Accessible.name
        }
        WorkbenchActionButton {
            theme:stepper.theme;objectName:stepper.namePrefix+"Down";text:"▾";compact:true
            implicitWidth:26;implicitHeight:14;padding:0;font.pixelSize:10
            enabled:stepper.canDecrease;onClicked:stepper.decreaseRequested()
            Accessible.name:stepper.decreaseDescription
            ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus;ToolTip.text:Accessible.name
        }
    }

    // Numeric text retains NaN/Infinity draft spelling without changing Rust wire values.
    function editText(edit) {
        const scope = Object.assign({}, edit.scope)
        if (Object.prototype.hasOwnProperty.call(scope, "first")) {
            scope.first = String(scope.first)
        }
        if (Object.prototype.hasOwnProperty.call(scope, "last")) {
            scope.last = String(scope.last)
        }
        return {scope: scope, first_hz: String(edit.first_hz), last_hz: String(edit.last_hz), value_db: String(edit.value_db)}
    }
    function editValue(edit) {
        const scope = Object.assign({}, edit.scope)
        if (Object.prototype.hasOwnProperty.call(scope, "first")) {
            scope.first = Number(scope.first)
        }
        if (Object.prototype.hasOwnProperty.call(scope, "last")) {
            scope.last = Number(scope.last)
        }
        return {scope: scope, first_hz: Number(edit.first_hz), last_hz: Number(edit.last_hz), value_db: Number(edit.value_db)}
    }
    function replaceState(nextInformation, nextViewport, nextEdits, nextError, nextDiagnostic) {
        return presentation.replace({information: nextInformation, viewport: nextViewport,
            valueEdits: nextEdits, errorMessage: nextError, diagnostic: nextDiagnostic,display:{
                sources:["Imported captures","New flat sequence"],captures:(nextInformation.imported_count || 0)+" captures",
                edits:nextEdits.map(edit => editTable.displayRecord(edit, dialog.hertzPerMegahertz))}})
    }
    function document() { return JSON.stringify({source:source.currentIndex === 0 ? "imported":"flat",capture_count:captureCount,baseline_db:Number(baseline.text),recipe:recipe()}) }
    function refresh() {
        if (initializing || !visible || working || !editorTextAdmitted) {
            return false
        }
        const nextViewport = JSON.parse(backend.designer_preview(document(),Math.round(preview.value),viewStart,viewCount))
        const accepted = replaceState(information, nextViewport, valueEdits, nextViewport.error || "", nextViewport.diagnostic || null)
        if (accepted) {
            stagedAdoptionRejected = false
            exportOpenRejected = false
        }
        return accepted
    }
    function setWindow(start,count) {viewStart=start;viewCount=count;return refresh()}
    function restore() {
        if (!admitTextFields()) {
            return false
        }
        initializing = true
        try {
            const nextInformation = JSON.parse(backend.designer_begin())
            const nextEdits = nextInformation.request ? (nextInformation.request.recipe.edits || []).map(editText) : valueEdits
            const nextViewport = nextInformation.request
                ? JSON.parse(backend.designer_preview(JSON.stringify(nextInformation.request),firstPreviewCapture,fullSpanStart,fullSpanCount)) : viewport
            const nextError = nextInformation.request ? nextViewport.error || "" : nextInformation.error || ""
            const nextDiagnostic = nextInformation.request ? nextViewport.diagnostic || null : diagnostic
            if (!replaceState(nextInformation, nextViewport, nextEdits, nextError, nextDiagnostic)) {
                return false
            }
            selectedEdit = -1
            viewStart = fullSpanStart
            viewCount = fullSpanCount
            if (information.request) {
                const request=information.request, rules=request.recipe
                source.currentIndex=request.source === "flat" ? 1:0;count.text=String(request.capture_count);baseline.text=String(request.baseline_db)
                if (!tiltScope.restore(rules.tilt ? rules.tilt.scope:{mode:"all"})
                        || !rippleScope.restore(rules.ripple ? rules.ripple.scope:{mode:"all"})
                        || !notchScope.restore(rules.notch ? rules.notch.scope:{mode:"all"})
                        || !editScope.restore({mode:"all"})) {
                    return false
                }
                randomVariation.checked=!!rules.random_variation
                randomDeviation.text=String(rules.random_variation ? rules.random_variation.standard_deviation_db:exampleRandomStandardDeviationDb)
                randomSeed.text=String(rules.random_variation ? rules.random_variation.seed:exampleRandomSeed)
                tilt.checked=!!rules.tilt;tiltDb.text=String(rules.tilt ? rules.tilt.tilt_db:exampleTiltDb)
                ripple.checked=!!rules.ripple;rippleDb.text=String(rules.ripple ? rules.ripple.peak_to_peak_db:exampleRippleDepthDb)
                const period=rules.ripple ? rules.ripple.spacing:{mode:"frequency",spacing_hz:exampleRippleSpacingHz}
                distanceMode.checked=period.mode === "echo_distance";spacing.text=String((period.spacing_hz || exampleRippleSpacingHz)/dialog.hertzPerMegahertz);distance.text=String(period.distance_metres || exampleEchoDistanceMetres);vf.text=String(period.velocity_factor || exampleVelocityFactor)
                notch.checked=!!rules.notch
                center.text=String((rules.notch ? rules.notch.center_hz:(information.first_hz+information.last_hz)/2)/dialog.hertzPerMegahertz)
                bandwidth.text=String((rules.notch ? rules.notch.bandwidth_hz:exampleNotchBandwidthHz)/dialog.hertzPerMegahertz);depth.text=String(rules.notch ? rules.notch.depth_db:exampleNotchDepthDb);edge.text=String((rules.notch ? rules.notch.edge_hz:exampleNotchEdgeHz)/dialog.hertzPerMegahertz)
                editFirst.text=String(information.first_hz/dialog.hertzPerMegahertz);editLast.text=editFirst.text;preview.value=firstPreviewCapture
            }
            stagedAdoptionRejected = false
            exportOpenRejected = false
            return true
        } finally {
            initializing = false
        }
    }
    function addValueEdit() {
        if (!editorTextAdmitted) {
            return false
        }
        const next = valueEdits.slice()
        const edit = editText({scope:editScope.value(),
            first_hz:Math.round(Number(editFirst.text)*hertzPerMegahertz),
            last_hz:Math.round(Number(editLast.text)*hertzPerMegahertz),value_db:Number(editDb.text)})
        if (selectedEdit >= 0) {
            next[selectedEdit] = edit
        } else {
            if (!limitsAvailable || next.length >= domainLimits.maximum_value_edits) { return false }
            next.push(edit)
        }
        if (replaceState(information, viewport, next, errorMessage, diagnostic)) {
            selectedEdit = -1
            return refresh()
        }
        return false
    }
    function selectValueEdit(index) {
        const edit = valueEdits[index]
        if (!edit || !editorTextAdmitted || !editScope.restore(edit.scope)) { return }
        editFirst.text = String(Number(edit.first_hz) / hertzPerMegahertz)
        editLast.text = String(Number(edit.last_hz) / hertzPerMegahertz)
        editDb.text = edit.value_db
        selectedEdit = index
        editFirst.forceActiveFocus()
    }
    function removeValueEdit(index) {
        const next = valueEdits.slice()
        next.splice(index, 1)
        if (replaceState(information, viewport, next, errorMessage, diagnostic)) {
            if (selectedEdit === index) { selectedEdit = -1 }
            else if (selectedEdit > index) { selectedEdit-- }
            refresh()
        }
    }
    function applyDesign() {
        if (!editorTextAdmitted) {
            return false
        }
        const result = JSON.parse(backend.designer_stage(document(),JSON.stringify(parentOptions)))
        completed = 0
        working = !!result.running
        stagedAdoptionRejected = false
        replaceState(information, viewport, valueEdits, result.error || "", result.diagnostic || null)
    }
    function publishStaged(metadata) {
        if (typeof stagedAdopter === "function" && stagedAdopter(metadata) !== true) {
            stagedAdoptionRejected = true
            return false
        }
        stagedAdoptionRejected = false
        staged(metadata)
        close()
        return true
    }
    function openExport() {
        if (!editorTextAdmitted) {
            return false
        }
        exportOpenRejected = !pnmExport.showSnapshot(document(),captureCount,Math.round(preview.value))
        return !exportOpenRejected
    }
    onOpened: restore()
    onClosed: { pnmExport.close(); if (working) { backend.designer_cancel() } }
    RxmerPnmExportDialog {
        id:pnmExport;theme:dialog.theme;backend:dialog.backend
        onContextHelpRequested:function(code){dialog.contextHelpRequested(code)}
    }
    Timer {
        interval:80;repeat:true;running:dialog.working
        onTriggered: {
            const status=JSON.parse(dialog.backend.designer_poll())
            dialog.completed=status.completed || dialog.completed
            if (!status.running) {
                dialog.working=false
                if (status.staged) {dialog.publishStaged(status.metadata)}
                else {dialog.replaceState(dialog.information, dialog.viewport, dialog.valueEdits, status.error || "", status.diagnostic || null)}
            }
        }
    }
    contentItem:ColumnLayout {
        spacing:10
        GridLayout {
            Layout.fillWidth:true; Layout.fillHeight:true; columnSpacing:18
            columns: width >= dialog.twoPaneWidth ? 2 : 1
            ScrollView {
                id:effectsScroll;objectName:"designerEffectsScroll"
                Layout.preferredWidth:420;Layout.minimumWidth:0;Layout.fillWidth:parent.columns === 1;Layout.fillHeight:true;clip:true;enabled:!dialog.working
                contentWidth:availableWidth
                ColumnLayout {
                    width:effectsScroll.availableWidth;spacing:8
                    ConfigurationHeader { theme: dialog.theme }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Baseline source"
                        ComboBox {id:source;objectName:"designerSource";Accessible.name:"Designer baseline source";model:presentation.value ? presentation.value.display.sources : [];onActivated:dialog.refresh()}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Capture count"
                        visible: source.currentIndex === 1
                        TextField {id:count;objectName:"designerCount";Accessible.name:"Synthetic capture count";text:presentation.textAdmitted ? String(dialog.exampleFlatCaptureCount) : "";enabled:presentation.textAdmitted;Layout.preferredWidth:65;validator:IntValidator {bottom:1;top:dialog.maximumCaptures}
                            onEditingFinished:dialog.refresh()}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Imported captures"
                        visible: source.currentIndex === 0
                        Label { text:presentation.value ? presentation.value.display.captures : ""; color:dialog.theme.text; verticalAlignment:Text.AlignVCenter }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Flat RxMER"; unit: "dB"
                        visible: source.currentIndex === 1
                        TextField {id:baseline;Accessible.name:"Flat RxMER in dB";text:presentation.textAdmitted ? String(dialog.exampleFlatBaselineDb) : "";enabled:presentation.textAdmitted;Layout.preferredWidth:65;onEditingFinished:dialog.refresh()}
                    }
                    Label {text:"Starting variation";color:theme.accent;font.bold:true}
                    CheckBox {
                        id:randomVariation;objectName:"designerRandomVariation";text:"Random variation";enabled:source.currentIndex === 1
                        onToggled:dialog.refresh()
                        ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus
                        ToolTip.text:"Independent normally distributed dB offsets across all subcarriers. Available only for a new flat sequence; applied before tilt, ripple and notch."
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Standard deviation"; unit: "dB"
                        enabled:source.currentIndex === 1 && randomVariation.checked
                        RowLayout {
                            TextField {id:randomDeviation;objectName:"designerRandomDeviation";text:presentation.textAdmitted ? String(dialog.exampleRandomStandardDeviationDb) : "";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:65;onEditingFinished:dialog.refresh();Accessible.name:"Random variation standard deviation in dB"}
                            StepButtons {
                                theme:dialog.theme;namePrefix:"designerRandomDeviation"
                                canIncrease:dialog.limitsAvailable && randomDeviation.text.trim().length>0 && Number.isFinite(Number(randomDeviation.text)) && Number(randomDeviation.text)>=0 && Number(randomDeviation.text)<=dialog.domainLimits.maximum_random_standard_deviation_db-dialog.randomDeviationStepDb
                                canDecrease:dialog.limitsAvailable && randomDeviation.text.trim().length>0 && Number.isFinite(Number(randomDeviation.text)) && Number(randomDeviation.text)>=dialog.randomDeviationStepDb && Number(randomDeviation.text)<=dialog.domainLimits.maximum_random_standard_deviation_db
                                increaseDescription:"Increase standard deviation by 0.5 dB";decreaseDescription:"Decrease standard deviation by 0.5 dB"
                                onIncreaseRequested:{randomDeviation.text=String(Number(randomDeviation.text)+dialog.randomDeviationStepDb);dialog.refresh()}
                                onDecreaseRequested:{randomDeviation.text=String(Number(randomDeviation.text)-dialog.randomDeviationStepDb);dialog.refresh()}
                            }
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Random seed"
                        enabled:source.currentIndex === 1 && randomVariation.checked
                        TextField {id:randomSeed;objectName:"designerRandomSeed";text:presentation.textAdmitted ? String(dialog.exampleRandomSeed) : "";enabled:presentation.textAdmitted;Layout.preferredWidth:110;onEditingFinished:dialog.refresh();Accessible.name:"Designer random seed"
                            ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason || focusReason === Qt.ShortcutFocusReason));ToolTip.text:"Use the same seed to reproduce the same pattern. Each capture has a different pattern. This is separate from simulation Noise Seed."}
                    }
                    Label {text:source.currentIndex === 1 ? "Same variation across the channel; no frequency weighting." : "Imported captures keep their existing starting values.";color:theme.muted;wrapMode:Text.WordWrap;Layout.fillWidth:true;font.pixelSize:11}
                    Rectangle {Layout.fillWidth:true;height:1;color:theme.line}
                    Label {text:"Frequency effects";color:theme.accent;font.bold:true}
                    CheckBox {id:tilt;objectName:"designerTilt";text:"RxMER tilt";onToggled:dialog.refresh()}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "High minus low tilt"; unit: "dB"
                        enabled:tilt.checked
                        RowLayout {
                            TextField {
                                id:tiltDb;objectName:"designerTiltDb";text:presentation.textAdmitted ? String(dialog.exampleTiltDb) : "";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:80
                                Accessible.name:"High minus low edge tilt in dB"
                                onEditingFinished:dialog.refresh()
                                Keys.onUpPressed:dialog.stepTilt(dialog.tiltStepDb)
                                Keys.onDownPressed:dialog.stepTilt(-dialog.tiltStepDb)
                            }
                            StepButtons {
                                theme:dialog.theme;namePrefix:"designerTilt"
                                canIncrease:dialog.canStepTilt(dialog.tiltStepDb);canDecrease:dialog.canStepTilt(-dialog.tiltStepDb)
                                increaseDescription:"Increase RxMER tilt by 1 dB"
                                decreaseDescription:"Decrease RxMER tilt by 1 dB"
                                onIncreaseRequested:dialog.stepTilt(dialog.tiltStepDb)
                                onDecreaseRequested:dialog.stepTilt(-dialog.tiltStepDb)
                            }
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Tilt direction"
                        enabled:tilt.checked
                        WorkbenchActionButton {
                            theme:dialog.theme;objectName:"designerTiltDirection";text:Number(tiltDb.text)<0 ? "Low ← High":"Low → High";compact:true
                            enabled:dialog.canStepTilt(0) && Number(tiltDb.text)!==0
                            onClicked:{tiltDb.text=String(-Number(tiltDb.text));dialog.refresh()}
                            Accessible.name:"Reverse RxMER tilt direction"
                            ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus
                            ToolTip.text:"The arrow points toward the higher MER edge. Click to reverse direction, keeping the same magnitude. Positive dB raises the high-frequency edge; negative dB lowers it."
                            Accessible.description:ToolTip.text
                        }
                    }
                    RxmerDesignScope {id:tiltScope;objectName:"designerTiltScope";enabled:tilt.checked;opacity:enabled ? 1:0.5;theme:dialog.theme;captureCount:dialog.captureCount;maximumCaptures:dialog.maximumCaptures;onEdited:dialog.refresh()}
                    Rectangle {Layout.fillWidth:true; height:1;color:theme.line}
                    CheckBox {id:ripple;objectName:"designerRipple";text:"Ripple";onToggled:dialog.refresh()}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Peak-to-peak ripple"; unit: "dB"
                        RowLayout {
                            TextField {
                                id:rippleDb;objectName:"designerRippleDb";text:presentation.textAdmitted ? String(dialog.exampleRippleDepthDb) : "";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:80
                                Accessible.name:"Ripple peak-to-peak depth in dB"
                                onEditingFinished:dialog.refresh()
                                Keys.onUpPressed:dialog.stepRipple(rippleDb,dialog.rippleDepthStepDb)
                                Keys.onDownPressed:dialog.stepRipple(rippleDb,-dialog.rippleDepthStepDb)
                            }
                            StepButtons {
                                theme:dialog.theme;namePrefix:"designerRippleDepth"
                                canIncrease:dialog.canStepRipple(rippleDb,dialog.rippleDepthStepDb);canDecrease:dialog.canStepRipple(rippleDb,-dialog.rippleDepthStepDb)
                                increaseDescription:"Increase ripple peak-to-peak by 1 dB"
                                decreaseDescription:"Decrease ripple peak-to-peak by 1 dB"
                                onIncreaseRequested:dialog.stepRipple(rippleDb,dialog.rippleDepthStepDb)
                                onDecreaseRequested:dialog.stepRipple(rippleDb,-dialog.rippleDepthStepDb)
                            }
                        }
                    }
                    CheckBox {id:distanceMode;objectName:"designerRippleDistanceMode";text:"Use echo-distance spacing helper";onToggled:dialog.refresh();ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus;ToolTip.text:"Assumes a round-trip cable cavity: crest spacing = c × velocity factor / (2 × distance). Depth is an independent MER edit; no RF phase is modeled."}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Crest spacing"; unit: "MHz"
                        visible:!distanceMode.checked
                        RowLayout {
                            TextField {
                                id:spacing;objectName:"designerRippleSpacing";text:presentation.textAdmitted ? String(dialog.exampleRippleSpacingHz/dialog.hertzPerMegahertz) : "";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:80
                                Accessible.name:"Ripple crest spacing in MHz"
                                onEditingFinished:dialog.refresh()
                                Keys.onUpPressed:dialog.stepRipple(spacing,dialog.rippleSpacingStepMhz)
                                Keys.onDownPressed:dialog.stepRipple(spacing,-dialog.rippleSpacingStepMhz)
                            }
                            StepButtons {
                                theme:dialog.theme;namePrefix:"designerRippleSpacing"
                                canIncrease:dialog.canStepRipple(spacing,dialog.rippleSpacingStepMhz);canDecrease:dialog.canStepRipple(spacing,-dialog.rippleSpacingStepMhz)
                                increaseDescription:"Increase ripple crest spacing by 1 MHz"
                                decreaseDescription:"Decrease ripple crest spacing by 1 MHz"
                                onIncreaseRequested:dialog.stepRipple(spacing,dialog.rippleSpacingStepMhz)
                                onDecreaseRequested:dialog.stepRipple(spacing,-dialog.rippleSpacingStepMhz)
                            }
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Echo distance"; unit: "m"
                        visible:distanceMode.checked
                        TextField {id:distance;Accessible.name:"Echo distance in metres";text:presentation.textAdmitted ? String(dialog.exampleEchoDistanceMetres) : "";enabled:presentation.textAdmitted;Layout.preferredWidth:70;onEditingFinished:dialog.refresh()}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Velocity factor"
                        visible:distanceMode.checked
                        TextField {id:vf;Accessible.name:"Velocity factor";text:presentation.textAdmitted ? String(dialog.exampleVelocityFactor) : "";enabled:presentation.textAdmitted;Layout.preferredWidth:65;onEditingFinished:dialog.refresh()}
                    }
                    RxmerDesignScope {id:rippleScope;theme:dialog.theme;captureCount:dialog.captureCount;maximumCaptures:dialog.maximumCaptures;onEdited:dialog.refresh()}
                    Rectangle {Layout.fillWidth:true;height:1;color:theme.line}
                    CheckBox {id:notch;objectName:"designerNotch";text:"LTE / 5G-style notch";onToggled:dialog.refresh();ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible:hovered || visualFocus;ToolTip.text:"Synthetic reduction in MER over a frequency band, not an LTE or 5G waveform simulation."}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch center"; unit: "MHz"
                        RowLayout {
                            TextField {
                                id:center;objectName:"designerNotchCenter";text:"";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:75
                                Accessible.name:"Notch center in MHz"
                                onEditingFinished:dialog.refresh()
                                Keys.onUpPressed:dialog.stepNotch(center,dialog.notchCenterStepMhz)
                                Keys.onDownPressed:dialog.stepNotch(center,-dialog.notchCenterStepMhz)
                            }
                            StepButtons {
                                id:notchCenterSteps;theme:dialog.theme;namePrefix:"designerNotchCenter"
                                canIncrease:dialog.canStepNotch(center,dialog.notchCenterStepMhz);canDecrease:dialog.canStepNotch(center,-dialog.notchCenterStepMhz)
                                increaseDescription:"Increase notch center by 1 MHz"
                                decreaseDescription:"Decrease notch center by 1 MHz"
                                onIncreaseRequested:dialog.stepNotch(center,dialog.notchCenterStepMhz)
                                onDecreaseRequested:dialog.stepNotch(center,-dialog.notchCenterStepMhz)
                            }
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch width"; unit: "MHz"
                        RowLayout {
                            TextField {
                                id:bandwidth;objectName:"designerNotchWidth";text:presentation.textAdmitted ? String(dialog.exampleNotchBandwidthHz/dialog.hertzPerMegahertz) : "";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:65
                                Accessible.name:"Notch width in MHz"
                                onEditingFinished:dialog.refresh()
                                Keys.onUpPressed:dialog.stepNotch(bandwidth,dialog.notchWidthStepMhz)
                                Keys.onDownPressed:dialog.stepNotch(bandwidth,-dialog.notchWidthStepMhz)
                            }
                            StepButtons {
                                id:notchWidthSteps;theme:dialog.theme;namePrefix:"designerNotchWidth"
                                canIncrease:dialog.canStepNotch(bandwidth,dialog.notchWidthStepMhz);canDecrease:dialog.canStepNotch(bandwidth,-dialog.notchWidthStepMhz)
                                increaseDescription:"Increase notch width by 1 MHz"
                                decreaseDescription:"Decrease notch width by 1 MHz"
                                onIncreaseRequested:dialog.stepNotch(bandwidth,dialog.notchWidthStepMhz)
                                onDecreaseRequested:dialog.stepNotch(bandwidth,-dialog.notchWidthStepMhz)
                            }
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch depth"; unit: "dB"
                        RowLayout {
                            TextField {
                                id:depth;objectName:"designerNotchDepth";text:presentation.textAdmitted ? String(dialog.exampleNotchDepthDb) : "";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:75
                                Accessible.name:"Notch depth in dB"
                                onEditingFinished:dialog.refresh()
                                Keys.onUpPressed:dialog.stepNotch(depth,dialog.notchDepthStepDb)
                                Keys.onDownPressed:dialog.stepNotch(depth,-dialog.notchDepthStepDb)
                            }
                            StepButtons {
                                theme:dialog.theme;namePrefix:"designerNotchDepth"
                                canIncrease:dialog.canStepNotch(depth,dialog.notchDepthStepDb);canDecrease:dialog.canStepNotch(depth,-dialog.notchDepthStepDb)
                                increaseDescription:"Increase notch depth by 1 dB"
                                decreaseDescription:"Decrease notch depth by 1 dB"
                                onIncreaseRequested:dialog.stepNotch(depth,dialog.notchDepthStepDb)
                                onDecreaseRequested:dialog.stepNotch(depth,-dialog.notchDepthStepDb)
                            }
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch edge"; unit: "MHz"
                        RowLayout {
                            TextField {
                                id:edge;objectName:"designerNotchEdge";text:presentation.textAdmitted ? String(dialog.exampleNotchEdgeHz/dialog.hertzPerMegahertz) : "";enabled:presentation.textAdmitted;Layout.fillWidth:true;Layout.minimumWidth:0;Layout.preferredWidth:65
                                Accessible.name:"Notch edge in MHz"
                                onEditingFinished:dialog.refresh()
                                Keys.onUpPressed:dialog.stepNotch(edge,dialog.notchEdgeStepMhz)
                                Keys.onDownPressed:dialog.stepNotch(edge,-dialog.notchEdgeStepMhz)
                            }
                            StepButtons {
                                theme:dialog.theme;namePrefix:"designerNotchEdge"
                                canIncrease:dialog.canStepNotch(edge,dialog.notchEdgeStepMhz);canDecrease:dialog.canStepNotch(edge,-dialog.notchEdgeStepMhz)
                                increaseDescription:"Increase notch edge by 1 MHz"
                                decreaseDescription:"Decrease notch edge by 1 MHz"
                                onIncreaseRequested:dialog.stepNotch(edge,dialog.notchEdgeStepMhz)
                                onDecreaseRequested:dialog.stepNotch(edge,-dialog.notchEdgeStepMhz)
                            }
                        }
                    }
                    RxmerDesignScope {id:notchScope;objectName:"designerNotchScope";theme:dialog.theme;captureCount:dialog.captureCount;maximumCaptures:dialog.maximumCaptures;onEdited:dialog.refresh()}
                    Rectangle {Layout.fillWidth:true;height:1;color:theme.line}
                    Label {text:"Replace subcarrier values";color:theme.accent;font.bold:true}
                    Label {text:"Use exact carrier-center frequencies. Equal endpoints edit one subcarrier. Missing values stay missing.";color:theme.muted;Layout.fillWidth:true;wrapMode:Text.WordWrap;font.pixelSize:11}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "First carrier center"; unit: "MHz"
                        TextField {id:editFirst;objectName:"designerEditFirst";Accessible.name:"First carrier center in MHz";enabled:presentation.textAdmitted;Layout.preferredWidth:85}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Last carrier center"; unit: "MHz"
                        TextField {id:editLast;objectName:"designerEditLast";Accessible.name:"Last carrier center in MHz";enabled:presentation.textAdmitted;Layout.preferredWidth:85}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Replacement RxMER"; unit: "dB"
                        TextField {id:editDb;objectName:"designerEditDb";Accessible.name:"Replacement RxMER in dB";text:presentation.textAdmitted ? String(dialog.exampleEditValueDb) : "";enabled:presentation.textAdmitted;Layout.preferredWidth:75}
                    }
                    RxmerDesignScope {id:editScope;objectName:"designerEditScope";theme:dialog.theme;captureCount:dialog.captureCount;maximumCaptures:dialog.maximumCaptures}
                    RowLayout {
                        WorkbenchActionButton {
                            theme: dialog.theme; objectName: "designerAddValueEdit"
                            text: dialog.selectedEdit < 0 ? "Add value edit" : "Update value edit"
                            enabled: dialog.editorTextAdmitted && dialog.limitsAvailable
                                     && (dialog.selectedEdit >= 0 || dialog.valueEdits.length < dialog.domainLimits.maximum_value_edits)
                            onClicked: dialog.addValueEdit()
                        }
                        WorkbenchActionButton {
                            theme: dialog.theme; visible: dialog.selectedEdit >= 0; text: "Cancel edit"
                            onClicked: dialog.selectedEdit = -1
                        }
                    }
                    RxmerValueEditTable {
                        id: editTable; theme: dialog.theme; frequencyUnit: "MHz"; objectName: "designerEditTable"
                        visible: dialog.valueEdits.length > 0
                        records: presentation.value ? presentation.value.display.edits : []
                        onEditRequested: index => dialog.selectValueEdit(index)
                        onRemoveRequested: index => dialog.removeValueEdit(index)
                    }
                }
            }
            ColumnLayout {
                Layout.fillWidth:true;Layout.fillHeight:true
                RowLayout {
                    Label {text:"Original ┄  Designed ━  PLC ▰";color:theme.accent;Layout.fillWidth:true}
                    WorkbenchActionButton {theme:dialog.theme;objectName:"designerZoomPlc";text:"Zoom to PLC";enabled:!!dialog.viewport.plc_view && !dialog.working;onClicked:dialog.setWindow(dialog.viewport.plc_view.start,dialog.viewport.plc_view.count)}
                    WorkbenchActionButton {theme:dialog.theme;objectName:"designerFullSpan";text:"Full Span";enabled:!dialog.working;onClicked:dialog.setWindow(0,0)}
                }
                MeasurementPlot {theme:dialog.theme;viewport:dialog.viewport;Layout.fillWidth:true;Layout.fillHeight:true;onViewportRequested:function(start,count){dialog.setWindow(start,count)} }
                Label {text:dialog.viewport.plc_summary || "";color:theme.muted;font.pixelSize:11;Layout.fillWidth:true}
                RowLayout {
                    Label {text:progressLabels.value ? progressLabels.value.preview : "";color:theme.text}
                    Slider {id:preview;objectName:"designerPreviewCapture";Layout.fillWidth:true;from:1;to:Math.max(1,dialog.captureCount);stepSize:1;enabled:!dialog.working;onMoved:dialog.refresh();onValueChanged:if(progressLabels){Qt.callLater(dialog.refreshProgressLabels)}}
                }
                Repeater {model:dialog.viewport.timeline || [];delegate:RowLayout {required property var modelData
                    Label {text:modelData.label;Layout.preferredWidth:65;color:theme.muted}
                    Rectangle {Layout.fillWidth:true;height:14;color:theme.line;radius:3
                        Rectangle {x:parent.width*modelData.first;width:parent.width*(modelData.last-modelData.first);height:parent.height;radius:3;color:theme.accent;opacity:0.7}
                    }
                    Label {text:modelData.summary;Layout.preferredWidth:95;color:theme.muted;font.pixelSize:11}
                } }
                Label {text:source.currentIndex === 1 ? "Synthetic captures use the profile epoch for association only; replay timing comes from the workbench." : "Original files and capture times are preserved. Repeated Apply derives from the original baseline.";Layout.fillWidth:true;wrapMode:Text.WordWrap;color:theme.muted;font.pixelSize:11}
            }
        }
        ProgressBar {visible:dialog.working;Layout.fillWidth:true;from:0;to:Math.max(1,dialog.captureCount);value:dialog.completed}
        ContextualStatus {theme:dialog.theme;diagnostic:presentation.rejected || dialog.stagedAdoptionRejected || dialog.exportOpenRejected ? null : dialog.diagnostic;onHelpRequested:function(code){dialog.contextHelpRequested(code)};text:dialog.working ? (progressLabels.value ? progressLabels.value.progress : dialog.actionLimitMessage) : !dialog.editorTextAdmitted ? dialog.actionLimitMessage : presentation.rejected ? presentation.message : dialog.stagedAdoptionRejected ? (dialog.stagedAdoptionMessage || dialog.actionLimitMessage) : dialog.exportOpenRejected ? dialog.actionLimitMessage : dialog.errorMessage;visible:text.length>0;color:dialog.errorMessage.length ? theme.statusError:theme.accent;Layout.fillWidth:true;wrapMode:Text.WordWrap}
    }
    footer:ApplyCancelFooter {
        theme:dialog.theme;applyObjectName:"designerApply";applyEnabled:dialog.editorTextAdmitted && !presentation.rejected && dialog.limitsAvailable && !dialog.working && !!dialog.information.request && !dialog.errorMessage.length
        onApplied: dialog.applyDesign()
        WorkbenchActionButton {theme:dialog.theme;objectName:"designerExportPnm";text:"Save";enabled:dialog.editorTextAdmitted && !presentation.rejected && dialog.limitsAvailable && !dialog.working && !!dialog.information.request && !dialog.errorMessage.length
            onClicked:dialog.openExport()}
        onCancelled:dialog.reject()
    }
}
