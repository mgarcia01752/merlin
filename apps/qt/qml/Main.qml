/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import Merlin.Workbench
import "shell"
import "shared/theme"
import "shared/components"
import "downstream"
import "downstream/configuration/cmts"
import "upstream"
import "shell/directions"
import "validation"

ApplicationWindow {
    id: window
    width: 1240
    height: 780
    minimumWidth: 960
    minimumHeight: 640
    visible: true
    title: "MERLIN — DOCSIS OFDM/OFDMA Simulation Workbench"
    Timer { id: smokeTimer; interval:750; onTriggered:Qt.quit() }
    Branding { id: branding }
    AboutInfo { id: aboutInfo }
    UpdateInfo { id: updateInfo }
    OfdmSettings { id: ofdmSettings }
    ProfileInput { id: profileInput }
    SourceInput { id: sourceInput }
    MeasurementInputs { id: measurementInputs }
    ReceiverInstruments { id: receiverInstruments }
    ClosedLoop { id: closedLoop }
    UpstreamSession { id: upstreamSession }
    DirectionShell { id: directionBackend }
    DirectionShellHost {
        id: directionHost
        theme: applicationTheme
        backend: directionBackend
        downstreamBackend: closedLoop
        upstreamBackend: upstreamSession
        downstreamView: window.workbench
        upstreamView: directionTabs.upstreamItem
        onErrorReported: diagnostic => workbenchError.report(qsTr("Workbench error"), diagnostic)
        onUpstreamEntryRequested: identity => upstreamEntry.showFor(identity)
    }
    readonly property var workbench: directionTabs.downstreamItem
    property alias tabs: directionTabs
    property alias shellHost: directionHost
    property alias runControls: sharedControls
    property alias workbenchErrorPopup: workbenchError
    property alias cmtsConfiguration: cmtsWizard
    property Component upstreamWizardReview: Component { UpstreamWizardReview {} }
    property Component cmtsWizardReview: Component { CmtsWizardReviewProbe {} }
    property alias projectDirtyDialog: projectDirty
    readonly property string selectedDirection: directionHost.presentation.selectedDirection || ""
    // Compiled UI cursors only; native adapters retain all paths and revision guards.
    readonly property int noFileDirection: -1
    readonly property int downstreamFileDirection: 0
    readonly property int upstreamFileDirection: 1
    readonly property int newFileAction: 0
    readonly property int openFileAction: 1
    readonly property int closeFileAction: 2
    property bool finalCloseAccepted: false
    property int pendingFileDirection: noFileDirection
    property int pendingFileAction: newFileAction
    property bool saveBeforeFileDecision: false
    property bool configureAfterFileDecision: false

    property bool combinedAttached: false
    property bool combinedSaving: false
    property string combinedDecision: ""
    property string afterCombinedSave: ""
    function combinedFeedback(result) {
        if (result.error) directionHost.feedback(result.error)
        return !result.error
    }
    function savePair(mode, saveAs, continuation = "") {
        const result = JSON.parse(workbenchFile.save_combined(upstreamSession, mode, saveAs, workbench.saveOptionsPacket()))
        combinedSaving = !!result.preparing
        afterCombinedSave = combinedSaving ? continuation : ""
        combinedFeedback(result)
        if (!combinedSaving && continuation) finishSaveDecision(continuation, false)
        return combinedSaving
    }
    function finishSaveDecision(continuation, saved) {
        if (continuation === "single") resolveFileDecision(false, !saved)
        else finishPairDecision(false, !saved)
    }
    function finishNewProject() {
        if (combinedAttached) {
            workbenchFile.detach_combined()
            combinedAttached = false
        }
    }
    function beginPairDecision(action) {
        const state = action === "close" ? JSON.parse(workbenchFile.combined_close("begin")) : JSON.parse(workbenchFile.combined_state())
        combinedDecision = action
        if (!state.downstream_dirty && !state.upstream_dirty && !state.dirty) {
            finishPairDecision(false, false)
        } else if (!combinedDirty.openChecked()) {
            finishPairDecision(false, true)
        }
    }
    function finishPairDecision(discard, cancel) {
        const action = combinedDecision
        combinedDecision = ""
        if (action === "close") {
            const result = JSON.parse(workbenchFile.combined_close(cancel ? "cancel" : discard ? "discard" : "clean"))
            if (combinedFeedback(result) && result.closed) {
                finalCloseAccepted = true
                Qt.callLater(window.close)
            }
        } else if (action === "open") {
            const result = JSON.parse(workbenchFile.resolve_combined(upstreamSession, discard, cancel))
            if (combinedFeedback(result) && result.combined_opened) {
                combinedAttached = true
                workbench.adoptState({load:result})
                workbench.adoptProject(result)
                directionHost.poll()
            }
        }
    }
    ProjectDirtyDialog {
        id: combinedDirty
        objectName: "combinedDirtyDialog"
        theme: applicationTheme
        direction: "combined"
        action: window.combinedDecision
        saveAllowed: !!window.workbench && window.workbench.allBlocksComplete && !!directionHost.upstreamState.project?.can_save
        onSaveRequested: window.savePair("combined", false, window.combinedDecision)
        onDiscardRequested: window.finishPairDecision(true, false)
        onCancelled: window.finishPairDecision(false, true)
    }
    Timer {
        interval: applicationTheme.sessionPollIntervalMs
        running: window.combinedSaving
        repeat: true
        onTriggered: {
            const result=JSON.parse(workbenchFile.poll_update_recovery(upstreamSession))
            if (result.preparing) return
            window.combinedSaving=false
            if (result.combined_saved) window.combinedAttached=true
            directionHost.poll()
            window.combinedFeedback(result)
            if (window.afterCombinedSave) window.finishSaveDecision(window.afterCombinedSave, !!result.combined_saved)
            window.afterCombinedSave=""
        }
    }
    /** Route Open by native content detection and Save/New by their captured origin. */
    function routeFile(action, saveAs, showConfiguration = false) {
        const identity = directionTabs.identityFor(selectedDirection);
        if (!workbench || combinedDecision || combinedSaving || pendingFileDirection !== noFileDirection || !directionHost.accepts(selectedDirection, identity)) {
            return false;
        }
        if (action === "open") {
            workbench.openProject(showConfiguration);
        } else if (action === "new") {
            if (selectedDirection === "upstream") {
                const error = upstreamSession.request_new_project() || "";
                directionHost.poll();
                if (error) {
                    directionHost.feedback(error);
                    return false;
                }
                showFileDecision(true, showConfiguration);
            } else {
                const result = JSON.parse(workbenchFile.request_new_project());
                if (result.error) {
                    workbench.showFileMessage(result.error);
                    return false;
                }
                showFileDecision(false);
            }
        } else if (action === "save" && combinedAttached) {
            return savePair("combined", saveAs);
        } else if (action === "save") {
            if (selectedDirection === "upstream") {
                const error = upstreamSession.save_project(saveAs) || "";
                directionHost.poll();
                directionHost.feedback(error);
            } else {
                workbench.saveProject(saveAs);
            }
        } else {
            return false;
        }
        return true;
    }
    /** Open one compiled prompt for the native target, independent of selected tab. */
    function showFileDecision(upstream, showConfiguration = false) {
        const value = upstream ? JSON.parse(upstreamSession.state()).project : JSON.parse(workbenchFile.file_decision());
        if (!value || !value.decision) {
            return;
        }
        pendingFileDirection = upstream ? upstreamFileDirection : downstreamFileDirection;
        configureAfterFileDecision = showConfiguration;
        pendingFileAction = value.decision === "open" ? openFileAction : newFileAction;
        if (!value.dirty) {
            resolveFileDecision(false, false);
            return;
        }
        if (!projectDirty.openChecked()) {
            resolveFileDecision(false, true);
            directionHost.feedback("The project decision could not be displayed. Retry the file action.");
        }
    }
    /** Transfer actual native ownership; neither paths nor documents pass through QML. */
    function receiveUpstreamProject() {
        const showConfiguration = workbench.takeConfigureAfterOpen();
        const error = workbenchFile.handoff_upstream(upstreamSession) || "";
        directionHost.poll();
        if (error) {
            directionHost.feedback(error);
            return;
        }
        showFileDecision(true, showConfiguration);
    }
    /** Resolve only the original native intent; failed/stale actions preserve both tabs. */
    function resolveFileDecision(discard, cancel) {
        if (pendingFileAction === closeFileAction) {
            pendingFileDirection = noFileDirection;
            saveBeforeFileDecision = false;
            continueClose(JSON.parse(directionBackend.close_decision(discard, cancel)));
            return;
        }
        const upstream = pendingFileDirection === upstreamFileDirection;
        const opening = pendingFileAction === openFileAction;
        const showConfiguration = configureAfterFileDecision;
        configureAfterFileDecision = false;
        pendingFileDirection = noFileDirection;
        saveBeforeFileDecision = false;
        if (upstream) {
            const error = upstreamSession.resolve_project(discard, cancel) || "";
            directionHost.poll();
            directionHost.feedback(error);
            if (!error && !cancel && !opening) finishNewProject()
            if (!error && !cancel && opening) {
                directionHost.selectDirection("upstream");
            }
            if (showConfiguration && !error && !cancel) {
                const identity = directionHost.presentation.upstreamIdentity;
                Qt.callLater(function() {
                    if (directionHost.accepts("upstream", identity)) {
                        directionTabs.upstreamItem.openConfigurationWorkspace("overview");
                    }
                });
            }
        } else {
            const result = JSON.parse(workbenchFile.resolve_project(discard, cancel));
            if (result.error) {
                workbench.showFileMessage(result.error);
            }
            if (result.created) finishNewProject()
            if (result.created || result.opened) {
                workbench.configureAfterOpen = showConfiguration;
                workbench.adoptProject(result);
                if (opening) {
                    directionHost.selectDirection("downstream");
                }
            }
            directionHost.poll();
        }
    }
    /** Continue only after the exact captured Save succeeds; chooser Cancel aborts. */
    function saveForFileDecision() {
        if (combinedAttached) {
            savePair("combined", false, "single")
            return
        }
        saveBeforeFileDecision = true;
        if (pendingFileDirection === upstreamFileDirection) {
            const error = upstreamSession.save_project(false) || "";
            directionHost.poll();
            const project = JSON.parse(upstreamSession.state()).project;
            if (!error && project.status === "saved" && !project.dirty) {
                resolveFileDecision(false, false);
            } else if (error || project.status !== "saving") {
                resolveFileDecision(false, true);
                directionHost.feedback(error);
            }
        } else if (!workbench.saveProject(false, true)) {
            resolveFileDecision(false, true);
        }
    }
    /** A failed write never authorizes a pending replacement. */
    function downstreamWriteSettled(saved) {
        if (saveBeforeFileDecision && pendingFileDirection === downstreamFileDirection) {
            resolveFileDecision(false, !saved);
        }
    }
    /** Present the next native dirty owner; admission remains live until both agree. */
    function continueClose(result) {
        if (result.error) {
            directionHost.feedback(result.error);
            return;
        }
        if (result.cancelled) {
            return;
        }
        if (result.ready) {
            const finished = JSON.parse(directionBackend.finish_close());
            if (finished.error) {
                directionHost.feedback(finished.error);
                return;
            }
            finalCloseAccepted = true;
            Qt.callLater(window.close);
            return;
        }
        pendingFileAction = closeFileAction;
        pendingFileDirection = result.direction === "upstream" ? upstreamFileDirection : downstreamFileDirection;
        if (!projectDirty.openChecked()) {
            resolveFileDecision(false, true);
            directionHost.feedback("The close decision could not be displayed. Retry closing.");
        }
    }
    Connections { target: window.workbench; function onCmtsRequested() { cmtsWizard.begin() } }
    CmtsWizard {
        id: cmtsWizard
        theme: applicationTheme
        backend: workbenchFile
        workbench: window.workbench
        onAdopted: result => { window.workbench.adoptProject(result); directionHost.poll() }
        onProblem: message => workbenchError.report(qsTr("Downstream CMTS configuration"),message)
    }
    WorkbenchFile {
        id: workbenchFile
    }
    WorkbenchEntryDialog {
        id: upstreamEntry
        theme: applicationTheme
        property string originIdentity: ""
        function showFor(identity) {
            originIdentity = identity;
            openChecked();
        }
        function choose(action) {
            if (directionHost.accepts("upstream", originIdentity)) {
                window.routeFile(action, false, true);
            }
        }
        onCreateRequested: choose("new")
        onOpenRequested: choose("open")
    }
    WorkbenchErrorDialog {
        id: workbenchError
        theme: applicationTheme
    }
    ProjectDirtyDialog {
        id: projectDirty
        objectName: "projectDirtyDialog"
        theme: applicationTheme
        direction: window.pendingFileDirection === window.upstreamFileDirection ? "upstream" : "downstream"
        action: window.pendingFileAction === window.closeFileAction ? "close" : window.pendingFileAction === window.openFileAction ? "open" : "new"
        saveAllowed: window.pendingFileDirection === window.upstreamFileDirection ? !!directionHost.upstreamState.project && !!directionHost.upstreamState.project.can_save : !!window.workbench && !window.workbench.runState.busy && !window.workbench.loadingProject
        onSaveRequested: window.saveForFileDecision()
        onDiscardRequested: window.resolveFileDecision(true, false)
        onCancelled: window.resolveFileDecision(false, true)
    }
    TransmitterAnalyzer { id: transmitterAnalyzer }
    property Component configuredRxmerExportReview: Component { ConfiguredRxmerExportProbe {} }
    property Component simulationSetupReviewComponent: Component { SimulationSetupReviewProbe {} }
    property Component preEqPlaybackReview: Component { PreEqPlaybackReviewProbe {} }
    property Component combinedProjectReviewComponent: Component { CombinedProjectReviewProbe {} }
    property Component iucSelectionReviewComponent: Component { IucSelectionReviewProbe {} }
    property Component channelWorkbenchReviewComponent: Component { ChannelWorkbenchReviewProbe {} }
    property Component cmtsReceiverReviewComponent: Component { CmtsReceiverReviewProbe {} }
    property Component cmTransmitterReviewComponent: Component { CmTransmitterReviewProbe {} }
    property Component ofdmaReviewComponent: Component { OfdmaWorkspaceProbe {} }
    property Component executionReviewComponent: Component { ExecutionReviewProbe {} }
    property Component gridReviewComponent: Component { ConfigurationGridProbe {} }
    property Component iucPerformanceReviewComponent: Component { IucPerformanceReviewProbe {} }
    property Component prbsReviewComponent: Component { PrbsReviewProbe {} }
    function startNativeReview(flag) {
        const args = Qt.application.arguments
        const index = args.indexOf(flag)
        if (index + 2 >= args.length) {
            console.error("Expected a native review case and a new PNG filename")
            Qt.exit(1)
            return
        }
        const probe = args[index+1].startsWith("upstream-wizard-") ? upstreamWizardReview : args[index+1].startsWith("cmts-wizard-") ? cmtsWizardReview : args[index+1].startsWith("combined-") ? combinedProjectReviewComponent
            : args[index+1].startsWith("preeq-") ? preEqPlaybackReview
            : args[index+1].startsWith("channel-wb-") ? channelWorkbenchReviewComponent
            : args[index+1].startsWith("configured-rxmer-") ? configuredRxmerExportReview
            : args[index+1].startsWith("simulation-setup-") ? simulationSetupReviewComponent : args[index+1].startsWith("iuc-selection-") ? iucSelectionReviewComponent : args[index+1].startsWith("cmts-receiver-") ? cmtsReceiverReviewComponent : args[index+1].startsWith("cm-transmitter-") ? cmTransmitterReviewComponent : flag === "--iuc-performance-review" ? iucPerformanceReviewComponent : flag === "--execution-review" ? executionReviewComponent : flag === "--prbs-review" ? prbsReviewComponent : args[index+1].startsWith("grid-") ? gridReviewComponent : ofdmaReviewComponent
        probe.createObject(window, {mainWindow:window, host:directionHost,
            theme:applicationTheme, renderRoot:window.contentItem.parent, scenario:args[index+1], png:args[index+2]})
    }
    property Component presentationBackendComponent: Component { PresentationRetention {} }
    function createPresentationBackend(parent) {
        return presentationBackendComponent.createObject(parent)
    }
    Theme { id: applicationTheme; presentationBackendFactory: window.createPresentationBackend; onDarkChanged: branding.update_icon(dark) }
    readonly property bool projectFileProbeRequested: Qt.application.arguments.indexOf("--project-file-probe") >= 0
    property QtObject projectFileProbe: null
    property Component projectFileProbeComponent: Component {
        ProjectFileProbe {
            onFinished: function(success, message) { Qt.exit(success ? 0 : 1) }
        }
    }
    /** Exercise actual native file menus, dirty decisions and both project owners. */
    function startProjectFileProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--project-file-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Project file probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        projectFileProbe = projectFileProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, dirtyDialog: projectDirty,
            captureItem: unifiedFrame, screenshotPath: args[imageArgument + 1]
        })
        if (!projectFileProbe) {
            Qt.exit(1)
        }
    }
    readonly property bool updateRecoveryProbeRequested: Qt.application.arguments.indexOf("--update-recovery-probe") >= 0
    property QtObject updateRecoveryProbe: null
    property Component updateRecoveryProbeComponent: Component {
        UpdateRecoveryProbe {
            onFinished: function(success, message) { Qt.exit(success ? 0 : 1) }
        }
    }
    /** Exercise only fixed native restart scenarios; normal startup adds no probe. */
    function startUpdateRecoveryProbe() {
        const args = Qt.application.arguments
        const modeArgument = args.indexOf("--update-recovery-probe")
        const imageArgument = args.indexOf("--update-recovery-image")
        if (modeArgument < 0 || modeArgument + 1 >= args.length || imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Update recovery probe requires mode and a fresh image path.")
            Qt.exit(1)
            return
        }
        updateRecoveryProbe = updateRecoveryProbeComponent.createObject(window, {
            rootWindow:window,workbench:workbench,tabs:directionTabs,host:directionHost,
            controls:sharedControls,fileBackend:workbenchFile,upstreamBackend:upstreamSession,
            mode:args[modeArgument + 1],screenshotPath:args[imageArgument + 1]
        })
        if (!updateRecoveryProbe) {
            Qt.exit(1)
        }
    }
    readonly property bool presentationProbeRequested: Qt.application.arguments.indexOf("--session-presentation-probe") >= 0
    readonly property bool directionProbeRequested: Qt.application.arguments.indexOf("--direction-shell-probe") >= 0
    readonly property bool upstreamConfigurationProbeRequested: Qt.application.arguments.indexOf("--upstream-configuration-probe") >= 0
    readonly property bool upstreamExecutionProbeRequested: Qt.application.arguments.indexOf("--upstream-execution-probe") >= 0
    readonly property bool upstreamInputsProbeRequested: Qt.application.arguments.indexOf("--upstream-inputs-probe") >= 0
    readonly property bool upstreamGridProbeRequested: Qt.application.arguments.indexOf("--upstream-grid-probe") >= 0
    property QtObject presentationProbe: null
    property QtObject directionProbe: null
    property QtObject upstreamConfigurationProbe: null
    property QtObject upstreamExecutionProbe: null
    property QtObject upstreamInputsProbe: null
    property QtObject upstreamGridProbe: null
    readonly property bool upstreamInstrumentsProbeRequested: Qt.application.arguments.indexOf("--upstream-instruments-probe") >= 0
    property QtObject upstreamInstrumentsProbe: null
    readonly property bool upstreamFecProbeRequested: Qt.application.arguments.indexOf("--upstream-fec-probe") >= 0
    property QtObject upstreamFecProbe: null
    property Component upstreamFecProbeComponent: Component {
        UpstreamFecProbe {
            onFinished: function(success, message) { Qt.exit(success ? 0 : 1) }
        }
    }
    /** Exercise actual native decoder/soft observations under fixed finite scenarios. */
    function startUpstreamFecProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--upstream-fec-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Upstream FEC probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        upstreamFecProbe = upstreamFecProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            screenshotPath: args[imageArgument + 1]
        })
        if (!upstreamFecProbe) { Qt.exit(1) }
    }
    readonly property bool downstreamSharedProbeRequested: Qt.application.arguments.indexOf("--downstream-shared-probe") >= 0
    property QtObject downstreamSharedProbe: null
    property Component downstreamSharedProbeComponent: Component {
        DownstreamSharedInstrumentsProbe {
            onFinished: function(success, message) { Qt.exit(success ? 0 : 1) }
        }
    }
    /** Exercise preserved downstream consumers with actual original/native data. */
    function startDownstreamSharedProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--downstream-shared-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Downstream shared probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        downstreamSharedProbe = downstreamSharedProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            screenshotPath: args[imageArgument + 1]
        })
        if (!downstreamSharedProbe) { Qt.exit(1) }
    }
    property Component upstreamInstrumentsProbeComponent: Component {
        UpstreamInstrumentsProbe {
            onFinished: function(success, message) { Qt.exit(success ? 0 : 1) }
        }
    }
    /** Run actual public-data consumers with an explicit fresh evidence destination. */
    function startUpstreamInstrumentsProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--upstream-instruments-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Upstream instruments probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        upstreamInstrumentsProbe = upstreamInstrumentsProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            screenshotPath: args[imageArgument + 1]
        })
        if (!upstreamInstrumentsProbe) { Qt.exit(1) }
    }
    property Component upstreamGridProbeComponent: Component {
        UpstreamResourceGridProbe {
            onFinished: function(success, message) {
                console.log("MERLIN_UPSTREAM_GRID_PROBE " + message)
                Qt.exit(success ? 0 : 1)
            }
        }
    }
    /** Run the fixed native grid consumer with a fresh evidence destination. */
    function startUpstreamGridProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--upstream-grid-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Upstream grid probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        upstreamGridProbe = upstreamGridProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            screenshotPath: args[imageArgument + 1]
        })
        if (!upstreamGridProbe) {
            Qt.exit(1)
        }
    }
    property Component upstreamInputsProbeComponent: Component {
        UpstreamInputsProbe {
            onFinished: function(success, message) {
                console.log("MERLIN_UPSTREAM_INPUTS_PROBE " + message)
                Qt.exit(success ? 0 : 1)
            }
        }
    }
    /** Run fixed native source/measured cases with a fresh evidence destination. */
    function startUpstreamInputsProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--upstream-inputs-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Upstream inputs probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        upstreamInputsProbe = upstreamInputsProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            screenshotPath: args[imageArgument + 1]
        })
        if (!upstreamInputsProbe) {
            Qt.exit(1)
        }
    }
    property Component upstreamExecutionProbeComponent: Component {
        UpstreamExecutionProbe {
            onFinished: function(success, message) {
                console.log("MERLIN_UPSTREAM_EXECUTION_PROBE " + message)
                Qt.exit(success ? 0 : 1)
            }
        }
    }
    /** Run the fixed native execution check with a fresh evidence path. */
    function startUpstreamExecutionProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--upstream-execution-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Upstream execution probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        upstreamExecutionProbe = upstreamExecutionProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            screenshotPath: args[imageArgument + 1]
        })
        if (!upstreamExecutionProbe) {
            Qt.exit(1)
        }
    }
    property Component upstreamConfigurationProbeComponent: Component {
        UpstreamConfigurationProbe {
            onFinished: function(success, message) {
                console.log("MERLIN_UPSTREAM_CONFIGURATION_PROBE " + message)
                Qt.exit(success ? 0 : 1)
            }
        }
    }
    /** Run the fixed native configuration check with a fresh evidence path. */
    function startUpstreamConfigurationProbe() {
        const args = Qt.application.arguments
        const imageArgument = args.indexOf("--upstream-configuration-image")
        if (imageArgument < 0 || imageArgument + 1 >= args.length) {
            console.error("Upstream configuration probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        upstreamConfigurationProbe = upstreamConfigurationProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            screenshotPath: args[imageArgument + 1]
        })
        if (!upstreamConfigurationProbe) {
            Qt.exit(1)
        }
    }
    property Component directionProbeComponent: Component {
        DirectionShellProbe {
            onFinished: function(success, message) {
                console.log("MERLIN_DIRECTION_SHELL_PROBE " + message)
                Qt.exit(success ? 0 : 1)
            }
        }
    }
    /** Run the fixed native shell check only with two caller-owned evidence paths. */
    function startDirectionProbe() {
        const args = Qt.application.arguments
        const downstreamImage = args.indexOf("--direction-shell-downstream-image")
        const upstreamImage = args.indexOf("--direction-shell-upstream-image")
        if (downstreamImage < 0 || downstreamImage + 1 >= args.length
                || upstreamImage < 0 || upstreamImage + 1 >= args.length) {
            console.error("Direction shell probe requires two fresh screenshot paths.")
            Qt.exit(1)
            return
        }
        directionProbe = directionProbeComponent.createObject(window, {
            rootWindow: window, workbench: workbench, tabs: directionTabs,
            host: directionHost, controls: sharedControls, captureItem: unifiedFrame,
            downstreamImagePath: args[downstreamImage + 1], upstreamImagePath: args[upstreamImage + 1]
        })
        if (!directionProbe) {
            Qt.exit(1)
        }
    }
    property Component presentationProbeComponent: Component {
        SessionPresentationProbe {
            onFinished: function(success, message) {
                console.log("MERLIN_SESSION_PRESENTATION_PROBE " + message)
                Qt.exit(success ? 0 : 1)
            }
        }
    }
    /** Run only the fixed repository probe; normal startup creates no probe owner. */
    function startPresentationProbe() {
        const applicationArguments = Qt.application.arguments
        const imageArgument = applicationArguments.indexOf("--session-presentation-image")
        if (imageArgument < 0 || imageArgument + 1 >= applicationArguments.length) {
            console.error("Session presentation probe requires a fresh screenshot path.")
            Qt.exit(1)
            return
        }
        presentationProbe = presentationProbeComponent.createObject(window, {
            theme: applicationTheme, workbench: workbench, window: window,
            screenshotPath: applicationArguments[imageArgument + 1], captureItem: unifiedFrame
        })
        if (!presentationProbe) {
            Qt.exit(1)
        }
    }
    property bool restoringUpdate: false
    /** Begin guarded native recovery without blocking the Qt event loop. */
    function beginUpdateRestore() {
        const result = JSON.parse(workbenchFile.restore_update(upstreamSession))
        restoringUpdate = result.preparing === true
        if (result.error) {
            workbench.showFileMessage(result.error)
        }
    }
    Timer {
        interval: applicationTheme.sessionPollIntervalMs
        running: window.restoringUpdate
        repeat: true
        onTriggered: {
            const result = JSON.parse(workbenchFile.poll_update_recovery(upstreamSession))
            if (result.preparing === true) {
                return
            }
            window.restoringUpdate = false
            if (result.restored === true) {
                window.combinedAttached = !!result.combined_attached
                workbench.adoptState({load:result})
                workbench.adoptProject(result)
                directionHost.poll()
            } else if (result.error) {
                workbench.showFileMessage(result.error)
            }
        }
    }
    Component.onCompleted: {
        branding.update_icon(applicationTheme.dark)
        if (Qt.application.arguments.indexOf("--restore-update") >= 0) {
            Qt.callLater(window.beginUpdateRestore)
        } else {
            Qt.callLater(function() { workbench.beginOpen(JSON.parse(workbenchFile.startup())) })
        }
        if (Qt.application.arguments.includes("--execution-review")) {
            Qt.callLater(startNativeReview, "--execution-review")
        } else if (Qt.application.arguments.includes("--iuc-performance-review")) {
            Qt.callLater(startNativeReview, "--iuc-performance-review")
        } else if (Qt.application.arguments.includes("--prbs-review")) {
            Qt.callLater(startNativeReview, "--prbs-review")
        } else if (Qt.application.arguments.includes("--ofcfg-review")) {
            Qt.callLater(startNativeReview, "--ofcfg-review")
        } else if (updateRecoveryProbeRequested) {
            Qt.callLater(startUpdateRecoveryProbe)
        } else if (projectFileProbeRequested) {
            Qt.callLater(startProjectFileProbe)
        } else if (presentationProbeRequested) {
            Qt.callLater(startPresentationProbe)
        } else if (directionProbeRequested) {
            Qt.callLater(startDirectionProbe)
        } else if (upstreamConfigurationProbeRequested) {
            Qt.callLater(startUpstreamConfigurationProbe)
        } else if (upstreamExecutionProbeRequested) {
            Qt.callLater(startUpstreamExecutionProbe)
        } else if (upstreamInputsProbeRequested) {
            Qt.callLater(startUpstreamInputsProbe)
        } else if (downstreamSharedProbeRequested) {
            Qt.callLater(startDownstreamSharedProbe)
        } else if (upstreamInstrumentsProbeRequested) {
            Qt.callLater(startUpstreamInstrumentsProbe)
        } else if (upstreamFecProbeRequested) {
            Qt.callLater(startUpstreamFecProbe)
        } else if (upstreamGridProbeRequested) {
            Qt.callLater(startUpstreamGridProbe)
        } else if (Qt.application.arguments.indexOf("--smoke-test") >= 0) {
            smokeTimer.start()
        } else if (Qt.application.arguments.indexOf("--check-updates") >= 0) {
            Qt.callLater(function() { updates.showUpdates(); updates.refresh() })
        }
    }
    ThemePalette { targetControl: window; theme: applicationTheme }
    color: applicationTheme.background
    onClosing: function(close) {
        if (updates.state.installing || updates.preparingRecovery || window.restoringUpdate) {
            close.accepted = false
            updates.showUpdates()
            return
        }
        if (finalCloseAccepted) {
            return
        }
        close.accepted = false
        if (pendingFileDirection !== noFileDirection) {
            return
        }
        if (!workbench || workbench.loadingProject || directionHost.upstreamState.preparing) {
            directionHost.feedback("Wait for the project file operation to finish before closing.")
            return
        }
        if (combinedSaving || combinedDecision) return
        if (combinedAttached) { beginPairDecision("close"); return }
        continueClose(JSON.parse(directionBackend.begin_close()))
    }
    menuBar: Item {
        implicitHeight: Math.max(topMenu.implicitHeight, 32)
        Rectangle { anchors.fill: parent; color: applicationTheme.panel }
        RowLayout {
            anchors.fill: parent; spacing: 12
            WorkbenchMenuBar {
                id: topMenu
                Layout.fillWidth: true
                theme: applicationTheme
                combinedAttached: window.combinedAttached
                combinedAvailable: fileActionsEnabled && !!window.workbench?.allBlocksComplete && !!directionHost.upstreamState.configured && !!directionHost.upstreamState.project?.can_save
                onCombinedSaveRequested: window.savePair("combined", true)
                onExportDirectionRequested: window.savePair(window.selectedDirection, true)
                fileActionsEnabled: !window.combinedSaving && !window.combinedDecision && !!window.workbench && window.pendingFileDirection === window.noFileDirection
                    && !window.workbench.runState.busy && !window.workbench.loadingProject
                    && !directionHost.upstreamState.busy && !updates.state.installing && !updates.preparingRecovery && !window.restoringUpdate
                saveActionsEnabled: fileActionsEnabled && (window.selectedDirection === "downstream"
                    || (!!directionHost.upstreamState.project && !!directionHost.upstreamState.project.can_save))
                cmtsEnabled: fileActionsEnabled && window.selectedDirection === "downstream"
                onCmtsRequested: cmtsWizard.begin()
                onNewRequested: window.routeFile("new", false)
                onOpenRequested: window.routeFile("open", false)
                onSaveRequested: function(saveAs) { window.routeFile("save", saveAs) }
                onGlobalSettingsRequested: { if (!updates.state.installing && !updates.preparingRecovery && !window.restoringUpdate) workbench.settingsPopup.openChecked() }
                onAboutRequested: workbench.aboutPopup.openChecked()
                onFaqRequested: workbench.openHelp("")
                onTerminologyRequested: function(target) { Qt.openUrlExternally(target) }
            }
            UpdateNotification {
                id: updates
                Layout.preferredWidth: 80; Layout.preferredHeight: 28
                Layout.rightMargin: 12
                theme: applicationTheme; backend: updateInfo
                canUpdate: !!window.workbench && !directionHost.presentation.applicationBusy
                    && !directionHost.upstreamState.busy && !directionHost.upstreamState.preparing
                    && !window.restoringUpdate
                    && !window.workbench.loadingProject
                prepareUpdate: function() { return workbench.saveUpdateRecovery(upstreamSession) }
                pollRecovery: function() { return JSON.parse(workbenchFile.poll_update_recovery(upstreamSession)) }
                startupCheck: !window.updateRecoveryProbeRequested && !window.projectFileProbeRequested && !window.presentationProbeRequested && !window.directionProbeRequested && !window.upstreamConfigurationProbeRequested && !window.upstreamExecutionProbeRequested && !window.upstreamInputsProbeRequested && !window.upstreamGridProbeRequested && !window.upstreamInstrumentsProbeRequested && !window.downstreamSharedProbeRequested && !window.upstreamFecProbeRequested && Qt.application.arguments.indexOf("--check-updates")<0 && Qt.application.arguments.indexOf("--smoke-test")<0
            }
        }
    }
    Rectangle {
        anchors.fill: parent
        color: applicationTheme.background
    }
    MeasurementDropArea {
        id: measurementDrop
        objectName: "measurementDrop"
        parent: directionTabs
        anchors.fill: parent
        anchors.topMargin: directionTabs.tabHeight + directionTabs.frameSpacing
        z: 1
        theme: applicationTheme
        direction: window.selectedDirection
        available: unifiedFrame.enabled && !window.combinedSaving && !window.combinedDecision
            && window.pendingFileDirection === window.noFileDirection
            && !!window.workbench && !window.workbench.loadingProject && !window.workbench.runState.busy
            && !directionHost.upstreamState.busy && !directionHost.upstreamState.preparing
        blank: direction === "upstream" ? !directionHost.upstreamState.project?.has_workbench : !window.workbench?.hasProject
        onFilesOffered: urls => {
            const r = JSON.parse(workbenchFile.drop_files(upstreamSession, direction === "upstream",
                JSON.stringify(urls), window.workbench.saveOptionsPacket()))
            if (r.error) workbenchError.report(qsTr("Measurement import"), r.error)
            working = !!r.pending
        }
        onCancelRequested: workbenchFile.cancel_drop_files()
        onRestartRequested: window.routeFile("new", false)
    }
    Timer {
        interval: applicationTheme.sessionPollIntervalMs
        running: measurementDrop.working
        repeat: true
        onTriggered: {
            const r = JSON.parse(workbenchFile.poll_drop_files(upstreamSession))
            if (r.pending) return
            measurementDrop.working = false
            if (r.error) { workbenchError.report(qsTr("Measurement import"), r.error); return }
            if (r.downstream) window.workbench.adoptProject(r.downstream)
            directionHost.poll()
            measurementDrop.report(window.selectedDirection, r.members || [])
        }
    }
    ColumnLayout {
        id: unifiedFrame
        anchors.fill: parent
        enabled: !updates.state.installing && !updates.preparingRecovery && !window.restoringUpdate
        readonly property int shellEdgeMargin: 16
        readonly property int shellRowGap: 8
        spacing: shellRowGap
        PersistentDirectionTabs {
            id: directionTabs
            Layout.fillWidth: true
            Layout.fillHeight: true
            theme: applicationTheme
            presentationHost: directionHost.presentation
            downstreamComponent: Component {
                DownstreamWorkbench {
                    showHeader: false
                    showRunControls: false
                    pollInView: false
                    theme: applicationTheme
                    settingsBackend: ofdmSettings
                    profileBackend: profileInput
                    sourceBackend: sourceInput
                    transmitterBackend: transmitterAnalyzer
                    measurementBackend: measurementInputs
                    aboutBackend: aboutInfo
                    receiverBackend: receiverInstruments
                    runBackend: closedLoop
                    fileBackend: workbenchFile
                    onProjectDecisionRequested: window.showFileDecision(false, takeConfigureAfterOpen())
                    onCombinedProjectDetected: window.beginPairDecision("open")
                    onUpstreamProjectDetected: window.receiveUpstreamProject()
                    onProjectWriteSettled: function(saved) { window.downstreamWriteSettled(saved) }
                    onUpdatesRequested: { updates.showUpdates(); updates.refresh() }
                    onExternalLinkRequested: function(target) { Qt.openUrlExternally(target) }
                }
            }
            upstreamComponent: Component {
                UpstreamWorkbench {
                    theme: applicationTheme
                    host: directionHost
                    onDraftRequested: function(section) { directionHost.beginDraft(section) }
                    onDraftApplyRequested: function(section, token, values) { directionHost.applyDraft(section, token, values) }
                    onDraftCancelled: function(token) { directionHost.cancelDraft(token) }
                    onConfigurationLoadRequested: directionHost.loadConfiguration()
                    onCaptureLoadRequested: function(family) { directionHost.loadCapture(family) }
                    onCapturePageRequested: function(family, first) { directionHost.capturePage(family, first) }
                    onCapturePlotRequested: function(family, first, count) { directionHost.capturePlot(family, first, count) }
                    onResourceGridRequested: directionHost.beginResourceGrid()
                    onInstrumentOpenRequested: function(kind) { directionHost.beginInstrument(kind) }
                    onInstrumentRequested: function(kind, selection, context) { directionHost.requestInstrument(kind, selection, context) }
                    onResourceGridViewRequested: function(request, context) { directionHost.requestResourceGrid(request, context) }
                    onResourceGrantRequested: function(grantId, context) { directionHost.selectResourceGrant(grantId, context) }
                }
            }
            onDirectionRequested: function(direction) { directionHost.selectDirection(direction) }
            onRunActionRequested: function(action, direction, identity) {
                directionHost.runAction(action, direction, identity)
            }
            onSaveRequested: function(direction, identity, saveAs) {
                if (directionHost.accepts(direction, identity)) window.routeFile("save", saveAs)
            }
            onOpenRequested: window.routeFile("open", false)
        }
        SimulationSetupDialog {
            id: downstreamSetup
            direction: "downstream"
            theme: applicationTheme
            backend: closedLoop
            identity: directionTabs.identityFor(direction) || ""
            state: ({configured: !!window.workbench && window.workbench.hasProject
                           && !window.workbench.loadingProject && window.workbench.runState.receiver_status === "complete",
                     project: {has_workbench: !!window.workbench && window.workbench.hasProject && !window.workbench.loadingProject}})
            readonly property bool selected: window.selectedDirection === direction
            onSelectedChanged: if (!selected) {
                if (visible) reject()
                editor.detailsPopup.close()
            }
            applicationBusy: !!directionHost.presentation.applicationBusy
            activity: window.workbench && window.workbench.runState.busy && !window.workbench.runState.diagnostic
                ? window.workbench.progressText : ""
            elapsed: window.workbench ? window.workbench.elapsedText : ""
            onErrorReported: diagnostic => workbenchError.report(qsTr("Downstream Simulation Setup"), diagnostic, editor.amountInput)
            onPolicyAccepted: directionHost.poll()
        }
        UpstreamSimulationSetup {
            id: upstreamSetup
            theme: applicationTheme
            backend: upstreamSession
            state: directionHost.upstreamState
            identity: directionTabs.identityFor("upstream") || ""
            readonly property bool upstreamSelected: window.selectedDirection === "upstream"
            onUpstreamSelectedChanged: {
                if (!upstreamSelected) {
                    if (visible) reject()
                    editor.detailsPopup.close()
                }
            }
            applicationBusy: !!directionHost.presentation.applicationBusy
            activity: state.execution_view?.activity || ""
            elapsed: state.execution_view?.elapsed || ""
            onErrorReported: diagnostic => workbenchError.report(qsTr("Upstream Simulation Setup"), diagnostic, editor.amountInput)
            onPolicyAccepted: directionHost.poll()
        }
        DirectionRunControls {
            id: sharedControls
            availableFooterWidth: unifiedFrame.width - Layout.leftMargin - Layout.rightMargin
            Layout.fillWidth: true
            Layout.leftMargin: unifiedFrame.shellEdgeMargin
            Layout.rightMargin: unifiedFrame.shellEdgeMargin
            Layout.bottomMargin: unifiedFrame.shellEdgeMargin
            theme: applicationTheme
            direction: window.selectedDirection
            identity: directionTabs.identityFor(direction)
            readonly property bool downstream: direction === "downstream"
            readonly property var currentState: downstream
                ? (window.workbench ? window.workbench.runState : ({})) : directionHost.upstreamState
            readonly property var setupPopup: downstream ? downstreamSetup : upstreamSetup
            setupAvailable: directionHost.accepts(direction, identity) && !directionHost.presentationRejected
                && (setupPopup.configured || !!setupPopup.state.project?.has_workbench)
            setupSummary: setupPopup.acceptedSummary()
            progressAvailable: setupPopup.configured
            onSetupRequested: setupPopup.openSetup()
            onPlanRequested: setupPopup.editor.openAcceptedDetails()
            canConfigure: !!directionTabs.downstreamItem && !!directionTabs.upstreamItem
                && !currentState.busy && !directionHost.presentationRejected
                && (!downstream || !window.workbench.loadingProject)
            readonly property var executionEditor: setupPopup.editor
            canStart: directionHost.accepts(direction, identity) && !setupPopup.pending
                && !setupPopup.editor.presentationCoverage.rejected && !(setupPopup.visible && setupPopup.didEdit) && !!currentState.can_start && !directionHost.presentationRejected
                && (!downstream || (window.workbench && window.workbench.hasProject
                    && window.workbench.allBlocksComplete && !window.workbench.loadingProject))
            busy: !!currentState.busy
            paused: downstream ? !!currentState.paused : !!currentState.progress && currentState.progress.status === "Paused"
            status: downstream ? directionHost.downstreamStatus
                : (directionHost.presentation.display ? directionHost.presentation.display.upstreamStatus : "")
            readonly property bool liveDownstream: downstream && !!window.workbench && !!currentState.busy
                && !currentState.diagnostic && !currentState.run_error
            readonly property bool liveUpstream: !downstream && !!currentState.progress && !!currentState.execution_view
                && (currentState.progress.status === "Running" || currentState.progress.status === "Paused")
            liveProgress: liveDownstream ? qsTr("Symbols: %1").arg(currentState.completed_symbols_text)
                : liveUpstream ? qsTr("Grants: %1").arg(currentState.progress.completed_grants_text) : ""
            elapsed: liveDownstream && currentState.timing ? qsTr("Elapsed %1").arg(currentState.timing.elapsed_text)
                : liveUpstream ? currentState.execution_view.elapsed : ""
            activityTooltip: liveDownstream ? window.workbench.activityText : ""
            diagnostic: downstream && window.workbench ? window.workbench.runState.diagnostic : null
            onHelpRequested: function(code, direction, identity) {
                if (direction === "downstream" && directionHost.accepts(direction, identity)) {
                    window.workbench.openHelp(code)
                }
            }
            onActionRequested: function(action, direction, identity) {
                directionTabs.requestRunAction(action, direction, identity)
            }
        }
    }
    Timer {
        interval: applicationTheme.sessionPollIntervalMs
        running: true
        repeat: true
        onTriggered: {
            if (window.workbench) {
                window.workbench.adoptTransmitterState(JSON.parse(transmitterAnalyzer.poll()))
                window.workbench.pollRun()
            }
            // Applying an execution policy advances the session revision read by the shell.
            if (window.selectedDirection === "downstream" || downstreamSetup.pending) downstreamSetup.editor.refresh()
            downstreamSetup.pollSetup()
            if (window.selectedDirection === "upstream" || upstreamSetup.editor.detailsPopup.visible)
                upstreamSetup.editor.refresh()
            directionHost.poll()
            upstreamSetup.pollSetup()
            if (window.saveBeforeFileDecision && window.pendingFileDirection === window.upstreamFileDirection) {
                const actual = JSON.parse(upstreamSession.state())
                if (!actual.preparing) {
                    window.resolveFileDecision(false, actual.project.status !== "saved" || !!actual.project.dirty)
                }
            }
            sharedControls.retryRejectedText()
        }
    }
}
