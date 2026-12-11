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
    readonly property int fixturePresentationBytes: 4 * 1024 * 1024
    readonly property int fixturePresentationEntries: 100000
    readonly property int fixtureRetainedViews: 64
    readonly property int fixtureOpenViews: 4
    PresentationBudget {
        id: presentationBudget
        maximumBytes: window.fixturePresentationBytes
        maximumEntries: window.fixturePresentationEntries
        maximumViews: window.fixtureRetainedViews
        maximumOpen: window.fixtureOpenViews
    }
    width: tests.desktopWidth
    height: tests.desktopHeight
    visible: true
    padding: 0
    Theme {
        id: theme
        presentationBackendFactory: presentationBudget.createAdapter
    }
    ThemePalette {
        targetControl: window
        theme: theme
    }
    ThemePalette {
        targetControl: window.Window.window
        theme: theme
    }
    QtObject {
        id: host
        property var presentation: ({})
        property var upstreamState: ({})
        property var instrumentState: ({})
    }
    UpstreamWorkbench {
        id: workbench
        anchors.fill: parent
        theme: theme
        host: host
    }
    SignalSpy {
        id: navigationSpy
        target: workbench
        signalName: "sectionRequested"
    }
    SignalSpy {
        id: instrumentSpy
        target: workbench
        signalName: "instrumentOpenRequested"
    }
    TestCase {
        id: tests
        name: "UpstreamStartupPresentation"
        when: windowShown
        readonly property real desktopWidth: 1280
        readonly property real desktopHeight: 780
        readonly property real narrowWidth: 640
        readonly property real narrowHeight: 480
        readonly property int renderSettleDelayMs: 100
        readonly property var sectionIds: ["ucd", "profiles", "grants", "transmitter", "channel", "receiver", "source", "preEqualization", "rxmer", "verification"]

        /* Return a block by its documented stable navigation identifier. */
        function blockFor(key) {
            return findChild(workbench, "upstream" + key.charAt(0).toUpperCase() + key.slice(1) + "Block");
        }

        /* Reset presentation fixtures. These cases do not execute a backend. */
        function init() {
            presentationBudget.maximumBytes = window.fixturePresentationBytes;
            presentationBudget.maximumEntries = window.fixturePresentationEntries;
            presentationBudget.maximumOpen = window.fixtureOpenViews;
            window.width = desktopWidth;
            window.height = desktopHeight;
            theme.dark = true;
            host.presentation = ({});
            host.upstreamState = ({});
            host.instrumentState = ({});
            navigationSpy.clear();
            instrumentSpy.clear();
            workbench.configurationWorkspace.close();
            const viewport = findChild(workbench, "upstreamViewport");
            viewport.contentX = 0;
            viewport.contentY = 0;
            for (const key of sectionIds) {
                workbench.sectionDialogs[key].close();
            }
            waitForRendering(workbench);
        }

        /* Exercise the shared popup close control and focus restoration. */
        function closeWithX(popup) {
            mouseClick(findChild(popup.header, "popupCloseButton"));
            tryCompare(popup, "opened", false);
        }

        function primaryPopup(key) {
            return ["ucd", "profiles", "grants"].includes(key) ? workbench.configurationWorkspace : workbench.sectionDialogs[key];
        }

        function test_all_blocks_open_their_configuration_section_or_drill_in_by_mouse() {
            for (const key of sectionIds) {
                const block = blockFor(key);
                verify(block !== null, key);
                mouseClick(block);
                const popup = primaryPopup(key);
                tryCompare(popup, "opened", true);
                compare(navigationSpy.signalArguments[navigationSpy.count - 1][0], key);
                if (popup === workbench.configurationWorkspace) {
                    compare(popup.entrySection, key);
                    verify(!popup.advanced);
                } else if (key === "channel") {
                    verify(!popup.configured);
                    verify(!findChild(popup.contentItem, "usChannelResponse").enabled);
                    mouseClick(findChild(popup.contentItem, "usChannelInput"));
                    tryCompare(popup.instrumentChooser, "opened", true);
                    verify(!popup.instrumentChooser.available);
                    closeWithX(popup.instrumentChooser);
                } else {
                    verify(findChild(popup, "upstreamObservationSummary").text.indexOf("Unavailable") === 0);
                }
                closeWithX(popup);
                tryCompare(block, "activeFocus", true);
            }
            compare(navigationSpy.count, sectionIds.length);
        }

        function test_channel_waveform_arrows_and_focus_follow_cm_to_cmts() {
            mouseClick(blockFor("channel"))
            const popup = workbench.sectionDialogs.channel
            tryCompare(popup, "opened", true)
            for (const name of ["usWaveInput", "usWaveToModel", "usWaveFromModel", "usWaveOutput"]) {
                const wire = findChild(popup.contentItem, name)
                verify(wire.arrowHead && wire.fromX > wire.toX, name)
                compare(wire.fromY, wire.toY)
            }
            const path = ["usChannelInput", "usInputTap", "usChannelModel", "usOutputTap", "usChannelOutput"]
            for (const key of [Qt.Key_Left, Qt.Key_Tab]) {
                findChild(popup.contentItem, path[0]).forceActiveFocus()
                for (const name of path.slice(1)) {
                    keyClick(key)
                    tryCompare(findChild(popup.contentItem, name), "activeFocus", true)
                }
            }
            closeWithX(popup)
        }

        function test_keyboard_navigation_escape_and_focus_return() {
            const source = blockFor("source");
            source.forceActiveFocus(Qt.TabFocusReason);
            keyClick(Qt.Key_Space);
            tryCompare(workbench.sectionDialogs.source, "opened", true);
            keyClick(Qt.Key_Escape);
            tryCompare(workbench.sectionDialogs.source, "opened", false);
            tryCompare(source, "activeFocus", true);
            keyClick(Qt.Key_Tab);
            tryCompare(blockFor("rxmer"), "activeFocus", true);
            for (const key of sectionIds) {
                const block = blockFor(key);
                block.forceActiveFocus(Qt.TabFocusReason);
                keyClick(Qt.Key_Return);
                tryCompare(primaryPopup(key), "opened", true);
                keyClick(Qt.Key_Escape);
                tryCompare(primaryPopup(key), "opened", false);
                tryCompare(block, "activeFocus", true);
            }
        }

        function test_cm_transmitter_stages_and_exact_instrument_routes() {
            host.presentation = {upstreamIdentity: "accepted"};
            host.upstreamState = {has_result: true, result: {run: "7"}};
            const popup = workbench.sectionDialogs.transmitter;
            const expected = ["Source /", "LDPC", "Grant", "QAM", "Pilots / Joint", "CM", "Useful", "CP / Window /"];
            workbench.openSection("transmitter");
            tryCompare(popup, "opened", true);
            compare(instrumentSpy.signalArguments[0][0], "tx_path");
            host.instrumentState = {session_token: "accepted", run: "7", status: "ready",
                snapshot: {kind: "tx_path", generated_bits: "237", planned_words: "1", plots: {}}};
            verify(popup.currentPath);
            for (let index = 0; index < expected.length; ++index) {
                const chip = popup.stageRepeater.itemAt(index).stageButton;
                verify(chip.text.startsWith(expected[index]));
                chip.forceActiveFocus(Qt.TabFocusReason);
                keyClick(Qt.Key_Space);
                compare(popup.selectedStage, index);
            }
            compare(popup.stageValue(popup.stagesByPlane[0]), "237 bits generated");
            host.instrumentState = Object.assign({}, host.instrumentState, {run: "6"});
            verify(!popup.currentPath);
            for (const route of ["tx_grid", "tx_corrected", "tx_useful", "tx_output"]) {
                popup.openDestination(route);
                compare(instrumentSpy.signalArguments[instrumentSpy.count - 1][0], route);
                const instrument = findChild(workbench, route === "tx_grid" || route === "tx_corrected" ? "upstreamQamDialog" : "upstreamSpectrumDialog");
                tryCompare(instrument, "opened", true);
                instrument.close();
                workbench.openSection("transmitter");
                tryCompare(popup, "opened", true);
            }
            closeWithX(popup);
        }

        function test_cmts_receiver_planes_and_passive_navigation() {
            host.presentation = {upstreamIdentity: "session"}
            const popup = workbench.sectionDialogs.receiver
            host.upstreamState = {}
            verify(workbench.openSection("receiver"))
            tryCompare(popup, "opened", true)
            verify(!findChild(popup.contentItem, "upstreamFecInspect").visible)
            verify(popup.stageRepeater.itemAt(0).stageButton.highlighted)
            verify(popup.runReadout.includes("Run upstream"))
            compare(instrumentSpy.count, 0)
            closeWithX(popup)
            host.upstreamState = {has_result: true, result: {run: "4", iuc_performance_available: true}}
            verify(workbench.openSection("receiver"))
            tryCompare(popup, "opened", true)
            compare(instrumentSpy.signalArguments[0][0], "rx_path")
            host.instrumentState = {session_token: "session", run: "4", status: "ready",
                snapshot: {kind: "rx_path", run_status: "Completed", iuc: 9, plots: {}, counts: {}}}
            verify(popup.currentPath)
            verify(findChild(popup.contentItem, "upstreamFecInspect").visible)
            compare(popup.stageRepeater.count, 9)
            // The retained stage order is scientific. The visible path starts on the right.
            for (const width of [960, 1177, desktopWidth]) {
                window.width = width
                window.height = 640
                tryCompare(popup.parent, "width", width)
                tryVerify(() => {
                    let previous = null
                    for (let index = 0; index < popup.stageRepeater.count; ++index) {
                        const chip = popup.stageRepeater.itemAt(index).stageButton
                        const position = chip.mapToItem(popup.contentItem, 0, 0)
                        if (chip.width <= 0 || position.x < 0 || position.x + chip.width > popup.contentItem.width
                                || chip.contentItem.paintedHeight > chip.height
                                || (previous && (previous.y !== position.y || previous.x <= position.x + chip.width))) return false
                        previous = position
                    }
                    return true
                })
            }
            const identity = findChild(popup.contentItem, "upstreamObservationSummary")
            verify(identity && identity.visible)
            const corner = identity.mapToItem(popup.contentItem, 0, 0)
            verify(corner.y >= 0 && corner.y + identity.height <= popup.contentItem.height)

            popup.stageRepeater.itemAt(0).stageButton.forceActiveFocus(Qt.TabFocusReason)
            for (let index = 1; index < popup.stageRepeater.count; ++index) {
                keyClick(Qt.Key_Left)
                compare(popup.selectedStage, index)
                verify(popup.stageRepeater.itemAt(index).stageButton.highlighted)
            }
            keyClick(Qt.Key_Right)
            compare(popup.selectedStage, popup.stageRepeater.count - 2)
            host.instrumentState = Object.assign({}, host.instrumentState, {session_token: "old"})
            verify(!popup.currentPath)
            for (const [route, consumer] of [["rx_input","upstreamSpectrumDialog"],["rx_fft","upstreamQamDialog"],
                    ["rx_estimate","upstreamResponseDialog"],["rx_equalized","upstreamQamDialog"],
                    ["rx_soft","upstreamFecDialog"],["fec","upstreamFecDialog"]]) {
                popup.openDestination(route)
                compare(instrumentSpy.signalArguments[instrumentSpy.count - 1][0], route)
                const instrument = findChild(workbench, consumer)
                tryCompare(instrument, "opened", true)
                const selectedStage = popup.selectedStage
                closeWithX(instrument)
                tryCompare(popup, "opened", true)
                compare(popup.selectedStage, selectedStage)
                compare(instrumentSpy.signalArguments[instrumentSpy.count - 1][0], "rx_path")
            }
            popup.openDestination("receiver_configuration")
            const editor = workbench.configurationEditor("receiver")
            verify(editor !== popup)
            tryCompare(editor, "opened", true)
            editor.close()
            host.upstreamState = {}
            verify(!popup.performanceReady)
            verify(!popup.canInspect)
        }

        function test_host_readiness_and_observations_are_display_only() {
            const block = blockFor("transmitter");
            compare(block.blockStatus, "attention");
            host.presentation = ({
                    blocks: {
                        transmitter: {
                            status: "complete",
                            reason: "Adapter-provided readiness fixture"
                        }
                    },
                    details: {
                        transmitter: {
                            summary: "Adapter-provided display fixture",
                            rows: [
                                {
                                    label: "State",
                                    value: "Accepted display fixture"
                                }
                            ]
                        }
                    }
                });
            compare(block.blockStatus, "complete");
            compare(block.statusReason, "Adapter-provided readiness fixture");
            mouseClick(block);
            const popup = workbench.sectionDialogs.transmitter;
            tryCompare(popup, "opened", true);
            compare(findChild(popup, "upstreamObservationSummary").text, "Adapter-provided display fixture");
            closeWithX(popup);
            compare(host.presentation.details.transmitter.rows[0].value, "Accepted display fixture");
            host.presentation = ({});
            compare(block.blockStatus, "attention");
            compare(blockFor("receiver").blockStatus, "attention");
            const before = navigationSpy.count;
            workbench.openSection("unknown");
            compare(navigationSpy.count, before);
        }

        function test_optional_input_and_automatic_comparison_readiness_data() {
            return [{tag: "dark", dark: true}, {tag: "light", dark: false}];
        }

        function test_optional_input_and_automatic_comparison_readiness(data) {
            theme.dark = data.dark;
            host.presentation = {blocks: {
                rxmer: {status: "unused", reason: "This ideal configuration does not use RxMER."},
                verification: {status: "complete", reason: "Automatic independent source comparison enabled."}
            }};
            const rxmer = blockFor("rxmer");
            const verification = blockFor("verification");
            compare(rxmer.statusLabel, "Not used");
            compare(verification.statusLabel, "Complete");
            compare(findChild(rxmer, "statusStripe").color, theme.muted);
            compare(findChild(verification, "statusStripe").color, theme.statusComplete);
            verify(rxmer.Accessible.description.indexOf("Not used:") === 0);
            verify(verification.Accessible.description.includes("Automatic independent source comparison enabled."));
            host.presentation = {blocks: {
                rxmer: {status: "complete", reason: "Native measurement plan accepted."},
                verification: {status: "complete", reason: "Automatic independent source comparison enabled."}
            }};
            compare(findChild(rxmer, "statusStripe").color, theme.statusComplete);
            compare(findChild(verification, "statusStripe").color, theme.statusComplete);
        }

        function test_rejected_host_snapshot_preserves_admitted_readiness() {
            host.presentation = {blocks: {transmitter: {status: "complete", reason: "Admitted display"}}};
            compare(blockFor("transmitter").blockStatus, "complete");
            const accepted = workbench.presentation;
            presentationBudget.maximumBytes = presentationBudget.bytes;
            host.presentation = {blocks: {transmitter: {status: "attention", reason: "Candidate display"}}};
            verify(workbench.presentationRejected);
            compare(workbench.presentation, accepted);
            compare(blockFor("transmitter").blockStatus, "complete");
            compare(blockFor("transmitter").statusReason, "Admitted display");
        }

        function test_checked_open_rejection_preserves_hidden_dialog_and_recovers() {
            const popup = workbench.sectionDialogs.receiver;
            presentationBudget.maximumOpen = 0;
            verify(!workbench.openSection("receiver"));
            compare(popup.opened, false);
            presentationBudget.maximumOpen = window.fixtureOpenViews;
            verify(workbench.openSection("receiver"));
            tryCompare(popup, "opened", true);
            closeWithX(popup);
        }

        function test_reference_planes_and_distinct_route_roles() {
            const tx = blockFor("transmitter");
            const channel = blockFor("channel");
            const receiver = blockFor("receiver");
            compare(tx.heading, "CM Transmitter");
            compare(channel.heading, "Channel\nSimulator");
            compare(receiver.heading, "CMTS Receiver");
            verify(receiver.x + receiver.width < channel.x);
            verify(channel.x + channel.width < tx.x);
            compare(channel.x - receiver.x - receiver.width, tx.x - channel.x - channel.width);
            const data = findChild(workbench, "txChannelData");
            const received = findChild(workbench, "channelReceiverData");
            const control = findChild(workbench, "receiverControl");
            const measurement = findChild(workbench, "preEqualizationMeasurement");
            const verification = findChild(workbench, "receiverVerification");
            compare(data.role, "data");
            for (const name of ["txChannelData", "channelReceiverData", "sourceData", "rxmerMeasurement", "preEqualizationMeasurement", "receiverVerification", "configurationCollector", "receiverControl", "ucdControl", "profilesControl", "grantsControl"]) {
                const route = findChild(workbench, name);
                compare(route.comparison, false, name + " must use a solid line");
                compare(route.theme.muted, theme.muted);
            }
            compare(data.fromX, tx.x);
            compare(data.toX, channel.x + channel.width);
            compare(received.fromX, channel.x);
            compare(received.toX, receiver.x + receiver.width);
            verify(data.fromX > data.toX);
            verify(received.fromX > received.toX);
            compare(control.role, "control");
            compare(control.toX, receiver.x);
            compare(control.toY, receiver.y + receiver.height / 2);
            compare(control.fromY, control.toY);
            const group = findChild(workbench, "upstreamConfigurationGroup");
            verify(control.fromX > group.x && control.fromX < group.x + group.width);
            const collector = findChild(workbench, "configurationCollector");
            compare(collector.fromX, control.fromX);
            verify(collector.fromY < control.fromY && collector.toY > control.fromY);
            verify(collector.fromY > group.y && collector.toY < group.y + group.height);
            compare(findChild(workbench, "configurationControl"), null);
            compare(findChild(workbench, "upstreamConnectionLegend"), null);
            compare(measurement.role, "measurement");
            compare(verification.role, "verification");
            compare(measurement.toY, data.fromY);
            verify(measurement.toX > data.toX && measurement.toX < data.fromX);
            compare(verification.fromY, receiver.y);
            verify(verification.toY < verification.fromY);
            compare(findChild(workbench, "upstreamCorrectionLabel"), null);
            compare(findChild(workbench, "upstreamChannelLabel"), null);
            compare(findChild(workbench, "upstreamReceiverLabel"), null);
            verify(workbench.sectionDialogs.receiver.referencePlane.indexOf("received observations") >= 0);
            verify(workbench.sectionDialogs.preEqualization.referencePlane.indexOf("not a CMTS") >= 0);
        }

        function test_both_themes_update_routes_blocks_and_popups_data() {
            return [
                {
                    tag: "dark",
                    dark: true
                },
                {
                    tag: "light",
                    dark: false
                }
            ];
        }

        function test_both_themes_update_routes_blocks_and_popups(data) {
            theme.dark = data.dark;
            compare(findChild(workbench, "txChannelData").theme.muted, theme.muted);
            compare(findChild(workbench, "rxmerMeasurement").theme.muted, theme.muted);
            const group = findChild(workbench, "upstreamConfigurationGroup");
            compare(group.color, theme.workbenchConfigurationFill);
            compare(group.border.color, theme.accent);
            compare(group.radius, theme.workbenchConfigurationRadius);
            mouseClick(blockFor("transmitter"));
            const popup = workbench.sectionDialogs.transmitter;
            tryCompare(popup, "opened", true);
            compare(popup.background.color, theme.panel);
            compare(findChild(popup, "upstreamObservationSummary").color, theme.muted);
            verify(waitForRendering(popup.contentItem));
            closeWithX(popup);
            verify(waitForRendering(workbench));
        }

        function test_narrow_resize_keeps_geometry_and_scrolls_data() {
            return [
                {
                    tag: "dark",
                    dark: true
                },
                {
                    tag: "light",
                    dark: false
                }
            ];
        }

        function test_narrow_resize_keeps_geometry_and_scrolls(data) {
            theme.dark = data.dark;
            window.width = narrowWidth;
            window.height = narrowHeight;
            const viewport = findChild(workbench, "upstreamViewport");
            const tx = blockFor("transmitter");
            verify(viewport.compactViewport);
            compare(viewport.contentWidth, workbench.minimumDiagramWidth + theme.workbenchCanvasSideMargin);
            compare(viewport.contentHeight, workbench.minimumDiagramHeight + theme.workbenchCanvasBottomMargin);
            compare(findChild(workbench, "upstreamDiagram").scale, 1);
            verify(viewport.contentWidth > viewport.width);
            const scrollbar = findChild(workbench, "upstreamHorizontalScrollBar");
            tryVerify(function () {
                return scrollbar.visible;
            });
            // A real scrollbar drag must expose content beyond the left edge.
            mouseDrag(scrollbar, scrollbar.width / 4, scrollbar.height / 2, scrollbar.width / 2, 0);
            verify(viewport.contentX > 0);
            blockFor("source").forceActiveFocus(Qt.TabFocusReason);
            viewport.contentX = 0;
            tx.forceActiveFocus(Qt.TabFocusReason);
            verify(viewport.contentX > 0);
            keyClick(Qt.Key_Return);
            const popup = workbench.sectionDialogs.transmitter;
            tryCompare(popup, "opened", true);
            verify(popup.width <= window.width - popup.windowMargin * 2);
            verify(popup.height <= window.height - popup.windowMargin * 2);
            verify(waitForRendering(popup.contentItem));
            keyClick(Qt.Key_Escape);
            tryCompare(popup, "opened", false);
            tryCompare(tx, "activeFocus", true);
            window.width = desktopWidth + workbench.blockWidth;
            window.height = desktopHeight;
            verify(!viewport.compactViewport);
            compare(viewport.contentWidth, viewport.width);
            compare(viewport.contentHeight, viewport.height);
            const receiver = blockFor("receiver");
            const channel = blockFor("channel");
            compare(channel.x - receiver.x - receiver.width, tx.x - channel.x - channel.width);
        }

        function test_render_to_ignored_evidence() {
            wait(renderSettleDelayMs);
            compare(grabImage(workbench).width, workbench.width);
            grabImage(workbench).save("upstream-startup-dark.png");
            theme.dark = false;
            wait(renderSettleDelayMs);
            compare(grabImage(workbench).height, workbench.height);
            grabImage(workbench).save("upstream-startup-light.png");
            mouseClick(blockFor("receiver"));
            tryCompare(workbench.sectionDialogs.receiver, "opened", true);
            grabImage(window).save("upstream-receiver-light.png");
            closeWithX(workbench.sectionDialogs.receiver);
        }
    }
}
