/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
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
                if (wizard.step === 1) {
                    checkUnits("cmtsCarrierZero", wizard.design.zero_hz);
                    checkUnits("cmtsBandwidth", wizard.settings.occupied_bandwidth_hz);
                    checkUnits("cmtsSpacing", Number(wizard.settings.subcarrier_spacing));
                }
                if (wizard.step === 1 && !theme.dark)
                    wizard.setSetting("subcarrier_spacing", "50000");
                if (wizard.step === 2 && !theme.dark) {
                    wizard.setDesign("plc_reference", "group_center");
                    wizard.setDesign("plc_hz", wizard.coordinates.center_hz);
                }
                if (wizard.step === 3) {
                    const graph = Actions.popupItem(wizard, "cmtsEchoBudget");
                    if (graph.timing.window.roll_us !== 0.625 || !graph.timing.window.overlap_label.includes("1.875"))
                        throw new Error("Unexpected default echo budget");
                    wizard.setSetting("roll_off_samples", 64);
                    if (graph.timing.window.roll_us !== 0.3125 || !graph.timing.window.overlap_label.includes("2.188"))
                        throw new Error("Timing charts did not follow the changed draft");
                    wizard.setSetting("roll_off_samples", 128);
                }
                if ((wizard.step === 1 && scenario.endsWith("-channel")) ||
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
                if (wizard.step === 5 && theme.dark) {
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
                }
                if (wizard.step < 6) {
                    Actions.click(Actions.popupItem(wizard, "cmtsNext"), "Next");
                    return;
                }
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
            } else if (stage === "pageReady") {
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
                Actions.click(Actions.popupItem(wizard, "cmtsExport"), "Export draft");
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
                if ((nativeFiles && !diskReopened) || !wizard.initial.editing || wizard.design.base !== "Qam256")
                    throw new Error("accepted recipe missing");
                wizard.reject();
                console.info("MERLIN_CMTS_WIZARD_REVIEW", scenario, png);
                stop();
                Qt.exit(0);
            }
        } catch (error) {
            console.error("CMTS wizard probe", stage, error);
            Qt.exit(1);
        }
    }
}
