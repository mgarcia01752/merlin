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
                '{"profile":{"fft_bins":0,"assigned_iucs":[13],"advertised_iucs":[13]},"symbols":6,"selected_iuc":13,"viewed_iuc":13}'
            if (request.action === "apply") applications++
            return '{}'
        }
    }
    UpstreamCmtsWizard { id: wizard; theme: colors; host: fake }
    TestCase {
        name: "UpstreamCmtsNavigation"
        when: windowShown
        function action(name) { return findChild(wizard.footer, name) }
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
