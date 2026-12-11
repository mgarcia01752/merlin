/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound

import QtQuick
import "../shared/components/RxmerEditorSteps.js" as Steps
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/instruments"
import "../shared/presentation"

WorkbenchDialog {
    id: dialog
    required property var host
    objectName: "upstreamRxmerDesignerDialog"
    title: "Upstream RxMER Designer"
    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    // Presentation geometry; independent of scientific grid and capture limits.
    readonly property real preferredWidth: 1180
    readonly property real preferredHeight: 780
    readonly property real windowMargin: 24
    readonly property real sectionSpacing: 12
    readonly property real fieldSpacing: 8
    readonly property real twoPaneBreakpoint: 850
    readonly property real editorPaneWidth: 420
    readonly property real compactEditorHeight: 155
    readonly property real plotHeight: 330
    // UI unit conversion only; the Rust operation validates all frequency inputs.
    readonly property int hertzPerMegahertz: 1000000
    readonly property real maximumWireMhz: limits.maximum_frequency_hz / hertzPerMegahertz
    readonly property real oneHertzInMhz: 1 / hertzPerMegahertz
    // Editable example presets, separate from backend domains and run noise seeds.
    readonly property real exampleFlatDb: 35
    readonly property real exampleDeviationDb: 1.5
    readonly property int exampleRandomSeed: 41
    readonly property real exampleTiltDb: -4
    readonly property real exampleRippleDb: 2
    readonly property real exampleRippleSpacingMhz: 5
    readonly property real exampleNotchCenterMhz: 20
    readonly property real exampleNotchWidthMhz: 2
    readonly property real exampleNotchDepthDb: 12
    readonly property real exampleNotchEdgeMhz: 0.25
    readonly property real exampleEchoDistanceMetres: 6.37
    readonly property real exampleVelocityFactor: 0.85
    readonly property string exampleOutputFolder: "upstream-rxmer-design"
    width: Math.min(preferredWidth, parent ? parent.width - windowMargin : preferredWidth)
    height: Math.min(preferredHeight, parent ? parent.height - windowMargin : preferredHeight)

    readonly property var draft: host && host.draftState && host.draftState.section === "rxmerDesigner" ? host.draftState : ({})
    readonly property var limits: draft.options && draft.options.designer_limits ? draft.options.designer_limits : ({})
    readonly property var carrierSpacings: draft.options && draft.options.carrier_spacings_khz ? draft.options.carrier_spacings_khz : []
    readonly property var nativeView: host && host.upstreamState ? host.upstreamState.rxmer_designer_view : null
    readonly property var preview: nativeView && nativeView.view ? nativeView.view : ({})
    readonly property bool busy: !!host && !!host.upstreamState && (!!host.upstreamState.preparing || !!host.upstreamState.busy || !!host.upstreamState.application_busy)
    readonly property bool nativePresentationRejected: !!host && host.presentationRejected === true
    readonly property bool fieldsAdmitted: coverage.textAdmitted && !!coverage.value
    readonly property var form: coverage.value || ({token:"",basis:{},request:"",labels:{},status:"",error:"",saved:""})
    readonly property string currentRequest: coverage.rejected ? "" : form.request || ""
    readonly property bool currentDraft: !!form.token && form.token === draft.token
        && (draft.outcome === "editing" || draft.outcome === "rejected")
    readonly property string loadedSourceId: form.token && form.token === draft.token ? draft.options?.loaded_rxmer_id || "" : ""
    readonly property bool loadedSource: loadedSourceId.length > 0
    readonly property bool supportsVariation: loadedSource || sourceMode.currentIndex === 0
    readonly property bool cmtsInitialGrid: currentDraft && draft.options?.initial_grid_from_cmts === true
    readonly property bool gridReadOnly: loadedSource || cmtsInitialGrid
    readonly property bool previewCurrent: currentDraft && plottedCurrent && !!currentRequest
        && preview.request === currentRequest && !busy && !nativePresentationRejected && !coverage.rejected
    readonly property var visiblePlot: currentDraft ? form.plot : null
    // Coalesce consecutive keystrokes before dispatching bounded native work.
    readonly property int liveEditDelayMs: 150
    property bool calculationQueued: false
    property bool awaitingCalculation: false
    property bool plottedCurrent: false
    readonly property string draftDiagnostic: draft.error || ""
    property PresentationOwner presentationCoverage: PresentationOwner { id: coverage; theme: dialog.theme }
    property int selectedEdit: -1
    readonly property int maximumEdits: limits.maximum_value_edits || 0
    property bool initialized: false
    onPreviewChanged: if (initialized) Qt.callLater(settleCalculation)
    onBusyChanged: if (initialized) Qt.callLater(settleCalculation)
    onNativePresentationRejectedChanged: if (initialized) Qt.callLater(settleCalculation)
    onDraftDiagnosticChanged: if (initialized) Qt.callLater(settleCalculation)

    /** Keep the original native token/baseline while preparing bounded text controls. */
    function initialize() {
        initialized = false
        calculationQueued = false
        awaitingCalculation = false
        plottedCurrent = false
        if (!draft.values || !draft.values["field/0"] || !limits.request_bytes) { return false }
        const source = JSON.parse(draft.values["field/0"])
        if (!coverage.replace({token:draft.token || "",basis:source,request:"",error:"",calculationError:"",status:"",saved:"",plot:null,
                edits:[],editRows:[],labels:{sources:["New flat sequence","Explicit readings"],spacings:carrierSpacings.map(value => String(value)),policies:["Reject","Clamp"],scopes:draft.options?.loaded_rxmer_id ? ["This source"] : ["All captures","Capture 1"]}})) { return false }
        const request = source.request
        sourceMode.currentIndex = request.values.kind === "flat" ? 0 : 1
        flatDb.text = String(request.values.mer_db === undefined ? exampleFlatDb : request.values.mer_db)
        explicitReadings.text = loadedSource ? "" : JSON.stringify(request.values.readings_db || [])
        missing.text = JSON.stringify(request.values.missing_subcarriers || [])
        spacing.currentIndex = carrierSpacings.indexOf(request.subcarrier_spacing_khz)
        first.text = String(request.first_active_subcarrier)
        count.text = String(request.values.count || (request.values.readings_db || []).length)
        zeroHz.text = String(request.subcarrier_zero_hz)
        ccap.text = request.ccap_id
        cm.text = macText(request.cm_mac)
        rpd.text = macText(request.rpd_id)
        port.text = String(request.rpd_port)
        interfaceIndex.text = String(request.if_index)
        epoch.text = String(request.capture_time_epoch_seconds)
        averages.text = String(request.number_of_averages)
        preEq.checked = request.pre_eq_enabled === true
        rangePolicy.currentIndex = request.range_policy === "clamp" ? 1 : 0
        const rules = source.recipe || {}
        randomVariation.checked = !!rules.random_variation
        tilt.checked = !!rules.tilt
        ripple.checked = !!rules.ripple
        notch.checked = !!rules.notch
        echoMode.checked = rules.ripple?.spacing?.mode === "echo_distance"
        deviation.text = String(rules.random_variation?.standard_deviation_db ?? exampleDeviationDb)
        seed.text = String(rules.random_variation?.seed ?? exampleRandomSeed)
        tiltDb.text = String(rules.tilt?.tilt_db ?? exampleTiltDb)
        rippleDb.text = String(rules.ripple?.peak_to_peak_db ?? exampleRippleDb)
        rippleSpacing.text = String(rules.ripple?.spacing?.mode === "frequency"
                ? rules.ripple.spacing.spacing_hz / hertzPerMegahertz : exampleRippleSpacingMhz)
        distance.text = String(rules.ripple?.spacing?.distance_metres ?? exampleEchoDistanceMetres)
        velocityFactor.text = String(rules.ripple?.spacing?.velocity_factor ?? exampleVelocityFactor)
        notchCenter.text = String(rules.notch ? rules.notch.center_hz / hertzPerMegahertz : exampleNotchCenterMhz)
        notchWidth.text = String(rules.notch ? rules.notch.bandwidth_hz / hertzPerMegahertz : exampleNotchWidthMhz)
        notchDepth.text = String(rules.notch?.depth_db ?? exampleNotchDepthDb)
        notchEdge.text = String(rules.notch ? rules.notch.edge_hz / hertzPerMegahertz : exampleNotchEdgeMhz)
        outputName.text = exampleOutputFolder
        selectedEdit = -1
        editScope.currentIndex = 0
        editFirst.text = ""; editLast.text = ""; editDb.text = loadedSource ? "" : flatDb.text
        const restored = (source.recipe && source.recipe.edits) || []
        if (restored.length > maximumEdits) { return false }
        const admitted = coverage.reserveTextFields([flatDb, explicitReadings, missing, first, count, zeroHz,
            ccap, cm, rpd, port, interfaceIndex, epoch, averages, deviation, seed, tiltDb,
            rippleDb, rippleSpacing, distance, velocityFactor, notchCenter, notchWidth,
            notchDepth, notchEdge, editFirst, editLast, editDb, outputName])
        initialized = admitted
        return admitted && refreshRequest(restored.map(edit => ({scope:edit.scope, first_hz:String(edit.first_hz), last_hz:String(edit.last_hz), value_db:String(edit.value_db)})))
    }

    /** Admit serialized edits and derived feedback before keeping persistent copies. */
    function refreshRequest(nextEdits = form.edits, calculationError = form.calculationError) {
        if (!initialized) return false
        const request = makeRequest(nextEdits)
        const changed = request !== form.request
        const current = !changed && previewCurrent
        const error = changed ? "" : calculationError || ""
        const accepted = coverage.replace({token:form.token, basis:form.basis, labels:form.labels, request:request,
            edits:nextEdits, editRows:nextEdits.map(edit => editTable.displayRecord(edit, 1)),
            // Keep the last displayed curve until the latest edit has a native result.
            plot:current ? preview.plot : form.plot, calculationError:error, error:draftDiagnostic || error,
            status:!request ? "Complete the input fields to update the curve."
                : error ? "" : !current ? "Updating curve…"
                : preview.native_model_values ? "Native model precision. PNM export uses quarter-dB encoding."
                : "Values use quarter-dB file encoding.",
            saved:current && preview.saved_directory ? "Saved: " + preview.saved_directory : ""})
        if (changed) {
            plottedCurrent = false
            calculationQueued = accepted && !!request
            if (calculationQueued) liveUpdate.restart()
            else liveUpdate.stop()
        }
        return accepted
    }

    /** Format identity octets only; scientific interpretation remains native. */
    function macText(bytes) { return bytes.map(value => value.toString(16).padStart(2, "0")).join(":") }
    /** Convert editable hexadecimal identity spelling into the request's byte list. */
    function macBytes(text) {
        if (!/^(?:[0-9a-f]{2}:){5}[0-9a-f]{2}$/i.test(text)) throw new Error("Incomplete MAC address")
        return text.split(":").map(value => parseInt(value, 16))
    }
    /** Preserve empty/invalid decimal drafts for native rejection instead of coercing zero. */
    function numberInput(text) { return text.trim().length ? Number(text) : NaN }
    /** Incomplete text is an editing state; only finite numbers enter a native request. */
    function requestNumber(text) {
        const value = numberInput(text)
        if (!Number.isFinite(value)) throw new Error("Incomplete numerical field")
        return value
    }
    /** Serialize explicit input fields; this performs no RxMER or resource calculations. */
    function makeRequest(valueEdits) {
        if (!coverage.value || !coverage.value.basis.request) { return "" }
        try {
            // Loaded wire identity, grid and original readings stay with the native draft.
            const request = loadedSource ? form.basis.request : Object.assign({}, form.basis.request, {
                subcarrier_spacing_khz:carrierSpacings[spacing.currentIndex],
                subcarrier_zero_hz:requestNumber(zeroHz.text), first_active_subcarrier:requestNumber(first.text),
                ccap_id:ccap.text, cm_mac:macBytes(cm.text), rpd_id:macBytes(rpd.text),
                rpd_port:requestNumber(port.text), if_index:requestNumber(interfaceIndex.text),
                capture_time_epoch_seconds:requestNumber(epoch.text), number_of_averages:requestNumber(averages.text),
                pre_eq_enabled:preEq.checked, range_policy:rangePolicy.currentIndex === 1 ? "clamp" : "reject",
                values:sourceMode.currentIndex === 0 ? {kind:"flat",mer_db:requestNumber(flatDb.text),count:requestNumber(count.text),missing_subcarriers:JSON.parse(missing.text)}
                    : {kind:"samples",readings_db:JSON.parse(explicitReadings.text)}
            })
            const original = form.basis.recipe || {}
            const all = {mode:"all"}
            const recipe = {
                random_variation:randomVariation.checked && supportsVariation ? {standard_deviation_db:requestNumber(deviation.text),seed:requestNumber(seed.text)} : null,
                tilt:tilt.checked ? {scope:original.tilt?.scope || all,tilt_db:requestNumber(tiltDb.text)} : null,
                ripple:ripple.checked ? {scope:original.ripple?.scope || all,peak_to_peak_db:requestNumber(rippleDb.text),spacing:echoMode.checked
                    ? {mode:"echo_distance",distance_metres:requestNumber(distance.text),velocity_factor:requestNumber(velocityFactor.text)}
                    : {mode:"frequency",spacing_hz:Math.round(requestNumber(rippleSpacing.text)*hertzPerMegahertz)}} : null,
                notch:notch.checked ? {scope:original.notch?.scope || all,center_hz:Math.round(requestNumber(notchCenter.text)*hertzPerMegahertz),bandwidth_hz:Math.round(requestNumber(notchWidth.text)*hertzPerMegahertz),depth_db:requestNumber(notchDepth.text),edge_hz:Math.round(requestNumber(notchEdge.text)*hertzPerMegahertz)} : null,
                edits:valueEdits.map(edit => ({scope:edit.scope, first_hz:requestNumber(edit.first_hz),
                    last_hz:requestNumber(edit.last_hz), value_db:requestNumber(edit.value_db)}))
            }
            return JSON.stringify({format:form.basis.format,schema_version:form.basis.schema_version,source:form.basis.source,request:request,recipe:recipe})
        } catch (_) { return "" }
    }

    // A CMTS design represents one capture. Keep an explicitly selected one-based
    // scope in a restored or edited record even when it addresses that same capture.
    function selectValueEdit(index) {
        const edit = form.edits[index]
        if (!fieldsAdmitted || !edit) { return }
        editScope.currentIndex = edit.scope.mode === "range" ? 1 : 0
        editFirst.text = edit.first_hz; editLast.text = edit.last_hz; editDb.text = edit.value_db
        selectedEdit = index
        editFirst.forceActiveFocus()
    }
    function storeValueEdit() {
        if (!fieldsAdmitted || (selectedEdit < 0 && form.edits.length >= maximumEdits)) { return }
        const next = form.edits.slice()
        const edit = {scope:editScope.currentIndex === 1 ? {mode:"range",first:1,last:1} : {mode:"all"},
                      first_hz:editFirst.text, last_hz:editLast.text, value_db:editDb.text}
        if (selectedEdit < 0) { next.push(edit) }
        else { next[selectedEdit] = edit }
        if (refreshRequest(next)) { selectedEdit = -1 }
    }
    function removeValueEdit(index) {
        if (!fieldsAdmitted || index < 0 || index >= form.edits.length) { return }
        const next = form.edits.slice()
        next.splice(index, 1)
        if (refreshRequest(next)) {
            if (selectedEdit === index) { selectedEdit = -1 }
            else if (selectedEdit > index) { selectedEdit-- }
        }
    }

    /** Forward an exact accepted preview request through the original draft token. */
    function applyDesign() {
        if (!previewCurrent || draft.can_apply !== true || !form.token) { return false }
        return host.applyDraft("rxmerDesigner", form.token, {"field/0":currentRequest})
    }
    /** Consume control outcomes even when optional presentation admission rejects. */
    function receiveControl(value) {
        if (!opened || !form.token || value.token !== form.token) { return }
        if (value.outcome === "accepted") { close() }
    }
    /** Submit the latest valid request once the worker can accept it. */
    function updateCurve() {
        if (!calculationQueued || awaitingCalculation || busy || !opened || !currentDraft
                || nativePresentationRejected || !fieldsAdmitted || !currentRequest) return
        calculationQueued = false
        awaitingCalculation = true
        const error = host.previewRxmerDesign(currentRequest)
        if (error) {
            awaitingCalculation = false
            refreshRequest(form.edits, error)
        } else {
            Qt.callLater(settleCalculation)
        }
    }

    /** Publish a complete, matching calculation and dispatch any superseding edit. */
    function settleCalculation() {
        if (!initialized || !opened || !currentDraft || busy || nativePresentationRejected) return
        let error = form.calculationError
        if (awaitingCalculation) {
            awaitingCalculation = false
            if (!calculationQueued && currentRequest) {
                error = host.upstreamState.error || ""
                plottedCurrent = !error && !!preview.plot && preview.request === currentRequest
            }
        }
        refreshRequest(form.edits, error)
        if (calculationQueued && !liveUpdate.running) updateCurve()
    }
    Timer { id: liveUpdate; interval: dialog.liveEditDelayMs; onTriggered: dialog.updateCurve() }
    onOpened: initialize()
    onAboutToHide: {
        liveUpdate.stop()
        calculationQueued = false
        awaitingCalculation = false
        plottedCurrent = false
    }
    onClosed: {
        initialized = false
        if (host && currentDraft) {
            host.cancelRxmerDesign()
            if (form.token) { host.cancelDraft(form.token) }
        }
        coverage.clear()
    }
    Component.onDestruction: if (coverage) { coverage.clear() }

    component Input: TextField {
        maximumLength: dialog.limits.scalar_characters || 0
        enabled: dialog.fieldsAdmitted
        Layout.fillWidth: true
        selectByMouse: true
        color: dialog.theme.text
        onTextEdited: dialog.refreshRequest()
    }
    // All steps edit the same draft text as typing. Rust still admits the complete recipe.
    component SteppedInput: RowLayout {
        id: row
        required property string fieldName
        required property string description
        required property real increment
        required property real lowerBound
        required property real upperBound
        property alias text: field.text
        property alias maximumLength: field.maximumLength
        readonly property real current: dialog.numberInput(text)
        readonly property bool inRange: Number.isFinite(current) && current >= lowerBound && current <= upperBound
        function canStep(delta) {
            return enabled && dialog.fieldsAdmitted && inRange && current + delta >= lowerBound && current + delta <= upperBound
        }
        function step(delta) {
            if (canStep(delta)) {
                text = String(current + delta)
                dialog.refreshRequest()
            }
        }
        Input {
            id: field
            objectName: row.fieldName
            Accessible.name: row.description
            Layout.minimumWidth: 0
            Keys.onUpPressed: row.step(row.increment)
            Keys.onDownPressed: row.step(-row.increment)
        }
        StepButtons {
            theme: dialog.theme
            namePrefix: row.fieldName
            canIncrease: row.canStep(row.increment)
            canDecrease: row.canStep(-row.increment)
            increaseDescription: "Increase " + row.description
            decreaseDescription: "Decrease " + row.description
            onIncreaseRequested: row.step(row.increment)
            onDecreaseRequested: row.step(-row.increment)
        }
    }
    component Caption: Label { color: dialog.theme.muted; wrapMode: Text.WordWrap }

    contentItem: ColumnLayout {
        spacing: dialog.sectionSpacing
        GridLayout {
            id: panes
            Layout.fillWidth: true; Layout.fillHeight: true
            columns: dialog.availableWidth >= dialog.twoPaneBreakpoint ? 2 : 1
            columnSpacing: dialog.sectionSpacing
            rowSpacing: dialog.fieldSpacing
            ScrollView {
                id: editors
                objectName: "usDesignerEffectsScroll"
                Layout.minimumWidth: 0; Layout.minimumHeight: 0
                Layout.preferredWidth: dialog.editorPaneWidth
                Layout.fillWidth: panes.columns === 1
                Layout.fillHeight: true
                Layout.preferredHeight: panes.columns === 1 ? dialog.compactEditorHeight : dialog.preferredHeight
                clip: true
                contentWidth: availableWidth
                ScrollBar.horizontal.policy: ScrollBar.AlwaysOff
                ColumnLayout {
                    width: editors.availableWidth
                    spacing: dialog.fieldSpacing
                    ConfigurationHeader { theme: dialog.theme }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Baseline source"
                        RowLayout {
                            ComboBox {
                                id: sourceMode; objectName: "usDesignerSource"
                                visible: !dialog.loadedSource
                                Layout.fillWidth: true; model: dialog.form.labels.sources || []
                                enabled: dialog.fieldsAdmitted; Accessible.name: "CMTS RxMER baseline source"
                                onActivated: dialog.refreshRequest()
                            }
                            Label {
                                objectName: "usDesignerLoadedSource"
                                visible: dialog.loadedSource; Layout.fillWidth: true
                                text: "Loaded RxMER · ID " + dialog.loadedSourceId
                                color: dialog.theme.text; wrapMode: Text.Wrap
                            }
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Flat RxMER"; unit: "dB"; visible: !dialog.loadedSource
                        Input {id:flatDb;objectName:"usDesignerFlatDb";enabled:dialog.fieldsAdmitted && sourceMode.currentIndex === 0;Accessible.name:"Flat RxMER in dB"}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Carrier spacing"; unit: "kHz"
                        ComboBox {id:spacing;objectName:"usDesignerSpacing";Accessible.name:"Carrier spacing in kHz";Layout.fillWidth:true;model:dialog.form.labels.spacings || [];enabled:dialog.fieldsAdmitted && !dialog.gridReadOnly;onActivated:dialog.refreshRequest()}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "First physical carrier"
                        Input {id:first;objectName:"usDesignerFirst";readOnly:dialog.gridReadOnly;Accessible.name:"First physical carrier"}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Reading count"
                        Input {id:count;objectName:"usDesignerCount";enabled:dialog.fieldsAdmitted && (sourceMode.currentIndex === 0 || dialog.gridReadOnly);readOnly:dialog.gridReadOnly;Accessible.name:"Reading count"}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Carrier zero"; unit: "Hz"
                        Input {id:zeroHz;objectName:"usDesignerZeroHz";readOnly:dialog.gridReadOnly;Accessible.name:"Physical carrier zero frequency in Hz"}
                    }
                    Label { text: "Starting variation"; color: dialog.theme.accent; font.bold: true }
                    CheckBox {id:randomVariation;objectName:"usDesignerRandom";text:"Random variation";enabled:dialog.fieldsAdmitted && dialog.supportsVariation;onToggled:dialog.refreshRequest()}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Standard deviation"; unit: "dB"
                        enabled:randomVariation.checked && randomVariation.enabled
                        SteppedInput {
                            id: deviation; fieldName: "usDesignerDeviation"; text: String(dialog.exampleDeviationDb)
                            description: "Random standard deviation in dB"; increment: Steps.randomDeviationStepDb
                            lowerBound: 0; upperBound: Number(dialog.limits.maximum_random_standard_deviation_db)
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Random seed"
                        enabled:randomVariation.checked && randomVariation.enabled
                        Input {id:seed;objectName:"usDesignerSeed";text:String(dialog.exampleRandomSeed);Accessible.name:"Independent random seed"}
                    }
                    Label { text: "Frequency effects"; color: dialog.theme.accent; font.bold: true }
                    CheckBox {id:tilt;objectName:"usDesignerTilt";text:"RxMER tilt";enabled:dialog.fieldsAdmitted;onToggled:dialog.refreshRequest()}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "High minus low tilt"; unit: "dB"
                        enabled:tilt.checked
                        SteppedInput {
                            id: tiltDb; fieldName: "usDesignerTiltDb"; text: String(dialog.exampleTiltDb)
                            description: "Signed high minus low frequency tilt in dB"; increment: Steps.tiltStepDb
                            enabled:dialog.fieldsAdmitted && tilt.checked
                            lowerBound: -dialog.limits.maximum_absolute_tilt_db; upperBound: Number(dialog.limits.maximum_absolute_tilt_db)
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Tilt direction"
                        enabled: tilt.checked
                        WorkbenchActionButton {
                            theme: dialog.theme; objectName: "usDesignerTiltDirection"; compact: true
                            text: Number(tiltDb.text) < 0 ? "Low ← High" : "Low → High"
                            enabled: tiltDb.canStep(0) && Number(tiltDb.text) !== 0
                            Accessible.name: "Reverse RxMER tilt direction"
                            onClicked: { tiltDb.text = String(-Number(tiltDb.text)); dialog.refreshRequest() }
                            ToolTip.delay: theme.tooltipDelayMs; ToolTip.visible: hovered || visualFocus
                            ToolTip.text: "Reverse the tilt while keeping its magnitude. The arrow points toward the higher MER edge."
                        }
                    }
                    CheckBox {id:ripple;objectName:"usDesignerRipple";text:"Ripple";enabled:dialog.fieldsAdmitted;onToggled:dialog.refreshRequest()}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Peak-to-peak ripple"; unit: "dB"
                        enabled:ripple.checked
                        SteppedInput {
                            id: rippleDb; fieldName: "usDesignerRippleDb"; text: String(dialog.exampleRippleDb)
                            description: "Ripple peak to peak in dB"; increment: Steps.rippleDepthStepDb
                            lowerBound: 0; upperBound: Number(dialog.limits.maximum_ripple_peak_to_peak_db)
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Crest spacing"; unit: "MHz"
                        enabled:ripple.checked
                        SteppedInput {
                            id: rippleSpacing; fieldName: "usDesignerRippleSpacing"; text: String(dialog.exampleRippleSpacingMhz)
                            description: "Ripple crest spacing in MHz"; increment: Steps.rippleSpacingStepMhz
                            enabled:dialog.fieldsAdmitted && !echoMode.checked
                            lowerBound: dialog.oneHertzInMhz; upperBound: dialog.maximumWireMhz
                        }
                    }
                    CheckBox {id:echoMode;objectName:"usDesignerEchoMode";text:"Use echo-distance spacing helper";enabled:dialog.fieldsAdmitted && ripple.checked;onToggled:dialog.refreshRequest()}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Echo distance"; unit: "m"
                        visible:echoMode.checked;enabled:ripple.checked
                        Input {id:distance;text:String(dialog.exampleEchoDistanceMetres);Accessible.name:"Echo helper distance in metres"}
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Velocity factor"
                        visible:echoMode.checked;enabled:ripple.checked
                        Input {id:velocityFactor;text:String(dialog.exampleVelocityFactor);Accessible.name:"Echo helper velocity factor"}
                    }
                    CheckBox {id:notch;objectName:"usDesignerNotch";text:"LTE / 5G-style notch";enabled:dialog.fieldsAdmitted;onToggled:dialog.refreshRequest()}
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch center"; unit: "MHz"
                        enabled:notch.checked
                        SteppedInput {
                            id: notchCenter; fieldName: "usDesignerNotchCenter"; text: String(dialog.exampleNotchCenterMhz)
                            description: "Notch center in MHz"; increment: Steps.notchCenterStepMhz
                            lowerBound: 0; upperBound: dialog.maximumWireMhz
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch width"; unit: "MHz"
                        enabled:notch.checked
                        SteppedInput {
                            id: notchWidth; fieldName: "usDesignerNotchWidth"; text: String(dialog.exampleNotchWidthMhz)
                            description: "Notch width in MHz"; increment: Steps.notchWidthStepMhz
                            lowerBound: dialog.oneHertzInMhz; upperBound: dialog.maximumWireMhz
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch depth"; unit: "dB"
                        enabled:notch.checked
                        SteppedInput {
                            id: notchDepth; fieldName: "usDesignerNotchDepth"; text: String(dialog.exampleNotchDepthDb)
                            description: "Notch depth in dB"; increment: Steps.notchDepthStepDb
                            lowerBound: 0; upperBound: Number(dialog.limits.maximum_notch_depth_db)
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Notch edge"; unit: "MHz"
                        enabled:notch.checked
                        SteppedInput {
                            id: notchEdge; fieldName: "usDesignerNotchEdge"; text: String(dialog.exampleNotchEdgeMhz)
                            description: "Notch edge width in MHz"; increment: Steps.notchEdgeStepMhz
                            lowerBound: 0; upperBound: Number(notchWidth.text) / 2
                        }
                    }
                    Label { text: "Exact value edits"; color: dialog.theme.accent; font.bold: true }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "First carrier center"; unit: "Hz"
                        Input { id: editFirst; objectName:"usDesignerEditFirst"; Accessible.name: "First carrier center in Hz"; onTextEdited: {} }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Last carrier center"; unit: "Hz"
                        Input { id: editLast; objectName:"usDesignerEditLast"; Accessible.name: "Last carrier center in Hz"; onTextEdited: {} }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Replacement RxMER"; unit: "dB"
                        Input { id: editDb; objectName:"usDesignerEditDb"; Accessible.name: "Replacement RxMER in dB"; onTextEdited: {} }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "Capture scope"
                        ComboBox { id:editScope; objectName:"usDesignerEditScope"; Accessible.name:"Exact-value edit capture scope"; model:dialog.form.labels.scopes || []; enabled:dialog.fieldsAdmitted }
                    }
                    RowLayout {
                        WorkbenchActionButton {
                            theme:dialog.theme; objectName:"usDesignerAddEdit"
                            text:dialog.selectedEdit < 0 ? "Add value edit" : "Update value edit"
                            enabled:dialog.fieldsAdmitted && (dialog.selectedEdit >= 0 || dialog.maximumEdits > 0 && (dialog.form.edits || []).length < dialog.maximumEdits)
                            onClicked:dialog.storeValueEdit()
                        }
                        WorkbenchActionButton {
                            theme:dialog.theme; visible:dialog.selectedEdit >= 0; text:"Cancel edit"
                            onClicked:dialog.selectedEdit = -1
                        }
                    }
                    RxmerValueEditTable {
                        id:editTable; theme:dialog.theme; frequencyUnit:"Hz"; objectName:"usDesignerEditTable"
                        records: dialog.form.editRows || []
                        visible: records.length > 0
                        onEditRequested: index => dialog.selectValueEdit(index)
                        onRemoveRequested: index => dialog.removeValueEdit(index)
                    }
                    CheckBox {id:metadata;objectName:"usDesignerMetadata";text:"CMTS metadata and advanced inputs";enabled:dialog.fieldsAdmitted}
                    ColumnLayout {
                        visible:metadata.checked;enabled:!dialog.loadedSource;Layout.fillWidth:true;spacing:0
                        ConfigurationHeader { theme: dialog.theme }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "CCAP ID"
                            Input {id:ccap;objectName:"usDesignerCcap";maximumLength:dialog.limits.metadata_characters || 0;placeholderText:dialog.loadedSource && !text.length ? "Original binary identity retained" : "";Accessible.name:"CCAP identity"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "CM MAC"
                            Input {id:cm;readOnly:dialog.gridReadOnly;objectName:"usDesignerCm";Accessible.name:"CM MAC in hexadecimal"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "RPD ID"
                            Input {id:rpd;Accessible.name:"RPD identity in hexadecimal"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "RPD port"
                            Input {id:port;Accessible.name:"RPD port"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "Interface index"
                            Input {id:interfaceIndex;Accessible.name:"Upstream interface index"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "Capture epoch"; unit: "s"
                            Input {id:epoch;Accessible.name:"Synthetic capture epoch seconds"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "Number of averages"
                            Input {id:averages;Accessible.name:"Number of averages metadata"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "Pre-Eq enabled"
                            CheckBox {id:preEq;Accessible.name:"Pre-Eq enabled";onToggled:dialog.refreshRequest()}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "Range policy"
                            ComboBox {id:rangePolicy;Accessible.name:"Output range policy";Layout.fillWidth:true;model:dialog.form.labels.policies || [];onActivated:dialog.refreshRequest()}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "Missing physical carrier indices (JSON)"; visible: !dialog.loadedSource
                            Input {id:missing;readOnly:dialog.gridReadOnly;objectName:"usDesignerMissing";maximumLength:dialog.limits.request_bytes || 0;Accessible.name:"Missing physical carrier indices as JSON"}
                        }
                        ConfigurationRow {
                            theme: dialog.theme; parameter: "Explicit readings (JSON)"; unit: "dB"; visible: !dialog.loadedSource
                            Input {id:explicitReadings;objectName:"usDesignerReadings";maximumLength:dialog.limits.request_bytes || 0;enabled:dialog.fieldsAdmitted && sourceMode.currentIndex === 1;Accessible.name:"Explicit dB and null readings as JSON"}
                        }
                    }
                    ConfigurationRow {
                        theme: dialog.theme; parameter: "New output folder"
                        Input {id:outputName;objectName:"usDesignerOutputName";text:dialog.exampleOutputFolder;maximumLength:dialog.limits.output_name_characters || 0;Accessible.name:"New output bundle folder name"}
                    }
                    Label {visible:!!dialog.form.saved;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;color:dialog.theme.accent;text:dialog.form.saved}
                }
            }
            ColumnLayout {
                Layout.fillWidth: true; Layout.fillHeight: true; Layout.minimumWidth: 0
                spacing: dialog.fieldSpacing
                LoadingOverlayControls {
                    id: overlayControls; theme: dialog.theme; Layout.fillWidth: true
                    heading: "OFDMA IUC Profiles"; prefix: "IUC"
                    inventory: dialog.currentDraft ? dialog.draft.options?.loading_overlay : null
                    imported: dialog.loadedSource
                }
                RowLayout {
                    Layout.fillWidth: true
                    Item { Layout.fillWidth: true }
                    WorkbenchActionButton {
                        objectName: "usDesignerFullSpan"; theme: dialog.theme
                        text: "Full Span"; enabled: !!dialog.visiblePlot && !dialog.busy
                        onClicked: dialog.host.plotRxmerDesign(0, 0)
                    }
                }
                MeasurementPlot {
                    objectName: "usDesignerPlot"; overlay: overlayControls
                    Layout.minimumWidth: 0; Layout.fillWidth: true; Layout.fillHeight: true
                    Layout.preferredHeight: dialog.plotHeight
                    theme: dialog.theme
                    viewport: dialog.visiblePlot || ({points:[],x_ticks:[],y_ticks:[],bands:[],axis_label:"Designed upstream RxMER (dB)",frequency_label:"Original physical subcarrier index"})
                    enabled: !!dialog.visiblePlot && !dialog.busy
                    onViewportRequested: function(start, count) { dialog.host.plotRxmerDesign(start, count) }
                }
                Caption { Layout.fillWidth: true; visible: text.length > 0; text: dialog.form.status }
                Caption {
                    objectName: "usDesignerApplyScope"
                    Layout.fillWidth: true
                    text: dialog.loadedSource && dialog.form.basis?.source?.kind === "measured"
                        ? "Apply edits this source and preserves the original capture."
                        : dialog.loadedSource ? "Apply updates this source in the current playback."
                        : dialog.cmtsInitialGrid ? "Carrier grid and CM MAC are set by the CMTS configuration."
                        : "Synthetic CMTS probe RxMER · Capture association is validated separately."
                }
            }
        }
        Label {Layout.fillWidth:true;wrapMode:Text.WordWrap;color:dialog.theme.statusError;text:dialog.form.error;visible:text.length > 0}
    }
    footer: ApplyCancelFooter {
        theme:dialog.theme
        applyObjectName:"usDesignerApply"
        cancelObjectName:"usDesignerCancel"
        applyEnabled:dialog.previewCurrent && dialog.draft.can_apply === true && dialog.fieldsAdmitted
        onApplied:dialog.applyDesign()
        onCancelled:dialog.close()
        WorkbenchActionButton {objectName:"usDesignerSave";theme:dialog.theme;text:"Save";enabled:dialog.previewCurrent && dialog.fieldsAdmitted;onClicked:dialog.host.saveRxmerDesign(outputName.text)}
    }
}
