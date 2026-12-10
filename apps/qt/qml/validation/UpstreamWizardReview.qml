// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
import QtQuick
import "NativeReviewControls.js" as Actions

Timer {
    id: probe
    required property var host
    required property var mainWindow
    required property var renderRoot
    required property var theme
    required property string png
    required property string scenario
    readonly property bool reopen: scenario.includes("reopen")
    readonly property bool narrow: scenario.includes("25")
    readonly property var workspace: host.upstreamView?.configurationWorkspace
    readonly property var wizard: workspace?.cmtsConfiguration
    readonly property var controls: mainWindow.runControls
    property string stage: "begin"
    property int ticks: 0
    property int originalFrames: 0
    property string generation: ""
    interval: 150
    repeat: true
    running: true
    function next(name) { stage = name; ticks = 0; console.info("MERLIN_WIZARD_STAGE",name) }
    function click(name) { Actions.click(Actions.popupItem(wizard,name),name) }
    function require(ok, message) { if (!ok) throw new Error(message) }
    function shot(label, after) {
        next("capture")
        require(renderRoot.grabToImage(result => {
            if (!result.saveToFile(["review","recovered"].includes(label) ? png : png.replace(/\.png$/, "-" + label + ".png"))) Qt.exit(1)
            else next(after)
        }), "Cannot capture native wizard")
    }
    onTriggered: {
        try {
            require(++ticks < 1200, "Timeout " + stage)
            if (!mainWindow.workbench) return
            host.poll()
            if (mainWindow.workbenchErrorPopup.visible) throw new Error(mainWindow.workbenchErrorPopup.message)
            const us = host.upstreamState
            if (stage === "begin") {
                theme.dark = !narrow
                mainWindow.width = narrow ? mainWindow.minimumWidth : 1600
                mainWindow.height = narrow ? mainWindow.minimumHeight : 900
                host.selectDirection("upstream")
                if (reopen) {
                    console.info("MERLIN_WIZARD_PICKER","open")
                    require(mainWindow.routeFile("open",false), "Open refused")
                    next("restored")
                } else next("workspace")
            } else if (stage === "workspace" && host.upstreamView) {
                require(host.upstreamView.openConfigurationWorkspace("overview"),"Configuration refused")
                next("open")
            } else if (stage === "open" && workspace.opened && workspace.idle) {
                require(wizard.openChecked(), "Wizard refused"); next("source")
            } else if (stage === "source" && wizard.opened) {
                require(!wizard.readOnlyReason,wizard.readOnlyReason)
                Actions.select(wizard.sourceChoice,wizard.sourceChoice.count-1)
                generation = String(us.generation)
                shot("region","enterChannel")
            } else if (stage === "enterChannel") {
                click("wizardNext"); next("channel")
            } else if (stage === "channel" && wizard.page === 1 && !wizard.pending) {
                if (narrow && wizard.recipe.channel.subcarrier_spacing_khz !== 25) {
                    const spacing = Actions.popupItem(wizard,"wizardSpacing")
                    Actions.select(spacing,spacing.model.indexOf(25))
                    click("wizardCheck")
                    return
                }
                require(wizard.checked.profile.spacing_hz === (narrow ? 25000 : 50000),"Wrong channel spacing")
                shot("channel","alternate")
            } else if (stage === "alternate") {
                wizard.planRegion("low_split",wizard.recipe.channel.subcarrier_spacing_khz,true)
                click("wizardCheck"); next("checkedLow")
            } else if (stage === "checkedLow" && !wizard.pending) {
                require(wizard.checked.bandwidth_hz === 36800000,"Low-Split extent")
                shot("low-split","invalidGeometry")
            } else if (stage === "invalidGeometry") {
                wizard.setField(wizard.recipe.channel,"upper_frequency_hz",100000000)
                click("wizardCheck"); next("invalidPlacement")
            } else if (stage === "invalidPlacement" && wizard.diagnostic.visible) {
                shot("invalid-channel","fixChannel")
            } else if (stage === "fixChannel") {
                wizard.diagnostic.close()
                wizard.planRegion("high_split",wizard.recipe.channel.subcarrier_spacing_khz,true)
                click("wizardCheck"); next("restoreChannel")
            } else if (stage === "restoreChannel" && !wizard.pending) {
                require(wizard.checked.bandwidth_hz===94800000,"High-Split extent")
                const lower = wizard.recipe.channel.lower_frequency_hz
                // Endpoints on whole physical minislots keep the selected channel extent intact.
                const firstHole = lower + 20000000
                const secondHole = lower + 40000000
                wizard.replaceRecords(wizard.recipe.channel,"excluded_bands",[{lower_frequency_hz:firstHole,upper_frequency_hz:firstHole+4000000}])
                wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[{lower_frequency_hz:secondHole,upper_frequency_hz:secondHole+4000000}])
                click("wizardCheck"); next("checkedHoles")
            } else if (stage === "checkedHoles" && !wizard.pending) {
                require(wizard.checked.bandwidth_hz===94800000 && !wizard.dirty,"Internal holes changed the channel extent")
                click("wizardNext"); next("timing")
            } else if (stage === "timing") {
                originalFrames = wizard.checked.symbols
                wizard.setField(wizard.recipe.channel,"symbols_per_frame",0)
                require(!Actions.popupItem(wizard,"wizardNext").enabled,"Invalid draft allowed Next")
                click("wizardCheck"); next("invalid")
            } else if (stage === "invalid" && wizard.diagnostic.visible) {
                wizard.diagnostic.close()
                require(wizard.checked.symbols === originalFrames && generation === String(us.generation),"Invalid draft replaced prepared or active state")
                wizard.setField(wizard.recipe.channel,"symbols_per_frame",originalFrames)
                click("wizardCheck"); next("valid")
            } else if (stage === "valid" && !wizard.pending) {
                click("wizardNext"); next("profiles")
            } else if (stage === "profiles") {
                require(wizard.page===3 && wizard.recipe.iuc_profiles.length>1,"Missing advertised IUC")
                shot("profile","mixed")
            } else if (stage === "mixed") {
                const profile = wizard.recipe.iuc_profiles[0]
                const first = wizard.checked.profile.active_centers_hz[0]
                const width = wizard.checked.profile.spacing_hz * wizard.checked.profile.carriers_per_minislot
                wizard.replaceRecords(profile,"frequency_overrides",[{lower_frequency_hz:first,
                    upper_frequency_hz:first+width,modulation:"64qam",pilot_pattern:profile.default_pilot_pattern}])
                click("wizardCheck"); next("mixedChecked")
            } else if (stage === "mixedChecked" && !wizard.pending) {
                require(!wizard.dirty && wizard.checked.pilot_detail,"No checked pilot view")
                shot("mixed-profile","toGrants")
            } else if (stage === "toGrants") {
                click("wizardNext"); next("select")
            } else if (stage === "select") {
                wizard.setField(wizard.recipe.simulation,"grants",2)
                wizard.setField(wizard.recipe.simulation,"assigned_iucs",[5,13])
                wizard.setField(wizard.recipe.simulation,"selected_iuc",13)
                click("wizardCheck"); next("grants")
            } else if (stage === "grants" && !wizard.pending) {
                require(wizard.checked.selected_iuc===13,"Grant selection lost")
                require(Number(wizard.checked.schedule.plan.grants)===2,"Grant count")
                require(Actions.popupItem(wizard,"wizardChoice_selected_iuc").currentText === "13","Displayed transmitting IUC")
                require(Actions.popupItem(wizard,"wizardAssigned_13").checked,"Displayed IUC assignment")
                shot("grants","allocation")
            } else if (stage === "allocation") {
                click("wizardNext"); wizard.plot=2; next("pilot")
            } else if (stage === "pilot" && wizard.checked?.pilot_detail && !wizard.pending) {
                shot("pilots","review")
            } else if (stage === "review") {
                click("wizardNext"); next("checkedReview")
            } else if (stage === "checkedReview" && !wizard.pending) {
                require(wizard.page === 6,"Review unavailable")
                shot("review","details")
            } else if (stage === "details" && !narrow) {
                mainWindow.width = 1280; mainWindow.height = 720
                next("mediumReview")
            } else if (stage === "mediumReview") {
                shot("1280-review","showDetails")
            } else if (stage === "details" || stage === "showDetails") {
                click("wizardDetails"); next("openedDetails")
            } else if (stage === "openedDetails") {
                shot("details","closeDetails")
            } else if (stage === "closeDetails") {
                wizard.reviewPage.closeDetails()
                next("apply")
            } else if (stage === "apply") {
                click("wizardNext"); next("save")
            } else if (stage === "save" && !wizard.visible && us.can_start && !us.preparing) {
                require(us.transmit_iuc.selected === 13 && String(us.generation) !== generation,"Apply failed")
                workspace.close()
                console.info("MERLIN_WIZARD_PICKER","save")
                require(mainWindow.routeFile("save",true),"Save refused"); next("saved")
            } else if (stage === "saved" && !us.preparing && !us.project.dirty && ticks>4) {
                Qt.exit(0)
            } else if (stage === "restored" && us.can_start && controls.canStart && controls.contextCurrent && Actions.item(controls,"directionStart")?.enabled && !us.preparing) {
                require(us.transmit_iuc.selected===13,"Reopened project lost IUC")
                Actions.click(Actions.item(controls,"directionStart"),"Start"); next("run")
            } else if (stage === "run" && !us.busy && us.has_result) {
                require(us.result.reference_recovered && us.result.bits_tested > 0 && us.result.bit_errors===0, "Receiver failed independent comparison")
                console.info("MERLIN_WIZARD_RESULT",JSON.stringify(us.result))
                shot("recovered","done")
            } else if (stage === "done") {
                Qt.exit(0)
            }
        } catch(error) { console.error("Wizard review failed",stage,error); Qt.exit(1) }
    }
}
