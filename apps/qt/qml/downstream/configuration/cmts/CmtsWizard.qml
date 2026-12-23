/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../../shared/components"
import "../../../shared/instruments"

WorkbenchDialog {
    id: wizard
    required property var backend
    required property var workbench
    signal adopted(var result)
    signal problem(string message)
    objectName: "cmtsWizard"
    title: qsTr("Downstream CMTS configuration")
    parent: Overlay.overlay
    anchors.centerIn: parent
    width: Math.min(1080, parent.width - 32)
    height: Math.min(740, parent.height - 32)
    horizontalPadding: 16
    modal: true
    focus: true
    closePolicy: Popup.CloseOnEscape
    background: Rectangle {
        color: wizard.theme.panel
        border.color: wizard.theme.line
    }
    readonly property alias detailPopup: reviewDetails
    readonly property alias placementPopup: placementWarning
    readonly property int exclusionsStep: 4
    property var pendingChecks: ({})
    readonly property bool needsCheck: step > 0 && pendingChecks[step] === true
    function requireCheck() {
        if (visible && step > 0 && !needsCheck)
            pendingChecks = Object.assign({}, pendingChecks, {[step]: true});
    }
    function validateEdits() {
        const passed = checkPage();
        pendingChecks = Object.assign({}, pendingChecks, {[step]: !passed});
    }
    onDesignChanged: requireCheck()
    onSettingsChanged: requireCheck()
    onRemovalsChanged: requireCheck()
    onMixedChanged: requireCheck()
    property int step: 0
    readonly property var steps: [qsTr("Existing inputs"), qsTr("Channel plan"), qsTr("PLC placement"), qsTr("Symbol timing"), qsTr("Exclusions and pilots"), qsTr("Modulation profile"), qsTr("Review and create")]
    property var initial: ({})
    property var design: ({})
    property var settings: ({})
    property var choices: ({})
    property var coordinates: ({})
    property var layoutResult: ({})
    property var checkedBands: ({})
    property var removals: []
    property bool confirmed: false
    property bool useMeasured: false
    property bool mixed: false
    property string plcDisplayUnit: "MHz"
    readonly property int hzPerMHz: 1000000
    readonly property int wizardLabelSize: 15
    function call(action, reportError = true) {
        const packet = {
            design: design,
            settings: settings,
            remove: removals,
            confirmed: confirmed
        };
        const options = ["open", "inputs", "review", "apply", "export"].includes(action) ? workbench.saveOptionsPacket() : "";
        const r = JSON.parse(backend.cmts_wizard(action, options, JSON.stringify(packet)));
        if (r.error) {
            if (reportError && action === "plc" && Number.isSafeInteger(design.plc_hz) && design.plc_hz >= 0) {
                const suggestion = call("nearest_plc", false);
                if (Number.isSafeInteger(suggestion?.nearest_hz) && suggestion.nearest_hz !== design.plc_hz) {
                    placementWarning.diagnostic = r.error;
                    placementWarning.nearestHz = suggestion.nearest_hz;
                    placementWarning.openChecked();
                } else
                    problem(r.error);
            } else if (reportError)
                problem(r.error);
            return null;
        }
        return r;
    }
    function begin() {
        const r = call("open");
        if (!r)
            return;
        initial = r;
        design = r.design;
        settings = r.settings;
        choices = r.choices;
        removals = [];
        confirmed = false;
        useMeasured = !!design.coverage;
        mixed = design.spans.length > 0;
        coordinates = {};
        layoutResult = {};
        step = 0;
        pendingChecks = {};
        checkedBands = {};
        openChecked();
    }
    function setDesign(key, v, origin = "Explicit", refresh = true) {
        const origins = Object.assign({}, design.origins, {
            [key]: origin
        });
        design = Object.assign({}, design, {
            [key]: v,
            origins: origins
        });
        confirmed = false;
        if (refresh)
            updateLiveGeometry(key);
    }
    function updateLiveGeometry(key) {
        if ((step === 1 || step === 2) && ["zero_hz", "coverage", "plc_hz", "plc_reference", "occupied_bandwidth_hz", "subcarrier_spacing"].includes(key))
            refreshCoordinates(false);
    }
    function origin(key) {
        return ({
                Explicit: "explicit",
                Derived: "derived",
                Defaulted: "application default"
            })[design.origins?.[key] || "Defaulted"];
    }
    function setSetting(key, v, origin = "Explicit") {
        settings = Object.assign({}, settings, {
            [key]: v
        });
        design = Object.assign({}, design, {
            origins: Object.assign({}, design.origins, {
                [key]: origin
            })
        });
        confirmed = false;
        updateLiveGeometry(key);
    }
    function currentProfile() {
        const provenance = {};
        for (const key of ["profile_id", "base", "spans"]) {
            if (design.origins?.[key])
                provenance[key] = design.origins[key];
        }
        return {profile_id: design.profile_id, base: design.base, spans: design.spans, origins: provenance};
    }
    function useProfile(profile, others) {
        const origins = Object.assign({}, design.origins);
        for (const key of ["profile_id", "base", "spans"])
            delete origins[key];
        design = Object.assign({}, design, profile, {other_profiles: others, origins: Object.assign(origins, profile.origins)});
        mixed = profile.spans.length > 0;
        confirmed = false;
    }
    function selectProfile(index) {
        const others = (design.other_profiles || []).slice();
        const next = others.splice(index, 1)[0];
        others.push(currentProfile());
        useProfile(next, others);
    }
    function addProfile() {
        const others = (design.other_profiles || []).concat([currentProfile()]);
        if (others.length >= choices.maximum_profiles)
            return;
        let id = 0;
        while (others.some(profile => profile.profile_id === id))
            ++id;
        useProfile({profile_id: id, base: design.base, spans: [], origins: {profile_id: "Derived", base: "Derived"}}, others);
    }
    function toggle(id) {
        removals = removals.includes(id) ? removals.filter(x => x !== id) : removals.concat([id]);
        confirmed = false;
    }
    function measured(item) {
        setDesign("coverage", item.grid, "Derived");
        setDesign("zero_hz", item.grid.zero_frequency_hz, "Derived");
        setDesign("channel_id", item.channel, "Derived");
        setDesign("mac_address", item.mac, "Derived");
        setDesign("epoch", item.epoch, "Derived");
        setSetting("subcarrier_spacing", String(item.grid.spacing_hz), "Derived");
        useMeasured = true;
    }
    onStepChanged: {
        if (visible && (step === 1 || step === 2))
            refreshCoordinates(false);
    }
    function refreshCoordinates(reportError = true) {
        const r = call("coordinates", reportError);
        if (!r) {
            coordinates = {};
            return false;
        }
        coordinates = r;
        choices = r.choices;
        return true;
    }
    function checkPage(advance = false) {
        const action = ["inputs", "channel", "plc", "timing", "bands", advance ? "review" : "profiles", "review"][step];
        const result = call(action);
        if (!result)
            return false;
        if (result.grid)
            layoutResult = result;
        if (step === exclusionsStep)
            checkedBands = result;
        return true;
    }
    function next() {
        if (!needsCheck && checkPage(true))
            step++;
    }
    onClosed: {
        step = 0;
        initial = {};
        design = {};
        settings = {};
        choices = {};
        coordinates = {};
        layoutResult = {};
        removals = [];
    }
    component Caption: Label {
        font.pixelSize: wizard.wizardLabelSize
        color: wizard.theme.muted
        wrapMode: Text.Wrap
        Layout.fillWidth: true
        textFormat: Text.PlainText
    }
    component Field: ConfigurationRow {
        id: field
        font.pixelSize: wizard.wizardLabelSize
        property string current: ""
        property bool locked: false
        signal edited(string entry)
        theme: wizard.theme
        TextField {
            id: entry
            readOnly: field.locked
            Accessible.name: field.parameter
            Accessible.description: field.parameterHelp
            ToolTip.text: field.parameterHelp
            ToolTip.visible: hovered || (activeFocus && (focusReason === Qt.TabFocusReason || focusReason === Qt.BacktabFocusReason))
            ToolTip.delay: wizard.theme.tooltipDelayMs
            selectByMouse: true
            Binding {
                target: entry
                property: "text"
                when: !entry.activeFocus
                value: field.current
                restoreMode: Binding.RestoreNone
            }
            onTextEdited: field.edited(text)
        }
    }
    component Choice: ConfigurationRow {
        id: choice
        font.pixelSize: wizard.wizardLabelSize
        property var values: []
        property var current
        property bool valueEnabled: true
        signal picked(var value)
        theme: wizard.theme
        ComboBox {
            enabled: choice.valueEnabled
            model: choice.values
            currentIndex: choice.values.indexOf(choice.current)
            Accessible.name: choice.parameter
            Accessible.description: choice.parameterHelp
            ToolTip.text: choice.parameterHelp
            ToolTip.visible: hovered || visualFocus
            ToolTip.delay: wizard.theme.tooltipDelayMs
            onActivated: choice.picked(choice.values[currentIndex])
        }
    }
    component Note: Label {
        font.pixelSize: wizard.wizardLabelSize
        color: wizard.theme.text
        wrapMode: Text.Wrap
        Layout.fillWidth: true
        textFormat: Text.PlainText
    }
    contentItem: ColumnLayout {
        spacing: 10
        RowLayout {
            Label {
                text: (wizard.step + 1) + " / " + wizard.steps.length
                color: wizard.theme.accent
                font.bold: true
            }
            Label {
                text: wizard.steps[wizard.step]
                color: wizard.theme.text
                font.bold: true
                font.pixelSize: 21
            }
        }
        ProgressBar {
            Layout.fillWidth: true
            Layout.preferredHeight: 5
            from: 0
            to: wizard.steps.length
            value: wizard.step + 1
            Accessible.name: qsTr("Wizard progress")
        }
        ScrollView {
            id: scroll
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            contentWidth: availableWidth
            ColumnLayout {
                width: scroll.availableWidth
                spacing: 6
                Loader {
                    Layout.fillWidth: true
                    active: wizard.visible
                    sourceComponent: [measurements, channel, plc, timing, bands, profile, review][wizard.step]
                }
            }
        }
    }
    footer: Pane {
        id: navigation
        // Six final-page actions plus spacing and edge insets at desktop button size.
        readonly property bool compactActions: availableWidth < 660
        padding: wizard.theme.dialogFooterInset
        background: Item {}
        contentItem: RowLayout {
            spacing: 8
            WorkbenchActionButton {
                compact: navigation.compactActions
                theme: wizard.theme
                objectName: "cmtsCancel"
                text: qsTr("Cancel")
                onClicked: wizard.reject()
            }
            Item {
                Layout.fillWidth: true
            }
            WorkbenchActionButton {
                compact: navigation.compactActions
                theme: wizard.theme
                objectName: "cmtsCheck"
                text: qsTr("Check")
                Accessible.description: qsTr("Validate this page without changing the Workbench")
                visible: wizard.step > 0
                primary: wizard.needsCheck
                onClicked: wizard.validateEdits()
            }
            WorkbenchActionButton {
                compact: navigation.compactActions
                theme: wizard.theme
                objectName: "cmtsShowDetails"
                text: qsTr("Details")
                visible: wizard.step === 6
                onClicked: reviewDetails.openChecked()
            }
            WorkbenchActionButton {
                compact: navigation.compactActions
                theme: wizard.theme
                objectName: "cmtsExport"
                text: qsTr("Export PNM")
                visible: wizard.step === 6
                onClicked: wizard.call("export")
            }
            WorkbenchActionButton {
                compact: navigation.compactActions
                theme: wizard.theme
                objectName: "cmtsBack"
                text: qsTr("Back")
                enabled: wizard.step > 0
                onClicked: wizard.step--
            }
            WorkbenchActionButton {
                compact: navigation.compactActions
                theme: wizard.theme
                text: wizard.step === 6 ? qsTr("Apply") : qsTr("Next")
                objectName: "cmtsNext"
                primary: enabled
                enabled: !wizard.needsCheck && (wizard.step !== 6 || !wizard.removals.length || wizard.confirmed)
                onClicked: {
                    if (wizard.step !== 6) {
                        wizard.next();
                        return;
                    }
                    const r = wizard.call("apply");
                    if (r) {
                        wizard.adopted(r.downstream);
                        wizard.close();
                    }
                }
            }
        }
    }
    Component {
        id: measurements
        ColumnLayout {
            Note {
                text: initial.editing ? qsTr("Editing the accepted manual configuration.") : qsTr("Create a synthetic downstream channel and its modulation profiles.")
            }
            Caption {
                text: initial.inputs?.length ? qsTr("Keep compatible inputs, use a measured grid, or stage individual removals. A captured profile requires explicit replacement.") : qsTr("No downstream captures loaded. Continue with a manual channel plan.")
            }
            Repeater {
                model: initial.inputs || []
                ColumnLayout {
                    required property var modelData
                    Note {
                        text: modelData.kind + " · " + modelData.name
                    }
                    Caption {
                        text: "CM " + (modelData.mac || []).map(n => n.toString(16).padStart(2, "0")).join(":") + "  ·  Channel " + modelData.channel + "  ·  Capture timestamp (UTC seconds) " + modelData.epoch + "  ·  " + (modelData.grid?.spacing_hz || 0) / 1000 + " kHz  ·  " + (modelData.grid?.sample_count || 0) + " carriers"
                    }
                    Caption {
                        text: "SHA-256  " + modelData.sha256
                    }
                    RowLayout {
                        WorkbenchActionButton {
                            theme: wizard.theme
                            text: qsTr("Use measured grid")
                            ToolTip.text: qsTr("Use the original carrier coordinates, identity and timestamp from this capture.")
                            ToolTip.visible: hovered || visualFocus
                            ToolTip.delay: wizard.theme.tooltipDelayMs
                            Accessible.description: ToolTip.text
                            enabled: !!modelData.grid
                            onClicked: wizard.measured(modelData)
                        }
                        CheckBox {
                            visible: !modelData.manual
                            text: qsTr("Remove from Workbench on Apply")
                            ToolTip.text: qsTr("Stage removal from this Workbench. The original file stays on disk.")
                            ToolTip.visible: hovered || visualFocus
                            ToolTip.delay: wizard.theme.tooltipDelayMs
                            Accessible.description: ToolTip.text
                            checked: removals.includes(modelData.sha256)
                            onClicked: wizard.toggle(modelData.sha256)
                        }
                    }
                }
            }
            Caption {
                visible: !!initial.inputs?.length
                text: "Selected profile " + (initial.profile ?? "—") + "  ·  RxMER tolerance " + initial.rx_tolerance + " s  ·  Channel estimate tolerance " + initial.response_tolerance + " s  ·  Playback " + (initial.playback?.mode || "—")
            }
            WorkbenchActionButton {
                visible: !!design.coverage
                theme: wizard.theme
                text: qsTr("Use manual channel geometry")
                ToolTip.text: qsTr("Edit the channel coordinates while keeping measurements subject to compatibility checks.")
                ToolTip.visible: hovered || visualFocus
                ToolTip.delay: wizard.theme.tooltipDelayMs
                Accessible.description: ToolTip.text
                onClicked: {
                    useMeasured = false;
                    setDesign("coverage", null);
                }
            }
        }
    }
    Component {
        id: channel
        ColumnLayout {
            Note {
                text: qsTr("DOCSIS 3.1 downstream OFDM")
            }
            ConfigurationHeader {
                theme: wizard.theme
            }
            Field {
                parameter: qsTr("Channel identifier")
                parameterHelp: qsTr("Identifies this downstream OFDM channel. Retained measurements must identify the same channel.")
                current: String(design.channel_id)
                locked: useMeasured
                onEdited: s => setDesign("channel_id", integer(s))
            }
            Field {
                parameter: qsTr("CM MAC address")
                parameterHelp: qsTr("Identifies the modem associated with the profile. MERLIN also uses this nonzero unicast address as the synthetic PLC source. A new draft provides a local address. Measured-grid mode retains the captured address.")
                current: (design.mac_address || []).map(n => n.toString(16).padStart(2, "0")).join(":")
                locked: useMeasured
                onEdited: s => setDesign("mac_address", /^(?:[0-9a-fA-F]{2}:){5}[0-9a-fA-F]{2}$/.test(s) ? s.split(":").map(x => parseInt(x, 16)) : null)
            }
            Field {
                parameter: qsTr("Physical carrier zero")
                parameterHelp: qsTr("RF center frequency of FFT bin zero. It locates every carrier on the physical frequency axis, including the active band and the PLC.")
                objectName: "cmtsCarrierZero"
                unitEditor: FrequencyUnitPicker { theme: wizard.theme; id: carrierUnit; parameter: qsTr("Physical carrier zero") }
                locked: !!design.coverage
                current: carrierUnit.display(design.zero_hz)
                onEdited: s => setDesign("zero_hz", carrierUnit.parse(s))
            }
            Choice {
                parameter: qsTr("Occupied bandwidth")
                parameterHelp: qsTr("Nominal width of the OFDM channel. Only eligible carriers inside this envelope carry profile data.")
                objectName: "cmtsBandwidth"
                unitEditor: FrequencyUnitPicker { theme: wizard.theme; id: bandwidthUnit; parameter: qsTr("Occupied bandwidth") }
                values: (choices.bandwidth_hz || []).map(n => bandwidthUnit.display(n))
                current: bandwidthUnit.display(settings.occupied_bandwidth_hz)
                onPicked: v => setSetting("occupied_bandwidth_hz", bandwidthUnit.parse(v))
            }
            Choice {
                parameter: qsTr("Subcarrier spacing")
                parameterHelp: qsTr("Frequency difference between neighboring carrier centers. It determines the FFT size and the width of the PLC carrier group.")
                objectName: "cmtsSpacing"
                unitEditor: FrequencyUnitPicker { theme: wizard.theme; id: spacingUnit; initialUnit: "kHz"; parameter: qsTr("Subcarrier spacing") }
                values: (choices.spacings || []).map(n => spacingUnit.display(Number(n)))
                current: spacingUnit.display(Number(settings.subcarrier_spacing))
                valueEnabled: !design.coverage
                onPicked: v => setSetting("subcarrier_spacing", String(spacingUnit.parse(v)))
            }
            GeometryReadout {}
        }
    }
    function integer(s) {
        return /^\d+$/.test(s) ? Number(s) : null;
    }
    Component {
        id: plc
        ColumnLayout {
            ConfigurationHeader {
                theme: wizard.theme
            }
            Choice {
                objectName: "cmtsPlcReference"
                parameter: qsTr("PLC frequency reference")
                parameterHelp: qsTr("Choose whether the frequency identifies the first PLC carrier center or the center of the whole PLC group.")
                values: [qsTr("First carrier center"), qsTr("PLC group center")]
                current: design.plc_reference === "group_center" ? values[1] : values[0]
                onPicked: v => {
                    const group = v === values[1];
                    const hz = group ? coordinates.center_hz : coordinates.first_hz;
                    if (design.plc_hz !== null && !Number.isFinite(hz)) {
                        refreshCoordinates();
                        return;
                    }
                    setDesign("plc_reference", group ? "group_center" : "first_carrier", "Explicit", false);
                    if (design.plc_hz !== null)
                        setDesign("plc_hz", hz);
                    else
                        refreshCoordinates(false);
                }
            }
            Field {
                parameter: design.plc_hz === null ? qsTr("Suggested PLC frequency") : qsTr("PLC frequency")
                parameterHelp: qsTr("Frequency of the selected PLC reference. The suggestion uses the current grid. Enter an exact value to override it.")
                objectName: "cmtsPlcFrequency"
                unitEditor: FrequencyUnitPicker {
                    id: plcUnit
                    theme: wizard.theme
                    parameter: qsTr("PLC frequency")
                    onCurrentTextChanged: wizard.plcDisplayUnit = currentText
                }
                current: plcUnit.display(design.plc_hz ?? (design.plc_reference === "group_center" ? coordinates.center_hz : coordinates.first_hz))
                onEdited: s => setDesign("plc_hz", plcUnit.parse(s) ?? -1)
            }
            WorkbenchActionButton {
                theme: wizard.theme
                text: qsTr("Use suggested placement")
                ToolTip.text: qsTr("Use the available PLC position calculated from the current channel grid.")
                ToolTip.visible: hovered || visualFocus
                ToolTip.delay: wizard.theme.tooltipDelayMs
                Accessible.description: ToolTip.text
                onClicked: {
                    setDesign("plc_hz", null, "Derived");
                    refreshCoordinates();
                }
            }
            GeometryReadout { showPlc: true }
        }
    }
    WorkbenchDialog {
        id: placementWarning
        property string diagnostic: ""
        property real nearestHz: 0
        theme: wizard.theme
        parent: Overlay.overlay
        anchors.centerIn: parent
        title: qsTr("PLC placement")
        modal: true
        focus: true
        padding: 16
        width: Math.min(530, parent.width - 32)
        background: Rectangle { color: wizard.theme.panel; border.color: wizard.theme.line }
        contentItem: ColumnLayout {
            spacing: 14
            Note { text: placementWarning.diagnostic }
            Note {
                font.bold: true
                text: qsTr("Nearest valid %1: %2 %3")
                    .arg(wizard.design.plc_reference === "group_center" ? qsTr("group center") : qsTr("first carrier center"))
                    .arg(wizard.plcDisplayUnit === "Hz" ? placementWarning.nearestHz : wizard.plcDisplayUnit === "kHz" ? placementWarning.nearestHz / 1000 : placementWarning.nearestHz / wizard.hzPerMHz)
                    .arg(wizard.plcDisplayUnit)
            }
        }
        footer: Pane {
            padding: wizard.theme.dialogFooterInset
            background: Item {}
            contentItem: RowLayout {
                Item { Layout.fillWidth: true }
                WorkbenchActionButton {
                    objectName: "cmtsKeepEditing"
                    theme: wizard.theme
                    text: qsTr("Keep editing")
                    onClicked: placementWarning.reject()
                }
                WorkbenchActionButton {
                    objectName: "cmtsUseNearest"
                    theme: wizard.theme
                    primary: true
                    text: qsTr("Use nearest")
                    onClicked: {
                        wizard.setDesign("plc_hz", placementWarning.nearestHz);
                        placementWarning.accept();
                    }
                }
            }
        }
    }
    component GeometryReadout: GridLayout {
        id: readout
        property bool showPlc: false
        readonly property var geometry: wizard.coordinates
        readonly property int minimumGroupWidth: 305
        objectName: "cmtsLiveGeometry"
        Layout.fillWidth: true
        Layout.topMargin: 18
        columns: width >= 2 * minimumGroupWidth + columnSpacing ? 2 : 1
        uniformCellWidths: true
        columnSpacing: 24
        rowSpacing: 18
        ReviewGroup {
            theme: wizard.theme
            heading: qsTr("Active frequency range")
            rows: [
                [qsTr("First carrier center"), wizard.mhz(readout.geometry.lower_hz)],
                [qsTr("Last carrier center"), wizard.mhz(readout.geometry.upper_hz)],
                [qsTr("Lower band edge"), wizard.mhz(readout.geometry.band_edges_hz?.[0])],
                [qsTr("Upper band edge"), wizard.mhz(readout.geometry.band_edges_hz?.[1])]
            ]
        }
        ReviewGroup {
            theme: wizard.theme
            heading: qsTr("Carrier allocation")
            rows: [
                [qsTr("Carriers in envelope"), readout.geometry.grid?.sample_count],
                [qsTr("FFT size"), readout.geometry.fft === undefined ? "—" : readout.geometry.fft + qsTr(" bins")],
                [qsTr("First physical bin"), readout.geometry.grid?.first_subcarrier_index]
            ]
        }
        ReviewGroup {
            visible: readout.showPlc
            theme: wizard.theme
            heading: qsTr("PLC coordinates")
            rows: [
                [qsTr("First carrier center"), wizard.mhz(readout.geometry.first_hz)],
                [qsTr("Group center"), wizard.mhz(readout.geometry.center_hz)],
                [qsTr("Selected reference"), wizard.design.plc_reference === "group_center" ? qsTr("Group center") : qsTr("First carrier center")]
            ]
        }
    }
    Component {
        id: timing
        ColumnLayout {
            id: timingPage
            property var echoReport: ({})
            function signalTime(value) { return Number.isFinite(value) ? qsTr("%1 µs").arg(value) : "—"; }
            function refresh() { echoReport = wizard.call("echo_budget") || {}; }
            Component.onCompleted: refresh()
            Connections {
                target: wizard
                function onSettingsChanged() { if (wizard.step === 3) timingPage.refresh(); }
            }
            GridLayout {
                id: timingColumns
                objectName: "cmtsTimingColumns"
                readonly property int minimumPanelWidth: 368
                Layout.fillWidth: true
                columns: width >= 2 * minimumPanelWidth + columnSpacing ? 2 : 1
                uniformCellWidths: true
                columnSpacing: 16
                rowSpacing: 8
                ColumnLayout {
                    objectName: "cmtsTimingSettings"
                    Layout.fillWidth: true
                    Layout.preferredWidth: timingColumns.minimumPanelWidth
                    Layout.minimumWidth: 0
                    Layout.alignment: Qt.AlignTop
                    TextMetrics {
                        id: timingUnitMetrics
                        font.pixelSize: wizard.wizardLabelSize
                        text: qsTr("branches")
                    }
                    ConfigurationHeader {
                        minimumUnitWidth: Math.ceil(timingUnitMetrics.advanceWidth) + 2 * cellInset
                        theme: wizard.theme
                    }
                    Choice {
                        minimumUnitWidth: Math.ceil(timingUnitMetrics.advanceWidth) + 2 * cellInset
                        parameter: qsTr("Cyclic prefix")
                        parameterHelp: qsTr("Number of samples copied to the beginning of each OFDM symbol to protect reception against delay spread.")
                        unit: "samples"
                        values: choices.cyclic_prefix || []
                        current: settings.cyclic_prefix_samples
                        onPicked: v => setSetting("cyclic_prefix_samples", v)
                    }
                    Choice {
                        minimumUnitWidth: Math.ceil(timingUnitMetrics.advanceWidth) + 2 * cellInset
                        parameter: qsTr("Roll-off")
                        parameterHelp: qsTr("Number of samples used to taper symbol edges. The operational roll-off must be shorter than the cyclic prefix.")
                        unit: "samples"
                        values: choices.roll_off || []
                        current: settings.roll_off_samples
                        onPicked: v => setSetting("roll_off_samples", v)
                    }
                    Choice {
                        minimumUnitWidth: Math.ceil(timingUnitMetrics.advanceWidth) + 2 * cellInset
                        parameter: qsTr("Time-interleaver depth")
                        parameterHelp: qsTr("Number of branches used to spread adjacent data cells across symbols. The maximum depends on carrier spacing.")
                        unit: qsTr("branches")
                        values: choices.depths || []
                        current: settings.time_interleaver_depth
                        onPicked: v => setSetting("time_interleaver_depth", v)
                    }
                }
                Pane {
                    id: latencyPanel
                    objectName: "cmtsInterleaverLatency"
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    Layout.preferredWidth: timingColumns.minimumPanelWidth
                    Layout.minimumWidth: 0
                    horizontalPadding: 12
                    verticalPadding: 8
                    background: Rectangle {
                        radius: 5
                        color: wizard.theme.background
                        border.color: wizard.theme.line
                    }
                    contentItem: ColumnLayout {
                        spacing: 3
                        RowLayout {
                            Layout.fillWidth: true
                            Label {
                                text: qsTr("Interleaver latency")
                                color: wizard.theme.text
                                font.bold: true
                                Layout.fillWidth: true
                            }
                            Label {
                                objectName: "cmtsLatencyTime"
                                text: timingPage.signalTime(timingPage.echoReport.interleaver_delay_us)
                                font.bold: true
                                font.pixelSize: 18
                                color: wizard.theme.accent
                            }
                        }
                        RowLayout {
                            Layout.fillWidth: true
                            Label {
                                text: qsTr("After placement of the last codeword cell")
                                color: wizard.theme.muted
                                Layout.fillWidth: true
                                wrapMode: Text.WordWrap
                            }
                            Label {
                                objectName: "cmtsLatencySymbols"
                                readonly property var periods: timingPage.echoReport.interleaver_delay_symbols
                                text: !Number.isInteger(periods) ? "—" : periods === 1
                                    ? qsTr("1 OFDM symbol") : qsTr("%1 OFDM symbols").arg(periods)
                                color: wizard.theme.muted
                            }
                        }
                        Rectangle {
                            Layout.fillWidth: true
                            Layout.topMargin: 5
                            Layout.bottomMargin: 3
                            implicitHeight: 1
                            color: wizard.theme.line
                        }
                        GridLayout {
                            Layout.fillWidth: true
                            columns: 3
                            uniformCellWidths: true
                            Layout.alignment: Qt.AlignLeft
                            Repeater {
                                model: [
                                    [qsTr("Cyclic prefix"), timingPage.signalTime(timingPage.echoReport.window?.prefix_us)],
                                    [qsTr("Useful FFT"), timingPage.signalTime(timingPage.echoReport.window?.fft_us)],
                                    [qsTr("Symbol period"), timingPage.signalTime(timingPage.echoReport.window?.symbol_us)]
                                ]
                                ColumnLayout {
                                    id: clockValue
                                    required property var modelData
                                    Layout.fillWidth: true
                                    spacing: 2
                                    Label { text: clockValue.modelData[0]; color: wizard.theme.muted }
                                    Label { text: clockValue.modelData[1]; color: wizard.theme.text; font.bold: true }
                                }
                            }
                        }
                    }
                }
            }
            SymbolTimingCharts {
                objectName: "cmtsEchoBudget"
                theme: wizard.theme
                timing: timingPage.echoReport
                wizardView: true
                Layout.fillWidth: true
                Layout.preferredHeight: Math.max(implicitHeight, wizard.height / 2)
            }
        }
    }
    Component {
        id: bands
        ColumnLayout {
            Component.onCompleted: {
                if (!wizard.needsCheck) {
                    const initialAllocation = wizard.call("bands", false);
                    if (initialAllocation)
                        wizard.checkedBands = initialAllocation;
                    else
                        wizard.requireCheck();
                }
            }
            AllocationStrip { allocation: wizard.checkedBands }
            Note {
                text: qsTr("Internal exclusion bands")
            }
            CmtsBandEditor {
                theme: wizard.theme
                objectName: "cmtsExclusions"
                records: design.exclusions || []
                firstHz: coordinates.lower_hz
                spacingHz: coordinates.grid.spacing_hz
                onChanged: v => setDesign("exclusions", v)
            }
            CheckBox {
                id: advanced
                objectName: "cmtsAdvancedPilots"
                text: qsTr("Advanced carrier and pilot settings")
                ToolTip.text: qsTr("Show individual carrier exclusions and the additional continuous pilot density.")
                ToolTip.visible: hovered || visualFocus
                ToolTip.delay: wizard.theme.tooltipDelayMs
                Accessible.description: ToolTip.text
                checked: !!design.excluded_centers_hz?.length || design.pilot_density != null
            }
            CmtsBandEditor {
                visible: advanced.checked
                objectName: "cmtsIndividualCarriers"
                theme: wizard.theme
                individual: true
                records: design.excluded_centers_hz || []
                firstHz: coordinates.lower_hz
                spacingHz: coordinates.grid.spacing_hz
                onChanged: v => setDesign("excluded_centers_hz", v)
            }
            Field {
                visible: advanced.checked
                objectName: "cmtsPilotDensity"
                parameter: qsTr("Continuous pilot density")
                parameterHelp: qsTr("A continuous pilot is a fixed carrier that transmits a known reference every OFDM symbol. Density M sets the target number of additional pilots per 190 MHz (48–120, default 48). The total also includes eight predefined pilots around the PLC.")
                current: String(design.pilot_density ?? choices.default_pilot_density)
                onEdited: s => setDesign("pilot_density", integer(s) ?? -1)
            }
            GridLayout {
                id: allocationGrid
                objectName: "cmtsAllocationCounts"
                Layout.fillWidth: true
                readonly property int minimumGroupWidth: 305
                columns: width >= 2 * minimumGroupWidth + columnSpacing ? 2 : 1
                uniformCellWidths: true
                columnSpacing: 24
                readonly property var counts: wizard.checkedBands.role_counts
                function count(role) { return counts ? (counts[role] ?? 0) : "—"; }
                ReviewGroup {
                    theme: wizard.theme
                    heading: qsTr("Carrier allocation")
                    rows: [[qsTr("Carriers in envelope"), wizard.checkedBands.grid?.sample_count],
                           [qsTr("Data eligible"), allocationGrid.count("data")],
                           [qsTr("Excluded"), allocationGrid.count("exclusion")]]
                }
                ReviewGroup {
                    theme: wizard.theme
                    heading: qsTr("Pilots and control")
                    rows: [[qsTr("Continuous pilots"), allocationGrid.count("continuous_pilot")],
                           [qsTr("PLC carriers"), allocationGrid.count("plc")]]
                }
            }
        }
    }
    readonly property alias skipDialog: skipEditor
    WorkbenchDialog {
        id: skipEditor
        theme: wizard.theme
        parent: Overlay.overlay
        anchors.centerIn: parent
        width: Math.min(480, parent.width - 32)
        modal: true
        title: qsTr("Skip modulation")
        property int spanIndex: -1
        property string mainOrder: ""
        property string skipOrder: ""
        function edit(index) {
            spanIndex = index;
            const span = index >= 0 ? wizard.design.spans[index] : null;
            mainOrder = span?.modulation ?? wizard.design.base;
            skipOrder = span?.skip_modulation ?? mainOrder;
            openChecked();
        }
        contentItem: ColumnLayout {
            ConfigurationHeader { theme: wizard.theme }
            Choice {
                objectName: "cmtsMainModulation"
                parameter: qsTr("MainModulation")
                parameterHelp: qsTr("QAM on the first, third and subsequent alternate physical carriers of the range.")
                current: skipEditor.mainOrder
                values: wizard.choices.modulations || []
                onPicked: value => skipEditor.mainOrder = value
            }
            Choice {
                objectName: "cmtsSkipModulation"
                parameter: qsTr("SkipModulation")
                parameterHelp: qsTr("QAM on the second, fourth and subsequent alternate physical carriers of the range.")
                current: skipEditor.skipOrder
                values: wizard.choices.modulations || []
                onPicked: value => skipEditor.skipOrder = value
            }
            Caption {
                visible: skipEditor.spanIndex < 0 && wizard.design.spans?.length > 0
                text: qsTr("Apply replaces the existing spans with this channel-wide assignment.")
            }
        }
        footer: ApplyCancelFooter {
            theme: wizard.theme
            applyObjectName: "cmtsApplySkip"
            onCancelled: skipEditor.reject()
            onApplied: {
                let spans;
                if (skipEditor.spanIndex >= 0) {
                    spans = wizard.design.spans.slice();
                    spans[skipEditor.spanIndex] = Object.assign({}, spans[skipEditor.spanIndex],
                        {modulation: skipEditor.mainOrder, skip_modulation: skipEditor.skipOrder});
                } else {
                    spans = [{band: {start_hz: wizard.coordinates.lower_hz,
                                    end_hz: wizard.coordinates.upper_hz + wizard.coordinates.grid.spacing_hz},
                             modulation: skipEditor.mainOrder, skip_modulation: skipEditor.skipOrder, label: ""}];
                }
                wizard.setDesign("spans", spans);
                wizard.mixed = true;
                skipEditor.accept();
            }
        }
    }
    Component {
        id: profile
        ColumnLayout {
            id: profilePage
            property var bandwidth: ({})
            readonly property bool fullSkip: design.spans?.length === 1 && !!design.spans[0].skip_modulation
                && design.spans[0].band.start_hz === coordinates.lower_hz
                && design.spans[0].band.end_hz === coordinates.upper_hz + coordinates.grid?.spacing_hz
            function recalculate() {
                bandwidth = wizard.call("profile_bandwidth", false) || {};
            }
            Component.onCompleted: recalculate()
            Timer {
                id: refreshLoading
                interval: 150
                onTriggered: profilePage.recalculate()
            }
            Connections {
                target: wizard
                function onDesignChanged() {
                    profilePage.bandwidth = {};
                    refreshLoading.restart();
                }
            }
            RowLayout {
                Layout.fillWidth: true
                Label { text: qsTr("Editing profile"); color: wizard.theme.text }
                ComboBox {
                    id: profilePicker
                    objectName: "cmtsProfilePicker"
                    readonly property var catalog: [wizard.currentProfile()].concat(design.other_profiles || [])
                    model: catalog.map(profile => qsTr("Profile %1").arg(profile.profile_id ?? "—"))
                    currentIndex: 0
                    Accessible.name: qsTr("Editing profile")
                    ToolTip.text: qsTr("Choose a profile on this channel. Each has its own modulation and frequency spans.")
                    ToolTip.visible: hovered || visualFocus
                    ToolTip.delay: wizard.theme.tooltipDelayMs
                    onActivated: index => {
                        if (index > 0)
                            wizard.selectProfile(index - 1);
                        currentIndex = 0;
                    }
                }
                Label {
                    text: qsTr("%1 of %2").arg(profilePicker.count).arg(choices.maximum_profiles)
                    color: wizard.theme.muted
                }
                Item { Layout.fillWidth: true }
                WorkbenchActionButton {
                    objectName: "cmtsAddProfile"
                    theme: wizard.theme
                    text: qsTr("Add profile")
                    enabled: profilePicker.count < choices.maximum_profiles
                    onClicked: wizard.addProfile()
                }
                WorkbenchActionButton {
                    objectName: "cmtsRemoveProfile"
                    theme: wizard.theme
                    text: qsTr("Remove profile")
                    enabled: profilePicker.count > 1
                    onClicked: {
                        const others = design.other_profiles.slice();
                        wizard.useProfile(others.shift(), others);
                    }
                }
            }
            ConfigurationHeader {
                theme: wizard.theme
            }
            Field {
                parameter: qsTr("Profile ID")
                parameterHelp: qsTr("Identifies the downstream profile stored in the Workbench and exported in the binary modulation profile.")
                current: String(design.profile_id)
                onEdited: s => setDesign("profile_id", integer(s))
            }
            Choice {
                id: assignmentChoice
                objectName: "cmtsAssignment"
                parameter: qsTr("Assignment")
                parameterHelp: qsTr("Choose one QAM order, frequency-specific spans, or two alternating QAM orders.")
                values: [qsTr("Uniform"), qsTr("Frequency spans"), qsTr("Skip modulation")]
                current: profilePage.fullSkip ? values[2] : mixed ? values[1] : values[0]
                onPicked: v => {
                    if (v === values[2]) {
                        editor.currentIndex = Qt.binding(() => assignmentChoice.values.indexOf(assignmentChoice.current));
                        skipEditor.edit(profilePage.fullSkip ? 0 : -1);
                        return;
                    }
                    if (profilePage.fullSkip && v === values[1]) {
                        const span = Object.assign({}, design.spans[0]);
                        delete span.skip_modulation;
                        setDesign("spans", [span]);
                    }
                    mixed = v === values[1];
                    if (!mixed)
                        setDesign("spans", []);
                }
            }
            Choice {
                visible: !profilePage.fullSkip
                parameter: qsTr("Base modulation")
                parameterHelp: qsTr("Sets the modulation for eligible data carriers outside any frequency-span overrides.")
                values: choices.modulations || []
                current: design.base
                onPicked: v => setDesign("base", v)
            }
            WorkbenchActionButton {
                visible: profilePage.fullSkip
                theme: wizard.theme
                text: qsTr("MainModulation / SkipModulation · %1 / %2").arg(design.spans?.[0]?.modulation ?? "").arg(design.spans?.[0]?.skip_modulation ?? "")
                onClicked: skipEditor.edit(0)
            }
            CmtsBandEditor {
                onEditSkip: index => skipEditor.edit(index)
                objectName: "cmtsProfileSpans"
                visible: wizard.mixed && !profilePage.fullSkip
                theme: wizard.theme
                records: design.spans || []
                firstHz: layoutResult.lower_hz
                spacingHz: coordinates.grid.spacing_hz
                modulations: choices.modulations || []
                onChanged: v => setDesign("spans", v)
            }
            GridLayout {
                Layout.fillWidth: true
                Layout.topMargin: 18
                columns: width >= 650 ? 2 : 1
                uniformCellWidths: true
                columnSpacing: 24
                rowSpacing: 16
                ReviewGroup {
                    objectName: "cmtsBandwidthSummary"
                    theme: wizard.theme
                    heading: qsTr("Physical bandwidth")
                    rows: [
                        [qsTr("Occupied RF"), wizard.mhz(profilePage.bandwidth.occupied_hz)],
                        [qsTr("Used by pilots"), wizard.reportMHz(profilePage.bandwidth.pilot_hz)],
                        [qsTr("Available to data"), wizard.reportMHz(profilePage.bandwidth.data_hz)],
                        [qsTr("Gross modulation rate"), wizard.reportMbps(profilePage.bandwidth.gross_bps)]
                    ]
                }
                ReviewGroup {
                    theme: wizard.theme
                    heading: qsTr("Data by modulation")
                    rows: (profilePage.bandwidth.loadings || []).map(row => [
                        Math.pow(2, row.bits_per_cell) + "-QAM",
                        wizard.reportMHz(row.data_hz) + "  ·  " + wizard.reportMbps(row.gross_bps)
                    ])
                }
            }
            Caption {
                text: qsTr("Per profile on the shared RF channel, averaged over the pilot cycle. The data total excludes PLC, pilots and excluded carriers. The gross rate includes cyclic-prefix time, before FEC and NCP overhead.")
            }
        }
    }
    component AllocationStrip: ColumnLayout {
        id: chart
        Layout.fillWidth: true
        spacing: 10
        readonly property bool expanded: wizard.step === 4
        // Leave the last review row above the pinned actions at desktop scaling.
        readonly property int compactReviewHeight: 650
        readonly property real reviewHeightShare: wizard.height <= compactReviewHeight ? 0.12 : 0.16
        property var allocation: wizard.layoutResult
        readonly property int pilotStroke: 2
        readonly property int plcStroke: 4
        readonly property int protectedStroke: 6
        Note { text: qsTr("Physical carrier allocation"); font.bold: true }
        Canvas {
            id: strip
            Layout.fillWidth: true
            Layout.preferredHeight: chart.expanded && wizard.height > chart.compactReviewHeight ? Math.round(wizard.height / 4) : Math.round(wizard.height * chart.reviewHeightShare)
            property var layout: chart.allocation
            onLayoutChanged: requestPaint()
            onWidthChanged: requestPaint()
            onHeightChanged: requestPaint()
            onPaint: {
                const ctx = getContext("2d");
                ctx.clearRect(0, 0, width, height);
                const n = layout.grid?.sample_count;
                if (!n)
                    return;
                ctx.fillStyle = theme.accentSoft;
                ctx.fillRect(0, 0, width, height);
                for (const span of layout.spans) {
                    if (span.role !== "exclusion" && span.role !== "continuous_pilot" && span.role !== "plc")
                        continue;
                    const plc = span.role === "plc";
                    const pilot = span.role === "continuous_pilot";
                    ctx.fillStyle = plc ? theme.txPlc : pilot ? theme.txContinuousPilot : theme.excludedCarrier;
                    const center = (span.start + span.count / 2) * width / n;
                    const markerWidth = Math.max(plc ? chart.plcStroke : pilot ? chart.pilotStroke : 1, span.count * width / n);
                    ctx.fillRect(Math.round(center - markerWidth / 2), 0, markerWidth, height);
                }
                const guard = layout.protected_hz;
                if (guard) {
                    const scale = width / (n * layout.grid.spacing_hz);
                    ctx.fillStyle = theme.txPlc;
                    ctx.fillRect((guard.start - layout.lower_hz) * scale, height - chart.protectedStroke, (guard.end - guard.start) * scale, chart.protectedStroke);
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            Label { color: theme.text; text: chart.allocation.lower_hz === undefined ? "" : (chart.allocation.lower_hz / hzPerMHz) + " MHz" }
            Item { Layout.fillWidth: true }
            Label { color: theme.text; text: chart.allocation.upper_hz === undefined ? "" : (chart.allocation.upper_hz / hzPerMHz) + " MHz" }
        }
        Flow {
            Layout.fillWidth: true
            spacing: 12
            Repeater {
                model: [
                    {label: qsTr("Data eligible"), swatch: theme.accent},
                    {label: qsTr("PLC"), swatch: theme.txPlc},
                    {label: qsTr("Continuous pilot"), swatch: theme.txContinuousPilot},
                    {label: qsTr("Excluded"), swatch: theme.excludedCarrier},
                    {label: qsTr("Underline: PLC protection"), swatch: theme.txPlc}
                ]
                Row {
                    required property var modelData
                    spacing: 5
                    Rectangle { width: 14; height: 5; anchors.verticalCenter: parent.verticalCenter; color: modelData.swatch }
                    Label { text: modelData.label; color: theme.text; font.pixelSize: wizard.wizardLabelSize }
                }
            }
        }
    }
    function mhz(hz) {
        return Number.isFinite(hz) ? (hz / hzPerMHz) + " MHz" : "—";
    }
    function reportMHz(hz) {
        return Number.isFinite(hz) ? (hz / hzPerMHz).toFixed(3) + " MHz" : "—";
    }
    function reportMbps(bps) {
        const bitsPerMegabit = 1000000;
        return Number.isFinite(bps) ? (bps / bitsPerMegabit).toFixed(2) + " Mbit/s" : "—";
    }
    function modulationName(value) {
        return String(value || "").replace(/^Qam(\d+)$/, "$1-QAM");
    }
    CmtsReviewDetails {
        id: reviewDetails
        objectName: "cmtsReviewDetails"
        owner: wizard
        theme: wizard.theme
    }
    Component {
        id: review
        ColumnLayout {
            spacing: 16
            AllocationStrip {}
            GridLayout {
                id: summary
                objectName: "cmtsReviewGroups"
                Layout.fillWidth: true
                readonly property int minimumGroupWidth: 305
                columns: width >= 2 * minimumGroupWidth + columnSpacing ? 2 : 1
                uniformCellWidths: true
                columnSpacing: 24
                rowSpacing: 18
                ReviewGroup {
                    theme: wizard.theme
                    heading: qsTr("Channel")
                    rows: [
                        [qsTr("Channel ID"), design.channel_id],
                        [qsTr("Occupied bandwidth"), mhz(settings.occupied_bandwidth_hz)],
                        [qsTr("Carrier spacing"), Number(settings.subcarrier_spacing) / 1000 + " kHz"],
                        [qsTr("FFT size"), coordinates.fft + qsTr(" bins")]
                    ]
                }
                ReviewGroup {
                    theme: wizard.theme
                    heading: qsTr("PLC placement")
                    rows: [
                        [qsTr("First carrier"), mhz(layoutResult.first_hz)],
                        [qsTr("Group center"), mhz(layoutResult.center_hz)],
                        [qsTr("First physical bin"), layoutResult.plc_bin],
                        [qsTr("Frequency reference"), design.plc_reference === "group_center" ? qsTr("Group center") : qsTr("First carrier")]
                    ]
                }
                ReviewGroup {
                    theme: wizard.theme
                    heading: qsTr("Symbol timing")
                    rows: [
                        [qsTr("Cyclic prefix"), settings.cyclic_prefix_samples + qsTr(" samples")],
                        [qsTr("Roll-off"), settings.roll_off_samples + qsTr(" samples")],
                        [qsTr("Interleaver depth"), settings.time_interleaver_depth + qsTr(" branches")]
                    ]
                }
                ReviewGroup {
                    theme: wizard.theme
                    heading: qsTr("Modulation profile")
                    rows: [
                        [qsTr("Profiles on channel"), (design.other_profiles?.length || 0) + 1],
                        [qsTr("Selected profile ID"), design.profile_id],
                        [qsTr("Base modulation"), modulationName(design.base)],
                        [qsTr("Assignment"), design.spans?.length ? qsTr("Frequency spans (%1)").arg(design.spans.length) : qsTr("Uniform")]
                    ]
                }
            }
            Repeater {
                model: initial.inputs || []
                Caption {
                    required property var modelData
                    text: (removals.includes(modelData.sha256) ? "Remove: " : modelData.manual ? "Update: " : "Retain: ") + modelData.kind + " · " + modelData.name
                }
            }
            CheckBox {
                visible: removals.length > 0
                text: qsTr("Confirm removal of the listed Workbench inputs")
                ToolTip.text: qsTr("Authorize the removals shown above when you select Apply.")
                ToolTip.visible: hovered || visualFocus
                ToolTip.delay: wizard.theme.tooltipDelayMs
                Accessible.description: ToolTip.text
                checked: confirmed
                onClicked: confirmed = checked
            }
        }
    }
}
