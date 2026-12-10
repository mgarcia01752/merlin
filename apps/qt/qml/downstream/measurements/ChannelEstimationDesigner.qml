/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"
import "../../shared/instruments"

WorkbenchDialog {
    id: dialog
    required property var backend
    required property var settingsBackend
    required property var runState
    signal configurationApplied()
    title: qsTr("DS Channel Estimation Designer")
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(1240, parent ? parent.width - 32 : 1240)
    height: Math.min(780, parent ? parent.height - 32 : 780)
    modal: true
    focus: true
    readonly property var recipe: draft.value
    readonly property var report: plots.value
    readonly property var presets: catalog.value?.presets || []
    readonly property bool ready: valid && !draft.rejected && !plots.rejected && !runState.busy
    readonly property int previewDebounceMs: 140
    readonly property int maximumNumericCharacters: 24
    readonly property real initialReturnLossDb: 20
    property bool valid: false
    property int carrierStart: 0
    property int carrierCount: 0
    property int sampleStart: 0
    property int sampleCount: 0
    readonly property var emptyPlot: ({points:[],x_ticks:[],y_ticks:[]})
    property PresentationOwner draftOwner: PresentationOwner { id: draft; theme: dialog.theme }
    property PresentationOwner plotOwner: PresentationOwner { id: plots; theme: dialog.theme }
    property PresentationOwner catalogOwner: PresentationOwner { id: catalog; theme: dialog.theme }
    property WorkbenchErrorDialog warning: WorkbenchErrorDialog { theme: dialog.theme }
    function query(entry) { return JSON.parse(backend.channel_design(JSON.stringify(entry))) }
    function replace(next) {
        valid = false
        if (draft.replace(next)) refreshTimer.restart()
        else warning.report(title, draft.message)
    }
    function update(fields) { replace(Object.assign({}, recipe, fields)) }
    function baseline(captured, opening) {
        const initial = query({action:"initialize", captured:captured})
        if (initial.error) { warning.report(title, initial.error); return }
        if (!catalog.replace({presets:initial.presets,hasCapture:initial.has_capture,tunnel:initial.tunnel})) {
            warning.report(title,catalog.message); return
        }
        const accepted = runState.options?.channel_filter
        if (opening && accepted?.mode === "designed") replace(accepted.recipe)
        else if (!opening && recipe) update({baseline:initial.recipe.baseline,grid:initial.recipe.grid})
        else replace(initial.recipe)
    }
    function selectPreset(index) {
        const row = presets[index]
        if (row) update({preset:row.id, echoes:row.id === "custom" ? recipe.echoes : row.echoes})
    }
    function editEcho(index, fields) {
        const rows = recipe.echoes.slice()
        rows[index] = Object.assign({},rows[index],fields)
        update({echoes:rows})
    }
    function tunnelEdit(fields) { update({tunnel:Object.assign({},recipe.tunnel,fields)}) }
    function fitEdit(fields) { update({baseline:Object.assign({},recipe.baseline,fields)}) }
    function refresh() {
        if (!recipe || !visible) return
        valid = false
        const result = query({action:"preview",recipe:recipe,
            ordinate:["magnitude","wrapped","unwrapped","group_delay"][metric.currentIndex],
            frequency:{start:carrierStart,count:carrierCount},impulse:{start:sampleStart,count:sampleCount}})
        if (result.error) { warning.report(title,result.error); return }
        valid = plots.replace(result)
        if (!valid) warning.report(title,plots.message)
    }
    function applyDesign() {
        if (!ready) return
        const options = Object.assign({},runState.options,{channel_filter:{mode:"designed",recipe:recipe}})
        if (mce.checked) options.receiver_mode = "merlin_estimated"
        const reason = backend.apply(JSON.stringify(options),settingsBackend.current())
        if (reason.length) { warning.report(title,reason); return }
        configurationApplied()
        close()
    }
    onOpened: {
        advanced.checked = false; mce.checked = false
        carrierStart=0; carrierCount=0; sampleStart=0; sampleCount=0
        baseline(false,true)
    }
    onClosed: { refreshTimer.stop(); valid=false; plots.clear(); draft.clear(); catalog.clear() }
    Timer { id: refreshTimer; interval: dialog.previewDebounceMs; onTriggered: dialog.refresh() }

    component NumberField: TextField {
        required property real sourceValue
        required property string fieldName
        signal edited(real number)
        id: numeric
        property PresentationOwner fieldCoverage: PresentationOwner { id: fieldBudget; theme: dialog.theme }
        Component.onCompleted: fieldBudget.reserveTextFields([numeric])
        enabled: fieldBudget.textAdmitted
        maximumLength: dialog.maximumNumericCharacters
        Accessible.name: fieldName
        text: String(sourceValue)
        selectByMouse: true
        validator: DoubleValidator { locale: "C" }
        onTextEdited: {
            dialog.valid=false
            refreshTimer.stop()
            if (acceptableInput && text.trim().length) edited(Number(text))
        }
        onEditingFinished: {
            if (acceptableInput && text.trim().length) { if (Number(text)!==sourceValue) edited(Number(text)); else refreshTimer.restart() }
            else { dialog.valid=false; dialog.warning.report(dialog.title,fieldName+" requires a finite number.",this) }
        }
    }
    contentItem: RowLayout {
        spacing: 16
        ScrollView {
            id: controls
            Layout.fillHeight: true; Layout.fillWidth: true; Layout.preferredWidth: 5; Layout.minimumWidth: 290
            clip: true; contentWidth: availableWidth
            ColumnLayout {
                width: controls.availableWidth; spacing: 6
                ConfigurationHeader { theme: dialog.theme }
                ConfigurationRow {
                    theme: dialog.theme; parameter: qsTr("Response baseline")
                    ComboBox {
                        objectName:"channelDesignBaseline"
                        model: dialog.catalogOwner.value?.hasCapture ? ["Unity","Applied CM estimate"] : ["Unity"]
                        currentIndex: dialog.recipe?.baseline.kind === "capture" ? 1 : 0
                        onActivated: index => dialog.baseline(index === 1,false)
                    }
                }
                ConfigurationRow {
                    theme: dialog.theme; parameter: qsTr("Echo preset")
                    ComboBox {
                        objectName:"channelDesignPreset"; model: dialog.presets; textRole:"name"
                        currentIndex: dialog.presets.findIndex(row => row.id === dialog.recipe?.preset)
                        onActivated: index => dialog.selectPreset(index)
                    }
                }
                Label {
                    Layout.fillWidth:true; color:dialog.theme.muted; wrapMode:Text.WordWrap
                    text: (dialog.report?.modified ? "Modified from preset · " : "") +
                          (dialog.presets.find(row => row.id === dialog.recipe?.preset)?.condition || "")
                }
                Label { text:"Independent echoes"; color:dialog.theme.accent; font.bold:true }
                RowLayout {
                    Layout.fillWidth:true
                    Label { text:"On"; color:dialog.theme.muted; Layout.preferredWidth:32 }
                    Repeater {
                        model:["Delay (µs)","Level (dBc)","Phase (°)"]
                        Label { required property string modelData; text:modelData; Layout.fillWidth:true; Layout.preferredWidth:1; color:dialog.theme.muted }
                    }
                    Item { Layout.preferredWidth:26 }
                }
                Repeater {
                    model:dialog.recipe?.echoes.length || 0
                    RowLayout {
                        id: echoRow
                        required property int index
                        readonly property var echo: dialog.recipe?.echoes[index]
                        CheckBox { Layout.preferredWidth:32; checked:echoRow.echo?.enabled || false; Accessible.name:"Enable echo "+(echoRow.index+1); onClicked: dialog.editEcho(echoRow.index,{enabled:checked}) }
                        Repeater {
                            model:["delay_us","level_dbc","phase_degrees"]
                            NumberField {
                                required property string modelData
                                Layout.fillWidth:true; Layout.preferredWidth:1; Layout.minimumWidth:32
                                sourceValue:echoRow.echo?.[modelData] ?? 0
                                fieldName:"Echo "+(echoRow.index+1)+" "+modelData
                                onEdited: number => dialog.editEcho(echoRow.index,{[modelData]:number})
                            }
                        }
                        ToolButton { Layout.preferredWidth:26; text:"−"; Accessible.name:"Remove echo"; onClicked:dialog.update({echoes:dialog.recipe.echoes.filter((_,i)=>i!==echoRow.index)}) }
                    }
                }
                WorkbenchActionButton {
                    theme:dialog.theme; text:"Add echo"; enabled:!!dialog.recipe
                    onClicked: {
                        const echo = Object.assign({},dialog.presets.find(row=>row.id==="short").echoes[0])
                        echo.enabled=false
                        dialog.update({echoes:dialog.recipe.echoes.concat([echo])})
                    }
                }
                CheckBox {
                    id: tunnel; text:"Reflection tunnel"; checked:!!dialog.recipe?.tunnel
                    onClicked:dialog.update({tunnel:checked ? dialog.catalogOwner.value.tunnel : null})
                }
                Repeater {
                    model:dialog.recipe?.tunnel ? (advanced.checked ?
                        ["line_ohms","separation_metres","velocity_factor","one_way_loss_db","maximum_round_trips","minimum_level_dbc"] :
                        ["separation_metres","velocity_factor","one_way_loss_db"]) : []
                    ConfigurationRow {
                        required property string modelData
                        theme:dialog.theme; parameter:({line_ohms:"Line impedance",separation_metres:"Separation",velocity_factor:"Velocity factor",one_way_loss_db:"One-way loss",maximum_round_trips:"Maximum round trips",minimum_level_dbc:"Echo cutoff"})[modelData]
                        unit:({line_ohms:"Ω",separation_metres:"m",one_way_loss_db:"dB",minimum_level_dbc:"dBc"})[modelData] || ""
                        NumberField { fieldName:modelData; sourceValue:dialog.recipe?.tunnel?.[modelData] ?? 0; onEdited:n=>dialog.tunnelEdit({[modelData]:n}) }
                    }
                }
                Repeater {
                    model:dialog.recipe?.tunnel ? ["near","far"] : []
                    ColumnLayout {
                        id: boundary; required property string modelData
                        Layout.fillWidth:true
                        readonly property var original: dialog.recipe?.tunnel?.[modelData]
                        ConfigurationRow {
                            theme:dialog.theme; parameter:boundary.modelData+" interface"
                            ComboBox { model:["Resistance (Ω)","Return loss and phase"]; currentIndex:boundary.original?.kind==="return_loss"?1:0
                                onActivated:i=>dialog.tunnelEdit({[boundary.modelData]:i ? {kind:"return_loss",db:dialog.initialReturnLossDb,phase_degrees:0}:{kind:"resistance",ohms:dialog.recipe.tunnel.line_ohms}}) }
                        }
                        Repeater {
                            model:boundary.original?.kind==="return_loss"?["db","phase_degrees"]:["ohms"]
                            ConfigurationRow {
                                required property string modelData
                                theme:dialog.theme; parameter:({ohms:"Load resistance",db:"Return loss",phase_degrees:"Reflection phase"})[modelData]
                                unit:({ohms:"Ω",db:"dB",phase_degrees:"°"})[modelData]
                                NumberField { fieldName:modelData; sourceValue:boundary.original?.[modelData] ?? 0
                                    onEdited:n=>dialog.tunnelEdit({[boundary.modelData]:Object.assign({},boundary.original,{[modelData]:n})}) }
                            }
                        }
                    }
                }
                CheckBox { id:advanced; objectName:"channelDesignAdvanced"; text:"Advanced settings" }
                Label { visible:advanced.checked; text:"Phase reference · complex baseband DC"; color:dialog.theme.muted }
                Repeater {
                    model:advanced.checked && dialog.recipe?.baseline.kind==="capture" ? ["max_delay_samples","causal_shift_samples","maximum_rms_error","maximum_bin_error"] : []
                    ConfigurationRow {
                        required property string modelData
                        theme:dialog.theme; parameter:({max_delay_samples:"Maximum delay",causal_shift_samples:"Causal shift",maximum_rms_error:"RMS fit limit",maximum_bin_error:"Peak fit limit"})[modelData]
                        unit:modelData.endsWith("samples") ? "samples" : "voltage"
                        NumberField { fieldName:modelData; sourceValue:dialog.recipe?.baseline?.[modelData] ?? 0; onEdited:n=>dialog.fitEdit({[modelData]:n}) }
                    }
                }
                Label { visible:advanced.checked; Layout.fillWidth:true; wrapMode:Text.WordWrap; color:dialog.theme.muted
                    text:(dialog.presets.find(row=>row.id===dialog.recipe?.preset)?.source || "") }
            }
        }
        ColumnLayout {
            Layout.fillHeight:true; Layout.fillWidth:true; Layout.preferredWidth:7; Layout.minimumWidth:260
            RowLayout {
                ComboBox { id:metric; objectName:"channelDesignMetric"; model:["Magnitude","Wrapped phase","Unwrapped phase","Group delay"]; onActivated:dialog.refresh() }
                Item { Layout.fillWidth:true }
                Repeater {
                    model:[-1,1]
                    ToolButton {
                        required property int modelData
                        text:modelData<0 ? "←" : "→"
                        Accessible.name:modelData<0 ? "Pan to lower frequencies" : "Pan to higher frequencies"
                        enabled:dialog.ready && (modelData<0 ? dialog.report.frequency.start>0 :
                            dialog.report.frequency.start+dialog.report.frequency.count<dialog.report.frequency.total)
                        onClicked:{
                            const view=dialog.report.frequency
                            dialog.carrierStart=Math.max(0,Math.min(view.total-view.count,view.start+modelData*Math.ceil(view.count/2)))
                            dialog.carrierCount=view.count
                            dialog.refresh()
                        }
                    }
                }
                WorkbenchActionButton { theme:dialog.theme; text:"Full span"; onClicked:{dialog.carrierStart=0;dialog.carrierCount=0;dialog.sampleStart=0;dialog.sampleCount=0;dialog.refresh()} }
            }
            MeasurementPlot { theme:dialog.theme; Layout.fillWidth:true; Layout.fillHeight:true; viewport:dialog.report?.frequency || dialog.emptyPlot
                onViewportRequested:(start,count)=>{dialog.carrierStart=start; dialog.carrierCount=count; dialog.refresh()} }
            MeasurementPlot { theme:dialog.theme; Layout.fillWidth:true; Layout.fillHeight:true; viewport:dialog.report?.impulse || dialog.emptyPlot
                onViewportRequested:(start,count)=>{dialog.sampleStart=start; dialog.sampleCount=count; dialog.refresh()} }
            Label { Layout.fillWidth:true; color:dialog.theme.muted; wrapMode:Text.WordWrap
                text:dialog.report ? dialog.report.diagnostics.taps+" causal taps · RMS fit error "+dialog.report.diagnostics.rms_complex_error.toPrecision(3)+" · Peak "+dialog.report.diagnostics.maximum_complex_error.toPrecision(3) : "" }
            Label { visible:advanced.checked && !!dialog.report; color:dialog.theme.muted; Layout.fillWidth:true; wrapMode:Text.WordWrap
                text:dialog.report ? "Causal shift "+dialog.report.diagnostics.causal_shift_samples+" samples · Discarded energy fraction "+dialog.report.diagnostics.discarded_energy_fraction.toPrecision(3)+" · Omitted voltage bound "+dialog.report.omitted_voltage.toPrecision(3) : "" }
        }
    }
    footer:ApplyCancelFooter {
        theme:dialog.theme; applyObjectName:"channelDesignApply"; applyEnabled:dialog.ready
        onApplied:dialog.applyDesign(); onCancelled:dialog.reject()
        CheckBox { id:mce; text:"Use pilot-based channel and noise estimation (MCE)"; Accessible.description:"Select to apply MCE together with this design." }
    }
}
