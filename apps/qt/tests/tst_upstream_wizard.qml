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
            if (request.action === "open") return JSON.stringify({identity:"fixture",template:JSON.stringify({
                channel:{},iuc_profiles:[{iuc:13}],simulation:{selected_iuc:13}})})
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
            const helpButton = findChild(wizard.contentItem, "frameSymbolsHelpButton")
            verify(helpButton.enabled)
            waitForRendering(helpButton)
            mouseMove(helpButton, 10, 10)
            tryCompare(helpButton.ToolTip.toolTip, "visible", true)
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
