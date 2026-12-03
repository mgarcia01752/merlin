/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick
import QtQuick.Controls
import QtTest
import "../fixtures"
import "../../qml/shared/theme"
import "../../qml/upstream"

Pane {
    id: window
    width: 1000
    height: 700
    // Allow markup, native page labels and independent old/new display overlap.
    readonly property int fixtureDisplayBytes: 32 * 1024
    readonly property int fixtureDisplayEntries: 256
    PresentationBudget { id: budget; maximumBytes: window.fixtureDisplayBytes; maximumEntries: window.fixtureDisplayEntries }
    Theme { id: palette; presentationBackendFactory: budget.createAdapter }
    OfdmaWorkspace { id: workspace; theme: palette; host: nativeHost }

    // These are bridge control envelopes. Real 25/50 kHz values are covered by the native oracles.
    QtObject {
        id: nativeHost
        property var upstreamState: ({})
        property var instrumentState: ({})
        property var draftState: ({})
        property bool presentationRejected: false
        property int begins: 0
        property int attempts: 0
        property bool failNext: false
        property string cancelled: ""
        property int inspectedIuc: -1
        property int gridOpens: 0
        property var resourceGridState: ({})
        function beginResourceGrid() { gridOpens++; return true }
        property string inputMode: "Basic"

        function install(session, generation) {
            upstreamState = {configured: true, session: session, generation: generation, can_start: true}
            draftState = {}
            instrumentState = {}
        }
        function beginDraft(section) {
            begins++
            draftState = {section: section, token: "draft-" + begins, baseSession: upstreamState.session,
                          baseGeneration: upstreamState.generation, outcome: "editing", can_apply: true}
            return true
        }
        function beginInstrument(kind) {
            attempts++
            if (failNext) {
                failNext = false
                return false
            }
            instrumentState = {status: "ready", reason: "", run: null, session_token: upstreamState.session,
                query_sequence: String(attempts), configuration_generation: upstreamState.generation,
                snapshot: {kind: kind, metadata: {input_mode: inputMode}, options: {retained_points: 0},
                    receiver_observations: {maximum_frames: 0, maximum_scalar_slots: 0},
                    prefix: 0, rolloff: 0, symbols: 0, frames: 0, repetitions: 0, selected_iuc: 5, viewed_iuc: 5,
                    validated_iuc: 5, origin_sha256: "fixture-digest", canonical: null, template: null,
                    schedule: {plan: {policy: {mode:"payload", requested_bits:"8388608"}, grants:"4246", frames:"8492"},
                        profiles:[{iuc:5,scheduled:true,grants:"4246"},{iuc:13,scheduled:false,grants:"0"}]},
                    channel_input: "", correction_input: "", profile: {fft_bins: 0, spacing_hz: 0,
                        advertised_iucs: [5], assigned_iucs: [5]}}}
            return true
        }
        function requestInstrument(kind, selection, context) {
            if (selection.iuc !== undefined) inspectedIuc = selection.iuc
            if (selection.canonical_page === 0) {
                const snapshot = Object.assign({}, instrumentState.snapshot, {canonical: {page: 0, pages: 1, text: "original source page"}})
                instrumentState = Object.assign({}, instrumentState, {snapshot: snapshot})
            }
            return true
        }
        function cancelDraft(token) { cancelled = token; return true }
    }
    TestCase {
        name: "OfdmaWorkspaceControls"
        when: windowShown

        function init() {
            budget.maximumBytes = window.fixtureDisplayBytes
            nativeHost.presentationRejected = false
            nativeHost.cancelled = ""
            nativeHost.inspectedIuc = -1
            nativeHost.gridOpens = 0
            nativeHost.begins = 0
            nativeHost.attempts = 0
            nativeHost.failNext = false
            nativeHost.inputMode = "Basic"
            nativeHost.install("project-a", "1")
        }
        function cleanup() {
            workspace.close()
            tryCompare(workspace, "opened", false)
            compare(workspace.displayOwner.value, null)
        }
        function openReady() {
            verify(workspace.showSection("overview"))
            tryCompare(workspace, "ready", true)
            tryCompare(workspace, "ownsDraft", true)
        }
        function test_same_generation_project_replacement_acquires_new_draft() {
            openReady()
            const first = workspace.ownedToken
            nativeHost.install("project-b", "1")
            tryCompare(workspace, "inspectedSession", "project-b")
            tryCompare(workspace, "ownsDraft", true)
            verify(workspace.ownedToken !== first)
            compare(nativeHost.begins, 2)
        }
        function test_map_shows_all_grants_and_inspects_an_unscheduled_profile() {
            verify(workspace.showSection("grants"))
            tryCompare(workspace, "ready", true)
            const rows = findChild(workspace, "mapProfileRows")
            verify(rows)
            tryCompare(rows, "count", 2)
            tryVerify(() => !!rows.itemAt(1))
            compare(findChild(rows.itemAt(0), "mapGrantsIuc5").text, "4,246 grants")
            compare(findChild(rows.itemAt(1), "mapGrantsIuc13").text, "Advertised · 0 grants")
            verify(findChild(workspace, "mapPlannedTotals").text.includes("8,388,608 bits"))
            compare(nativeHost.gridOpens, 0)
            mouseClick(findChild(rows.itemAt(1), "mapInspectIuc13"))
            compare(nativeHost.inspectedIuc, 13)
            tryCompare(workspace, "showingProfiles", true)
            compare(workspace.snapshot.selected_iuc, 5)
        }
        function test_map_only_requests_cell_geometry_on_drill_in() {
            verify(workspace.showSection("grants"))
            tryCompare(workspace, "ready", true)
            tryVerify(() => !!findChild(workspace, "mapInspectCells"))
            compare(workspace.grantView, null)
            mouseClick(findChild(workspace, "mapInspectCells"))
            tryCompare(nativeHost, "gridOpens", 1)
            verify(workspace.grantView)
            workspace.grantDetail = false
            tryCompare(workspace, "grantView", null)
            tryVerify(() => !!findChild(workspace, "mapInspectCells"))
        }
        function test_foreign_token_cannot_be_applied_or_cancelled() {
            openReady()
            nativeHost.beginDraft("basic")
            tryCompare(workspace, "ownsDraft", false)
            workspace.close()
            tryCompare(workspace, "opened", false)
            compare(nativeHost.cancelled, "")
        }
        function test_failed_open_retries_same_identity() {
            nativeHost.failNext = true
            verify(workspace.showSection("overview"))
            tryCompare(workspace, "openFailed", true)
            compare(nativeHost.attempts, 1)
            const first = workspace.ownedToken
            workspace.retry()
            tryCompare(workspace, "ready", true)
            compare(nativeHost.attempts, 2)
            compare(workspace.ownedToken, first)
        }
        function test_cancelled_and_rejected_status_suppress_old_validation() {
            openReady()
            const status = findChild(workspace, "ofcfgStatus")
            tryVerify(() => status.text.indexOf("Validated") >= 0)
            nativeHost.instrumentState = Object.assign({}, nativeHost.instrumentState, {status: "unavailable", reason: "Query cancelled"})
            tryCompare(status, "text", "Query cancelled")
            verify(!workspace.ready)
            nativeHost.instrumentState = Object.assign({}, nativeHost.instrumentState, {status: "error", reason: "View failed"})
            tryCompare(status, "text", "View failed")
        }
        function test_shell_rejection_blocks_cached_actions() {
            openReady()
            nativeHost.presentationRejected = true
            tryCompare(workspace, "ready", false)
            verify(!workspace.query({validate: true}))
            nativeHost.presentationRejected = false
            tryCompare(workspace, "ready", true)
        }
        function test_configuration_import_error_is_not_repeated_in_the_footer() {
            const diagnostic = "This is a saved MERLIN workbench. Use File → Open to restore it."
            nativeHost.upstreamState = {configured: false, error: diagnostic}
            nativeHost.instrumentState = {status: "error", reason: diagnostic}
            verify(workspace.showSection("overview"))
            tryCompare(workspace, "opened", true)
            compare(findChild(workspace, "ofcfgStatus").text, "")
            compare(workspace.inspectionReason, "")
        }
        function test_display_admission_failure_preserves_previous_page_and_recovers() {
            openReady()
            workspace.advanced = true
            tryVerify(() => !!workspace.display.digest)
            const old = workspace.display
            budget.maximumBytes = budget.bytes
            verify(workspace.query({canonical_page: 0}))
            tryCompare(workspace.displayOwner, "rejected", true)
            verify(!workspace.ready)
            compare(workspace.display.page, old.page)
            budget.maximumBytes = window.fixtureDisplayBytes
            workspace.retry()
            tryCompare(workspace, "ready", true)
        }
        function test_measured_context_labels_and_text_release() {
            nativeHost.inputMode = "Measured"
            openReady()
            workspace.advanced = true
            verify(workspace.query({canonical_page: 0}))
            tryVerify(() => workspace.display.page === "original source page")
            verify(workspace.display.documentTitle.indexOf("before capture association") >= 0)
            verify(workspace.display.digest.indexOf("Original canonical context") >= 0)
            workspace.close()
            tryCompare(workspace, "opened", false)
            compare(findChild(workspace, "ofcfgDocumentPage").text, "")
        }
    }
}
