// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../shared/components"
import "../shared/presentation"

WorkbenchDialog {
    id: wizard
    focus: true
    padding: theme.dialogFooterInset
    required property var host
    title: qsTr("Upstream CMTS configuration")
    parent: Overlay.overlay
    anchors.centerIn: parent
    modal: true
    width: Math.min(1050, parent.width - 24)
    height: Math.min(750, parent.height - 24)
    property int page: 0
    property string identity: ""
    property string original: ""
    property string templateSource: ""
    property string template25: ""
    property var regions: []
    property var patternCatalog: []
    readonly property var pilotInventory: patternCatalog.find(entry => entry.spacing === recipe?.channel?.subcarrier_spacing_khz)?.values || []
    function choicesFor(owner, modulationKey, patternKey) {
        if (!recipe || !owner || owner[modulationKey] === "zero") return [0]
        const families = []
        function include(row, key) {
            if ((row === owner && key === patternKey) || !row) return
            const item = pilotInventory.find(entry => entry.pattern === row[key])
            if (item) families.push(item.boosted)
        }
        for (const profile of recipe.iuc_profiles) {
            include(profile, "default_pilot_pattern")
            for (const row of profile.frequency_overrides || []) include(row, "pilot_pattern")
        }
        return pilotInventory.filter(item => families.every(family => family === item.boosted)).map(item => item.pattern)
    }
    function configuredSelection() {
        return {iuc: recipe.iuc_profiles[profileIndex].iuc, pilot:{mode:"configured",
            frame_index:0,first_symbol:0,symbol_count:0,first_carrier:0,carrier_count:0}}
    }
    property bool widthEdited: false
    property bool autoPlacement: true
    property bool profilesEdited: false
    property bool synthetic: false
    readonly property var region: regions.find(item => item.id === recipe?.channel?.operating_region)
    readonly property var placement: (region || regions[0])?.channels.find(item => item.spacing === recipe?.channel?.subcarrier_spacing_khz)
    function regionName(id) { return ({low_split:"Low-Split", mid_split:"Mid-Split", high_split:"High-Split"})[id] || "Unspecified" }
    function planRegion(id, spacing, place) {
        const next = regions.find(item => item.id === id)
        const plan = next?.channels.find(item => item.spacing === spacing)
        if (!plan || !recipe) return
        const channel = Object.assign({}, recipe.channel, {operating_region:id, subcarrier_spacing_khz:spacing})
        if (place) {
            channel.lower_frequency_hz = plan.centers[0]
            channel.upper_frequency_hz = plan.centers[1]
        }
        recipe = Object.assign({},recipe,{channel:channel})
        dirty = true
    }
    function newSource() {
        loadSource(templateSource)
        synthetic = true
        if (!regions.length) return
        // The example supplies valid science defaults. Start a new continuous channel without example holes.
        delete recipe.channel.excluded_bands
        delete recipe.channel.unused_bands
        planRegion("high_split",recipe.channel.subcarrier_spacing_khz,true)
    }
    property var catalog: ({})
    readonly property alias reviewPage: dashboard
    readonly property alias diagnostic: warning
    readonly property alias sourceChoice: sources
    property string checkedSource: ""
    property string readOnlyReason: ""
    property var recipe: null
    readonly property var checked: projection.value
    property PresentationOwner projection: PresentationOwner { theme: wizard.theme }
    property bool pending: false
    property bool advanceAfterCheck: false
    property string submitted: ""
    property bool dirty: false
    property int profileIndex: 0
    property int plot: 0
    readonly property var pages: ["Existing inputs", "Channel plan", "Symbol timing", "IUC burst profiles",
                                  "CM assignment and grants", "Resource allocation", "Review and apply"]
    function call(action, text, selection) {
        return JSON.parse(host.upstreamBackend.cmts_wizard(JSON.stringify({
            action: action, identity: identity, recipe: text || "", selection: selection || {}
        })))
    }
    function report(message) { warning.report(title, message) }
    function loadSource(text) {
        autoPlacement = true; widthEdited = false; profilesEdited = false; synthetic = false; recipe = JSON.parse(text); checkedSource = text
        projection.clear(); dirty = false; profileIndex = 0
    }
    function setField(object, key, value) {
        if (page === 3) profilesEdited = true
        if (page === 1 && ["lower_frequency_hz","upper_frequency_hz","excluded_bands","unused_bands"].includes(key)) autoPlacement = false
        object[key] = value
        dirty = true
    }
    function replaceRecords(owner, key, value) {
        setField(owner, key, value)
        recipe = Object.assign({}, recipe)
    }
    function check(selection) {
        if (pending) return false
        const text = dirty ? JSON.stringify(recipe) : checkedSource
        const result = call("check", text, selection || configuredSelection())
        if (result.error) { report(result.error); return false }
        submitted = text
        pending = true
        return true
    }
    Timer {
        interval: 75
        running: wizard.visible && wizard.pending
        repeat: true
        onTriggered: {
            const result = wizard.call("poll")
            if (result.pending) return
            wizard.pending = false
            if (result.error || !wizard.projection.replace(result)) {
                wizard.advanceAfterCheck = false
                wizard.report(result.error || wizard.projection.message)
                return
            }
            // Publish a new object tree so each bound field reflects the admitted draft.
            wizard.recipe = JSON.parse(wizard.submitted)
            wizard.checkedSource = wizard.submitted
            wizard.dirty = false
            if (wizard.advanceAfterCheck) ++wizard.page
            wizard.advanceAfterCheck = false
        }
    }
    function inspectScheduled() {
        // A zero-sized viewport requests the whole allocation from the public Rust API.
        const accepted = check({iuc: checked.selected_iuc, pilot: {
            mode: "scheduled", first_symbol: 0, symbol_count: 0, frame_index: 0,
            first_carrier: 0, carrier_count: 0
        }})
        if (accepted) plot = 2
        return accepted
    }
    function apply() {
        if (dirty || !checked || pending) return
        const result = call("apply", checkedSource)
        if (result.error) { report(result.error); return }
        host.poll(); close()
    }
    onOpened: {
        page = 0; plot = 0; sources.currentIndex = 0
        const start = call("open")
        readOnlyReason = start.error || start.read_only || ""
        identity = start.identity || ""; original = start.existing || ""; templateSource = start.template || ""; template25 = start.template25 || ""; catalog = start.catalog || ({})
        patternCatalog = start.patterns || []; regions = start.regions || []
        if (!readOnlyReason) { if (original) loadSource(original); else newSource() }
    }
    onClosed: { call("close"); pending = false; advanceAfterCheck = false; recipe = null; projection.clear(); original = ""; checkedSource = ""; templateSource = ""; template25 = ""; catalog = ({}) }
    WorkbenchErrorDialog { id: warning; theme: wizard.theme }
    WorkbenchDialog {
        id: frameHelp
        objectName: "frameSymbolsHelp"
        theme: wizard.theme
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(440, wizard.width)
        modal: true
        focus: true
        title: qsTr("Symbols per frame")
        standardButtons: Dialog.Close
        padding: theme.dialogFooterInset
        contentItem: ColumnLayout {
            Label {
                Layout.fillWidth: true
                text: frameField.parameterHelp
                color: wizard.theme.text
                wrapMode: Text.WordWrap
            }
            GridLayout {
                columns: 2
                columnSpacing: wizard.theme.dialogFooterInset
                Label { text: qsTr("Subcarrier spacing"); color: wizard.theme.muted }
                Label { text: (wizard.checked?.profile?.spacing_hz / 1000) + " kHz"; color: wizard.theme.text }
                Label { text: qsTr("Encompassed bandwidth"); color: wizard.theme.muted }
                Label { text: (wizard.checked?.bandwidth_hz / 1000000) + " MHz"; color: wizard.theme.text }
                Label { text: qsTr("Allowed whole numbers"); color: wizard.theme.text }
                Label {
                    objectName: "frameSymbolsAllowedRange"
                    text: wizard.checked?.performance?.frame_symbol_limits?.join("–") || ""
                    font.bold: true
                    color: wizard.theme.accent
                }
            }
        }
    }
    component ButtonAction: WorkbenchActionButton { theme: wizard.theme }
    component Field: ConfigurationRow {
        id: field
        required property var owner
        required property string keyName
        property var fallback: ""
        property bool frequency: false
        theme: wizard.theme
        Layout.fillWidth: true
        unitEditor: FrequencyUnitPicker {
            id: units
            theme: wizard.theme
            parameter: field.parameter
            visible: field.frequency
        }
        TextField {
            id: input
            hoverEnabled: true
            Accessible.name: field.parameter
            Accessible.description: field.parameterHelp
            ToolTip.text: field.parameterHelp
            ToolTip.delay: wizard.theme.tooltipDelayMs
            ToolTip.visible: field.parameterHelp.length > 0 && (hovered ||
                (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason)))
            text: {
                const value = field.owner?.[field.keyName] ?? field.fallback
                return field.frequency && value !== "" ? units.display(value) : String(value)
            }
            selectByMouse: true
            onTextEdited: {
                let value = text
                if (text.trim() !== "" && Number.isFinite(Number(text))) {
                    value = field.frequency ? units.parse(text) : Number(text)
                }
                wizard.setField(field.owner, field.keyName, value)
            }
        }
    }
    component Choice: ConfigurationRow {
        id: choice
        required property var owner
        required property string keyName
        required property var values
        property var fallback
        theme: wizard.theme
        ComboBox {
            objectName: "wizardChoice_" + choice.keyName
            model: choice.values || []
            currentIndex: model.indexOf(choice.owner?.[choice.keyName] ?? choice.fallback)
            onActivated: {
                const value = model[currentIndex]
                if (choice.keyName === "default_modulation") {
                    if (value === "zero") choice.owner.default_pilot_pattern = 0
                    else if (choice.owner.default_pilot_pattern === 0) {
                        choice.owner.default_modulation = value
                        choice.owner.default_pilot_pattern = wizard.choicesFor(choice.owner,choice.keyName,"default_pilot_pattern")[0] ?? null
                    }
                }
                wizard.replaceRecords(choice.owner,choice.keyName,value)
            }
        }
    }
    contentItem: ColumnLayout {
        Label { text: (wizard.page + 1) + " / 7   " + wizard.pages[wizard.page]; color: wizard.theme.text; font.bold: true }
        ProgressBar { Layout.fillWidth: true; from: 0; to: wizard.pages.length; value: wizard.page + 1 }
        StackLayout {
            Layout.fillWidth: true; Layout.fillHeight: true; enabled: !wizard.pending; currentIndex: wizard.page
            ColumnLayout {
                Label { text: wizard.readOnlyReason || "Choose the source for this configuration."; wrapMode: Text.Wrap; Layout.fillWidth: true; color: wizard.theme.text }
                ComboBox { id: sources; visible: !wizard.readOnlyReason
                    model: wizard.original ? ["Current Basic recipe","New synthetic channel"] : ["New synthetic channel"]
                    onActivated: { if (wizard.original && currentIndex === 0) wizard.loadSource(wizard.original); else wizard.newSource() } }
                Label { visible: !wizard.readOnlyReason; text: "Select upstream operating region"; color: wizard.theme.text; font.bold: true }
                Repeater {
                    model: wizard.readOnlyReason ? [] : wizard.regions
                    RadioButton {
                        required property var modelData
                        text: wizard.regionName(modelData.id) + "   " + modelData.edges.map(hz => hz / 1000000).join("–") + " MHz"
                        checked: wizard.region?.id === modelData.id
                        onClicked: wizard.planRegion(modelData.id,wizard.recipe.channel.subcarrier_spacing_khz,wizard.synthetic && wizard.autoPlacement)
                    }
                }
                Label { visible: !!wizard.original && !wizard.synthetic && !wizard.region; text: "Operating region unspecified in the source."; color: wizard.theme.muted }
                RadioButton { visible: !wizard.readOnlyReason; enabled: false; text: "Ultra-High-Split (FDD) · unavailable in ordinary-coax-3.1-v1" }
                Item { Layout.fillHeight: true }
            }
            ScrollView {
                id: channelScroll
                clip: true
                contentWidth: availableWidth
                ColumnLayout {
                    width: channelScroll.availableWidth
                Label { text: wizard.regionName(wizard.region?.id) + (wizard.region ? "   ·   " + wizard.region.edges.map(hz => hz / 1000000).join("–") + " MHz" : "") + (wizard.placement ? "   ·   Encompassed spectrum " +
                    wizard.placement.width_limits.map(hz => hz / 1000000).join("–") + " MHz" + (wizard.region ? "   ·   Widest contiguous fit " + (wizard.placement.centers[1] - wizard.placement.centers[0]) / 1000000 + " MHz" : "") : ""); color: wizard.theme.text }
                Field { parameter: "Lower carrier center"; parameterHelp: "First included carrier center."; frequency: true; owner: wizard.recipe?.channel; keyName: "lower_frequency_hz" }
                Field { parameter: "Upper bound"; parameterHelp: "Exclusive carrier-center bound."; frequency: true; owner: wizard.recipe?.channel; keyName: "upper_frequency_hz" }
                ConfigurationRow {
                    theme: wizard.theme; parameter: "Subcarrier spacing"; unit: "kHz"; parameterHelp: "Spacing selects the FFT geometry. Check validates all retained bands and profiles."
                    ComboBox { objectName: "wizardSpacing"; model: wizard.catalog.channel?.properties.subcarrier_spacing_khz.enum || []
                        currentIndex: model.indexOf(wizard.recipe?.channel?.subcarrier_spacing_khz)
                        onActivated: {
                            const spacing = model[currentIndex]
                            if (wizard.region) wizard.planRegion(wizard.region.id,spacing,wizard.synthetic && wizard.autoPlacement)
                            else wizard.replaceRecords(wizard.recipe.channel,"subcarrier_spacing_khz",spacing)
                            // Adapt untouched synthetic profile defaults only. Explicit profile edits require Check.
                            if (wizard.synthetic && !wizard.profilesEdited) {
                                const template = JSON.parse(spacing === 25 ? wizard.template25 : wizard.templateSource)
                                for (const row of wizard.recipe.iuc_profiles) {
                                    const defaults = template.iuc_profiles.find(p => p.iuc === row.iuc)
                                    if (defaults) row.default_pilot_pattern = defaults.default_pilot_pattern
                                }
                            }
                        }
                    }
                }
                ConfigurationRow {
                    theme: wizard.theme; parameter: "Encompassed bandwidth"; parameterHelp: "Width between outer nonexcluded carrier edges. Editing keeps the first center fixed. Interior holes reduce eligible resources."
                    unitEditor: FrequencyUnitPicker { id: bwUnit; theme: wizard.theme; parameter: "Encompassed bandwidth" }
                    TextField {
                        selectByMouse: true
                        text: bwUnit.display(wizard.checked && !wizard.dirty ? wizard.checked.bandwidth_hz :
                            wizard.recipe?.channel?.upper_frequency_hz - wizard.recipe?.channel?.lower_frequency_hz)
                        onTextEdited: { wizard.widthEdited = true; wizard.dirty = true }
                        onEditingFinished: if (wizard.widthEdited) {
                            wizard.widthEdited = false
                            const width = bwUnit.parse(text)
                            const low = wizard.recipe?.channel?.lower_frequency_hz
                            if (wizard.recipe.channel.excluded_bands?.some(band => band.lower_frequency_hz === low || band.upper_frequency_hz === wizard.recipe.channel.upper_frequency_hz)) { wizard.report("Edit the carrier bounds or the end exclusion before setting encompassed bandwidth."); return }
                            if (Number.isSafeInteger(low)) wizard.replaceRecords(wizard.recipe.channel,"upper_frequency_hz",width === null ? null : low + width)
                        }
                    }
                }
                Label {
                    Layout.fillWidth: true
                    color: wizard.theme.muted
                    visible: !!wizard.checked?.profile?.physical_edges_hz
                    text: "Checked physical edges: " + (wizard.checked?.profile?.physical_edges_hz || []).map(hz => hz / 1000000).join("–") + " MHz"
                }
                WizardBands { theme: wizard.theme; title: "Excluded bands"; values: wizard.recipe?.channel?.excluded_bands || []
                    overrides: false; modulations: wizard.catalog.modulation?.enum || []
                    onEditing: wizard.dirty = true
                    onEdited: rows => wizard.replaceRecords(wizard.recipe?.channel, "excluded_bands", rows) }
                WizardBands { theme: wizard.theme; title: "Unused bands"; values: wizard.recipe?.channel?.unused_bands || []
                    overrides: false; modulations: wizard.catalog.modulation?.enum || []
                    onEditing: wizard.dirty = true
                    onEdited: rows => wizard.replaceRecords(wizard.recipe?.channel, "unused_bands", rows) }
                Item { Layout.fillHeight: true }
            }
            }
            ColumnLayout {
                Choice { values: wizard.catalog.channel?.properties.cyclic_prefix_samples.enum; unit: "samples"; parameter: "Cyclic prefix"; parameterHelp: "Samples prefixed to each transmitted FFT block."; owner: wizard.recipe?.channel; keyName: "cyclic_prefix_samples"; fallback: wizard.checked?.prefix ?? "" }
                Choice { values: wizard.catalog.channel?.properties.rolloff_samples.enum; unit: "samples"; parameter: "Roll-off"; parameterHelp: "Samples in the transmitted window transition."; owner: wizard.recipe?.channel; keyName: "rolloff_samples"; fallback: wizard.checked?.rolloff ?? "" }
                Field {
                    id: frameField
                    parameter: qsTr("Symbols per frame")
                    parameterHelp: qsTr("Number of consecutive OFDMA symbols in one upstream frame. A value of 6 makes the frame six symbol periods long.")
                    owner: wizard.recipe?.channel
                    keyName: "symbols_per_frame"
                    fallback: wizard.checked?.symbols ?? ""
                    unitEditor: Item {
                        ContextHelpButton {
                            objectName: "frameSymbolsHelpButton"
                            theme: wizard.theme
                            helpText: frameField.parameterHelp
                            Accessible.name: qsTr("Show allowed symbols per frame")
                            anchors.left: parent.left
                            anchors.verticalCenter: parent.verticalCenter
                            width: height
                            height: Math.min(parent.height, frameField.minimumRowHeight)
                            enabled: !!wizard.checked?.performance?.frame_symbol_limits
                            onClicked: frameHelp.openChecked()
                        }
                    }
                }
                Item { Layout.fillHeight: true }
            }
            ScrollView {
                id: profileScroll
                clip: true
                contentWidth: availableWidth
                ColumnLayout {
                    width: profileScroll.availableWidth
                RowLayout {
                    ComboBox { model: wizard.recipe?.iuc_profiles.map(p => "IUC "+p.iuc) || []; currentIndex: wizard.profileIndex
                        onActivated: { wizard.profileIndex = currentIndex; if (!wizard.dirty) wizard.check() } }
                    ButtonAction { text: "Add IUC"; enabled: (wizard.recipe?.iuc_profiles.length || 0) < (wizard.catalog.iuc?.enum.length || 0); onClicked: {
                        const rows = wizard.recipe.iuc_profiles.slice()
                        const nextId = wizard.catalog.iuc.enum.find(value => !rows.some(row => row.iuc === value))
                        if (nextId === undefined) return
                        rows.push(Object.assign({},rows[wizard.profileIndex],{iuc:nextId}))
                        wizard.recipe = Object.assign({},wizard.recipe,{iuc_profiles:rows})
                        wizard.profileIndex = rows.length-1; wizard.profilesEdited = true; wizard.dirty=true
                    } }
                    ButtonAction { text: "Remove IUC"; enabled: (wizard.recipe?.iuc_profiles.length || 0)>1; onClicked: {
                        const rows=wizard.recipe.iuc_profiles.slice(); rows.splice(wizard.profileIndex,1)
                        wizard.profileIndex=0; wizard.recipe=Object.assign({},wizard.recipe,{iuc_profiles:rows}); wizard.profilesEdited = true; wizard.dirty=true
                    } }
                }
                Choice { values: wizard.catalog.iuc?.enum; unit: ""; parameter: "Advertised IUC"; parameterHelp: "Burst profile advertised by the CMTS."; owner: wizard.recipe?.iuc_profiles[wizard.profileIndex]; keyName: "iuc" }
                Choice { values: wizard.catalog.modulation?.enum; unit: ""; parameter: "Default modulation"; parameterHelp: "Default modulation for data minislots of this IUC."; owner: wizard.recipe?.iuc_profiles[wizard.profileIndex]; keyName: "default_modulation" }
                Choice { values: wizard.choicesFor(owner,"default_modulation","default_pilot_pattern"); parameter: "Pilot pattern"; parameterHelp: "DOCSIS pilot pattern identifier for this profile and numerology."; owner: wizard.recipe?.iuc_profiles[wizard.profileIndex]; keyName: "default_pilot_pattern" }
                WizardBands { theme: wizard.theme; title: "Minislot overrides"; values: wizard.recipe?.iuc_profiles[wizard.profileIndex]?.frequency_overrides || []
                    patternChoices: row => wizard.choicesFor(row,"modulation","pilot_pattern"); overrides: true; modulations: wizard.catalog.modulation?.enum || []
                    onEditing: wizard.dirty = true
                    onEdited: rows => wizard.replaceRecords(wizard.recipe?.iuc_profiles[wizard.profileIndex], "frequency_overrides", rows) }
                Label { text: wizard.checked?.pilot_detail ? "Checked representative minislot · IUC " + wizard.checked.viewed_iuc + " · " + wizard.checked.profile.spacing_hz / 1000 + " kHz" +
                    " · Pattern " + (wizard.checked.pilot_detail.cells[0]?.detail?.pilot_pattern ?? "unavailable") : "Check the profile to view its configured pilot pattern."; color: wizard.theme.text; wrapMode: Text.Wrap; Layout.fillWidth: true }
                PilotMinislotChart { theme: wizard.theme; visible: !!grid; grid: wizard.checked?.pilot_detail || null
                    Layout.fillWidth: true; Layout.preferredHeight: 210 }
                Flow { Layout.fillWidth: true; spacing: 12
                    ResourceRolePalette { id: pilotColors; theme: wizard.theme }
                    Repeater { model: ["data","known_pilot","complementary","zero_loaded","excluded","unused"]
                        Label { required property string modelData; text: "■ " + modelData.replace("_"," "); color: pilotColors.colors[modelData] }
                    }
                }
                Item { Layout.fillHeight: true }
            }
            }
            ColumnLayout {
                ConfigurationRow {
                    theme: wizard.theme
                    parameter: "Assigned IUCs"
                    parameterHelp: "Select the advertised burst profiles available to this CM. Check validates the assignment."
                    RowLayout {
                        Repeater {
                            model: wizard.recipe?.iuc_profiles || []
                            CheckBox {
                                required property var modelData
                                objectName: "wizardAssigned_" + modelData.iuc
                                text: "IUC " + modelData.iuc
                                checked: (wizard.recipe?.simulation.assigned_iucs ?? [wizard.recipe?.simulation.selected_iuc]).includes(modelData.iuc)
                                onClicked: {
                                    const prior = wizard.recipe.simulation.assigned_iucs ?? [wizard.recipe.simulation.selected_iuc]
                                    wizard.replaceRecords(wizard.recipe.simulation, "assigned_iucs", checked ?
                                        prior.concat([modelData.iuc]) : prior.filter(iuc => iuc !== modelData.iuc))
                                }
                            }
                        }
                    }
                }
                Choice { values: wizard.recipe?.iuc_profiles.map(row => row.iuc); unit: ""; parameter: "Scheduled IUC"; parameterHelp: "Assigned burst profile used by this simulated CM."; owner: wizard.recipe?.simulation; keyName: "selected_iuc" }
                Field { objectName: "framesPerGrantRow"; parameter: qsTr("Frames per synthetic grant"); parameterHelp: qsTr("How many consecutive OFDMA frames the CM can transmit in one scheduled opportunity."); owner: wizard.recipe?.simulation; keyName: "frames"; fallback: wizard.checked?.frames ?? "" }
                Field { objectName: "grantCountRow"; parameter: qsTr("Number of grants"); parameterHelp: qsTr("How many transmission opportunities the simulator schedules for the selected IUC. Multiply by frames per grant to get total scheduled frames."); owner: wizard.recipe?.simulation; keyName: "grants"; fallback: wizard.checked?.repetitions ?? "" }
                Label { Layout.fillWidth: true; wrapMode: Text.Wrap; color: wizard.theme.text
                    text: wizard.checked?.schedule?.plan ? qsTr("Checked schedule · IUC %1 · %2 grants × %3 frames · %4 total frames")
                        .arg(wizard.checked.selected_iuc).arg(wizard.checked.schedule.plan.grants)
                        .arg(wizard.checked.frames).arg(wizard.checked.schedule.plan.frames) : "Grant schedule unavailable" }
                Label { Layout.fillWidth: true; wrapMode: Text.Wrap; color: wizard.theme.muted
                    text: wizard.checked?.schedule?.plan ? qsTr("%1 planned LDPC words · %2 meaningful bits of capacity")
                        .arg(wizard.checked.schedule.plan.codewords).arg(wizard.checked.schedule.plan.capacity_bits) : "" }
                Item { Layout.fillHeight: true }
            }
            ColumnLayout {
                ComboBox { model: ["Channel","IUC loading","Pilots","Grants"]; currentIndex: wizard.plot; onActivated: wizard.plot=currentIndex }
                Loader {
                    Layout.fillWidth: true; Layout.fillHeight: true
                    active: wizard.page === 5 && !!wizard.checked
                    sourceComponent: [freq,profile,pilot,grants][wizard.plot]
                }
            }
            WizardReviewDashboard {
                id: dashboard
                theme: wizard.theme
                snapshot: wizard.checked
                regionName: wizard.regionName(wizard.region?.id)
                regionEdges: wizard.region?.edges
                recipe: wizard.recipe
            }
        }
        Label { visible: wizard.dirty; text: "Edited · last validated allocation retained"; color: wizard.theme.text }
    }
    Component { id: freq; OfdmaFrequencyView { theme:wizard.theme; profile:wizard.checked.profile; summary:wizard.checked } }
    Component { id: profile; OfdmaProfileView { theme:wizard.theme; profile:wizard.checked.profile; summary:wizard.checked
        onIucRequested: iuc => wizard.check({iuc:iuc}); onGridRequested: wizard.inspectScheduled(); onPilotRequested: wizard.plot=2 } }
    Component { id: grants; OfdmaGrantSchedule { theme:wizard.theme; observation:wizard.checked.schedule; interactive:true
        onInspectProfile: iuc => {wizard.check({iuc:iuc}); wizard.plot=1}; onInspectCells: wizard.inspectScheduled() } }
    Component { id: pilot; OfdmaPilotView { theme:wizard.theme; workspaceSnapshot:wizard.checked; interactive:true
        onProjectionRequested: (iuc,selection) => wizard.check({iuc:iuc,pilot:selection}) } }
    footer: Pane {
      padding: wizard.theme.dialogFooterInset
      background: null
      contentItem: RowLayout {
        ButtonAction { text: "Cancel"; onClicked: wizard.close() }
        Item { Layout.fillWidth: true }
        ButtonAction { objectName: "wizardCheck"; text: "Check"; visible: wizard.page>0 && wizard.page<5; enabled:wizard.dirty && !wizard.pending; onClicked:wizard.check() }
        ButtonAction { objectName: "wizardBack"; text: "Back"; enabled:wizard.page>0 && !wizard.pending; onClicked: --wizard.page }
        ButtonAction { objectName: "wizardNext"; text: wizard.page===6 ? "Apply" : "Next"; primary:true; enabled: !wizard.readOnlyReason && (!wizard.dirty || wizard.page === 0) && !wizard.pending
            onClicked: {
                if (wizard.page===6) wizard.apply()
                else if (wizard.page === 0 && wizard.dirty && !wizard.synthetic) ++wizard.page
                else if (wizard.page === 5 && !(wizard.checked?.pilot_detail?.mode === "scheduled" && wizard.checked.viewed_iuc === wizard.checked.selected_iuc)) {
                    wizard.advanceAfterCheck = wizard.inspectScheduled()
                }
                else if (wizard.checked && !wizard.dirty) ++wizard.page
                else wizard.advanceAfterCheck = wizard.check()
            } }
      }
    }
}
