// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
import QtQuick
import QtQuick.Controls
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
    readonly property bool fm: scenario.includes("-fm-")
    readonly property bool narrow: scenario.includes("25")
    readonly property var workspace: host.upstreamView?.configurationWorkspace
    readonly property var wizard: workspace?.cmtsConfiguration
    readonly property var controls: mainWindow.runControls
    property string stage: "begin"
    property int ticks: 0
    property int originalFrames: 0
    property int originalRoll: 0
    property var sourceRoll
    readonly property var timingPage: wizard ? Actions.popupItem(wizard,"wizardSymbolTiming") : null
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
                shot("channel", fm ? "requestClosest" : "alternate")
            } else if (stage === "requestClosest") {
                const lock = Actions.popupItem(wizard,"wizardWidthLock")
                lock.checked = true
                lock.toggled()
                wizard.setField(wizard.recipe.channel,"lower_frequency_hz",80000000)
                wizard.editWidth(95000000)
                click("wizardCheck"); next("offerClosest")
            } else if (stage === "offerClosest" && wizard.diagnostic.opened) {
                require(wizard.diagnostic.message.includes("174.8 MHz"),"Missing closest upper bound")
                shot("closest-settings","useClosest")
            } else if (stage === "useClosest") {
                Actions.click(wizard.diagnostic.standardButton(Dialog.Ok),"Use closest settings")
                next("checkedClosest")
            } else if (stage === "checkedClosest" && !wizard.pending) {
                require(!wizard.dirty && wizard.lockedWidthHz === 94800000 &&
                        wizard.checked.bandwidth_hz === 94800000 && wizard.recipe.channel.lower_frequency_hz === 80000000 &&
                        wizard.recipe.channel.upper_frequency_hz === 174800000,"Closest channel did not pass native admission")
                wizard.setField(wizard.recipe.channel,"lower_frequency_hz",narrow ? 5025000 : 5050000)
                const lock = Actions.popupItem(wizard,"wizardWidthLock")
                lock.checked = false
                lock.toggled()
                next("enableFm")
            } else if (stage === "enableFm") {
                const toggle = Actions.popupItem(wizard,"wizardFmToggle")
                toggle.checked = true
                toggle.toggled()
                const guard = Actions.popupItem(wizard,"wizardFmGuard")
                guard.text = "100"
                guard.textEdited()
                require(wizard.fmPreview?.plan?.remaining_minislots === 207,"Invalid FM preview " + JSON.stringify(wizard.fmPreview))
                click("wizardCheck"); next("checkedFm")
            } else if (stage === "checkedFm" && !wizard.pending) {
                require(!wizard.dirty && wizard.checked.bandwidth_hz === 82800000,"FM edge admission failed")
                shot("fm","lockWidth")
            } else if (stage === "lockWidth") {
                const lock = Actions.popupItem(wizard,"wizardWidthLock")
                lock.checked = true
                lock.toggled()
                require(wizard.lockedWidthHz === 94800000,"Lock captured the trimmed span")
                shot("bandwidth-lock","moveUpper")
            } else if (stage === "moveUpper") {
                const upper = Actions.popupItem(wizard,"upper_frequency_hz")
                upper.text = narrow ? "110.225" : "110.25"
                upper.textEdited()
                require(wizard.recipe.channel.lower_frequency_hz === (narrow ? 15425000 : 15450000),"Lower center did not follow")
                click("wizardCheck"); next("moveLower")
            } else if (stage === "moveLower" && !wizard.pending) {
                require(!wizard.dirty && wizard.checked.bandwidth_hz === 94800000,"Interior FM exclusion changed span")
                const lower = Actions.popupItem(wizard,"lower_frequency_hz")
                lower.text = narrow ? "5.025" : "5.05"
                lower.textEdited()
                require(wizard.recipe.channel.upper_frequency_hz === (narrow ? 99825000 : 99850000),"Upper bound did not follow")
                wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[{lower_frequency_hz:null,upper_frequency_hz:null}])
                require(wizard.fmPreview?.plan?.remaining_minislots === 207,"Blank unused row broke preview")
                click("wizardCheck"); next("checkedLock")
            } else if (stage === "checkedLock" && !wizard.pending) {
                require(!wizard.dirty && wizard.checked.bandwidth_hz === 82800000,"FM edge admission after move failed")
                require(!JSON.parse(wizard.checkedSource).channel.unused_bands,"Blank unused row submitted")
                const lock = Actions.popupItem(wizard,"wizardWidthLock")
                lock.checked = false
                lock.toggled()
                next("alternate")
            } else if (stage === "alternate") {
                wizard.planRegion("low_split",wizard.recipe.channel.subcarrier_spacing_khz,true)
                click("wizardCheck"); next("checkedLow")
            } else if (stage === "checkedLow" && !wizard.pending) {
                require(wizard.checked.bandwidth_hz === 36800000,"Low-Split extent")
                if (fm) require(!wizard.fmPreview.plan,"Low-Split retained an FM exclusion")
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
                require(wizard.checked.bandwidth_hz===(fm ? 82800000 : 94800000),"High-Split extent")
                const lower = wizard.recipe.channel.lower_frequency_hz
                // Endpoints on whole physical minislots keep the selected channel extent intact.
                const firstHole = lower + 20000000
                const secondHole = lower + 40000000
                wizard.replaceRecords(wizard.recipe.channel,"excluded_bands",[{lower_frequency_hz:firstHole,upper_frequency_hz:firstHole+4000000}])
                wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[{lower_frequency_hz:secondHole,upper_frequency_hz:secondHole+4000000}])
                click("wizardCheck"); next("checkedHoles")
            } else if (stage === "checkedHoles" && !wizard.pending) {
                require(wizard.checked.bandwidth_hz===(fm ? 82800000 : 94800000) && !wizard.dirty,"Internal holes changed the channel extent")
                click("wizardNext"); next("timing")
            } else if (stage === "timing" && timingPage?.timing) {
                originalRoll = wizard.checked.rolloff
                sourceRoll = wizard.recipe.channel.rolloff_samples
                require(timingPage.timing.guard_samples === wizard.checked.prefix - originalRoll,"Wrong guard")
                require(timingPage.timing.fft_samples === (narrow ? 4096 : 2048),"Wrong upstream FFT")
                require(timingPage.timing.window.detail.points.length > 0,"Missing overlap detail")
                require(!timingPage.report.draft && !wizard.dirty,"Preview changed the draft")
                for (let i = 0; i < 4; ++i) {
                    const metric = Actions.popupItem(wizard,"wizardTimingMetric" + i)
                    require(metric.visible && metric.contentWidth <= metric.width + 1,"Clipped timing value")
                }
                shot("timing","velocity")
            } else if (stage === "velocity") {
                const editor = Actions.popupItem(wizard,"wizardTimingVelocity")
                require(editor.enabled && editor.text === "0.82","Missing velocity factor")
                editor.text = ""
                editor.textEdited()
                next("unknownVelocity")
            } else if (stage === "unknownVelocity") {
                require(timingPage.timing.reflector_ft === null && !wizard.dirty,"Unknown velocity changed timing")
                const editor = Actions.popupItem(wizard,"wizardTimingVelocity")
                editor.text = "0.82"
                editor.textEdited()
                const roll = Actions.popupItem(wizard,"wizardChoice_rolloff_samples")
                Actions.select(roll,roll.model.indexOf(0))
                next("rectangular")
            } else if (stage === "rectangular") {
                require(timingPage.report.draft && timingPage.timing.guard_samples === wizard.checked.prefix &&
                    timingPage.timing.window.detail.points.every(p => p.sum === null),"Rectangular preview failed")
                shot("rectangular","rejectRoll")
            } else if (stage === "rejectRoll") {
                wizard.setField(wizard.recipe.channel,"rolloff_samples",wizard.checked.prefix)
                next("invalidRoll")
            } else if (stage === "invalidRoll") {
                require(timingPage.report.error && !timingPage.report.draft &&
                    timingPage.timing.roll_samples === originalRoll, "Invalid edit lost checked waveform")
                wizard.replaceRecords(wizard.recipe.channel,"rolloff_samples",sourceRoll)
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
                shot("recovered","openProfiles")
            } else if (stage === "openProfiles") {
                generation = String(us.generation)
                require(host.upstreamView.openConfigurationWorkspace("profiles"),"Profile inspection refused")
                next("editScheduled")
            } else if (stage === "editScheduled" && workspace.canEdit) {
                require(workspace.viewed === 13, "Expected scheduled profile after reopen")
                Actions.click(Actions.popupItem(workspace,"ofcfgEditSection"),"Edit scheduled IUC")
                next("cancelEdit")
            } else if (stage === "cancelEdit" && wizard.opened && !wizard.pending) {
                require(wizard.page === 3 && wizard.checked?.viewed_iuc === 13 &&
                        Actions.popupItem(wizard,"wizardProfileIuc").currentText === "IUC 13","Wrong inspected IUC")
                const modulation = Actions.popupItem(wizard,"wizardChoice_default_modulation")
                Actions.select(modulation,modulation.model.indexOf("16qam"))
                require(wizard.dirty && !Actions.popupItem(wizard,"wizardReview").enabled,"Unchecked edit can advance")
                click("wizardCancel")
                next("inspectOther")
            } else if (stage === "inspectOther" && workspace.canEdit) {
                require(String(us.generation) === generation && !us.project.dirty, "Cancel changed the project")
                const choice = Actions.popupItem(workspace,"ofcfgProfileIuc")
                Actions.select(choice,choice.model.indexOf(5))
                next("viewOther")
            } else if (stage === "viewOther" && workspace.canEdit && workspace.viewed === 5) {
                shot("edit-tab","editOther")
            } else if (stage === "editOther") {
                Actions.click(Actions.popupItem(workspace,"ofcfgEditSection"),"Edit IUC / QAM")
                next("editRange")
            } else if (stage === "editRange" && wizard.opened && !wizard.pending) {
                require(wizard.page === 3 && wizard.checked?.viewed_iuc === 5, "Wrong unscheduled IUC")
                const profile = wizard.recipe.iuc_profiles[wizard.profileIndex]
                const modulation = Actions.popupItem(wizard,"wizardChoice_default_modulation")
                Actions.select(modulation,modulation.model.indexOf("256qam"))
                const row = profile.frequency_overrides[0]
                const width = wizard.checked.profile.spacing_hz * wizard.checked.profile.carriers_per_minislot
                wizard.replaceRecords(profile,"frequency_overrides",[Object.assign({},row,{
                    upper_frequency_hz:row.lower_frequency_hz+2*width,modulation:"16qam"})])
                click("wizardCheck")
                next("checkedRange")
            } else if (stage === "checkedRange" && !wizard.pending) {
                require(!wizard.dirty && wizard.checked.selected_iuc === 13,"Profile edit changed schedule")
                shot("edit-profile","reviewRange")
            } else if (stage === "reviewRange") {
                click("wizardReview")
                next("applyRange")
            } else if (stage === "applyRange" && !wizard.pending) {
                require(wizard.page === 6 && wizard.checked.viewed_iuc === 13, "Missing scheduled review")
                click("wizardNext")
                next("updated")
            } else if (stage === "updated" && workspace.canEdit && String(us.generation) !== generation) {
                require(us.transmit_iuc.selected === 13 && us.project.dirty,"Profile edit was not applied")
                Actions.click(Actions.popupItem(workspace,"ofcfgEditSection"),"Reopen edited recipe")
                next("verifyRange")
            } else if (stage === "verifyRange" && wizard.opened && !wizard.pending) {
                const profiles = wizard.recipe.iuc_profiles
                const edited = profiles.find(row => row.iuc === 5)
                const range = edited.frequency_overrides[0]
                const width = wizard.checked.profile.spacing_hz * wizard.checked.profile.carriers_per_minislot
                require(edited.default_modulation === "256qam" && range.modulation === "16qam" &&
                        range.upper_frequency_hz - range.lower_frequency_hz === 2 * width, "Edited QAM range lost")
                require(profiles.find(row => row.iuc === 13).default_modulation === "qpsk" &&
                        wizard.recipe.simulation.selected_iuc === 13, "Cancelled edit or inspection changed IUC 13")
                click("wizardCancel")
                next("done")
            } else if (stage === "done") {
                Qt.exit(0)
            }
        } catch(error) { console.error("Wizard review failed",stage,error); Qt.exit(1) }
    }
}
