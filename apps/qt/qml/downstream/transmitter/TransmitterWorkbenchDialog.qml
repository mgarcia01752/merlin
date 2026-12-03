/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../shared/components"
import "../../shared/presentation"
import "../instruments/messages"
import "../instruments/qam"
import "../instruments/spectrum"
import "../instruments/stages"

WorkbenchDialog {
    property var spectrumSettingsOwner: null
    id: dialog
    required property var backend
    required property var transmitterState
    required property var runState
    property alias spectrumPopup: spectrum
    property alias stagePopup: stageInspector
    property alias qamPopup: qam
    property alias messagePopup: messages
    property alias stageRepeater: stages
    readonly property int selectedTap:presentation.value ? presentation.value.selectedTap : 0
    readonly property bool usePreview: selectedTap === 0 && !runState.has_result && !runState.busy
    onUsePreviewChanged: if (!usePreview && backend) { backend.cancel() }
    readonly property var retainedState: presentation.value ? presentation.value.retainedState : ({has_result:false,can_generate:false,busy:false})
    readonly property string seenToken: presentation.value ? presentation.value.seenToken : ""
    readonly property string seenPreviewToken: presentation.value ? presentation.value.seenPreviewToken : ""
    readonly property var graphicalStages: presentation.value ? presentation.value.graphicalStages : []
    readonly property var outputPreview: presentation.value ? presentation.value.outputPreview : ({points:[]})
    readonly property bool outputAvailable: presentation.value ? presentation.value.outputAvailable : false
    property PresentationOwner presentationCoverage: PresentationOwner {
        id:presentation;theme:dialog.theme
        initialValue:({retainedState:{has_result:false,can_generate:false,busy:false},seenToken:"",seenPreviewToken:"",graphicalStages:[],outputPreview:{points:[]},outputAvailable:false,selectedTap:0})
    }
    /** Admit concrete parent previews/tap metadata before child aliases change. */
    function adoptPresentation(changes) {
        return presentation.value && presentation.replace(Object.assign({},presentation.value,changes))
    }
    function refreshPreviews() {
        const stages=JSON.parse(backend.stage_previews())
        const completed=runState.has_result
        const available=completed || transmitterState.has_result
        const preview=available ? JSON.parse(completed ? backend.view_tap(3,0,0,false) : backend.view(0,0,false)) : ({points:[]})
        return adoptPresentation({graphicalStages:stages,outputAvailable:!!available,outputPreview:preview,seenPreviewToken:transmitterState.result_token || ""})
    }
    onTransmitterStateChanged: {
        const token=transmitterState.result_token || ""
        if (visible && token!==seenPreviewToken) {refreshPreviews()}
    }
    function refreshSpectrum(index = selectedTap) {
        if (!backend) {return false}
        return adoptPresentation({retainedState:JSON.parse(backend.spectrum_tap(index === 0 ? 3 : index-1)),seenToken:runState.result_token || "",selectedTap:index})
    }
    function openSpectrum(index) {if (!refreshSpectrum(index)) {return false};spectrum.clearView();return spectrum.openChecked()}
    function openStage(index) { stageInspector.stageIndex=index===2 && graphicalStages.length>2 ? graphicalStages[2].stage_index : index;stageInspector.openChecked() }
    onRunStateChanged: {
        if (seenToken !== (runState.result_token || "")) {
            refreshSpectrum();if(visible){refreshPreviews()}
            if (stageInspector.visible) { stageInspector.refresh() }
            if (qam.visible) { qam.refresh() }
            if (messages.visible) { messages.refresh() }
        }
    }
    onOpened: {refreshSpectrum();refreshPreviews()}
    title: "Transmitter Workbench"
    parent: Overlay.overlay; anchors.centerIn: parent
    width: Math.min(1160,parent ? parent.width-40 : 1160)
    height: Math.min(620,parent ? parent.height-40 : 620)
    modal:true;standardButtons:Dialog.Close
    contentItem: ScrollView {
      id:txScroll;clip:true
      ColumnLayout {
        width:txScroll.availableWidth
        spacing:12
        Label {visible:presentation.rejected;text:presentation.message;color:dialog.theme.statusAttention;Layout.fillWidth:true;wrapMode:Text.WordWrap}
        RowLayout {
            Layout.fillWidth:true;spacing:12
            Label {text:"Transmitter Signal Path";font.pixelSize:19;font.bold:true;color:dialog.theme.text;Layout.fillWidth:true}
        }
        Rectangle {
            Layout.fillWidth:true;Layout.preferredHeight:246
            radius:12;color:dialog.theme.background;border.color:dialog.theme.line
            RowLayout {
                anchors.fill:parent;anchors.margins:12;spacing:5
                Repeater {
                    id:stages
                    model: ["Source\nPRBS-TX","BCH / LDPC","Bit Processing /\nRandomizer","QAM Mapper","Cell\nInterleavers","Frame\nAssembly","IFFT / CP /\nWindow / OLA"]
                    ColumnLayout {
                        required property int index
                        required property string modelData
                        property alias tapButton:tap
                        Layout.fillWidth:true;Layout.preferredWidth:1;Layout.minimumWidth:0;spacing:8
                        RowLayout {
                            Layout.fillWidth:true;spacing:1
                            StageChip { theme:dialog.theme;text:modelData;Layout.preferredHeight:72;onClicked: index===6 ? dialog.openSpectrum(0) : dialog.openStage([0,1,2,4,5,6][index]) }
                            Label { visible:index<6;text:"→";color:dialog.theme.muted;font.pixelSize:15 }
                        }
                        TransmitterGraphCard {
                            id:tap
                            objectName:"txStageTap"+index
                            theme:dialog.theme;text:["Bits","LDPC Word","Bits / Labels","Mapped I/Q","Ordered Cells","Physical Bins","Spectrum Analyzer"][index]
                            caption:["Source bits","Coded bits","Bit / label view","Constellation","Cell sequence","Carrier map","TX Output"][index]
                            Layout.fillWidth:true;Layout.preferredHeight:127
                            observation:index===6 ? {available:dialog.outputAvailable} : dialog.graphicalStages.length>index ? dialog.graphicalStages[index].observation : ({available:false})
                            spectrum:index===6;spectrumView:dialog.outputPreview
                            onClicked:index===6 ? dialog.openSpectrum(0) : dialog.openStage([0,1,2,4,5,6][index])
                        }
                    }
                }
            }
        }
        RowLayout {
            Layout.fillWidth:true;spacing:12
            ReceiverChip { objectName:"txMessages";theme:dialog.theme;text:"OCD / DPD Messages";Layout.minimumWidth:200;Layout.preferredWidth:230;Layout.maximumWidth:230;onClicked:messages.openChecked() }
            Label { text:"→ PLC Encoding / Mapping → Frame Assembly";color:dialog.theme.muted;Layout.fillWidth:true;wrapMode:Text.WordWrap }
        }
        RowLayout {
            Layout.fillWidth:true;spacing:12
            ReceiverChip { objectName:"txProtected";theme:dialog.theme;text:"NCP / Pilots";Layout.minimumWidth:200;Layout.preferredWidth:230;Layout.maximumWidth:230;onClicked:dialog.openStage(6) }
            Label { text:"Separate generation / mapping → Frame Assembly";color:dialog.theme.muted;Layout.fillWidth:true;wrapMode:Text.WordWrap }
        }
        Label { text:"Diagnostic Instruments";color:dialog.theme.accent;font.bold:true }
        RowLayout {
            Layout.fillWidth:true
            ReceiverChip { objectName:"txMessageInspector";theme:dialog.theme;text:"Message Inspector";onClicked:messages.openChecked() }
            ReceiverChip { objectName:"txBitInspector";theme:dialog.theme;text:"Bit / Codeword Inspector";onClicked:dialog.openStage(0) }
        }
      }
    }
    TransmitterStageDialog { id:stageInspector;theme:dialog.theme;backend:dialog.backend }
    TransmitterQamDialog { id:qam;theme:dialog.theme;backend:dialog.backend }
    TransmitterMessageDialog { id:messages;theme:dialog.theme;backend:dialog.backend }
    QtObject {
        id:spectrumProxy
        function generate() { if (dialog.usePreview) { dialog.backend.generate() } }
        function cancel() { if (dialog.usePreview) { dialog.backend.cancel() } }
        function view(start,count,captureAxis,settingsDocument) {
            const tap=dialog.presentationCoverage.value.selectedTap
            const preview=tap===0 && !dialog.runState.has_result && !dialog.runState.busy
            return preview ? dialog.backend.view_rbw(start,count,captureAxis,settingsDocument) : dialog.backend.view_tap_rbw(tap===0 ? 3 : tap-1,start,count,captureAxis,settingsDocument)
        }
        function timing(velocity) { return dialog.backend.timing(velocity) }
    }
    SpectrumAnalyzerDialog { settingsOwner: dialog.spectrumSettingsOwner;
        id:spectrum;theme:dialog.theme;backend:spectrumProxy
        state:dialog.usePreview ? dialog.transmitterState : dialog.retainedState
        autoGenerate:dialog.usePreview;showTiming:true
        tapOptions:["TX Output · Before Channel","TX IFFT","TX Cyclic Prefix","TX Window"]
        selectedTap:dialog.selectedTap
        onTapRequested:function(index){if(dialog.refreshSpectrum(index)){clearView();updateResult()}}
        generateDescription:dialog.usePreview ? "Run the transmitter preview." : "Use Start on the main workbench to capture TX stages."
    }
}
