/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound

import QtQuick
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
    readonly property real minimumEditorWidth: 350
    readonly property real plotHeight: 330
    // UI unit conversion only; the Rust operation validates all frequency inputs.
    readonly property int hertzPerMegahertz: 1000000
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
    readonly property bool fieldsAdmitted: coverage.textAdmitted && !!coverage.value
    readonly property var form: coverage.value || ({token:"",basis:{},request:"",labels:{},status:"",error:"",saved:""})
    readonly property string currentRequest: coverage.rejected ? "" : form.request || ""
    readonly property bool previewCurrent: !!currentRequest && preview.request === currentRequest && !busy
    readonly property string draftDiagnostic: draft.error || ""
    property PresentationOwner presentationCoverage: PresentationOwner { id: coverage; theme: dialog.theme }
    property bool initialized: false
    onPreviewChanged: if (initialized) { refreshRequest() }
    onBusyChanged: if (initialized) { refreshRequest() }
    onDraftDiagnosticChanged: if (initialized) { refreshRequest() }

    /** Keep the original native token/baseline while preparing bounded text controls. */
    function initialize() {
        initialized = false
        if (!draft.values || !draft.values["field/0"] || !limits.request_bytes) { return false }
        const source = JSON.parse(draft.values["field/0"])
        if (!coverage.replace({token:draft.token || "",basis:source,request:"",error:"",status:"",saved:"",
                labels:{sources:["New flat sequence","Explicit readings"],spacings:carrierSpacings.map(value => value + " kHz"),policies:["Reject","Clamp"]}})) { return false }
        const request = source.request
        sourceMode.currentIndex = request.values.kind === "flat" ? 0 : 1
        flatDb.text = String(request.values.mer_db === undefined ? exampleFlatDb : request.values.mer_db)
        explicitReadings.text = JSON.stringify(request.values.readings_db || [])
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
        randomVariation.checked = false; tilt.checked = false; ripple.checked = false; notch.checked = false
        deviation.text = String(exampleDeviationDb)
        seed.text = String(exampleRandomSeed)
        tiltDb.text = String(exampleTiltDb)
        rippleDb.text = String(exampleRippleDb)
        rippleSpacing.text = String(exampleRippleSpacingMhz)
        distance.text = String(exampleEchoDistanceMetres)
        velocityFactor.text = String(exampleVelocityFactor)
        notchCenter.text = String(exampleNotchCenterMhz)
        notchWidth.text = String(exampleNotchWidthMhz)
        notchDepth.text = String(exampleNotchDepthDb)
        notchEdge.text = String(exampleNotchEdgeMhz)
        outputName.text = exampleOutputFolder
        edits.text = "[]"
        const admitted = coverage.reserveTextFields([flatDb, explicitReadings, missing, first, count, zeroHz,
            ccap, cm, rpd, port, interfaceIndex, epoch, averages, deviation, seed, tiltDb,
            rippleDb, rippleSpacing, distance, velocityFactor, notchCenter, notchWidth,
            notchDepth, notchEdge, edits, outputName])
        initialized = admitted
        return admitted && refreshRequest()
    }

    /** Admit serialized edits and derived feedback before keeping persistent copies. */
    function refreshRequest() {
        if (!initialized) { return false }
        const request = makeRequest()
        return coverage.replace({token:form.token,basis:form.basis,labels:form.labels,request:request,
            status:busy ? "Preparing upstream work" : preview.request === request
                ? "Preview ready. Values use quarter-dB file encoding." : "Preview the current design before Apply or Save.",
            error:(host && host.upstreamState ? host.upstreamState.error : "") || draft.error || "",
            saved:preview.saved_directory ? "Saved: " + preview.saved_directory : ""})
    }

    /** Format identity octets only; scientific interpretation remains native. */
    function macText(bytes) { return bytes.map(value => value.toString(16).padStart(2, "0")).join(":") }
    /** Convert editable hexadecimal identity spelling into the request's byte list. */
    function macBytes(text) { return text.split(":").map(value => /^[0-9a-fA-F]{2}$/.test(value) ? parseInt(value, 16) : null) }
    /** Preserve empty/invalid decimal drafts for native rejection instead of coercing zero. */
    function numberInput(text) { return text.trim().length ? Number(text) : NaN }
    /** Serialize explicit input fields; this performs no RxMER or resource calculations. */
    function makeRequest() {
        if (!coverage.value || !coverage.value.basis.request) { return "" }
        try {
            const request = Object.assign({}, form.basis.request, {
                subcarrier_spacing_khz:carrierSpacings[spacing.currentIndex],
                subcarrier_zero_hz:numberInput(zeroHz.text), first_active_subcarrier:numberInput(first.text),
                ccap_id:ccap.text, cm_mac:macBytes(cm.text), rpd_id:macBytes(rpd.text),
                rpd_port:numberInput(port.text), if_index:numberInput(interfaceIndex.text),
                capture_time_epoch_seconds:numberInput(epoch.text), number_of_averages:numberInput(averages.text),
                pre_eq_enabled:preEq.checked, range_policy:rangePolicy.currentIndex === 1 ? "clamp" : "reject",
                values:sourceMode.currentIndex === 0 ? {kind:"flat",mer_db:numberInput(flatDb.text),count:numberInput(count.text),missing_subcarriers:JSON.parse(missing.text)}
                    : {kind:"samples",readings_db:JSON.parse(explicitReadings.text)}
            })
            const all = {mode:"all"}
            const recipe = {
                random_variation:randomVariation.checked && sourceMode.currentIndex === 0 ? {standard_deviation_db:numberInput(deviation.text),seed:numberInput(seed.text)} : null,
                tilt:tilt.checked ? {scope:all,tilt_db:numberInput(tiltDb.text)} : null,
                ripple:ripple.checked ? {scope:all,peak_to_peak_db:numberInput(rippleDb.text),spacing:echoMode.checked
                    ? {mode:"echo_distance",distance_metres:numberInput(distance.text),velocity_factor:numberInput(velocityFactor.text)}
                    : {mode:"frequency",spacing_hz:Math.round(numberInput(rippleSpacing.text)*hertzPerMegahertz)}} : null,
                notch:notch.checked ? {scope:all,center_hz:Math.round(numberInput(notchCenter.text)*hertzPerMegahertz),bandwidth_hz:Math.round(numberInput(notchWidth.text)*hertzPerMegahertz),depth_db:numberInput(notchDepth.text),edge_hz:Math.round(numberInput(notchEdge.text)*hertzPerMegahertz)} : null,
                edits:JSON.parse(edits.text)
            }
            return JSON.stringify({format:form.basis.format,schema_version:form.basis.schema_version,request:request,recipe:recipe})
        } catch (_) { return "" }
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
    onOpened: initialize()
    onClosed: {
        initialized = false
        if (host) {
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
    component Caption: Label { color: dialog.theme.muted; wrapMode: Text.WordWrap }

    contentItem: ScrollView {
        clip: true
        contentWidth: availableWidth
        ColumnLayout {
            width: parent.width
            spacing: dialog.sectionSpacing
            Label { text:"Design Synthetic CMTS RxMER"; color:dialog.theme.text; font.bold:true }
            GridLayout {
                Layout.fillWidth: true
                columns: width >= dialog.twoPaneBreakpoint ? 2 : 1
                columnSpacing: dialog.sectionSpacing
                ColumnLayout {
                    Layout.fillWidth: true
                    Layout.minimumWidth: dialog.minimumEditorWidth
                    spacing: dialog.fieldSpacing
                    ComboBox { id:sourceMode; objectName:"usDesignerSource"; Layout.fillWidth:true; model:dialog.form.labels.sources || []; enabled:dialog.fieldsAdmitted;onActivated:dialog.refreshRequest() }
                    GridLayout {
                        Layout.fillWidth:true; columns:2; columnSpacing:dialog.fieldSpacing
                        Caption {text:"Flat RxMER (dB)"}
                        Input {id:flatDb;objectName:"usDesignerFlatDb";enabled:dialog.fieldsAdmitted && sourceMode.currentIndex === 0;Accessible.name:"Flat RxMER in dB"}
                        Caption {text:"Carrier spacing"}
                        ComboBox {id:spacing;objectName:"usDesignerSpacing";Layout.fillWidth:true;model:dialog.form.labels.spacings || [];enabled:dialog.fieldsAdmitted;onActivated:dialog.refreshRequest()}
                        Caption {text:"First physical carrier"}
                        Input {id:first;objectName:"usDesignerFirst";Accessible.name:"First physical carrier"}
                        Caption {text:"Reading count"}
                        Input {id:count;objectName:"usDesignerCount";enabled:dialog.fieldsAdmitted && sourceMode.currentIndex === 0;Accessible.name:"Reading count"}
                        Caption {text:"Carrier zero (Hz)"}
                        Input {id:zeroHz;objectName:"usDesignerZeroHz";Accessible.name:"Physical carrier zero frequency in Hz"}
                    }
                    CheckBox {id:randomVariation;objectName:"usDesignerRandom";text:"Random variation";enabled:dialog.fieldsAdmitted && sourceMode.currentIndex === 0;onToggled:dialog.refreshRequest()}
                    GridLayout {
                        Layout.fillWidth:true;columns:4;enabled:randomVariation.checked && randomVariation.enabled
                        Caption {text:"Std dev (dB)"}
                        Input {id:deviation;objectName:"usDesignerDeviation";text:String(dialog.exampleDeviationDb);Accessible.name:"Random standard deviation in dB"}
                        Caption {text:"Seed"}
                        Input {id:seed;objectName:"usDesignerSeed";text:String(dialog.exampleRandomSeed);Accessible.name:"Independent random seed"}
                    }
                    RowLayout {
                        Layout.fillWidth:true
                        CheckBox {id:tilt;objectName:"usDesignerTilt";text:"RxMER tilt";enabled:dialog.fieldsAdmitted;onToggled:dialog.refreshRequest()}
                        Input {id:tiltDb;objectName:"usDesignerTiltDb";text:String(dialog.exampleTiltDb);enabled:dialog.fieldsAdmitted && tilt.checked;Accessible.name:"Signed high minus low frequency tilt in dB"}
                        Caption {text:"dB"}
                    }
                    CheckBox {id:ripple;objectName:"usDesignerRipple";text:"Ripple";enabled:dialog.fieldsAdmitted;onToggled:dialog.refreshRequest()}
                    GridLayout {
                        Layout.fillWidth:true;columns:2;enabled:ripple.checked
                        Caption {text:"Peak-to-peak (dB)"}
                        Input {id:rippleDb;objectName:"usDesignerRippleDb";text:String(dialog.exampleRippleDb);Accessible.name:"Ripple peak to peak in dB"}
                        Caption {text:"Crest spacing (MHz)"}
                        Input {id:rippleSpacing;objectName:"usDesignerRippleSpacing";text:String(dialog.exampleRippleSpacingMhz);enabled:dialog.fieldsAdmitted && !echoMode.checked;Accessible.name:"Ripple crest spacing in MHz"}
                    }
                    CheckBox {id:echoMode;objectName:"usDesignerEchoMode";text:"Use echo-distance spacing helper";enabled:dialog.fieldsAdmitted && ripple.checked;onToggled:dialog.refreshRequest()}
                    GridLayout {
                        visible:echoMode.checked;Layout.fillWidth:true;columns:4;enabled:ripple.checked
                        Caption {text:"Distance (m)"}
                        Input {id:distance;text:String(dialog.exampleEchoDistanceMetres);Accessible.name:"Echo helper distance in metres"}
                        Caption {text:"VF"}
                        Input {id:velocityFactor;text:String(dialog.exampleVelocityFactor);Accessible.name:"Echo helper velocity factor"}
                    }
                    CheckBox {id:notch;objectName:"usDesignerNotch";text:"LTE / 5G-style notch";enabled:dialog.fieldsAdmitted;onToggled:dialog.refreshRequest()}
                    GridLayout {
                        Layout.fillWidth:true;columns:4;enabled:notch.checked
                        Caption {text:"Center (MHz)"}
                        Input {id:notchCenter;objectName:"usDesignerNotchCenter";text:String(dialog.exampleNotchCenterMhz);Accessible.name:"Notch center in MHz"}
                        Caption {text:"Width (MHz)"}
                        Input {id:notchWidth;objectName:"usDesignerNotchWidth";text:String(dialog.exampleNotchWidthMhz);Accessible.name:"Notch width in MHz"}
                        Caption {text:"Depth (dB)"}
                        Input {id:notchDepth;objectName:"usDesignerNotchDepth";text:String(dialog.exampleNotchDepthDb);Accessible.name:"Notch depth in dB"}
                        Caption {text:"Edge (MHz)"}
                        Input {id:notchEdge;objectName:"usDesignerNotchEdge";text:String(dialog.exampleNotchEdgeMhz);Accessible.name:"Notch edge width in MHz"}
                    }
                }
                ColumnLayout {
                    Layout.fillWidth:true
                    Layout.alignment:Qt.AlignTop
                    spacing:dialog.fieldSpacing
                    MeasurementPlot {
                        objectName:"usDesignerPlot";Layout.fillWidth:true;Layout.preferredHeight:dialog.plotHeight
                        theme:dialog.theme;viewport:dialog.preview.plot || ({points:[],x_ticks:[],y_ticks:[],bands:[],axis_label:"Designed upstream RxMER (dB)",frequency_label:"Original physical subcarrier index"})
                        enabled:!!dialog.preview.plot && !dialog.busy
                        onViewportRequested:function(start,count) {dialog.host.plotRxmerDesign(start,count)}
                    }
                    Caption {objectName:"usDesignerLegend";text:"Dashed: starting values · Solid: designed"}
                    Label {Layout.fillWidth:true;wrapMode:Text.WordWrap;color:dialog.theme.muted;text:dialog.form.status}
                    CheckBox {id:metadata;objectName:"usDesignerMetadata";text:"CMTS Metadata and Advanced Inputs";enabled:dialog.fieldsAdmitted}
                    GridLayout {
                        visible:metadata.checked;Layout.fillWidth:true;columns:2
                        Caption {text:"CCAP ID"}
                        Input {id:ccap;objectName:"usDesignerCcap";maximumLength:dialog.limits.metadata_characters || 0;Accessible.name:"Synthetic CCAP identity"}
                        Caption {text:"CM MAC"}
                        Input {id:cm;objectName:"usDesignerCm";Accessible.name:"CM MAC in hexadecimal"}
                        Caption {text:"RPD ID"}
                        Input {id:rpd;Accessible.name:"RPD identity in hexadecimal"}
                        Caption {text:"RPD port"}
                        Input {id:port;Accessible.name:"RPD port"}
                        Caption {text:"Interface index"}
                        Input {id:interfaceIndex;Accessible.name:"Upstream interface index"}
                        Caption {text:"Epoch seconds"}
                        Input {id:epoch;Accessible.name:"Synthetic capture epoch seconds"}
                        Caption {text:"Averages metadata"}
                        Input {id:averages;Accessible.name:"Number of averages metadata"}
                        CheckBox {id:preEq;text:"Pre-Eq enabled";Layout.columnSpan:2;onToggled:dialog.refreshRequest()}
                        Caption {text:"Range policy"}
                        ComboBox {id:rangePolicy;Layout.fillWidth:true;model:dialog.form.labels.policies || [];onActivated:dialog.refreshRequest()}
                        Caption {text:"Missing carrier indices (JSON)"}
                        Input {id:missing;objectName:"usDesignerMissing";maximumLength:dialog.limits.request_bytes || 0;Accessible.name:"Missing physical carrier indices as JSON"}
                        Caption {text:"Explicit readings (JSON)"}
                        Input {id:explicitReadings;objectName:"usDesignerReadings";maximumLength:dialog.limits.request_bytes || 0;enabled:dialog.fieldsAdmitted && sourceMode.currentIndex === 1;Accessible.name:"Explicit dB and null readings as JSON"}
                        Caption {text:"Exact value edits (JSON)"}
                        Input {id:edits;objectName:"usDesignerEdits";maximumLength:dialog.limits.request_bytes || 0;Accessible.name:"Exact frequency value edits as JSON"}
                    }
                    RowLayout {
                        Layout.fillWidth:true
                        Caption {text:"New output folder"}
                        Input {id:outputName;objectName:"usDesignerOutputName";text:dialog.exampleOutputFolder;maximumLength:dialog.limits.output_name_characters || 0;Accessible.name:"New output bundle folder name"}
                    }
                    Label {visible:!!dialog.form.saved;Layout.fillWidth:true;wrapMode:Text.WrapAnywhere;color:dialog.theme.accent;text:dialog.form.saved}
                }
            }
            Label {Layout.fillWidth:true;wrapMode:Text.WordWrap;color:dialog.theme.statusError;text:dialog.form.error;visible:text.length > 0}
            Label {Layout.fillWidth:true;wrapMode:Text.WordWrap;color:dialog.theme.muted;text:"Synthetic CMTS probe RxMER. Generation does not perform a measurement or establish capture association."}
        }
    }
    footer: ApplyCancelFooter {
        theme:dialog.theme
        applyObjectName:"usDesignerApply"
        cancelObjectName:"usDesignerCancel"
        applyEnabled:dialog.previewCurrent && dialog.draft.can_apply === true && dialog.fieldsAdmitted
        onApplied:dialog.applyDesign()
        onCancelled:dialog.close()
        WorkbenchActionButton {objectName:"usDesignerPreview";theme:dialog.theme;text:"Preview";enabled:dialog.fieldsAdmitted && !!dialog.currentRequest && !dialog.busy;onClicked:dialog.host.previewRxmerDesign(dialog.currentRequest)}
        WorkbenchActionButton {objectName:"usDesignerFullSpan";theme:dialog.theme;text:"Full Span";enabled:!!dialog.preview.plot && !dialog.busy;onClicked:dialog.host.plotRxmerDesign(0,0)}
        WorkbenchActionButton {objectName:"usDesignerSave";theme:dialog.theme;text:"Save";enabled:dialog.previewCurrent && dialog.fieldsAdmitted;onClicked:dialog.host.saveRxmerDesign(outputName.text)}
    }
}
