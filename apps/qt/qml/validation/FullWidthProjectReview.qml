/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
import QtQuick

// File/Open, Save As, reopen and original receiver-result evidence for the ten measured projects.
QtObject {
    id: review
    required property var mainWindow
    required property var host
    required property string scenario
    readonly property int requestedBits: 8 * 1024 * 1024
    readonly property int advertisedProfiles: 5
    readonly property int guiPollMs: 100
    readonly property int guiDeadlineMs: 60 * 60 * 1000
    readonly property var identifiers: /full-width-(25|50)k-(09|10|11|12|13)/.exec(scenario)
    readonly property int spacingHz: identifiers ? Number(identifiers[1]) * 1000 : 0
    readonly property int iuc: identifiers ? Number(identifiers[2]) : 0
    readonly property bool partial: scenario.includes("partial")
    property string phase: "open"
    property string firstSession: ""
    property string savedFile: ""
    property var firstSettings: null
    property var accepted: null
    property var lastLiveProgress: null
    property int progressPolls: 0
    property string completedRun: ""
    property string cancelledRun: ""
    property string rejection: ""

    function require(condition, reason) {
        if (!condition) throw new Error("Full-width workbench: " + reason)
    }
    function picker(action, tag) {
        console.info("MERLIN_FULL_WIDTH_PICKER", tag)
        require(mainWindow.routeFile(action, action === "save"), "native menu refused " + action)
    }
    function settings(state) {
        const details = state.configuration_view.details
        function field(section, label) {
            return details[section].rows.find(row => row.label === label).value
        }
        const execution = JSON.parse(host.upstreamBackend.execution_status())
        require(Number(field("profiles","Selected data IUC")) === iuc, "unexpected saved IUC")
        require(Number(field("profiles","Profile inventory")) === advertisedProfiles, "profile inventory")
        require(Number(field("ucd","Spacing (Hz)")) === spacingHz, "native spacing")
        require(field("rxmer","Residual playback admitted") === "true", "measurement inactive")
        require(Number(field("rxmer","Associated source captures")) === 1, "capture count")
        require(execution.policy && Number(execution.policy.requested_bits) === requestedBits, "payload policy")
        return {details:details, policy:execution.policy, plans:execution.plans}
    }
    function pollFile(state) {
        if (mainWindow.workbenchErrorPopup.visible)
            throw new Error(mainWindow.workbenchErrorPopup.message)
        if (state.error || (state.project && state.project.status === "rejected"))
            throw new Error(state.error || "Project was rejected")
        if (!mainWindow.workbench || !host.presentation || !mainWindow.runControls.contextCurrent) return false
        if (phase === "open") {
            require(identifiers && !state.has_result, "expected a fresh project")
            phase = "opened"
            picker("open","original")
            return false
        }
        if (!state.can_start || state.busy || !state.project) return false
        if (phase === "opened" && state.project.status === "opened") {
            require(mainWindow.selectedDirection === "upstream", "File/Open did not switch direction")
            firstSettings = settings(state)
            firstSession = state.session
            phase = "saved"
            picker("save","save-as")
        } else if (phase === "saved" && state.project.status === "saved") {
            savedFile = state.project.path
            phase = "reopened"
            picker("open","reopen")
        } else if (phase === "reopened" && state.project.status === "opened") {
            require(state.project.path === savedFile && state.session !== firstSession, "Save As/reopen identity")
            accepted = settings(state)
            require(JSON.stringify(firstSettings) === JSON.stringify(accepted), "reopened settings changed")
            require(!state.has_result && mainWindow.selectedDirection === "upstream", "stale on reopen")
            phase = "ready"
            console.info("MERLIN_FULL_WIDTH_READY", JSON.stringify({scenario:scenario, project:state.project,
                session:state.session, settings:accepted}))
        }
        return phase === "ready" && mainWindow.runControls.canStart && mainWindow.runControls.contextCurrent
    }
    function observe(state) {
        if (state.progress) {
            progressPolls++
            lastLiveProgress = state.progress
        }
        if (state.error && !state.busy) throw new Error(state.error)
    }
    function startLifecycle(state) {
        completedRun = state.result.run
        require(host.runAction("start", "upstream", host.presentation.upstreamIdentity), "restart refused")
        phase = "restarting"
    }
    function pollLifecycle(state) {
        if (phase === "restarting" && state.progress && Number(state.progress.completed_grants) > 0) {
            require(state.progress.run !== completedRun, "reused completed run ID")
            cancelledRun = state.progress.run
            require(host.runAction("stop", "upstream", host.presentation.upstreamIdentity), "stop after restart")
            phase = "cancelling"
        } else if (phase === "cancelling" && !state.busy && state.result) {
            require(state.result.run === cancelledRun && state.result.status === "Cancelled", "restart terminal")
            require(state.result.bits_tested > 0 && state.result.bits_tested < requestedBits, "partial prefix")
            phase = "rejecting"
            picker("open", "invalid")
        } else if (phase === "rejecting" && mainWindow.workbench.fileFeedbackPopup.visible) {
            rejection = mainWindow.workbench.fileMessage
            require(rejection && state.project.path === savedFile && state.result.run === cancelledRun, "failed import damaged project")
            mainWindow.workbench.fileFeedbackPopup.close()
            phase = "switching"
            picker("open", "replacement")
        } else if (phase === "switching" && state.can_start && state.project.path !== savedFile) {
            const details = state.configuration_view.details
            const selected = details.profiles.rows.find(row => row.label === "Selected data IUC").value
            const spacing = details.ucd.rows.find(row => row.label === "Spacing (Hz)").value
            require(Number(selected) !== iuc && Number(spacing) !== spacingHz, "expected another IUC and spacing")
            require(!state.result && !state.has_result && !state.progress, "stale result after project switch")
            console.info("MERLIN_FULL_WIDTH_LIFECYCLE", JSON.stringify({completed:completedRun, cancelled:cancelledRun,
                rejected:rejection, replacement:state.project.path, replacement_iuc:selected, replacement_hz:spacing,
                stale_results:state.has_result, start_enabled:state.can_start}))
            return true
        }
        return false
    }
    function terminal(snapshot, state) {
        const accounting = JSON.parse(host.upstreamBackend.execution_status()).progress
        require(accounting && Number(accounting.requested_bits) === requestedBits, "actual execution counters")
        require(snapshot.iuc === iuc && snapshot.spacing_hz === spacingHz, "wrong run profile")
        require(snapshot.rxmer_reference && snapshot.viewport.reference.some(value => value !== null), "missing input reference")
        require(progressPolls > 0, "no live worker progress observed")
        if (!partial) {
            require(snapshot.run_status === "Completed", "terminal state " + snapshot.run_status)
            require(Number(snapshot.transmitted_source_bits) === requestedBits, "incomplete transmitted payload")
        }
        // Export the native series for offline descriptive statistics. QML only selects fields.
        console.info("MERLIN_FULL_WIDTH_REPORT", JSON.stringify({scenario:scenario, session:state.session,
            generation:state.generation, run:snapshot.run_id, iuc:snapshot.iuc, channel:snapshot.upstream_channel_id,
            profile:snapshot.profile_id, spacing_hz:snapshot.spacing_hz, status:snapshot.run_status,
            starting_grant:snapshot.first_grant_id, started_grants:snapshot.started_grants,
            completed_grants:snapshot.completed_grants, observed_samples:snapshot.observed_samples,
            observation_duration_ns:snapshot.observation_duration_ns, elapsed_ms:snapshot.elapsed_ms,
            execution:accounting, plans:accepted.plans, observed_progress_polls:progressPolls,
            last_live_progress:lastLiveProgress, reference:snapshot.rxmer_reference, fec:snapshot.fec,
            verification:snapshot.verification, mer_method:snapshot.mer_method, viewport:snapshot.viewport}))
    }
}
