/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "../../../shared/components"
import "../../instruments/spectrum"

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
    property int step: 0
    readonly property var steps: [qsTr("Existing inputs"), qsTr("Channel plan"), qsTr("PLC placement"), qsTr("Symbol timing"), qsTr("Exclusions and pilots"), qsTr("Modulation profile"), qsTr("Review and create")]
    property var initial: ({})
    property var design: ({})
    property var settings: ({})
    property var choices: ({})
    property var coordinates: ({})
    property var layoutResult: ({})
    property var removals: []
    property bool confirmed: false
    property bool useMeasured: false
    property bool mixed: false
    readonly property int hzPerMHz: 1000000
    readonly property int wizardLabelSize: 15
    function call(action) {
        const packet = {
            design: design,
            settings: settings,
            remove: removals,
            confirmed: confirmed
        };
        const r = JSON.parse(backend.cmts_wizard(action, workbench.saveOptionsPacket(), JSON.stringify(packet)));
        if (r.error) {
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
        openChecked();
    }
    function setDesign(key, v, origin = "Explicit") {
        const origins = Object.assign({}, design.origins, {
            [key]: origin
        });
        design = Object.assign({}, design, {
            [key]: v,
            origins: origins
        });
        confirmed = false;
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
    function refreshCoordinates() {
        const r = call("coordinates");
        if (!r)
            return false;
        coordinates = r;
        choices = r.choices;
        return true;
    }
    function next() {
        if (step === 1 || step === 2) {
            if (!refreshCoordinates())
                return;
        }
        if (step === 2 && !call("plc"))
            return;
        if (step === 3 || step === 4 || step === 5) {
            const r = call(step === 5 ? "review" : step === 4 ? "bands" : "timing");
            if (!r)
                return;
            layoutResult = r;
        }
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
        padding: wizard.theme.dialogFooterInset
        background: Item {}
        contentItem: RowLayout {
            spacing: 8
            WorkbenchActionButton {
                theme: wizard.theme
                objectName: "cmtsCancel"
                text: qsTr("Cancel")
                onClicked: wizard.reject()
            }
            Item {
                Layout.fillWidth: true
            }
            WorkbenchActionButton {
                theme: wizard.theme
                objectName: "cmtsShowDetails"
                text: qsTr("Details")
                visible: wizard.step === 6
                onClicked: reviewDetails.openChecked()
            }
            WorkbenchActionButton {
                theme: wizard.theme
                objectName: "cmtsExport"
                text: qsTr("Export draft PNM")
                visible: wizard.step === 6
                onClicked: wizard.call("export")
            }
            WorkbenchActionButton {
                theme: wizard.theme
                objectName: "cmtsBack"
                text: qsTr("Back")
                enabled: wizard.step > 0
                onClicked: wizard.step--
            }
            WorkbenchActionButton {
                theme: wizard.theme
                text: wizard.step === 6 ? qsTr("Apply") : qsTr("Next")
                objectName: "cmtsNext"
                enabled: wizard.step !== 6 || !wizard.removals.length || wizard.confirmed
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
                text: initial.editing ? qsTr("Editing the accepted manual configuration.") : qsTr("Create one synthetic downstream modulation profile.")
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
                parameterHelp: qsTr("Identifies the cable modem associated with this profile. Measured-grid mode uses the address from the selected capture.")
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
            Caption {
                text: qsTr("The original bin-zero reference locates the FFT on the RF axis. The next step shows the active carrier centers.")
            }
        }
    }
    function integer(s) {
        return /^\d+$/.test(s) ? Number(s) : null;
    }
    Component {
        id: plc
        ColumnLayout {
            Caption {
                text: geometryText()
            }
            ConfigurationHeader {
                theme: wizard.theme
            }
            Choice {
                parameter: qsTr("PLC frequency reference")
                parameterHelp: qsTr("Choose whether the frequency identifies the first PLC carrier center or the center of the whole PLC group.")
                values: [qsTr("First carrier center"), qsTr("PLC group center")]
                current: design.plc_reference === "group_center" ? values[1] : values[0]
                onPicked: v => {
                    if (!refreshCoordinates())
                        return;
                    const group = v === values[1];
                    if (design.plc_hz !== null)
                        setDesign("plc_hz", group ? coordinates.center_hz : coordinates.first_hz);
                    setDesign("plc_reference", group ? "group_center" : "first_carrier");
                }
            }
            Field {
                parameter: design.plc_hz === null ? qsTr("Suggested PLC frequency") : qsTr("PLC frequency")
                parameterHelp: qsTr("Frequency of the selected PLC reference. The suggestion uses the current grid. Enter an exact value to override it.")
                objectName: "cmtsPlcFrequency"
                unitEditor: FrequencyUnitPicker { theme: wizard.theme; id: plcUnit; parameter: qsTr("PLC frequency") }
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
            Caption {
                text: qsTr("The complete 6 MHz protected neighborhood must remain active.")
            }
        }
    }
    function geometryText() {
        const g = coordinates.grid;
        if (!g)
            return "";
        return coordinates.fft + " FFT bins  ·  " + g.sample_count + " active-envelope carriers  ·  " + (coordinates.lower_hz / hzPerMHz) + "–" + (coordinates.upper_hz / hzPerMHz) + " MHz (carrier centers)  ·  " + coordinates.band_edges_hz.map(hz => hz / hzPerMHz).join("–") + " MHz (active envelope edges)";
    }
    Component {
        id: timing
        ColumnLayout {
            id: timingPage
            property var echoReport: ({})
            function refresh() { echoReport = wizard.call("echo_budget") || {}; }
            Component.onCompleted: refresh()
            Connections {
                target: wizard
                function onSettingsChanged() { if (wizard.step === 3) timingPage.refresh(); }
            }
            ConfigurationHeader {
                theme: wizard.theme
            }
            Choice {
                parameter: qsTr("Cyclic prefix")
                parameterHelp: qsTr("Number of samples copied to the beginning of each OFDM symbol to protect reception against delay spread.")
                unit: "samples"
                values: choices.cyclic_prefix || []
                current: settings.cyclic_prefix_samples
                onPicked: v => setSetting("cyclic_prefix_samples", v)
            }
            Choice {
                parameter: qsTr("Roll-off")
                parameterHelp: qsTr("Number of samples used to taper symbol edges. The operational roll-off must be shorter than the cyclic prefix.")
                unit: "samples"
                values: choices.roll_off || []
                current: settings.roll_off_samples
                onPicked: v => setSetting("roll_off_samples", v)
            }
            Choice {
                parameter: qsTr("Time-interleaver depth")
                parameterHelp: qsTr("Number of branches used to spread adjacent data cells across symbols. The maximum depends on carrier spacing.")
                unit: qsTr("branches")
                values: choices.depths || []
                current: settings.time_interleaver_depth
                onPicked: v => setSetting("time_interleaver_depth", v)
            }
            Caption {
                text: timingPage.echoReport.budget_label ? timingPage.echoReport.budget_label
                      + qsTr(" · Maximum ideal excess echo delay after roll-off. Actual tolerance also depends on the channel and receiver timing.") : ""
            }
            SymbolTimingCharts {
                objectName: "cmtsEchoBudget"
                theme: wizard.theme
                timing: timingPage.echoReport
                Layout.fillWidth: true
                Layout.preferredHeight: Math.max(implicitHeight, wizard.height / 2)
            }
        }
    }
    Component {
        id: bands
        ColumnLayout {
            AllocationStrip {}
            Note {
                text: qsTr("Internal exclusion bands")
            }
            CmtsBandEditor {
                theme: wizard.theme
                records: design.exclusions || []
                firstHz: layoutResult.lower_hz
                spacingHz: coordinates.grid.spacing_hz
                onChanged: v => setDesign("exclusions", v)
            }
            CheckBox {
                id: advanced
                text: qsTr("Advanced carrier and pilot settings")
                ToolTip.text: qsTr("Show individual carrier exclusions and the additional continuous pilot density.")
                ToolTip.visible: hovered || visualFocus
                ToolTip.delay: wizard.theme.tooltipDelayMs
                Accessible.description: ToolTip.text
                checked: !!design.excluded_centers_hz?.length || design.pilot_density != null
            }
            CmtsBandEditor {
                visible: advanced.checked
                theme: wizard.theme
                individual: true
                records: design.excluded_centers_hz || []
                firstHz: layoutResult.lower_hz
                spacingHz: coordinates.grid.spacing_hz
                onChanged: v => setDesign("excluded_centers_hz", v)
            }
            Field {
                visible: advanced.checked
                parameter: qsTr("Continuous pilot density")
                parameterHelp: qsTr("Controls the automatic placement of additional continuous pilots. These known reference carriers are reserved from data loading.")
                current: String(design.pilot_density ?? choices.default_pilot_density)
                onEdited: s => setDesign("pilot_density", integer(s) ?? -1)
            }
            WorkbenchActionButton {
                theme: wizard.theme
                text: qsTr("Update allocation")
                ToolTip.text: qsTr("Recalculate the display with the current exclusions and pilot settings.")
                ToolTip.visible: hovered || visualFocus
                ToolTip.delay: wizard.theme.tooltipDelayMs
                Accessible.description: ToolTip.text
                onClicked: {
                    const r = call("bands");
                    if (r)
                        layoutResult = r;
                }
            }
        }
    }
    Component {
        id: profile
        ColumnLayout {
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
                parameter: qsTr("Assignment")
                parameterHelp: qsTr("Choose uniform loading or define a different modulation for each selected frequency span.")
                values: [qsTr("Uniform"), qsTr("Frequency spans")]
                current: mixed ? values[1] : values[0]
                onPicked: v => {
                    mixed = v === values[1];
                    if (!mixed)
                        setDesign("spans", []);
                }
            }
            Choice {
                parameter: qsTr("Base modulation")
                parameterHelp: qsTr("Sets the modulation for eligible data carriers outside any frequency-span overrides.")
                values: choices.modulations || []
                current: design.base
                onPicked: v => setDesign("base", v)
            }
            CmtsBandEditor {
                visible: mixed
                theme: wizard.theme
                records: design.spans || []
                firstHz: layoutResult.lower_hz
                spacingHz: coordinates.grid.spacing_hz
                modulations: choices.modulations || []
                onChanged: v => setDesign("spans", v)
            }
            Caption {
                text: qsTr("Assignments apply to eligible data carriers. PLC, pilots and exclusions retain their roles.")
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
        readonly property int pilotStroke: 2
        readonly property int plcStroke: 4
        readonly property int protectedStroke: 6
        Note { text: qsTr("Physical carrier allocation"); font.bold: true }
        Canvas {
            id: strip
            Layout.fillWidth: true
            Layout.preferredHeight: chart.expanded ? Math.round(wizard.height / 4) : Math.round(wizard.height * chart.reviewHeightShare)
            property var layout: wizard.layoutResult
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
                    ctx.fillStyle = plc ? theme.txPlc : pilot ? theme.txContinuousPilot : theme.muted;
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
            Label { color: theme.text; text: layoutResult.lower_hz === undefined ? "" : (layoutResult.lower_hz / hzPerMHz) + " MHz" }
            Item { Layout.fillWidth: true }
            Label { color: theme.text; text: layoutResult.upper_hz === undefined ? "" : (layoutResult.upper_hz / hzPerMHz) + " MHz" }
        }
        Flow {
            Layout.fillWidth: true
            spacing: 12
            Repeater {
                model: [
                    {label: qsTr("Data eligible"), swatch: theme.accent},
                    {label: qsTr("PLC"), swatch: theme.txPlc},
                    {label: qsTr("Continuous pilot"), swatch: theme.txContinuousPilot},
                    {label: qsTr("Excluded"), swatch: theme.muted},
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
                        [qsTr("Synthetic profile ID"), design.profile_id],
                        [qsTr("Base modulation"), modulationName(design.base)],
                        [qsTr("Loading"), design.spans?.length ? qsTr("Frequency spans") : qsTr("Uniform")],
                        [qsTr("Override bands"), design.spans?.length ?? 0]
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
