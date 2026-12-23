// Copyright 2026 MERLIN contributors
// SPDX-License-Identifier: GPL-3.0-only
import QtQuick
import QtQuick.Controls
import QtTest
import "fixtures"
import "../qml/shared/theme"
import "../qml/upstream"

Pane {
    id: app
    width: 960
    height: 680
    visible: true
    PresentationBudget { id: budget; maximumBytes: 1000000; maximumEntries: 10000; maximumViews: 96; maximumOpen: 12 }
    Theme { id: colors; presentationBackendFactory: budget.createAdapter }
    ThemePalette { targetControl: app.Window.window; theme: colors }
    ThemePalette { targetControl: app; theme: colors }
    ThemePalette { targetControl: wizard; theme: colors }
    QtObject {
        id: fake
        property int applications: 0
        property bool reject: false
        readonly property var upstreamBackend: fake
        function poll() {}
        function cmts_wizard(raw) {
            const request = JSON.parse(raw)
            if (request.action === "open") return JSON.stringify({identity:"fixture",
                regions:[{id:"high_split",edges:[5000000,204000000],channels:[
                    {spacing:50,centers:[5050000,99850000],minislot_hz:400000,width_limits:[10000000,95000000]},
                    {spacing:25,centers:[5025000,99825000],minislot_hz:400000,width_limits:[6400000,95000000]}]}],template:JSON.stringify({
                channel:{},iuc_profiles:[{iuc:13}],simulation:{selected_iuc:13}})})
            if (request.action === "symbol_timing") {
                const input = request.selection
                if (input.rolloff >= input.prefix) return '{"error":"Roll-off must be shorter than the cyclic prefix."}'
                return JSON.stringify({window:{detail:{points:[]},overview:{points:[]},prefix_us:1.875,roll_us:input.rolloff ? 0.625 : 0,
                        fft_us:20,symbol_us:21.875},guard_us:input.rolloff ? 1.25 : 1.875,guard_samples:input.rolloff ? 128 : 192,
                    prefix_samples:192,roll_samples:input.rolloff,fft_samples:2048,symbol_samples:2240,
                    extra_path_ft:input.velocity_factor ? 1008.16 : null,reflector_ft:input.velocity_factor ? 504.08 : null})
            }
            if (request.action === "plan_fm") {
                const channel = JSON.parse(request.recipe)
                if (channel.upper_frequency_hz <= 85000000) return '{"plan":null}'
                if (channel.unused_bands?.length) return '{"error":"Conflict with unused band"}'
                return JSON.stringify({plan:{centers_hz:[87850000,99850000],edges_hz:[87825000,99825000],
                    requested_hz:[88000000-request.selection,108000000+request.selection],
                    excluded_carriers:240,remaining_minislots:207}})
            }
            if (request.action === "check") return '{"pending":true}'
            if (request.action === "poll") return reject ? '{"error":"Invalid frame length"}' :
                '{"profile":{"spacing_hz":25000,"fft_bins":0,"assigned_iucs":[13],"advertised_iucs":[13]},"bandwidth_hz":24000000,"performance":{"frame_symbol_limits":[6,18]},"symbols":6,"selected_iuc":13,"viewed_iuc":13}'
            if (request.action === "apply") applications++
            return '{}'
        }
    }
    UpstreamCmtsWizard { id: wizard; theme: colors; host: fake }
    TestCase {
        name: "UpstreamCmtsNavigation"
        when: windowShown
        function action(name) { return findChild(wizard.footer, name) }
        function test_checked_throughput_grid() {
            verify(wizard.openChecked())
            tryCompare(wizard, "opened", true)
            wizard.page = 6
            const grid = findChild(wizard.reviewPage, "estimatedThroughputGrid")
            verify(grid && grid.visible)
            const checked = wizard.checked
            const performance = {payload_bps:130130000, coded_bps:148310000, source_bits:68480}
            const plan = {capacity_bits:68480, codewords:8, duration_ns:526250}
            verify(wizard.projection.replace(Object.assign({}, checked, {performance:performance, schedule:{plan:plan}})))
            compare(grid.fields.map(field => field[1]), ["130.13 Mbit/s", "148.31 Mbit/s", 68480, 68480, 8, "526.250 µs"])
            verify(wizard.projection.replace(Object.assign({}, wizard.checked, {performance:Object.assign({}, performance,
                {inter_grant_idle_ns:1000, elapsed_bps:129000000})})))
            compare(grid.fields[6], ["Rate including grant gaps", "129.00 Mbit/s"])
            wizard.close()
        }
        function test_grant_help() {
            verify(wizard.openChecked())
            tryCompare(wizard, "opened", true)
            wizard.page = 4
            const original = JSON.stringify(wizard.recipe)
            for (const [name, meaning] of [["framesPerGrantRow", "one scheduled opportunity"],
                                           ["grantCountRow", "total scheduled frames"]]) {
                const row = findChild(wizard.contentItem, name)
                const label = findChild(row, "parameterHelpLabel")
                const editor = row.editor
                waitForRendering(editor)
                mouseMove(label, 10, 10)
                tryCompare(label.ToolTip.toolTip, "text", row.parameterHelp)
                tryCompare(label.ToolTip.toolTip, "visible", true)
                verify(row.parameterHelp.includes(meaning))
                compare(editor.Accessible.description, row.parameterHelp)
                mouseMove(editor, 10, 10)
                tryCompare(editor, "hovered", true)
                tryCompare(editor.ToolTip, "visible", true)
                mouseMove(app, 1, 1)
                editor.forceActiveFocus(Qt.TabFocusReason)
                tryCompare(editor.ToolTip.toolTip, "visible", true)
            }
            compare(JSON.stringify(wizard.recipe), original)
            verify(!wizard.dirty)
            wizard.close()
        }
        function test_override_help() {
            verify(wizard.openChecked())
            tryCompare(wizard, "opened", true)
            wizard.page = 3
            const button = findChild(wizard.contentItem, "minislotOverrideHelpButton")
            verify(button.visible)
            waitForRendering(button)
            mouseMove(button, 10, 10)
            tryCompare(button.ToolTip.toolTip, "visible", true)
            verify(button.ToolTip.text.includes("whole eligible minislots"))
            const dialog = findChild(wizard, "minislotOverrideHelp")
            mouseClick(button)
            tryCompare(dialog, "opened", true)
            keyClick(Qt.Key_Escape)
            tryCompare(dialog, "visible", false)
            wizard.recipe = {channel:{subcarrier_spacing_khz:25}, iuc_profiles:[
                {iuc:13,frequency_overrides:[{lower_frequency_hz:62800000, upper_frequency_hz:66800000,
                                               modulation:"64qam", pilot_pattern:9}]}], simulation:{selected_iuc:13}}
            const draft = JSON.stringify(wizard.recipe)
            const end = findChild(wizard.contentItem, "endFrequency")
            verify(end.visible)
            end.forceActiveFocus(Qt.TabFocusReason)
            verify(end.ToolTip.text.includes("Exclusive"))
            button.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            tryCompare(dialog, "opened", true)
            keyClick(Qt.Key_Escape)
            tryCompare(dialog, "visible", false)
            compare(JSON.stringify(wizard.recipe), draft)
            verify(!wizard.dirty)
            wizard.close()
        }
        function test_pattern_choices_preserve_other_profiles() {
            wizard.openChecked()
            tryCompare(wizard, "opened", true)
            wizard.patternCatalog = [{spacing:50,values:[
                {pattern:1,boosted:false},{pattern:4,boosted:false},{pattern:7,boosted:true}]}]
            wizard.recipe = {channel:{subcarrier_spacing_khz:50},iuc_profiles:[
                {iuc:5,default_modulation:"16qam",default_pilot_pattern:1},
                {iuc:13,default_modulation:"qpsk",default_pilot_pattern:4}],
                simulation:{selected_iuc:13}}
            const first = wizard.recipe.iuc_profiles[0]
            compare(wizard.choicesFor(first,"default_modulation","default_pilot_pattern"),[1,4])
            first.default_modulation = "zero"
            compare(wizard.choicesFor(first,"default_modulation","default_pilot_pattern"),[0])
            compare(wizard.recipe.simulation.selected_iuc,13)
            wizard.close()
        }
        function channelControl(name) { return findChild(wizard.contentItem, name) }
        function typeFrequency(control, value) {
            control.forceActiveFocus(Qt.TabFocusReason)
            control.selectAll()
            for (const digit of value)
                keyClick(digit === "." ? Qt.Key_Period : Qt.Key_0 + Number(digit))
            compare(control.text, value)
            keyClick(Qt.Key_Tab)
        }
        function startChannelDraft() {
            verify(wizard.openChecked())
            tryCompare(wizard, "opened", true)
            wizard.page = 1
            wizard.loadSource(JSON.stringify({channel:{lower_frequency_hz:5050000,upper_frequency_hz:99850000,
                operating_region:"high_split",subcarrier_spacing_khz:50},iuc_profiles:[{iuc:13}],simulation:{selected_iuc:13}}))
        }
        function test_bandwidth_lock_keyboard_and_units() {
            startChannelDraft()
            const lower = channelControl("lower_frequency_hz")
            const upper = channelControl("upper_frequency_hz")
            const lock = channelControl("wizardWidthLock")
            const width = channelControl("wizardWidth")
            verify(!lock.checked)
            typeFrequency(width, "40")
            compare(upper.text, "45.05")
            mouseClick(lock)
            typeFrequency(lower, "20.05")
            compare(upper.text, "60.05")
            typeFrequency(upper, "88.4")
            compare(lower.text, "48.4")
            compare(width.text, "40")
            const units = channelControl("wizardWidthUnits")
            units.currentIndex = units.model.indexOf("kHz")
            units.activated(units.currentIndex)
            compare(width.text, "40000")
            typeFrequency(width, "0")
            verify(wizard.channelIssue.includes("positive bandwidth"))
            compare(upper.text, "88.4")
            typeFrequency(width, "24000.0001")
            verify(wizard.channelIssue.includes("whole Hz"))
            typeFrequency(width, "24000")
            compare(lower.text, "64.4")
            compare(upper.text, "88.4")
            const anchor = channelControl("wizardWidthAnchor")
            compare(anchor.currentIndex, 1)
            anchor.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Up)
            compare(anchor.currentIndex, 0)
            typeFrequency(width, "40000")
            compare(upper.text, "104.4")
            const upperUnits = channelControl("upper_frequency_hzUnits")
            upperUnits.currentIndex = upperUnits.model.indexOf("Hz")
            upperUnits.activated(upperUnits.currentIndex)
            typeFrequency(upper, "120000000")
            compare(lower.text, "80")
            typeFrequency(upper, "20000000")
            verify(wizard.channelIssue.includes("negative"))
            verify(!action("wizardNext").enabled)
            typeFrequency(lower, "180")
            verify(wizard.channelIssue.includes("High-Split"))
            typeFrequency(lower, "20.025")
            verify(wizard.channelIssue.includes("grid"))
            wizard.replaceRecords(wizard.recipe.channel,"subcarrier_spacing_khz",25)
            compare(wizard.channelIssue, "")
            compare(upper.text, "60025000")
            mouseClick(lock)
            typeFrequency(lower, "21")
            compare(upper.text, "60025000")
            upperUnits.currentIndex = upperUnits.model.indexOf("MHz")
            units.currentIndex = units.model.indexOf("MHz")
            wizard.close()
        }
        function test_bandwidth_with_fm_and_empty_bands() {
            startChannelDraft()
            const lock = channelControl("wizardWidthLock")
            const toggle = channelControl("wizardFmToggle")
            const source = JSON.stringify(wizard.recipe)
            mouseClick(toggle)
            mouseClick(lock)
            const empty = {lower_frequency_hz:null,upper_frequency_hz:null}
            wizard.replaceRecords(wizard.recipe.channel,"excluded_bands",[empty,empty])
            wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[empty])
            verify(wizard.fmPreview.plan)
            verify(wizard.check())
            tryCompare(wizard,"dirty",false)
            const submitted = JSON.parse(wizard.checkedSource).channel
            compare(submitted.unused_bands,undefined)
            compare(submitted.excluded_bands.length,1)
            compare(channelControl("wizardWidth").text,"94.8")
            typeFrequency(channelControl("upper_frequency_hz"),"100.05")
            compare(wizard.recipe.channel.lower_frequency_hz,5250000)
            compare(JSON.parse(wizard.draftText()).channel.excluded_bands.length,1)
            wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[empty])
            typeFrequency(channelControl("firstFrequency"), "25.05")
            verify(wizard.channelIssue.includes("Unused bands, row 1"))
            verify(!wizard.check())
            verify(!wizard.pending)
            wizard.diagnostic.close()
            typeFrequency(channelControl("endFrequency"), "24")
            verify(wizard.channelIssue.includes("greater than First"))
            typeFrequency(channelControl("endFrequency"), "25.45")
            compare(wizard.channelIssue, "")
            compare(JSON.parse(wizard.draftText()).channel.unused_bands[0].upper_frequency_hz,25450000)
            wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[])
            wizard.replaceRecords(wizard.recipe.channel,"excluded_bands",[{lower_frequency_hz:"bad",upper_frequency_hz:null}])
            verify(wizard.channelIssue.includes("Excluded bands, row 1"))
            wizard.loadSource(source)
            verify(!lock.checked)
            compare(wizard.channelIssue,"")
            wizard.close()
        }
        function test_timing_draft_guard_and_unknown_velocity() {
            startChannelDraft()
            const checked = {profile:{spacing_hz:50000},prefix:192,rolloff:64,symbols:6,bandwidth_hz:94800000}
            verify(wizard.projection.replace(checked))
            wizard.page = 2
            const page = channelControl("wizardSymbolTiming")
            tryVerify(() => page.timing?.guard_samples === 128)
            verify(!page.report.draft)
            const vf = channelControl("wizardTimingVelocity")
            compare(channelControl("wizardTimingReflector").text,"504.1 ft")
            vf.forceActiveFocus(Qt.TabFocusReason)
            vf.selectAll()
            keyClick(Qt.Key_Backspace)
            tryCompare(channelControl("wizardTimingReflector"),"text","—")
            verify(!wizard.dirty)
            typeFrequency(vf,"0.82")
            wizard.replaceRecords(wizard.recipe.channel,"rolloff_samples",0)
            tryVerify(() => page.report.draft && page.timing.guard_samples === 192)
            wizard.replaceRecords(wizard.recipe.channel,"rolloff_samples",192)
            tryVerify(() => page.report.error.includes("shorter"))
            compare(page.timing.guard_samples,128)
            compare(wizard.checked,checked)
            verify(!action("wizardNext").enabled)
            wizard.close()
            tryCompare(page,"report",null)
        }
        function test_closest_channel_settings() {
            startChannelDraft()
            const dialog = wizard.diagnostic
            mouseClick(channelControl("wizardWidthLock"))
            typeFrequency(channelControl("lower_frequency_hz"), "80")
            typeFrequency(channelControl("wizardWidth"), "95")
            const original = JSON.stringify(wizard.recipe)
            mouseClick(action("wizardCheck"))
            tryCompare(dialog, "opened", true)
            verify(dialog.message.includes("94.8 MHz"))
            verify(dialog.message.includes("174.8 MHz"))
            waitForRendering(dialog.standardButton(Dialog.Cancel))
            mouseClick(dialog.standardButton(Dialog.Cancel))
            tryCompare(dialog, "visible", false)
            compare(JSON.stringify(wizard.recipe), original)
            verify(!wizard.pending && wizard.dirty)
            mouseClick(action("wizardCheck"))
            tryCompare(dialog, "opened", true)
            const use = dialog.standardButton(Dialog.Ok)
            compare(use.text, "Use closest settings")
            waitForRendering(use)
            mouseClick(use)
            tryCompare(wizard, "dirty", false)
            compare(wizard.lockedWidthHz, 94800000)
            compare(channelControl("upper_frequency_hz").text, "174.8")
            compare(JSON.parse(wizard.checkedSource).channel.lower_frequency_hz,80000000)
            typeFrequency(channelControl("upper_frequency_hz"), "175")
            typeFrequency(channelControl("wizardWidth"), "95")
            compare(wizard.closestSettings(), {lower_frequency_hz:80200000,upper_frequency_hz:175000000})
            typeFrequency(channelControl("upper_frequency_hz"), "205.025")
            compare(wizard.closestSettings(), {lower_frequency_hz:110400000,upper_frequency_hz:204000000})
            typeFrequency(channelControl("lower_frequency_hz"), "5.001")
            compare(wizard.closestSettings(), {lower_frequency_hz:5050000,upper_frequency_hz:99850000})
            typeFrequency(channelControl("wizardWidth"), "9.9")
            compare(wizard.closestSettings(), null)
            wizard.replaceRecords(wizard.recipe.channel,"subcarrier_spacing_khz",25)
            compare(wizard.closestSettings(), {lower_frequency_hz:5025000,upper_frequency_hz:14625000})
            wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[{lower_frequency_hz:6000000,upper_frequency_hz:6400000}])
            compare(wizard.closestSettings(), null)
            wizard.close()
        }
        function test_fm_empty_placeholder_and_spacing() {
            verify(wizard.openChecked())
            tryCompare(wizard, "opened", true)
            wizard.page = 1
            wizard.recipe.channel = {lower_frequency_hz:5050000,upper_frequency_hz:99850000,
                subcarrier_spacing_khz:50,excluded_bands:[{lower_frequency_hz:null,upper_frequency_hz:null}]}
            wizard.recipe = Object.assign({}, wizard.recipe)
            const toggle = findChild(wizard.contentItem, "wizardFmToggle")
            mouseClick(toggle)
            compare(JSON.parse(wizard.draftText()).channel.excluded_bands.length,1)
            const guard = findChild(wizard.contentItem, "wizardFmGuard")
            guard.text = "50"
            guard.textEdited()
            compare(wizard.fmPreview.plan.requested_hz[0],87950000)
            wizard.replaceRecords(wizard.recipe.channel, "subcarrier_spacing_khz", 25)
            compare(wizard.fmPreview.plan.requested_hz[0],87950000)
            mouseClick(toggle)
            compare(wizard.recipe.channel.excluded_bands,[])
            wizard.close()
        }
        function test_fm_draft_isolation() {
            verify(wizard.openChecked())
            tryCompare(wizard, "opened", true)
            wizard.page = 1
            const manual = {lower_frequency_hz:25050000,upper_frequency_hz:25450000}
            wizard.recipe.channel = {lower_frequency_hz:5050000,upper_frequency_hz:99850000,
                subcarrier_spacing_khz:50,excluded_bands:[manual]}
            wizard.recipe = Object.assign({}, wizard.recipe)
            const toggle = findChild(wizard.contentItem, "wizardFmToggle")
            const guard = findChild(wizard.contentItem, "wizardFmGuard")
            const units = findChild(wizard.contentItem, "wizardFmUnits")
            verify(!toggle.checked)
            mouseClick(toggle)
            compare(wizard.fmPreview.plan.requested_hz[0],88000000)
            guard.text = "100"
            guard.textEdited()
            compare(wizard.fmPreview.plan.requested_hz[0],87900000)
            units.currentIndex = units.model.indexOf("MHz")
            units.activated(units.currentIndex)
            compare(guard.text,"0.1")
            verify(wizard.check())
            tryCompare(wizard, "dirty", false)
            compare(JSON.parse(wizard.checkedSource).channel.excluded_bands.length,2)
            compare(wizard.recipe.channel.excluded_bands,[manual])
            wizard.setField(wizard.recipe.channel, "upper_frequency_hz", 84650000)
            compare(wizard.fmPreview.plan,null)
            wizard.setField(wizard.recipe.channel, "upper_frequency_hz", 99850000)
            compare(JSON.parse(wizard.draftText()).channel.excluded_bands.length,2)
            wizard.replaceRecords(wizard.recipe.channel,"unused_bands",[manual])
            verify(wizard.fmPreview.error.includes("Conflict"))
            verify(!action("wizardNext").enabled)
            guard.text = "-1"
            guard.textEdited()
            verify(wizard.fmPreview.error.includes("guard"))
            mouseClick(toggle)
            compare(wizard.fmPreview,null)
            compare(JSON.parse(wizard.draftText()).channel.excluded_bands,[manual])
            wizard.close()
            tryCompare(wizard,"visible",false)
            verify(wizard.openChecked())
            tryCompare(wizard,"opened",true)
            verify(!toggle.checked)
            compare(guard.text,"0")
            wizard.close()
        }
        function test_navigation() {
            verify(wizard.openChecked())
            tryCompare(wizard, "opened", true)
            const next = action("wizardNext")
            verify(next.enabled)
            next.forceActiveFocus(Qt.TabFocusReason)
            tryVerify(() => next.activeFocus)
            keyClick(Qt.Key_Space)
            tryCompare(wizard, "page", 1)
            next.clicked()
            compare(wizard.page, 2)
            // The deferred timing preview can move the button after the page opens.
            const timingPage = channelControl("wizardSymbolTiming")
            tryVerify(() => !!timingPage.timing)
            verify(waitForPolish(app.Window.window))
            const helpButton = channelControl("frameSymbolsHelpButton")
            verify(helpButton.visible && helpButton.enabled)
            mouseMove(app, 1, 1)
            mouseMove(helpButton)
            tryCompare(helpButton, "hovered", true)
            tryCompare(helpButton.ToolTip.toolTip, "visible", true)
            compare(helpButton.ToolTip.toolTip.text, helpButton.ToolTip.text)
            verify(helpButton.ToolTip.text.includes("consecutive OFDMA symbols"))
            mouseClick(helpButton)
            const help = findChild(wizard, "frameSymbolsHelp")
            tryCompare(help, "opened", true)
            compare(findChild(help.contentItem, "frameSymbolsAllowedRange").text, "6–18")
            keyClick(Qt.Key_Escape)
            tryCompare(help, "visible", false)
            helpButton.forceActiveFocus(Qt.TabFocusReason)
            keyClick(Qt.Key_Space)
            tryCompare(help, "opened", true)
            keyClick(Qt.Key_Escape)
            tryCompare(help, "visible", false)
            verify(next.enabled)
            const prior = wizard.checked
            wizard.setField(wizard.recipe.channel, "symbols_per_frame", 0)
            verify(!next.enabled)
            fake.reject = true
            action("wizardCheck").clicked()
            tryCompare(wizard.diagnostic, "visible", true)
            compare(wizard.checked, prior)
            wizard.diagnostic.close()
            fake.reject = false
            wizard.setField(wizard.recipe.channel, "symbols_per_frame", 6)
            action("wizardCheck").clicked()
            tryCompare(wizard, "dirty", false)
            for (let step=3; step<=6; ++step) { next.clicked(); tryCompare(wizard,"page",step) }
            action("wizardBack").clicked()
            compare(wizard.page,5)
            next.clicked()
            tryCompare(wizard,"page",6)
            next.clicked()
            tryCompare(wizard,"visible",false)
            compare(fake.applications,1)
            wizard.openChecked()
            tryCompare(wizard,"opened",true)
            wizard.close()
            compare(fake.applications,1)
        }
    }
}
