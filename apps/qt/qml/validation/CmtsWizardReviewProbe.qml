/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import "NativeReviewControls.js" as Actions

// Render the live wizard, traverse its seven pages, commit once and reopen the accepted design.
Timer {
    id: probe
    required property var mainWindow
    required property var host
    required property var renderRoot
    required property var theme
    required property string png
    required property string scenario
    readonly property var wizard: mainWindow.cmtsConfiguration
    property string stage: "open"
    readonly property bool nativeFiles: scenario.includes("native")
    property bool diskReopened: false
    property string blankIdentity: ""
    property bool backChecked: false
    property bool profilesChecked: false
    property string originalMac
    property int attempts: 0
    interval: 180
    repeat: true
    running: true
    function verifyFooterInsets() {
        const cancel = Actions.popupItem(wizard, "cmtsCancel");
        const next = Actions.popupItem(wizard, "cmtsNext");
        const origin = cancel.mapToItem(wizard.footer, 0, cancel.height);
        const corner = next.mapToItem(wizard.footer, next.width, next.height);
        const inset = theme.dialogFooterInset;
        if (Math.round(origin.x) !== inset || Math.round(wizard.footer.width - corner.x) !== inset
            || Math.round(wizard.footer.height - corner.y) !== inset || Math.round(wizard.footer.height - origin.y) !== inset)
            throw new Error("Wizard corner actions do not have the standard footer inset");
    }
    function savePage() {
        stage = "capturingPage";
        if (!renderRoot.grabToImage(result => {
            const saved = result.saveToFile(png);
            if (saved)
                console.info("MERLIN_CMTS_WIZARD_PAGE", scenario, png);
            stop();
            Qt.exit(saved ? 0 : 1);
        }))
            throw new Error("Could not capture wizard page");
    }
    function passCheck() {
        Actions.click(Actions.popupItem(wizard, "cmtsCheck"), "Check");
        if (wizard.needsCheck || mainWindow.workbenchErrorPopup.visible)
            throw new Error("Cannot validate " + wizard.steps[wizard.step]);
    }
    function verifyGeometry(firstHz, lastHz, count, bins) {
        const data = Actions.popupItem(wizard, "cmtsLiveGeometry").geometry;
        if (data.lower_hz !== firstHz || data.upper_hz !== lastHz || data.grid?.sample_count !== count || data.fft !== bins)
            throw new Error("Live channel statistics differ from the expected physical grid");
    }
    function checkUnits(name, expectedHz) {
        const field = Actions.popupItem(wizard, name);
        const unit = field.unitEditor;
        const initial = unit.currentIndex;
        for (let i = 0; i < unit.count; ++i) {
            Actions.select(unit, i);
            if (unit.parse(field.current) !== expectedHz)
                throw new Error("Unit change lost physical frequency for " + name);
        }
        Actions.select(unit, initial);
    }
    onTriggered: {
        try {
            if (++attempts > 200)
                throw new Error("wizard timeout at " + stage);
            if (mainWindow.workbenchErrorPopup.visible)
                throw new Error(mainWindow.workbenchErrorPopup.message);
            if (stage === "open") {
                if (!mainWindow.workbench || mainWindow.selectedDirection !== "downstream")
                    return;
                theme.dark = !scenario.includes("light");
                mainWindow.width = theme.dark ? 1600 : 960;
                mainWindow.height = theme.dark ? 900 : 640;
                if (scenario.includes("narrow"))
                    wizard.width = 610;
                Actions.click(Actions.item(mainWindow.runControls, "directionConfigure"), "Configure Workbench");
                stage = "create";
            } else if (stage === "create" && mainWindow.workbench.entryPopup.opened) {
                Actions.click(Actions.popupItem(mainWindow.workbench.entryPopup, "createWorkbenchChoice"), "Create New");
                stage = "launch";
            } else if (stage === "launch" && mainWindow.workbench.configurationPopup.opened) {
                const configuration = mainWindow.workbench.configurationPopup;
                const launch = Actions.popupItem(configuration, "wbCmtsWizard");
                if (scenario.endsWith("-entry")) {
                    stage = "capturingEntry";
                    if (!renderRoot.grabToImage(result => {
                        const saved = result.saveToFile(png);
                        if (saved)
                            console.info("MERLIN_CMTS_WIZARD_ENTRY", png);
                        stop();
                        Qt.exit(saved ? 0 : 1);
                    }))
                        throw new Error("Could not capture Workbench Configuration");
                    return;
                }
                Actions.click(launch, "CMTS Wizard");
                stage = "wizardOpened";
            } else if (stage === "wizardOpened" && wizard.opened) {
                verifyFooterInsets();
                if ((wizard.design.mac_address[0] & 3) !== 2 || wizard.design.origins.mac_address !== "Derived")
                    throw new Error("New wizard did not supply a local unicast MAC");
                originalMac = JSON.stringify(wizard.design.mac_address);
                if (!Actions.popupItem(wizard, "cmtsNext").enabled || Actions.popupItem(wizard, "cmtsCheck").visible)
                    throw new Error("First page must offer Next without Check");
                if (nativeFiles) {
                    Actions.popupItem(wizard, "cmtsNext").forceActiveFocus();
                    console.info("MERLIN_CMTS_PICKER", "keyboard");
                    stage = "keyboard";
                } else
                    stage = "navigate";
            } else if (stage === "keyboard" && wizard.step === 1) {
                stage = "navigate";
            } else if (stage === "navigate") {
                if (!wizard.visible)
                    return;
                const nextButton = Actions.popupItem(wizard, "cmtsNext");
                if (wizard.step === 3 && backChecked) {
                    if (!wizard.needsCheck || nextButton.enabled)
                        throw new Error("Returning to unchecked timing edits lost the required Check");
                    passCheck();
                } else if (wizard.needsCheck || !nextButton.enabled)
                    throw new Error("Unedited page unexpectedly requires Check: " + wizard.step);
                if (wizard.step === 1) {
                    checkUnits("cmtsCarrierZero", wizard.design.zero_hz);
                    checkUnits("cmtsBandwidth", wizard.settings.occupied_bandwidth_hz);
                    checkUnits("cmtsSpacing", Number(wizard.settings.subcarrier_spacing));
                    const spacing = Actions.popupItem(wizard, "cmtsSpacing").editor;
                    const bandwidth = Actions.popupItem(wizard, "cmtsBandwidth").editor;
                    Actions.select(spacing, spacing.find("50"));
                    verifyGeometry(407400000, 597350000, 3800, 4096);
                    Actions.select(bandwidth, bandwidth.find("96"));
                    verifyGeometry(407400000, 501350000, 1880, 4096);
                    const origin = Actions.popupItem(wizard, "cmtsCarrierZero").editor;
                    origin.text = "";
                    origin.textEdited();
                    if (wizard.coordinates.grid || mainWindow.workbenchErrorPopup.visible)
                        throw new Error("Incomplete RF input retained stale geometry or raised a popup");
                    origin.text = "401";
                    origin.textEdited();
                    verifyGeometry(408400000, 502350000, 1880, 4096);
                    origin.text = "400";
                    origin.textEdited();
                    Actions.select(bandwidth, bandwidth.find("192"));
                    if (theme.dark) {
                        Actions.select(spacing, spacing.find("25"));
                        verifyGeometry(407400000, 597375000, 7600, 8192);
                    }
                }
                if (wizard.step === 2) {
                    const reference = Actions.popupItem(wizard, "cmtsPlcReference").editor;
                    Actions.select(reference, 0);
                    const firstHz = wizard.coordinates.first_hz;
                    const groupHz = theme.dark ? 410987500 : 410975000;
                    wizard.setDesign("plc_hz", firstHz);
                    Actions.select(reference, 1);
                    if (wizard.design.plc_hz !== groupHz || wizard.coordinates.first_hz !== firstHz)
                        throw new Error("Changing to the group center moved the PLC");
                    Actions.select(reference, 0);
                    if (wizard.design.plc_hz !== firstHz || wizard.coordinates.center_hz !== groupHz)
                        throw new Error("Changing back moved the PLC");
                    if (!backChecked) {
                        wizard.setDesign("plc_hz", 450000000);
                        if (!wizard.needsCheck || Actions.popupItem(wizard, "cmtsNext").enabled)
                            throw new Error("PLC edit left Next enabled");
                        Actions.click(Actions.popupItem(wizard, "cmtsCheck"), "Check");
                        const warning = wizard.placementPopup;
                        if (wizard.step !== 2 || !warning.visible || warning.nearestHz !== 449800000 ||
                            !warning.diagnostic.includes("First PLC carrier center: 450 MHz") ||
                            !warning.diagnostic.includes("447.2 MHz") || !warning.diagnostic.includes("1 MHz") ||
                            warning.diagnostic.includes("InvalidInput"))
                            throw new Error("Incorrect placement warning: " + warning.diagnostic);
                        if (scenario.endsWith("-warning")) {
                            stage = "pageReady";
                            return;
                        }
                        Actions.click(Actions.popupItem(warning, "cmtsKeepEditing"), "Keep editing");
                        if (wizard.design.plc_hz !== 450000000)
                            throw new Error("Dismissed correction changed the draft");
                        Actions.click(Actions.popupItem(wizard, "cmtsCheck"), "Check");
                        Actions.click(Actions.popupItem(warning, "cmtsUseNearest"), "Use nearest");
                        if (wizard.design.plc_hz !== 449800000 || wizard.step !== 2)
                            throw new Error("Nearest placement was not staged for review");
                    }
                    wizard.setDesign("plc_hz", firstHz);
                    if (!theme.dark)
                        Actions.select(reference, 1);
                }
                if (wizard.step === 3) {
                    const graph = Actions.popupItem(wizard, "cmtsEchoBudget");
                    const delay = Actions.popupItem(wizard, "cmtsLatencyTime");
                    const periods = Actions.popupItem(wizard, "cmtsLatencySymbols");
                    const initialDelay = theme.dark ? "637.5 µs" : "337.5 µs";
                    if (delay.text !== initialDelay || periods.text !== "15 OFDM symbols" || !graph.wizardView)
                        throw new Error("Incorrect matched interleaver latency for the draft");
                    wizard.setSetting("time_interleaver_depth", 1);
                    if (delay.text !== "0 µs" || periods.text !== "0 OFDM symbols")
                        throw new Error("Depth one must have zero matched delay");
                    wizard.setSetting("time_interleaver_depth", 2);
                    if (periods.text !== "1 OFDM symbol")
                        throw new Error("Depth two must delay by one period");
                    wizard.setSetting("cyclic_prefix_samples", 256);
                    if (delay.text !== (theme.dark ? "41.25 µs" : "21.25 µs"))
                        throw new Error("Interleaver latency did not follow the cyclic prefix");
                    wizard.setSetting("cyclic_prefix_samples", 512);
                    wizard.setSetting("time_interleaver_depth", 16);
                    if (graph.timing.window.roll_us !== 0.625 || !graph.timing.window.overlap_label.includes("1.875"))
                        throw new Error("Unexpected default echo budget");
                    wizard.setSetting("roll_off_samples", 64);
                    if (delay.text !== initialDelay || graph.timing.window.roll_us !== 0.3125 || !graph.timing.window.overlap_label.includes("2.188"))
                        throw new Error("Timing charts did not follow the changed draft");
                    wizard.setSetting("roll_off_samples", 128);
                }
                if (wizard.step === wizard.exclusionsStep) {
                    const editor = Actions.popupItem(wizard, "cmtsExclusions");
                    const grid = Actions.popupItem(wizard, "cmtsAllocationCounts");
                    const next = Actions.popupItem(wizard, "cmtsNext");
                    if (Actions.item(editor, "cmtsBandRow0"))
                        throw new Error("Empty exclusion row visible before Add");
                    const baseline = JSON.stringify(wizard.checkedBands);
                    Actions.click(Actions.item(editor, "cmtsAddRecord"), "Add");
                    if (JSON.stringify(wizard.checkedBands) !== baseline || next.enabled)
                        throw new Error("Add replaced the checked graph or left Next enabled");
                    wizard.setDesign("exclusions", [{start_hz: 450000000, end_hz: 425000000}]);
                    Actions.click(Actions.popupItem(wizard, "cmtsCheck"), "Check");
                    if (next.enabled || !mainWindow.workbenchErrorPopup.visible || JSON.stringify(wizard.checkedBands) !== baseline)
                        throw new Error("Failed Check changed the allocation or enabled Next");
                    mainWindow.workbenchErrorPopup.accept();
                    wizard.setDesign("exclusions", [{start_hz: 425000000, end_hz: 450000000}]);
                    if (JSON.stringify(wizard.checkedBands) !== baseline || next.enabled)
                        throw new Error("Unchecked edits replaced the graph");
                    passCheck();
                    const excluded = theme.dark ? 1000 : 500;
                    if (!next.enabled || grid.count("exclusion") !== excluded ||
                        grid.count("data") + grid.count("plc") + grid.count("continuous_pilot") + excluded !== wizard.checkedBands.grid.sample_count)
                        throw new Error("Incorrect checked allocation for 425–450 MHz: " + JSON.stringify(grid.counts));
                    if (scenario.endsWith("-bands")) {
                        const advanced = Actions.popupItem(wizard, "cmtsAdvancedPilots");
                        advanced.checked = true;
                        const individual = Actions.popupItem(wizard, "cmtsIndividualCarriers");
                        if (Actions.item(individual, "cmtsBandRow0"))
                            throw new Error("Individual exclusion controls appeared before Add");
                        Actions.click(Actions.item(individual, "cmtsAddRecord"), "Add");
                        // Extend the checked band by one carrier on the current physical grid.
                        individual.update(0, "start_hz", wizard.design.exclusions[0].end_hz);
                        const row = Actions.item(individual, "cmtsBandRow0");
                        const units = row.unitPicker;
                        if (!units.visible || units.parent !== row || units.currentText !== "MHz")
                            throw new Error("Carrier center and display unit must share one row");
                        const hz = wizard.design.excluded_centers_hz[0];
                        for (const unit of ["Hz", "kHz", "MHz"]) {
                            units.currentIndex = units.find(unit);
                            if (units.parse(units.display(hz)) !== hz || wizard.design.excluded_centers_hz[0] !== hz)
                                throw new Error("Changing display units changed the carrier center");
                        }
                        const density = Actions.popupItem(wizard, "cmtsPilotDensity");
                        const label = Actions.item(density, "parameterHelpLabel");
                        if (!label.ToolTip.text.includes("190 MHz") || density.editor.ToolTip.text !== label.ToolTip.text)
                            throw new Error("Both the density label and value must explain the reference span");
                        passCheck();
                        if (!next.enabled || grid.count("exclusion") !== excluded + 1)
                            throw new Error("Checked allocation must include the individual excluded carrier");
                    } else {
                        const checked = JSON.stringify(wizard.checkedBands);
                        Actions.click(Actions.item(editor, "cmtsAddRecord"), "Add");
                        wizard.setDesign("exclusions", []);
                        if (JSON.stringify(wizard.checkedBands) !== checked || next.enabled)
                            throw new Error("Adding or removing bands replaced the validated red strip");
                    }
                }
                if ((wizard.step === 1 && scenario.endsWith("-channel")) ||
                    (wizard.step === 2 && scenario.endsWith("-plc")) ||
                    (wizard.step === 3 && scenario.endsWith("-timing")) ||
                    (wizard.step === 4 && scenario.endsWith("-bands"))) {
                    stage = "pageReady";
                    return;
                }
                if (wizard.step === 3 && !backChecked) {
                    backChecked = true;
                    Actions.click(Actions.popupItem(wizard, "cmtsBack"), "Back");
                    if (wizard.step !== 2)
                        throw new Error("Back lost the PLC page");
                    return;
                }
                if (wizard.step === 5 && !profilesChecked) {
                    const assignment = Actions.popupItem(wizard, "cmtsAssignment").editor;
                    const before = JSON.stringify(wizard.design);
                    Actions.select(assignment, assignment.find("Skip modulation"));
                    const pair = wizard.skipDialog;
                    if (!pair.visible)
                        throw new Error("Skip modulation did not open its editor");
                    pair.reject();
                    if (JSON.stringify(wizard.design) !== before || assignment.currentText !== "Uniform")
                        throw new Error("Cancelling Skip changed the assignment");
                    Actions.select(assignment, assignment.find("Skip modulation"));
                    const main = Actions.popupItem(pair, "cmtsMainModulation").editor;
                    const skip = Actions.popupItem(pair, "cmtsSkipModulation").editor;
                    Actions.select(main, main.find("Qam64"));
                    Actions.select(skip, skip.find("Qam1024"));
                    if (scenario.endsWith("-skip")) {
                        stage = "pageReady";
                        return;
                    }
                    Actions.click(Actions.popupItem(pair, "cmtsApplySkip"), "Apply");
                    if (wizard.design.spans[0].modulation !== "Qam64" ||
                        wizard.design.spans[0].skip_modulation !== "Qam1024" || !wizard.checkPage())
                        throw new Error("Applied Skip pair failed native transmitter validation");
                    Actions.select(assignment, assignment.find("Uniform"));
                    if (Actions.popupItem(wizard, "cmtsProfileSpans").visible)
                        throw new Error("Uniform loading unexpectedly offers frequency spans");
                    const picker = Actions.popupItem(wizard, "cmtsProfilePicker");
                    const add = Actions.popupItem(wizard, "cmtsAddProfile");
                    for (let id = 1; id < 8; ++id) {
                        Actions.click(add, "Add profile");
                        if (wizard.design.profile_id !== id)
                            throw new Error("Incorrect new profile ID");
                        wizard.setDesign("base", "Qam64");
                    }
                    if (add.enabled || picker.count !== 8)
                        throw new Error("Wizard catalog limit is incorrect");
                    Actions.click(Actions.popupItem(wizard, "cmtsRemoveProfile"), "Remove profile");
                    if (picker.count !== 7 || !add.enabled)
                        throw new Error("Remove profile did not free a catalog slot");
                    Actions.click(add, "Add profile");
                    const original = picker.find("Profile 0");
                    Actions.select(picker, original);
                    if (wizard.design.base !== "Qam256" || wizard.design.other_profiles.length !== 7)
                        throw new Error("Selecting a profile lost its own loading");
                    profilesChecked = true;
                }
                if (wizard.step === 5 && theme.dark) {
                    Actions.select(Actions.popupItem(wizard, "cmtsAssignment").editor, 1);
                    if (!Actions.popupItem(wizard, "cmtsProfileSpans").visible)
                        throw new Error("Frequency span editing is unavailable");
                    wizard.setDesign("spans", [
                        {
                            label: "Upper data band",
                            modulation: "Qam1024",
                            band: {
                                start_hz: 490000000,
                                end_hz: 520000000
                            }
                        }
                    ]);
                    if (nativeFiles) {
                        const span = Actions.popupItem(wizard, "cmtsSpanModulation");
                        Actions.select(span, span.find("Skip modulation"));
                        const pair = wizard.skipDialog;
                        const second = Actions.popupItem(pair, "cmtsSkipModulation").editor;
                        Actions.select(second, second.find("Qam64"));
                        Actions.click(Actions.popupItem(pair, "cmtsApplySkip"), "Apply");
                    }
                }
                if (wizard.step === 5 && scenario.endsWith("-profile")) {
                    stage = "profileReady";
                    return;
                }
                if (wizard.step < 6) {
                    if (wizard.needsCheck)
                        passCheck();
                    Actions.click(Actions.popupItem(wizard, "cmtsNext"), "Next");
                    return;
                }
                if (Actions.popupItem(wizard, "cmtsExport").text !== "Export PNM")
                    throw new Error("Incorrect review export action label");
                const groups = Actions.popupItem(wizard, "cmtsReviewGroups");
                if (groups.columns !== (groups.width >= 2 * groups.minimumGroupWidth + groups.columnSpacing ? 2 : 1))
                    throw new Error("Review groups overlap at this width");
                Actions.click(Actions.popupItem(wizard, "cmtsShowDetails"), "Details");
                stage = "details";
            } else if (stage === "details" && wizard.detailPopup.opened) {
                if (scenario.endsWith("-details")) {
                    savePage();
                    return;
                }
                wizard.detailPopup.reject();
                stage = "capture";
            } else if (stage === "profileReady") {
                const totals = Actions.popupItem(wizard, "cmtsBandwidthSummary");
                if (totals.rows[2][1] === "—")
                    return;
                savePage();
            } else if (stage === "pageReady") {
                if (wizard.step === 3) {
                    const grid = Actions.popupItem(wizard, "cmtsTimingColumns");
                    const editors = Actions.popupItem(wizard, "cmtsTimingSettings");
                    const metrics = Actions.popupItem(wizard, "cmtsInterleaverLatency");
                    const charts = Actions.popupItem(wizard, "cmtsEchoBudget");
                    const narrow = scenario.includes("narrow");
                    if (grid.columns !== (narrow ? 1 : 2) || Math.abs(metrics.width - editors.width) > 1
                        || (!narrow && metrics.x < editors.x + editors.width)
                        || (narrow && metrics.y < editors.y + editors.height)
                        || charts.width < grid.width - 1 || charts.y < grid.y + grid.height)
                        throw new Error("Timing settings, calculated values or full-width plots are misplaced");
                }
                savePage();
            } else if (stage === "capture") {
                verifyFooterInsets();
                stage = "capturing";
                if (!renderRoot.grabToImage(result => {
                    if (!result.saveToFile(png)) {
                        console.error("Could not save wizard PNG");
                        Qt.exit(1);
                        return;
                    }
                    stage = nativeFiles ? "cancelExport" : "apply";
                }))
                    throw new Error("Could not grab wizard");
            } else if (stage === "cancelExport" || stage === "saveExport") {
                const cancelling = stage === "cancelExport";
                stage = cancelling ? "saveExport" : "apply";
                console.info("MERLIN_CMTS_PICKER", cancelling ? "cancel" : "export");
                Actions.click(Actions.popupItem(wizard, "cmtsExport"), "Export PNM");
            } else if (stage === "apply") {
                Actions.click(Actions.popupItem(wizard, "cmtsNext"), "Apply");
                stage = nativeFiles ? "saveWorkbench" : "reopen";
            } else if (stage === "saveWorkbench" && !wizard.visible) {
                console.info("MERLIN_CMTS_PICKER", "save");
                if (!mainWindow.routeFile("save", true))
                    throw new Error("Save As rejected");
                stage = "saved";
            } else if (stage === "saved" && mainWindow.workbench.fileMessage.startsWith("Saved ")) {
                if (!mainWindow.workbench.newProject())
                    throw new Error("Reset after Save failed");
                stage = "blank";
            } else if (stage === "blank") {
                wizard.begin();
                if (wizard.initial.editing)
                    throw new Error("New project retained the design");
                wizard.reject();
                host.poll();
                blankIdentity = String(host.presentation.downstreamIdentity);
                console.info("MERLIN_CMTS_PICKER", "open");
                if (!mainWindow.routeFile("open", false))
                    throw new Error("File Open rejected");
                stage = "loaded";
            } else if (stage === "loaded" && !mainWindow.workbench.loadingProject
                       && String(host.presentation.downstreamIdentity) !== blankIdentity) {
                diskReopened = true;
                stage = "reopen";
            } else if (stage === "reopen") {
                if (wizard.visible)
                    return;
                wizard.begin();
                if ((nativeFiles && !diskReopened) || !wizard.initial.editing || (wizard.design.base !== "Qam256" || wizard.design.other_profiles?.length !== 7))
                    throw new Error("accepted multi-profile recipe missing");
                if (JSON.stringify(wizard.design.mac_address) !== originalMac)
                    throw new Error("Applying or reopening the Workbench regenerated the MAC");
                wizard.reject();
                if (scenario.endsWith("-run-selection") || scenario.endsWith("-run-settings")) {
                    stage = "runConfiguration";
                    mainWindow.workbench.configureProject();
                    return;
                }
                console.info("MERLIN_CMTS_WIZARD_REVIEW", scenario, png);
                stop();
                Qt.exit(0);
            } else if (stage === "runConfiguration" && mainWindow.workbench.configurationPopup.opened) {
                const config = mainWindow.workbench.configurationPopup;
                if (config.profileIds.length !== 8)
                    throw new Error("The accepted channel must offer all eight profiles for execution");
                if (scenario.endsWith("-run-selection")) {
                    const tab = Actions.popupItem(config, "wbProfilesTab");
                    tab.TabBar.tabBar.currentIndex = tab.TabBar.index;
                }
                stage = "pageReady";
            }
        } catch (error) {
            console.error("CMTS wizard probe", stage, error);
            Qt.exit(1);
        }
    }
}
