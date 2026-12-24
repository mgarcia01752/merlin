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
    property var pendingWidthHz: undefined
    property var lockedWidthHz: null
    property bool holdUpper: false
    readonly property var requestedSpan: recipe?.channel?.upper_frequency_hz - recipe?.channel?.lower_frequency_hz
    property string channelIssue: ""

    function toggleLock() {
        lockedWidthHz = widthLock.checked && Number.isSafeInteger(recipe.channel.lower_frequency_hz) &&
            Number.isSafeInteger(recipe.channel.upper_frequency_hz) && requestedSpan > 0 ? requestedSpan : null
        refreshFm()
    }
    function moveBound(channel, upper, width) {
        const anchor = upper ? channel.upper_frequency_hz : channel.lower_frequency_hz
        const peer = upper ? "lower_frequency_hz" : "upper_frequency_hz"
        const value = upper ? anchor - width : anchor + width
        channel[peer] = Number.isSafeInteger(anchor) && Number.isSafeInteger(width) &&
            width > 0 && Number.isSafeInteger(value) && value >= 0 ? value : null
    }
    function editWidth(width) {
        if (widthLock.checked) lockedWidthHz = width
        const channel = Object.assign({}, recipe.channel)
        moveBound(channel, widthLock.checked && holdUpper, width)
        autoPlacement = false
        dirty = true
        recipe = Object.assign({}, recipe, {channel:channel})
        refreshFm()
    }
    function bandEmpty(row) {
        return row.lower_frequency_hz === null && row.upper_frequency_hz === null
    }
    function channelProblem(channel) {
        if (widthLock.checked) {
            if (!Number.isSafeInteger(lockedWidthHz) || lockedWidthHz <= 0)
                return qsTr("Enter a positive bandwidth in whole Hz.")
            const lower = channel.lower_frequency_hz
            const upper = channel.upper_frequency_hz
            if (!Number.isSafeInteger(lower) || !Number.isSafeInteger(upper) || upper - lower !== lockedWidthHz)
                return qsTr("Enter a valid bound and bandwidth. The lower center cannot be negative.")
            const spacing = channel.subcarrier_spacing_khz * 1000
            if (lower % spacing || upper % spacing)
                return qsTr("Both carrier bounds must align to the %1 kHz grid.").arg(channel.subcarrier_spacing_khz)
            if (region && (lower - spacing / 2 < region.edges[0] || upper - spacing / 2 > region.edges[1]))
                return qsTr("The locked span exceeds %1. Move a bound or reduce the bandwidth.").arg(regionName(region.id))
        }
        if (channel.lower_frequency_hz !== undefined || channel.upper_frequency_hz !== undefined) {
            if (!Number.isSafeInteger(channel.lower_frequency_hz) || !Number.isSafeInteger(channel.upper_frequency_hz))
                return qsTr("Enter both carrier bounds in whole Hz.")
            if (channel.lower_frequency_hz >= channel.upper_frequency_hz)
                return qsTr("Upper bound must be greater than the lower carrier center.")
        }
        for (const key of ["excluded_bands", "unused_bands"]) {
            const rows = channel[key] || []
            for (let i = 0; i < rows.length; ++i) {
                const row = rows[i]
                if (bandEmpty(row)) continue
                const name = key === "excluded_bands" ? qsTr("Excluded bands") : qsTr("Unused bands")
                if (!Number.isSafeInteger(row.lower_frequency_hz) || !Number.isSafeInteger(row.upper_frequency_hz))
                    return qsTr("%1, row %2 — enter valid First and End frequencies or remove the row.").arg(name).arg(i + 1)
                if (row.upper_frequency_hz <= row.lower_frequency_hz)
                    return qsTr("%1, row %2 — End must be greater than First.").arg(name).arg(i + 1)
            }
        }
        return ""
    }
    // Blank editor placeholders are never part of a Basic channel.
    function draftChannel() {
        const channel = Object.assign({}, recipe.channel)
        for (const key of ["excluded_bands", "unused_bands"]) {
            if (!channel[key]?.some(bandEmpty)) continue
            channel[key] = channel[key].filter(row => !bandEmpty(row))
            if (!channel[key].length) delete channel[key]
        }
        return channel
    }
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
        if (place && !widthLock.checked) {
            channel.lower_frequency_hz = plan.centers[0]
            channel.upper_frequency_hz = plan.centers[1]
        }
        recipe = Object.assign({},recipe,{channel:channel})
        refreshFm()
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
    property int pageAfterCheck: -1
    property string editSection: ""
    property int editIuc: -1
    function editCurrent(section, iuc) {
        if (visible || !Number.isInteger(iuc)) return false
        editSection = section
        editIuc = iuc
        if (openChecked()) return true
        editSection = ""
        editIuc = -1
        return false
    }
    function openCurrentPage() {
        const target = {overview:0, ucd:1, timing:2, profiles:3, pilots:3, grants:4}[editSection]
        const index = recipe.iuc_profiles.findIndex(row => row.iuc === editIuc)
        if (target === undefined || index < 0) {
            readOnlyReason = qsTr("The inspected profile is unavailable. Reopen the configuration.")
            return
        }
        profileIndex = index
        page = target
        if (page > 0) check()
    }
    property string submitted: ""
    property bool dirty: false
    property int profileIndex: 0
    property int plot: 0
    readonly property var pages: ["Existing inputs", "Channel plan", "Symbol timing", "IUC burst profiles",
                                  "CM assignment and grants", "Resource allocation", "Review and apply"]
    function call(action, text, selection) {
        return JSON.parse(host.upstreamBackend.cmts_wizard(JSON.stringify({
            action: action, identity: identity, recipe: text || "", selection: selection ?? {}
        })))
    }
    function report(message) { warning.fit = null; warning.report(title, message) }
    property var fmPreview: null
    function refreshFm() {
        channelIssue = channelProblem(recipe.channel)
        fmPreview = !fm.active ? null : channelIssue ? {error:channelIssue} :
            fm.guardHz === null || fm.guardHz > 88000000
                ? {error:qsTr("Enter a guard from 0 to 88 MHz in whole Hz.")}
                : call("plan_fm", JSON.stringify(draftChannel()), fm.guardHz)
    }
    function editFm() {
        // An untouched placeholder from Add carries no user allocation.
        const rows = recipe.channel.excluded_bands
        if (fm.active && !fmPreview && rows?.length === 1 &&
                bandEmpty(rows[0])) {
            replaceRecords(recipe.channel, "excluded_bands", [])
            return
        }
        dirty = true
        refreshFm()
    }
    function draftText() {
        const channel = draftChannel()
        if (fmPreview?.plan) {
            const [first, end] = fmPreview.plan.centers_hz
            channel.excluded_bands = (channel.excluded_bands || []).concat([{lower_frequency_hz:first, upper_frequency_hz:end}])
        }
        return JSON.stringify(Object.assign({}, recipe, {channel:channel}))
    }
    function loadSource(text) {
        timingPage.reset()
        widthLock.checked = false
        lockedWidthHz = null
        holdUpper = false
        channelIssue = ""
        fm.reset()
        fmPreview = null
        autoPlacement = true; pendingWidthHz = undefined; profilesEdited = false; synthetic = false; recipe = JSON.parse(text); checkedSource = text
        projection.clear(); dirty = false; profileIndex = 0
    }
    function setField(object, key, value) {
        if (page === 3) profilesEdited = true
        if (page === 2 && object === recipe.channel) timingPage.schedule()
        if (page === 1 && ["lower_frequency_hz","upper_frequency_hz","excluded_bands","unused_bands"].includes(key)) autoPlacement = false
        object[key] = value
        if (object === recipe.channel) {
            if (key === "lower_frequency_hz" || key === "upper_frequency_hz") {
                holdUpper = key === "upper_frequency_hz"
                if (widthLock.checked) moveBound(object, holdUpper, lockedWidthHz)
                recipe = Object.assign({}, recipe, {channel:Object.assign({}, object)})
            }
            refreshFm()
        }
        dirty = true
    }
    function replaceRecords(owner, key, value) {
        setField(owner, key, value)
        recipe = Object.assign({}, recipe)
    }
    // Stay inside both the requested center interval and the split's physical edges.
    // Manual holes restart minislot packing. Leave those plans to native admission.
    function closestSettings() {
        const channel = draftChannel()
        const split = region || regions.find(item => item.id === "high_split")
        const plan = split?.channels.find(item => item.spacing === channel.subcarrier_spacing_khz)
        if (!plan || channel.excluded_bands?.length || channel.unused_bands?.length ||
                channel.subcarrier_zero_hz !== undefined || fmPreview?.plan) return null
        const low = channel.lower_frequency_hz
        const high = channel.upper_frequency_hz
        if (!Number.isSafeInteger(low) || !Number.isSafeInteger(high) || low >= high) return null
        const step = plan.spacing * 1000
        const first = Math.ceil(Math.max(low, split.edges[0] + step / 2) / step) * step
        const end = Math.floor(Math.min(high, split.edges[1] + step / 2) / step) * step
        const limit = Math.min(end - first, plan.centers[1] - plan.centers[0])
        const width = Math.floor(limit / plan.minislot_hz) * plan.minislot_hz
        if (!Number.isSafeInteger(width) || width < plan.width_limits[0] || width === high - low) return null
        const lower = holdUpper ? end - width : first
        const fit = {lower_frequency_hz:lower, upper_frequency_hz:lower + width}
        if (fm.active && (fm.guardHz === null ||
                call("plan_fm", JSON.stringify(Object.assign({}, channel, fit)), fm.guardHz).error)) return null
        return fit
    }
    function offerClosestSettings(fit) {
        const low = fit.lower_frequency_hz
        const high = fit.upper_frequency_hz
        warning.fit = fit
        warning.report(qsTr("Closest channel settings"),
            qsTr("The channel must fit the split and use whole minislots. The closest fit inside your bounds is %1 MHz.").arg((high - low) / 1000000) +
            "\n\n" + qsTr("Lower carrier center    %1 MHz").arg(low / 1000000) +
            "\n" + qsTr("Upper bound    %1 MHz (exclusive)").arg(high / 1000000) +
            "\n\n" + qsTr("Use these settings to update the draft and run Check again."))
    }
    function useClosestSettings(fit) {
        const channel = Object.assign({}, recipe.channel, fit)
        if (widthLock.checked) lockedWidthHz = fit.upper_frequency_hz - fit.lower_frequency_hz
        autoPlacement = false
        dirty = true
        recipe = Object.assign({}, recipe, {channel:channel})
        check()
    }
    function check(selection) {
        if (pending) return false
        if (dirty) {
            refreshFm()
            const fit = page === 1 ? closestSettings() : null
            if (fit) { offerClosestSettings(fit); return false }
            if (channelIssue) { report(channelIssue); return false }
            if (fmPreview?.error) { report(fmPreview.error); return false }
        }
        const text = dirty ? draftText() : checkedSource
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
                wizard.pageAfterCheck = -1
                wizard.report(result.error || wizard.projection.message)
                return
            }
            // Publish a new object tree so each bound field reflects the admitted draft.
            // Keep the automatic row out of manual editors across repeated checks.
            const admitted = JSON.parse(wizard.submitted)
            if (wizard.fmPreview?.plan) admitted.channel.excluded_bands.pop()
            wizard.recipe = admitted
            wizard.checkedSource = wizard.submitted
            wizard.dirty = false
            if (wizard.pageAfterCheck >= 0) wizard.page = wizard.pageAfterCheck
            wizard.pageAfterCheck = -1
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
        if (readOnlyReason) return
        if (original) {
            loadSource(original)
            if (editSection) openCurrentPage()
        } else if (editSection) {
            readOnlyReason = qsTr("The current Basic recipe is unavailable. Reopen the configuration.")
        } else newSource()
    }
    onClosed: {
        call("close")
        pending = false
        pageAfterCheck = -1
        editSection = ""
        editIuc = -1
        recipe = null
        projection.clear()
        original = ""
        checkedSource = ""
        templateSource = ""
        template25 = ""
        catalog = ({})
    }
    WorkbenchErrorDialog {
        id: warning
        theme: wizard.theme
        property var fit: null
        standardButtons: fit ? Dialog.Ok | Dialog.Cancel : Dialog.Ok
        onAboutToShow: {
            const button = standardButton(Dialog.Ok)
            if (button) button.text = fit ? qsTr("Use closest settings") : qsTr("OK")
        }
        onAccepted: {
            const selected = fit
            fit = null
            if (selected) wizard.useClosestSettings(selected)
        }
        onRejected: fit = null
    }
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
            objectName: field.frequency ? field.keyName + "Units" : ""
            visible: field.frequency
        }
        TextField {
            id: input
            objectName: field.frequency ? field.keyName : ""
            hoverEnabled: true
            Accessible.name: field.parameter
            Accessible.description: field.parameterHelp
            ToolTip.text: field.parameterHelp
            ToolTip.delay: wizard.theme.tooltipDelayMs
            ToolTip.visible: field.parameterHelp.length > 0 && (hovered ||
                (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason)))
            Binding {
                target: input
                property: "text"
                when: !field.frequency || !input.activeFocus
                restoreMode: Binding.RestoreNone
                value: {
                    const value = field.owner?.[field.keyName] ?? field.fallback
                    return field.frequency ? units.display(value) : String(value)
                }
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
                    Layout.fillWidth: true
                    enabled: !wizard.editSection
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
                RowLayout {
                    Layout.fillWidth: true
                    CheckBox {
                        id: widthLock
                        objectName: "wizardWidthLock"
                        text: qsTr("Lock bandwidth (OBW)")
                        onToggled: wizard.toggleLock()
                    }
                    Item { Layout.fillWidth: true }
                    Label { visible: widthLock.checked; text: qsTr("When resizing, keep"); color: wizard.theme.muted }
                    ComboBox {
                        visible: widthLock.checked
                        objectName: "wizardWidthAnchor"
                        implicitContentWidthPolicy: ComboBox.WidestText
                        Accessible.name: qsTr("Fixed bound when resizing")
                        model: [qsTr("Lower carrier center"), qsTr("Upper bound")]
                        currentIndex: wizard.holdUpper ? 1 : 0
                        onActivated: index => wizard.holdUpper = index === 1
                    }
                }
                ConfigurationRow {
                    theme: wizard.theme
                    parameter: widthLock.checked ? qsTr("Locked span before exclusions") : qsTr("Encompassed bandwidth")
                    parameterHelp: widthLock.checked
                        ? qsTr("Edit either carrier bound to move the other by the same amount. Edge exclusions can reduce checked bandwidth.")
                        : qsTr("Width between outer nonexcluded carrier edges. Editing keeps the first center fixed. Interior holes reduce eligible resources.")
                    unitEditor: FrequencyUnitPicker { id: bwUnit; objectName: "wizardWidthUnits"; theme: wizard.theme; parameter: "Bandwidth" }
                    TextField {
                        id: widthInput
                        objectName: "wizardWidth"
                        Accessible.name: qsTr("Bandwidth")
                        selectByMouse: true
                        Binding {
                            target: widthInput
                            property: "text"
                            when: !widthInput.activeFocus
                            restoreMode: Binding.RestoreNone
                            value: bwUnit.display(widthLock.checked ? wizard.lockedWidthHz :
                                wizard.checked && !wizard.dirty ? wizard.checked.bandwidth_hz : wizard.requestedSpan)
                        }
                        onTextEdited: {
                            if (widthLock.checked) wizard.editWidth(bwUnit.parse(text))
                            else { wizard.pendingWidthHz = bwUnit.parse(text); wizard.dirty = true }
                        }
                        onEditingFinished: if (wizard.pendingWidthHz !== undefined) {
                            const width = wizard.pendingWidthHz
                            wizard.pendingWidthHz = undefined
                            const low = wizard.recipe.channel.lower_frequency_hz
                            const high = wizard.recipe.channel.upper_frequency_hz
                            if (wizard.fmPreview?.plan?.centers_hz[0] === low ||
                                wizard.fmPreview?.plan?.centers_hz[1] === high ||
                                wizard.recipe.channel.excluded_bands?.some(band => band.lower_frequency_hz === low || band.upper_frequency_hz === high)) {
                                wizard.report(qsTr("Use Lock bandwidth to edit the span before edge exclusions."))
                                return
                            }
                            wizard.editWidth(width)
                        }
                    }
                }
                Label {
                    Layout.fillWidth: true
                    wrapMode: Text.Wrap
                    color: wizard.theme.muted
                    visible: !!wizard.checked?.profile?.physical_edges_hz
                    text: "Checked physical edges: " + (wizard.checked?.profile?.physical_edges_hz || []).map(hz => hz / 1000000).join("–") + " MHz" +
                        (widthLock.checked && wizard.checked ? qsTr("   ·   Checked bandwidth %1 MHz").arg(wizard.checked.bandwidth_hz / 1000000) : "")
                }
                Label {
                    Layout.fillWidth: true
                    visible: !!wizard.channelIssue && !fm.active
                    text: wizard.channelIssue
                    color: wizard.theme.statusAttention
                    wrapMode: Text.Wrap
                }
                WizardBands { theme: wizard.theme; title: "Excluded bands"; values: wizard.recipe?.channel?.excluded_bands || []
                    overrides: false; modulations: wizard.catalog.modulation?.enum || []
                    onEditing: wizard.dirty = true
                    onEdited: rows => wizard.replaceRecords(wizard.recipe?.channel, "excluded_bands", rows) }
                WizardFmExclusion {
                    id: fm
                    theme: wizard.theme
                    preview: wizard.fmPreview
                    spacingKhz: wizard.recipe?.channel?.subcarrier_spacing_khz
                    onEdited: wizard.editFm()
                }
                WizardBands { theme: wizard.theme; title: "Unused bands"; values: wizard.recipe?.channel?.unused_bands || []
                    overrides: false; modulations: wizard.catalog.modulation?.enum || []
                    onEditing: wizard.dirty = true
                    onEdited: rows => wizard.replaceRecords(wizard.recipe?.channel, "unused_bands", rows) }
                Item { Layout.fillHeight: true }
            }
            }
            WizardSymbolTiming {
                id: timingPage
                owner: wizard
                fields: [
                    Choice { values: wizard.catalog.channel?.properties.cyclic_prefix_samples.enum; unit: "samples"; parameter: "Cyclic prefix"; parameterHelp: "Samples prefixed to each transmitted FFT block."; owner: wizard.recipe?.channel; keyName: "cyclic_prefix_samples"; fallback: wizard.checked?.prefix ?? "" },
                    Choice { values: wizard.catalog.channel?.properties.rolloff_samples.enum; unit: "samples"; parameter: "Roll-off"; parameterHelp: "Samples in the transmitted window transition."; owner: wizard.recipe?.channel; keyName: "rolloff_samples"; fallback: wizard.checked?.rolloff ?? "" },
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
                ]
            }
            ScrollView {
                id: profileScroll
                clip: true
                contentWidth: availableWidth
                ColumnLayout {
                    width: profileScroll.availableWidth
                RowLayout {
                    ComboBox { objectName: "wizardProfileIuc"; model: wizard.recipe?.iuc_profiles.map(p => "IUC "+p.iuc) || []; currentIndex: wizard.profileIndex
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
        ButtonAction { objectName: "wizardCancel"; text: "Cancel"; onClicked: wizard.close() }
        Item { Layout.fillWidth: true }
        ButtonAction { objectName: "wizardCheck"; text: "Check"; visible: wizard.page>0 && wizard.page<5; enabled:wizard.dirty && !wizard.pending; onClicked:wizard.check() }
        ButtonAction { objectName: "wizardBack"; text: "Back"; enabled:wizard.page>0 && !wizard.pending; onClicked: --wizard.page }
        ButtonAction {
            objectName: "wizardReview"
            text: qsTr("Review")
            visible: !!wizard.editSection && wizard.page > 0 && wizard.page < 5
            enabled: !!wizard.checked && !wizard.dirty && !wizard.pending
            onClicked: {
                if (wizard.inspectScheduled()) wizard.pageAfterCheck = 6
            }
        }
        ButtonAction { objectName: "wizardNext"; text: wizard.page===6 ? "Apply" : "Next"; primary:true; enabled: !wizard.readOnlyReason && (!wizard.dirty || wizard.page === 0) && !wizard.pending
            onClicked: {
                if (wizard.page===6) wizard.apply()
                else if (wizard.page === 0 && wizard.dirty && (!wizard.synthetic || widthLock.checked)) ++wizard.page
                else if (wizard.page === 5 && !(wizard.checked?.pilot_detail?.mode === "scheduled" && wizard.checked.viewed_iuc === wizard.checked.selected_iuc)) {
                    if (wizard.inspectScheduled()) wizard.pageAfterCheck = 6
                }
                else if (wizard.checked && !wizard.dirty) ++wizard.page
                else if (wizard.check()) wizard.pageAfterCheck = wizard.page + 1
            } }
      }
    }
}
