/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/presentation"

WorkbenchDialog {
    id: workspace
    required property var host
    signal advancedRequested(string section)
    signal scheduledGridRequested()
    property string entrySection: "overview"
    property bool advanced: false
    readonly property bool showingFrequency: !advanced && entrySection === "ucd"
    readonly property alias frequencyView: frequencyLoader.item
    readonly property bool showingProfiles: !advanced && entrySection === "profiles"
    readonly property alias profileView: profileLoader.item
    readonly property bool showingGrant: !advanced && entrySection === "grants"
    readonly property alias grantView: grantLoader.item
    readonly property bool showingPilots: !advanced && entrySection === "pilots"
    readonly property alias pilotView: pilotLoader.item
    property bool grantDetail: false
    property string grantContext: ""
    property bool grantOpenFailed: false
    readonly property var runtime: host.upstreamState || ({})
    readonly property var observation: host.instrumentState || ({})
    // The shell already displays the current action error in its own popup.
    readonly property string inspectionReason: observation.reason === runtime.error ? "" : observation.reason || ""
    // Read directly from the shell's admitted presentation. Scientific arrays have one display owner.
    readonly property var snapshot: visible && identityCurrent && runtime.configured && observation.snapshot && observation.snapshot.kind === "workspace" ? observation.snapshot : null
    readonly property var profile: snapshot ? snapshot.profile : null
    readonly property var draft: host.draftState || ({})
    readonly property bool idle: !runtime.preparing && !runtime.busy && !runtime.application_busy
    readonly property bool shellRejected: host.presentationRejected === true
    readonly property bool admissionRejected: shellRejected || displayOwner.rejected
    readonly property bool ready: !openFailed && observation.status === "ready" && snapshot !== null && idle && !admissionRejected
    readonly property bool identityCurrent: inspectedSession !== "" && inspectedSession === runtime.session
            && inspectedGeneration === runtime.generation
    readonly property bool ownsDraft: identityCurrent && draft.section === "basic" && draft.token === ownedToken
            && ownedToken !== "" && draft.baseSession === inspectedSession && draft.baseGeneration === inspectedGeneration
    readonly property var display: displayOwner.value || ({})
    property PresentationOwner displayOwner: PresentationOwner { theme: workspace.theme }
    property string inspectedSession: ""
    property string ownedToken: ""
    property bool openFailed: false
    readonly property bool basic: snapshot !== null && snapshot.metadata.input_mode === "Basic"
    readonly property int viewed: snapshot ? snapshot.viewed_iuc : -1
    readonly property bool editableRecipe: basic && !snapshot.canonical_changed && !snapshot.settings_changed
    readonly property bool canEdit: ready && editableRecipe && ownsDraft && !cmtsWizard.visible
            && profile?.iuc === viewed && profile.advertised_iucs.includes(viewed)
            && (!showingProfiles || (profileView?.labels.iuc === viewed && !profileView.coverage.rejected))
    function editSection(section) {
        if (!canEdit || advanced) return false
        return cmtsWizard.editCurrent(section, viewed)
    }
    readonly property int preferredWidth: 1220
    readonly property int preferredHeight: 768
    readonly property int windowInset: 18
    readonly property int gutter: 16
    readonly property int compactWidth: 840
    readonly property int compactNavigationWidth: 1060
    property string inspectedGeneration: ""
    property bool wantsRefresh: false
    objectName: "upstreamOfdmaWorkspace"
    title: "Upstream OFDMA configuration"
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(preferredWidth, parent ? parent.width - windowInset * 2 : preferredWidth)
    height: Math.min(preferredHeight, parent ? parent.height - windowInset * 2 : preferredHeight)
    modal: true
    focus: true
    padding: gutter
    background: Rectangle { color: workspace.theme.panel; border.color: workspace.theme.line; radius: workspace.gutter }

    readonly property real hzPerMHz: 1000000
    function frequencyPair(values) {
        return values ? values.map(hz => String(hz / hzPerMHz)).join(" – ") : "RF alignment unavailable"
    }
    function fieldOrigin(path) {
        const sources = profile && profile.field_origins
        if (!sources) return ""
        const value = sources[path] || sources[""] || ""
        if (value.startsWith("/")) return "From recipe " + value
        if (value.startsWith("derived.")) return "Derived · " + value.substring("derived.".length).replace(/_/g, " ")
        return value ? "Template " + value : ""
    }
    // Independently formatted labels and the canonical text control retain one admitted copy.
    function updateDisplay() {
        if (!opened || !snapshot) {
            displayOwner.clear()
            return
        }
        const v = snapshot
        const p = v.profile
        const measured = v.metadata.input_mode === "Measured"
        const origins = {}
        for (const path of ["/presets/0/channel/subcarrier_spacing_khz", "/simulation/selected_iuc",
                            "/presets/0/channel/cyclic_prefix_samples", "/presets/0/channel/frame_symbols",
                            "/simulation/frames", "/simulation/grants"]) {
            origins[path] = fieldOrigin(path)
        }
        const changes = [v.canonical_changed ? "canonical document" : "",
                         v.settings_changed ? "effective session settings" : ""].filter(Boolean)
        displayOwner.replace({
            spacing: String(p.spacing_hz), selected: String(v.selected_iuc), active: frequencyPair(p.active_centers_hz),
            edges: frequencyPair(p.physical_edges_hz), prefix: v.prefix + " / " + v.rolloff,
            symbols: String(v.symbols), frames: String(v.frames), grants: String(v.repetitions), fft: String(p.fft_bins),
            assignment: p.assigned_iucs ? "Assigned to CM: " + p.assigned_iucs.join(", ") : "",
            template: v.template ? "Template: " + v.template + "   ·   " + (p.origin_source || "RF alignment unavailable") : "",
            limits: "Capture limits: " + v.options.retained_points + " points per selected tap   ·   "
                    + v.receiver_observations.maximum_frames + " receiver estimate frames   ·   "
                    + v.receiver_observations.maximum_scalar_slots + " scalar slots",
            digest: v.origin_sha256 ? (measured ? "Original canonical context SHA-256: " : "Source SHA-256: ") + v.origin_sha256 : "",
            documentTitle: measured ? "Original canonical context before capture association" :
                    v.inspecting_generated ? "Original generated canonical JSON" : "Accepted canonical JSON",
            page: advanced && v.canonical ? v.canonical.text : "", origins: origins,
            edits: changes.length ? "Advanced edits: " + changes.join(", ") + ". Applying the recipe restores its generated settings." : "",
            validation: v.validated_iuc != null ? "Validated IUC " + v.validated_iuc + ". Apply to accept the recipe." : ""
        })
    }
    function showSection(section) {
        entrySection = section
        advanced = false
        return openChecked()
    }
    function refresh() {
        if (!opened || !idle || !runtime.configured || shellRejected || (!wantsRefresh && identityCurrent))
            return
        wantsRefresh = false
        if (!identityCurrent) {
            grantDetail = false
            grantContext = ""
            ownedToken = ""
            inspectedSession = runtime.session
            inspectedGeneration = runtime.generation
        }
        openFailed = false
        if (!ownsDraft) {
            const previous = host.draftState ? host.draftState.token : ""
            if (!host.beginDraft("basic")) {
                openFailed = true
                return
            }
            const started = host.draftState
            if (!started || started.section !== "basic" || !started.token || started.token === previous ||
                    started.baseSession !== inspectedSession || started.baseGeneration !== inspectedGeneration || shellRejected) {
                openFailed = true
                return
            }
            ownedToken = started.token
        }
        openFailed = !host.beginInstrument("workspace")
    }
    function checkGeneration() {
        if (opened && idle && runtime.configured && !shellRejected && (wantsRefresh || !identityCurrent))
            Qt.callLater(refresh)
    }
    function retry() {
        if (opened && idle && !shellRejected) {
            wantsRefresh = true
            refresh()
        }
    }
    function query(selection) {
        if (!ready || !identityCurrent)
            return false
        const context = {query_sequence: observation.query_sequence,
            configuration_generation: observation.configuration_generation,
            session_token: observation.session_token, run: observation.run}
        return host.requestInstrument("workspace", selection, context)
    }
    function inspectGrantProfile(iuc) {
        if (!showingGrant || !query({iuc: iuc}))
            return false
        entrySection = "profiles"
        return true
    }
    function inspectGrant() {
        if (!opened || !showingGrant || !grantDetail || !ready || !identityCurrent || grantOpenFailed)
            return
        if (viewed !== snapshot.selected_iuc) {
            query({iuc: snapshot.selected_iuc})
            return
        }
        if (grantContext === observation.session_token)
            return
        grantContext = observation.session_token
        grantOpenFailed = !host.beginResourceGrid()
    }
    onShowingGrantChanged: grantDetail = false
    onGrantDetailChanged: {
        grantContext = ""
        grantOpenFailed = false
        if (grantDetail) Qt.callLater(inspectGrant)
    }
    onReadyChanged: { if (ready && showingGrant) Qt.callLater(inspectGrant) }
    onViewedChanged: { if (grantDetail && snapshot && viewed === snapshot.selected_iuc) Qt.callLater(inspectGrant) }
    function openAdvanced(section) {
        close()
        advancedRequested(section)
    }
    onOpened: { wantsRefresh = true; checkGeneration(); updateDisplay() }
    onRuntimeChanged: checkGeneration()
    onIdentityCurrentChanged: checkGeneration()
    onIdleChanged: checkGeneration()
    onShellRejectedChanged: checkGeneration()
    onSnapshotChanged: Qt.callLater(updateDisplay)
    onAdvancedChanged: Qt.callLater(updateDisplay)
    onClosed: {
        grantDetail = false
        grantContext = ""
        grantOpenFailed = false
        if (ownsDraft && draft.outcome !== "accepted")
            host.cancelDraft(ownedToken)
        ownedToken = ""
        inspectedSession = ""
        inspectedGeneration = ""
        openFailed = false
        wantsRefresh = false
        displayOwner.clear()
    }

    component Action: WorkbenchActionButton { theme: workspace.theme; compact: workspace.width < workspace.compactNavigationWidth }
    component Caption: Label { color: workspace.theme.muted; wrapMode: Text.Wrap }
    component Heading: Label { color: workspace.theme.text; font.bold: true; font.pixelSize: 19; wrapMode: Text.Wrap }
    component Metric: ConfigurationRow {
        id: metric
        required property string label
        required property string reading
        property string origin: ""
        parameter: label
        theme: workspace.theme
        Label {
            text: metric.reading
            color: workspace.theme.text
            verticalAlignment: Text.AlignVCenter
            wrapMode: Text.Wrap
            Accessible.description: metric.origin
            ToolTip.visible: originHover.hovered && metric.origin.length > 0
            ToolTip.text: metric.origin
            HoverHandler { id: originHover }
        }
    }

    readonly property alias cmtsConfiguration: cmtsWizard
    UpstreamCmtsWizard { id: cmtsWizard; theme: workspace.theme; host: workspace.host }
    contentItem: ColumnLayout {
        spacing: workspace.gutter
        RowLayout {
            Layout.fillWidth: true
            Action { text: "Upstream CMTS Wizard"; enabled: workspace.idle; onClicked: cmtsWizard.openChecked() }
            Item { Layout.fillWidth: true }
            Action {
                objectName: "ofcfgEditTiming"
                visible: workspace.editableRecipe && !workspace.advanced && workspace.entrySection === "overview"
                enabled: workspace.canEdit
                text: qsTr("Edit symbol timing")
                onClicked: workspace.editSection("timing")
            }
            Action {
                objectName: "ofcfgEditSection"
                visible: workspace.editableRecipe && !workspace.advanced
                enabled: workspace.canEdit
                primary: true
                text: workspace.showingFrequency ? qsTr("Edit frequency plan")
                    : workspace.showingProfiles ? qsTr("Edit IUC / QAM")
                    : workspace.showingPilots ? qsTr("Edit pilot pattern")
                    : workspace.showingGrant ? qsTr("Edit assignments and grants")
                    : qsTr("Edit operating region")
                onClicked: workspace.editSection(workspace.entrySection)
            }
            Action {
                objectName: "ofcfgAdvancedEdit"
                visible: !!workspace.snapshot && !workspace.editableRecipe && !workspace.advanced
                enabled: workspace.ready
                text: workspace.showingGrant ? qsTr("Edit MAP / grants")
                    : workspace.showingProfiles || workspace.showingPilots ? qsTr("Edit burst groups")
                    : qsTr("Edit UCD / channel")
                onClicked: workspace.openAdvanced(workspace.showingGrant ? "grants"
                    : workspace.showingProfiles || workspace.showingPilots ? "profiles" : "ucd")
            }
        }
        RowLayout {
            Layout.fillWidth: true
            Action { text: "Overview"; primary: !workspace.advanced && !workspace.showingFrequency && !workspace.showingProfiles && !workspace.showingGrant && !workspace.showingPilots; onClicked: { workspace.advanced = false; workspace.entrySection = "overview" } }
            Action { text: "Frequency plan"; primary: workspace.showingFrequency; enabled: !!workspace.snapshot; onClicked: { workspace.advanced = false; workspace.entrySection = "ucd" } }
            Action { text: "Burst profiles"; primary: workspace.showingProfiles; enabled: !!workspace.snapshot; onClicked: { workspace.advanced = false; workspace.entrySection = "profiles" } }
            Action { text: "Pilot pattern"; objectName: "openOfdmaPilots"; primary: workspace.showingPilots; enabled: !!workspace.snapshot; onClicked: { workspace.advanced = false; workspace.entrySection = "pilots" } }
            Action { text: "Grant map"; primary: workspace.showingGrant; enabled: !!workspace.snapshot; onClicked: { workspace.advanced = false; workspace.entrySection = "grants" } }
            Action {
                text: "Advanced"; primary: workspace.advanced; enabled: workspace.ready
                onClicked: {
                    workspace.advanced = true
                    if (workspace.ready)
                        workspace.query({iuc: workspace.viewed, canonical_page: 0})
                }
            }
            Item { Layout.fillWidth: true }
            Action { text: "Load configuration…"; enabled: workspace.idle; onClicked: workspace.host.loadConfiguration(true) }
        }
        Rectangle { Layout.fillWidth: true; height: 1; color: workspace.theme.line }
        Loader {
            id: pilotLoader
            Layout.fillWidth: true
            Layout.fillHeight: true
            Layout.minimumWidth: 0
            Layout.minimumHeight: 0
            active: workspace.opened && workspace.showingPilots && !!workspace.profile
            visible: active
            sourceComponent: OfdmaPilotView {
                theme: workspace.theme
                workspaceSnapshot: workspace.snapshot
                interactive: workspace.ready
                onProjectionRequested: (iuc, selection) => workspace.query({iuc: iuc, pilot: selection})
            }
        }
        ScrollView {
            id: scroll
            visible: !workspace.showingPilots
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentWidth: availableWidth
            ColumnLayout {
                width: scroll.availableWidth
                spacing: workspace.gutter
                Heading { text: workspace.advanced ? "Advanced configuration" : workspace.showingFrequency ? "UCD frequency plan" : workspace.showingProfiles ? "IUC burst profiles" : workspace.showingPilots ? "OFDMA pilot pattern" : workspace.showingGrant ? "Synthetic MAP grant allocation" : "Basic channel overview" }
                Caption {
                    visible: !workspace.snapshot
                    Layout.fillWidth: true
                    text: workspace.runtime.configured ? workspace.inspectionReason || "Reading the accepted configuration…"
                        : "Load a Basic recipe, a canonical configuration or a measured experiment. For a saved workbench, use File → Open."
                }
                Loader {
                    id: frequencyLoader
                    Layout.fillWidth: true
                    active: workspace.opened && workspace.showingFrequency && !!workspace.profile
                    visible: active
                    sourceComponent: OfdmaFrequencyView { theme: workspace.theme; profile: workspace.profile; summary: workspace.snapshot; contextKey: workspace.inspectedSession + "/" + workspace.inspectedGeneration + "/" + workspace.viewed }
                }
                Loader {
                    id: profileLoader
                    Layout.fillWidth: true
                    active: workspace.opened && workspace.showingProfiles && !!workspace.profile
                    visible: active
                    sourceComponent: OfdmaProfileView {
                        interactive: workspace.ready
                        theme: workspace.theme
                        profile: workspace.profile
                        summary: workspace.snapshot
                        contextKey: workspace.inspectedSession + "/" + workspace.inspectedGeneration + "/" + workspace.viewed
                        onIucRequested: iuc => workspace.query({iuc: iuc})
                        onPilotRequested: workspace.entrySection = "pilots"
                        onGridRequested: {
                            if (workspace.ready && workspace.viewed === workspace.snapshot.selected_iuc)
                                workspace.scheduledGridRequested()
                        }
                    }
                }
                Loader {
                    Layout.fillWidth: true
                    active: workspace.opened && workspace.showingGrant && !workspace.grantDetail && !!workspace.snapshot
                    visible: active
                    sourceComponent: OfdmaGrantSchedule {
                        theme: workspace.theme
                        observation: workspace.snapshot ? workspace.snapshot.schedule : null
                        interactive: workspace.ready
                        onInspectCells: workspace.grantDetail = true
                        onInspectProfile: iuc => workspace.inspectGrantProfile(iuc)
                    }
                }
                Action {
                    visible: workspace.showingGrant && workspace.grantDetail
                    text: "Back to whole schedule"
                    onClicked: workspace.grantDetail = false
                }
                Action {
                    visible: workspace.showingGrant && workspace.grantDetail && workspace.grantOpenFailed
                    text: "Retry grant map"
                    onClicked: { workspace.grantContext = ""; workspace.grantOpenFailed = false; workspace.inspectGrant() }
                }
                Loader {
                    id: grantLoader
                    Layout.fillWidth: true
                    active: workspace.opened && workspace.showingGrant && workspace.grantDetail
                    visible: active
                    sourceComponent: ResourceGridView {
                        theme: workspace.theme
                        host: workspace.host
                        allocationProfile: workspace.snapshot && workspace.profile && workspace.viewed === workspace.snapshot.selected_iuc ? workspace.profile : null
                        plannedGrants: workspace.snapshot && workspace.snapshot.schedule && workspace.snapshot.schedule.plan ? workspace.snapshot.schedule.plan.grants : null
                        allocationSessionToken: workspace.observation.session_token || ""
                        onViewRequested: (request, context) => workspace.host.requestResourceGrid(request, context)
                        onGrantRequested: (grantId, context) => workspace.host.selectResourceGrant(grantId, context)
                    }
                }
                ColumnLayout {
                    visible: workspace.snapshot !== null && !workspace.advanced && !workspace.showingFrequency && !workspace.showingProfiles && !workspace.showingGrant && !workspace.showingPilots
                    Layout.fillWidth: true
                    spacing: workspace.gutter
                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0
                        ConfigurationHeader { theme: workspace.theme }
                        Metric { label: "Input"; reading: workspace.snapshot ? workspace.snapshot.metadata.input_mode : "—" }
                        Metric { label: "Subcarrier spacing"; unit: "Hz"; origin: (workspace.display.origins || ({}))["/presets/0/channel/subcarrier_spacing_khz"] || ""; reading: workspace.display.spacing || "—" }
                        Metric { label: "Scheduled IUC"; origin: (workspace.display.origins || ({}))["/simulation/selected_iuc"] || ""; reading: workspace.display.selected || "—" }
                        Metric { label: "First / last active center"; unit: "MHz"; reading: workspace.display.active || "—" }
                        Metric { label: "Physical edges"; unit: "MHz"; reading: workspace.display.edges || "—" }
                        Metric { label: "Prefix / rolloff"; unit: "samples"; origin: (workspace.display.origins || ({}))["/presets/0/channel/cyclic_prefix_samples"] || ""; reading: workspace.display.prefix || "—" }
                        Metric { label: "Symbols per frame"; unit: "symbols"; origin: (workspace.display.origins || ({}))["/presets/0/channel/frame_symbols"] || ""; reading: workspace.display.symbols || "—" }
                        Metric { label: "Frames per grant"; unit: "frames"; origin: (workspace.display.origins || ({}))["/simulation/frames"] || ""; reading: workspace.display.frames || "—" }
                        Metric { label: "Allocation-mode repetitions"; unit: "grants"; origin: (workspace.display.origins || ({}))["/simulation/grants"] || ""; reading: workspace.display.grants || "—" }
                        Metric { label: "Channel"; reading: workspace.snapshot ? workspace.snapshot.channel_input : "—" }
                        Metric { label: "CM transmit correction"; reading: workspace.snapshot ? workspace.snapshot.correction_input : "—" }
                        Metric { label: "FFT"; unit: "bins"; reading: workspace.display.fft || "—" }
                    }
                    ConfigurationRow {
                        theme: workspace.theme
                        parameter: "Inspect IUC"
                        ComboBox {
                            id: iucChoice
                            objectName: "ofcfgViewedIuc"
                            Accessible.name: "Inspect advertised IUC"
                            model: workspace.profile ? workspace.profile.advertised_iucs : []
                            currentIndex: workspace.profile ? model.indexOf(workspace.viewed) : -1
                            enabled: workspace.ready
                            onActivated: index => workspace.query({iuc: model[index]})
                        }
                    }
                    Caption { text: workspace.display.assignment || "" }
                    Caption {
                        Layout.fillWidth: true
                        visible: workspace.basic
                        text: workspace.display.template || ""
                    }
                }
                ColumnLayout {
                    visible: workspace.advanced
                    Layout.fillWidth: true
                    Heading { text: "Numeric editors" }
                    Flow {
                        Layout.fillWidth: true
                        spacing: workspace.gutter
                        Action { text: "UCD / channel"; enabled: workspace.ready; onClicked: workspace.openAdvanced("ucd") }
                        Action { text: "Burst profiles"; enabled: workspace.ready; onClicked: workspace.openAdvanced("profiles") }
                        Action { text: "MAP / grants"; enabled: workspace.ready; onClicked: workspace.openAdvanced("grants") }
                    }
                    Caption {
                        visible: !!workspace.snapshot
                        Layout.fillWidth: true
                        text: workspace.display.limits || ""
                    }
                    Caption { visible: !!workspace.snapshot; Layout.fillWidth: true; text: workspace.display.digest || ""; wrapMode: Text.WrapAnywhere }
                    RowLayout {
                        visible: !!workspace.snapshot && !!workspace.snapshot.canonical_changed
                        Action { text: "Accepted document"; onClicked: workspace.query({iuc: workspace.viewed, canonical_page: 0}) }
                        Action { text: "Original generated document"; onClicked: workspace.query({iuc: workspace.viewed, canonical_page: 0, generated: true}) }
                    }
                    Heading { text: workspace.display.documentTitle || ""; visible: !!workspace.snapshot }
                    ScrollView {
                        visible: !!workspace.snapshot && !!workspace.snapshot.canonical
                        Layout.fillWidth: true
                        Layout.preferredHeight: workspace.preferredHeight / 3
                        TextArea { readOnly: true; selectByMouse: true; font.family: "monospace"; objectName: "ofcfgDocumentPage"; text: workspace.display.page || ""; color: workspace.theme.text; wrapMode: TextEdit.NoWrap }
                    }
                    RowLayout {
                        visible: !!workspace.snapshot && !!workspace.snapshot.canonical && workspace.snapshot.canonical.pages > 1
                        Action { text: "Previous page"; enabled: workspace.ready && !!workspace.snapshot.canonical && workspace.snapshot.canonical.page > 0; onClicked: workspace.query({iuc: workspace.viewed, generated: workspace.snapshot.inspecting_generated, canonical_page: workspace.snapshot.canonical.page - 1}) }
                        Action { text: "Next page"; enabled: workspace.ready && !!workspace.snapshot.canonical && workspace.snapshot.canonical.page + 1 < workspace.snapshot.canonical.pages; onClicked: workspace.query({iuc: workspace.viewed, generated: workspace.snapshot.inspecting_generated, canonical_page: workspace.snapshot.canonical.page + 1}) }
                    }
                }
            }
        }
        Caption {
            Layout.fillWidth: true
            objectName: "ofcfgStatus"
            visible: !workspace.showingPilots || !workspace.snapshot || workspace.openFailed || workspace.admissionRejected || workspace.observation.status === "error"
            color: workspace.admissionRejected || workspace.openFailed ? workspace.theme.statusError : workspace.theme.muted
            text: workspace.admissionRejected ? "Presentation limits reached. Retry after freeing display space."
                : workspace.openFailed ? "Could not open the configuration inspection."
                : workspace.observation.status !== "ready" ? workspace.inspectionReason
                : workspace.display.edits || workspace.display.validation ||
                    (workspace.runtime.can_start ? "Ready to run the accepted configuration." : "")
        }
    }
    footer: RowLayout {
        spacing: workspace.gutter
        Item { Layout.fillWidth: true }
        Action { text: "Retry"; visible: !!workspace.runtime.configured && (workspace.openFailed || workspace.admissionRejected || workspace.observation.status === "error" || workspace.observation.status === "unavailable"); enabled: workspace.idle && !workspace.shellRejected; onClicked: workspace.retry() }
        Action { text: "Validate"; visible: !workspace.showingPilots; enabled: workspace.basic && workspace.ready; onClicked: workspace.query({iuc: workspace.viewed, validate: true}) }
        Action { text: "Apply"; visible: !workspace.showingPilots; primary: true; enabled: workspace.ready && workspace.basic && workspace.snapshot.validated_iuc === workspace.viewed && workspace.ownsDraft && workspace.draft.can_apply; onClicked: workspace.host.applyDraft("basic", workspace.ownedToken, {selected_iuc: workspace.viewed}) }
        Action { text: "Close"; onClicked: workspace.close() }
    }
}
