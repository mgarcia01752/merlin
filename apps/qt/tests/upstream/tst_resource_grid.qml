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
import "fixtures/ResourceGridFixture.js" as ResourceFixture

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
    ThemePalette {
        targetControl: dialog
        theme: theme
    }
    QtObject {
        id: host
        property var resourceGridState: ({})
    }
    Component { id: unopenedGrid; ResourceGridView {} }
    QtObject { id: newHost; property var resourceGridState: ({}) }
    ResourceGridView {
        id: view
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.top: parent.top
        theme: theme
        host: host
    }
    ResourceGridDialog {
        id: dialog
        theme: theme
        host: host
    }
    SignalSpy {
        id: querySpy
        target: view
        signalName: "viewRequested"
    }
    SignalSpy {
        id: grantSpy
        target: view
        signalName: "grantRequested"
    }
    SignalSpy {
        id: inspectionSpy
        target: view
        signalName: "cellInspected"
    }
    TestCase {
        id: tests
        name: "UpstreamResourceGridPresentation"
        when: windowShown
        readonly property real desktopWidth: 1200
        readonly property real desktopHeight: 960
        readonly property real narrowWidth: 640
        readonly property real narrowHeight: 480
        // Rust MAX_RESOURCE_GRID_CELLS from resources/view.rs; not a PHY limit.
        readonly property int acceptedMaximumCells: 16384
        readonly property int renderSettleDelayMs: 100
        readonly property int constantVisualItemBudget: 160
        readonly property int wheelZoomDelta: 120
        property var originals: []

        /* Load unchanged public DTO output from the documented Rust-process fixture. */
        function initTestCase() {
            originals = ResourceFixture.snapshots;
            compare(originals.length, 2);
            compare(originals[0].grid.cells.length, 204);
            compare(originals[1].grid.cells.length, 396);
        }

        /* Wrap a real accepted snapshot with application-only session/query ownership. */
        function stateFor(index) {
            return {
                status: "ready",
                reason: "",
                snapshot: originals[index],
                max_cells: acceptedMaximumCells,
                configuration_generation: String(originals[index].configuration_generation),
                session_token: index === 0 ? "configured-50k" : "configured-25k",
                snapshot_session_token: index === 0 ? "configured-50k" : "configured-25k",
                grants: [
                    {
                        grant_id: originals[0].grid.grant_id,
                        session_token: "configured-50k",
                        label: "50 kHz configured grant 17"
                    },
                    {
                        grant_id: originals[1].grid.grant_id,
                        session_token: "configured-25k",
                        label: "25 kHz configured grant 17"
                    }
                ]
            };
        }

        /* Reset application presentation state without inventing a queried scientific view. */
        function restoreOriginal(index) {
            host.resourceGridState = {
                status: "unavailable",
                reason: "No view selected"
            };
            host.resourceGridState = stateFor(index);
            tryCompare(view, "displayable", true);
            tryCompare(findChild(view, "resourceGridCanvas"), "paintedCellCount", originals[index].grid.cells.length);
        }

        function init() {
            presentationBudget.maximumBytes = window.fixturePresentationBytes;
            presentationBudget.maximumEntries = window.fixturePresentationEntries;
            presentationBudget.maximumOpen = window.fixtureOpenViews;
            dialog.close();
            window.width = desktopWidth;
            window.height = desktopHeight;
            theme.dark = true;
            view.allocationProfile = null;
            view.allocationSessionToken = "";
            view.plannedGrants = null;
            restoreOriginal(0);
            querySpy.clear();
            grantSpy.clear();
            inspectionSpy.clear();
        }

        /* Count actual visual objects; cell-count growth must not create QML cell delegates. */
        function visualItems(item) {
            let count = 1;
            for (const child of item.children) {
                count += visualItems(child);
            }
            return count;
        }

        function test_original_coordinates_roles_and_metadata_data() {
            return [
                {
                    tag: "50k-dark",
                    index: 0,
                    dark: true
                },
                {
                    tag: "50k-light",
                    index: 0,
                    dark: false
                },
                {
                    tag: "25k-dark",
                    index: 1,
                    dark: true
                },
                {
                    tag: "25k-light",
                    index: 1,
                    dark: false
                }
            ];
        }

        function test_original_coordinates_roles_and_metadata(data) {
            restoreOriginal(data.index);
            theme.dark = data.dark;
            wait(renderSettleDelayMs);
            const canvas = findChild(view, "resourceGridCanvas");
            const image = grabImage(canvas);
            const snapshot = originals[data.index];
            const grid = snapshot.grid;
            for (const role of ["data", "complementary", "known_pilot", "zero_loaded", "excluded", "unallocated"]) {
                const cell = grid.cells.find(cell => cell.role === role);
                const rectangle = view.cellRectangle(cell);
                compare(image.pixel(Math.round(rectangle.x + rectangle.width / 2), Math.round(rectangle.y + rectangle.height / 2)), view.roleColor(role));
                compare(view.cellAt(rectangle.x + rectangle.width / 2, rectangle.y + rectangle.height / 2), cell);
            }
            const exclusion = view.cellRectangle(grid.cells[0]);
            const pilot = view.cellRectangle(grid.cells[1]);
            compare(grid.cells[0].physical_carrier, data.index === 0 ? 99 : 199);
            fuzzyCompare(exclusion.y - pilot.y, canvas.cellHeight, 0.001);
            compare(grid.cells[0].frame_symbol, 0);
            compare(grid.cells[0].grant_symbol, 6);
            compare(grid.cells[0].prefix_start_sample, data.index === 0 ? 16960 : 29248);
            const metadata = findChild(view, "resourceGridMetadata").text;
            verify(metadata.indexOf("Full-frame coded bits " + grid.frame_bits) >= 0);
            verify(metadata.indexOf("Full-grant coded bits " + grid.grant_bits) >= 0);
            verify(metadata.indexOf("Absolute frame 12") >= 0);
            verify(metadata.indexOf("Transmission planned " + (data.index === 0 ? "false" : "true")) >= 0);
            verify(findChild(view, "resourceGridStatus").text.indexOf("before Pre-Eq C") >= 0);
        }

        function test_click_inspects_unchanged_cell_and_context() {
            const canvas = findChild(view, "resourceGridCanvas");
            const cell = originals[0].grid.cells[2];
            const rectangle = view.cellRectangle(cell);
            mouseClick(findChild(view, "resourceGridNavigation"), rectangle.x + rectangle.width / 2, rectangle.y + rectangle.height / 2);
            compare(inspectionSpy.count, 1);
            compare(inspectionSpy.signalArguments[0][0], cell);
            compare(inspectionSpy.signalArguments[0][1].session_token, "configured-50k");
            compare(inspectionSpy.signalArguments[0][1].configuration_generation, "1");
            compare(view.inspectedCell.visit_index, 72);
            compare(view.inspectedCell.frame_bit_offset, 247);
            compare(view.inspectedCell.grant_bit_offset, 575);
            verify(findChild(view, "resourceCellInspection").text.indexOf('"physical_carrier": 101') >= 0);
            view.inspectAt(0, 0);
            compare(inspectionSpy.count, 1);
            verify(canvas.paintedCellCount > 0);
            const stale = stateFor(0);
            stale.configuration_generation = "2";
            host.resourceGridState = stale;
            view.inspectAt(rectangle.x + rectangle.width / 2, rectangle.y + rectangle.height / 2);
            compare(inspectionSpy.count, 1);
            compare(view.inspectedCell, null);
        }

        function test_wheel_zoom_requests_nonzero_original_window_and_freezes() {
            const pointer = findChild(view, "resourceGridNavigation");
            const canvas = findChild(view, "resourceGridCanvas");
            mouseWheel(pointer, view.leftAxisMargin + canvas.plotWidth / 2, view.topAxisMargin + canvas.plotHeight / 2, 0, wheelZoomDelta);
            compare(querySpy.count, 1);
            const request = querySpy.signalArguments[0][0];
            compare(Object.keys(request).sort().join(","), "carrier_count,first_carrier,first_symbol,frame_index,max_cells,symbol_count");
            compare(request.first_symbol, 2);
            compare(request.symbol_count, 3);
            compare(request.first_carrier, 108);
            compare(request.carrier_count, 17);
            compare(request.max_cells, acceptedMaximumCells);
            compare(querySpy.signalArguments[0][1].session_token, "configured-50k");
            tryCompare(canvas, "paintedCellCount", 0);
            compare(view.displayable, false);
            compare(findChild(view, "resourceZoomIn").enabled, false);
            view.inspectAt(view.leftAxisMargin + 1, view.topAxisMargin + 1);
            compare(inspectionSpy.count, 0);
            // A real but differently bounded old snapshot cannot acknowledge this query.
            host.resourceGridState = stateFor(0);
            compare(view.displayable, false);
            compare(originals[0].grid.first_symbol, 0);
            compare(originals[0].grid.cells.length, 204);
        }

        function test_matching_owned_original_view_acknowledges_boundary_pan() {
            const pointer = findChild(view, "resourceGridNavigation");
            pointer.forceActiveFocus(Qt.TabFocusReason);
            keyClick(Qt.Key_Left);
            compare(querySpy.count, 1);
            compare(querySpy.signalArguments[0][0].first_symbol, 0);
            compare(querySpy.signalArguments[0][0].first_carrier, 99);
            compare(view.displayable, false);
            host.resourceGridState = stateFor(0);
            tryCompare(view, "displayable", true);
            compare(view.pendingWindow, null);
            compare(view.pendingWindowContext, null);
        }

        function test_pointer_pan_keyboard_full_span_and_frame_requests() {
            const pointer = findChild(view, "resourceGridNavigation");
            const canvas = findChild(view, "resourceGridCanvas");
            mouseDrag(pointer, view.leftAxisMargin + canvas.plotWidth / 2, view.topAxisMargin + canvas.plotHeight / 2, 0, canvas.cellHeight * 2);
            compare(querySpy.count, 1);
            compare(querySpy.signalArguments[0][0].first_carrier, 101);
            restoreOriginal(0);
            pointer.forceActiveFocus(Qt.TabFocusReason);
            keyClick(Qt.Key_Up);
            compare(querySpy.count, 2);
            compare(querySpy.signalArguments[1][0].first_carrier, 133);
            restoreOriginal(1);
            mouseClick(findChild(view, "resourceFullCarriers"));
            const full = querySpy.signalArguments[2][0];
            compare(full.first_carrier, 0);
            compare(full.carrier_count, 4096);
            compare(full.symbol_count, 4);
            verify(full.symbol_count * full.carrier_count <= full.max_cells);
            compare(originals[1].grid.frame_bits, 712);
            restoreOriginal(0);
            const frame = findChild(view, "resourceFrameChoice");
            compare(frame.from, 0);
            compare(frame.to, 1);
            mouseClick(frame.down.indicator);
            compare(querySpy.signalArguments[3][0].frame_index, 0);
        }

        function test_real_grant_session_selection_rejects_late_snapshot() {
            const combo = findChild(view, "resourceGrantChoice");
            mouseClick(combo);
            keyClick(Qt.Key_End);
            keyClick(Qt.Key_Return);
            compare(grantSpy.count, 1);
            compare(grantSpy.signalArguments[0][0], 17);
            compare(grantSpy.signalArguments[0][1].session_token, "configured-50k");
            compare(grantSpy.signalArguments[0][1].target_session_token, "configured-25k");
            compare(view.displayable, false);
            compare(combo.enabled, false);
            host.resourceGridState = stateFor(0);
            compare(view.displayable, false);
            host.resourceGridState = stateFor(1);
            tryCompare(view, "displayable", true);
            compare(view.grid.frame_bits, 712);
            const late = stateFor(1);
            late.snapshot = originals[0];
            late.snapshot_session_token = "configured-50k";
            host.resourceGridState = late;
            compare(view.displayable, false);
            compare(view.inspectedCell, null);
            compare(view.cellAt(view.leftAxisMargin + 1, view.topAxisMargin + 1), null);
        }

        function test_unavailable_stale_and_over_budget_have_no_cells_data() {
            return [
                {
                    tag: "unavailable",
                    kind: "unavailable"
                },
                {
                    tag: "loading",
                    kind: "loading"
                },
                {
                    tag: "error",
                    kind: "error"
                },
                {
                    tag: "stale-generation",
                    kind: "stale"
                },
                {
                    tag: "missing-snapshot",
                    kind: "missing"
                },
                {
                    tag: "query-budget",
                    kind: "budget"
                }
            ];
        }

        function test_unavailable_stale_and_over_budget_have_no_cells(data) {
            const state = stateFor(0);
            if (data.kind === "stale") {
                state.configuration_generation = "2";
            } else if (data.kind === "missing") {
                state.snapshot = null;
            } else if (data.kind === "budget") {
                state.max_cells = 1;
            } else {
                state.status = data.kind;
                state.reason = "Host " + data.kind;
            }
            host.resourceGridState = state;
            compare(view.displayable, false);
            const canvas = findChild(view, "resourceGridCanvas");
            tryCompare(canvas, "paintedCellCount", 0);
            compare(view.cellAt(view.leftAxisMargin + 1, view.topAxisMargin + 1), null);
            compare(findChild(view, "resourceGridMetadata").visible, false);
            verify(findChild(view, "resourceCellInspection").text.indexOf("Select a reported cell") === 0);
        }

        function test_rejected_host_snapshot_preserves_grid_and_freezes_actions() {
            const accepted = view.state;
            const grid = view.grid;
            presentationBudget.maximumBytes = presentationBudget.bytes;
            host.resourceGridState = stateFor(1);
            verify(view.presentationRejected);
            compare(view.state, accepted);
            compare(view.grid, grid);
            compare(view.actionsEnabled, false);
            view.zoom(view.zoomInFactor, 0.5, 0.5);
            compare(querySpy.count, 0);
            compare(view.cellAt(view.leftAxisMargin + 1, view.topAxisMargin + 1), null);
            verify(findChild(view, "resourceGridStatus").text.indexOf("Presentation limits") === 0);
        }

        function test_rejected_pending_request_and_inspection_emit_no_action() {
            const grid = view.grid;
            presentationBudget.maximumBytes = presentationBudget.bytes;
            view.requestWindow(grid.first_symbol, grid.symbol_count, grid.first_carrier, grid.carrier_count, grid.frame_index);
            verify(view.presentationRejected);
            compare(view.pendingWindow, null);
            compare(querySpy.count, 0);
            compare(view.grid, grid);
            compare(view.inspectedCell, null);
            view.inspectAt(view.leftAxisMargin + 1, view.topAxisMargin + 1);
            compare(inspectionSpy.count, 0);
        }

        /* A locally rejected edit must keep the visible frame aligned with its grid. */
        function test_rejected_frame_edit_restores_accepted_selector() {
            const grid = view.grid;
            const selector = findChild(view, "resourceFrameChoice");
            compare(selector.value, grid.frame_index);
            verify(selector.to > selector.from);
            presentationBudget.maximumBytes = presentationBudget.bytes;
            mouseClick(selector.down.indicator);
            verify(view.presentationRejected);
            compare(querySpy.count, 0);
            compare(view.grid, grid);
            compare(selector.value, grid.frame_index);
        }

        // Exact public grid fields from the ideal-25khz Workbench, queried with a one-cell viewport.
        // All windows share the frame/base grant. Their original counts and cells are kept separately.
        function mapInput() {
            const input = {"profile":{"iuc":5,"selected_iuc":5,"fft_bins":4096,"spacing_hz":25000,"spans":[{"first":0,"last":147,"role":"fixed_guard","source":"phy.fixed_fft_guard"},
                    {"first":148,"last":255,"role":"excluded","source":"unknown_exclusion_provenance"},
                    {"first":256,"last":383,"role":"eligible","source":"effective.profile"},
                    {"first":384,"last":1055,"role":"unused","source":"effective_ucd.unused_bands"},
                    {"first":1056,"last":3947,"role":"excluded","source":"unknown_exclusion_provenance"},
                    {"first":3948,"last":4095,"role":"fixed_guard","source":"phy.fixed_fft_guard"}]},"samples":{"0":0,"148":3700000,"256":6400000,"320":8000000,"383":9575000,"384":9600000},"reference":{"format":"merlin.upstream.resource_grid","schema_version":1,"configuration_generation":2,"transmission_planned":true,"grid":{"reference_plane":"configured_cm_transmit_resources","grant_id":1,"grant_epoch_sample":0,"grant_first_frame":0,"grant_frames":2,"profile_id":5,"iuc":5,"frame_index":0,"absolute_frame":0,"frame_prefix_sample":0,"frame_symbols":6,"fft_samples":4096,"sample_rate_hz":102400000,"spacing_hz":25000,"prefix_samples":192,"rolloff_samples":64,"symbol_stride_samples":4288,"first_symbol":0,"symbol_count":1,"first_carrier":384,"carrier_count":1,"frame_bits":2558,"grant_bits":5116,"full_frame_visits":576,"counts":{"data":0,"complementary":0,"known_pilot":0,"zero_loaded":0,"excluded":0,"unallocated":1},"cells":[{"frame_symbol":0,"grant_symbol":0,"physical_carrier":384,"prefix_start_sample":0,"useful_start_sample":192,"role":"unallocated","minislot_index":null,"pilot_pattern":null,"configured_data_loading":null,"grant_selected":false,"visit_index":null,"cell_loading":null,"amplitude_gain":null,"frame_bit_offset":null,"grant_bit_offset":null}]}},"windows":{"0":[{"data":0,"complementary":0,"known_pilot":0,"zero_loaded":0,"excluded":1,"unallocated":0},
                    {"frame_symbol":0,"grant_symbol":0,"physical_carrier":0,"prefix_start_sample":0,"useful_start_sample":192,"role":"excluded","minislot_index":null,"pilot_pattern":null,"configured_data_loading":null,"grant_selected":false,"visit_index":null,"cell_loading":null,"amplitude_gain":null,"frame_bit_offset":null,"grant_bit_offset":null}],"148":[{"data":0,"complementary":0,"known_pilot":0,"zero_loaded":0,"excluded":1,"unallocated":0},
                    {"frame_symbol":0,"grant_symbol":0,"physical_carrier":148,"prefix_start_sample":0,"useful_start_sample":192,"role":"excluded","minislot_index":null,"pilot_pattern":null,"configured_data_loading":null,"grant_selected":false,"visit_index":null,"cell_loading":null,"amplitude_gain":null,"frame_bit_offset":null,"grant_bit_offset":null}],"256":[{"data":0,"complementary":0,"known_pilot":1,"zero_loaded":0,"excluded":0,"unallocated":0},
                    {"frame_symbol":0,"grant_symbol":0,"physical_carrier":256,"prefix_start_sample":0,"useful_start_sample":192,"role":"known_pilot","minislot_index":0,"pilot_pattern":8,"configured_data_loading":4,"grant_selected":true,"visit_index":0,"cell_loading":0,"amplitude_gain":1,"frame_bit_offset":0,"grant_bit_offset":0}],"320":[{"data":0,"complementary":0,"known_pilot":0,"zero_loaded":1,"excluded":0,"unallocated":0},
                    {"frame_symbol":0,"grant_symbol":0,"physical_carrier":320,"prefix_start_sample":0,"useful_start_sample":192,"role":"zero_loaded","minislot_index":4,"pilot_pattern":0,"configured_data_loading":0,"grant_selected":true,"visit_index":null,"cell_loading":0,"amplitude_gain":null,"frame_bit_offset":null,"grant_bit_offset":null}],"384":[{"data":0,"complementary":0,"known_pilot":0,"zero_loaded":0,"excluded":0,"unallocated":1},
                    {"frame_symbol":0,"grant_symbol":0,"physical_carrier":384,"prefix_start_sample":0,"useful_start_sample":192,"role":"unallocated","minislot_index":null,"pilot_pattern":null,"configured_data_loading":null,"grant_selected":false,"visit_index":null,"cell_loading":null,"amplitude_gain":null,"frame_bit_offset":null,"grant_bit_offset":null}]}};
            input.profile.carrier_centers_hz = new Array(input.profile.fft_bins);
            for (const bin in input.samples)
                input.profile.carrier_centers_hz[Number(bin)] = input.samples[bin];
            return input;
        }
        function oneCellState(input, bin) {
            const snapshot = input.reference;
            const grid = Object.assign({}, snapshot.grid, {first_carrier:bin, counts:input.windows[bin][0],
                cells:[input.windows[bin][1]]});
            return Object.assign({}, stateFor(0), {configuration_generation:String(snapshot.configuration_generation),
                snapshot:Object.assign({}, snapshot, {grid:grid})});
        }

        function test_map_selected_cell_ucd_provenance_and_capacity_data() {
            return [{tag:"guard", bin:0, mask:"FFT guard", role:"excluded", bits:"unavailable"},
                {tag:"unknown-cause", bin:148, mask:"Excluded · cause unknown", role:"excluded", bits:"unavailable"},
                {tag:"pilot", bin:256, mask:"Eligible", role:"known_pilot", bits:"0"},
                {tag:"zero", bin:320, mask:"Eligible", role:"zero_loaded", bits:"0"},
                {tag:"unused", bin:384, mask:"Unused", role:"unallocated", bits:"unavailable"}];
        }
        function test_map_selected_cell_ucd_provenance_and_capacity(data) {
            const input = mapInput();
            const envelope = oneCellState(input, data.bin);
            view.allocationProfile = input.profile;
            view.allocationSessionToken = envelope.session_token;
            // Native ExperimentOptions.grants = 2 preserves this base-grant snapshot.
            view.plannedGrants = "2";
            host.resourceGridState = envelope;
            tryVerify(() => !!view.mapDetails && view.displayable);
            const cell = envelope.snapshot.grid.cells[0];
            const rectangle = view.cellRectangle(cell);
            view.inspectAt(rectangle.x + rectangle.width / 2, rectangle.y + rectangle.height / 2);
            compare(view.inspectedCell.role, data.role);
            verify(view.mapDetails.selection.includes("Prefix sample " + cell.prefix_start_sample));
            verify(view.mapDetails.scope.includes("Whole schedule: 2 grants"));
            verify(view.mapDetails.scope.includes("2 frames/base grant"));
            verify(view.mapDetails.capacity.includes("Viewport 1 cell   ·"));
            verify(view.mapDetails.capacity.includes("Full frame 2558 coded bits"));
            verify(view.mapDetails.capacity.includes("Base grant 5116 coded bits"));
            verify(view.mapDetails.selection.includes("Cell coded bits " + data.bits));
            verify(view.mapDetails.selection.includes("UCD " + data.mask));
            verify(view.mapDetails.selection.includes(String(input.samples[data.bin] / 1000000) + " MHz"));
            compare(view.mapDetails.legend[0].name, data.mask);
            compare(view.mapDetails.spans[0].first, data.bin);
            compare(view.mapDetails.spans[0].last, data.bin);
            compare(inspectionSpy.count, 1);
        }

        function test_map_rejects_foreign_profile_and_preserves_unaligned_resource_roles() {
            // Original typed-only 50 kHz fixture from api_resource_grid.rs / effective_profile.rs.
            const typed = {fft_bins:2048, spacing_hz:50000, iuc:9, selected_iuc:9, carrier_centers_hz:null,
                spans:[{first:0,last:98,role:"unallocated",source:"typed.profile"},
                    {first:99,last:99,role:"excluded",source:"unknown_exclusion_provenance"},
                    {first:100,last:131,role:"eligible",source:"effective.profile"},
                    {first:132,last:2047,role:"unallocated",source:"typed.profile"}]};
            view.allocationProfile = typed;
            view.allocationSessionToken = "foreign";
            compare(view.mapDetails, null);
            view.allocationSessionToken = stateFor(0).session_token;
            tryVerify(() => !!view.mapDetails);
            const cell = originals[0].grid.cells.find(cell => cell.physical_carrier === 99);
            const area = view.cellRectangle(cell);
            view.inspectAt(area.x + area.width / 2, area.y + area.height / 2);
            verify(view.mapDetails.selection.includes("UCD Excluded · cause unknown"));
            verify(!view.mapDetails.selection.includes("MHz"));
            compare(view.inspectedCell.role, "excluded");
            view.allocationSessionToken = "another-project";
            compare(view.mapDetails, null);
            compare(view.inspectedCell.role, "excluded");
            view.allocationSessionToken = stateFor(0).session_token;
            view.allocationProfile = Object.assign({}, typed, {iuc:13});
            compare(view.mapDetails, null);
        }
        function test_map_draws_ucd_strip_and_actual_resource_color_separately_data() {
            return [{tag:"dark",dark:true},{tag:"light",dark:false}];
        }
        function test_map_draws_ucd_strip_and_actual_resource_color_separately(data) {
            theme.dark = data.dark;
            const input = mapInput();
            const envelope = oneCellState(input, 384);
            view.allocationProfile = input.profile;
            view.allocationSessionToken = envelope.session_token;
            host.resourceGridState = envelope;
            tryVerify(() => !!view.mapDetails);
            const canvas = findChild(view, "resourceGridCanvas");
            const cell = view.cellRectangle(view.grid.cells[0]);
            const y = cell.y + cell.height / 2;
            const stripe = canvas.mapToItem(window, view.leftAxisMargin - view.allocationStripeGap - view.allocationStripeWidth / 2, y);
            const resource = canvas.mapToItem(window, cell.x + cell.width / 2, y);
            tryVerify(() => {
                const image = grabImage(window);
                return Qt.colorEqual(image.pixel(stripe.x,stripe.y),view.maskColor("unused"))
                    && Qt.colorEqual(image.pixel(resource.x,resource.y),view.roleColor("unallocated"));
            });
        }

        function test_frame_text_matches_the_admitted_original_value_data() {
            return [{tag: "dark", dark: true}, {tag: "light", dark: false}];
        }
        function test_frame_text_matches_the_admitted_original_value(data) {
            theme.dark = data.dark;
            newHost.resourceGridState = {};
            const opened = createTemporaryObject(unopenedGrid, window.contentItem, {theme: view.theme, host: newHost});
            verify(opened !== null);
            newHost.resourceGridState = oneCellState(mapInput(), 384);
            tryCompare(opened, "displayable", true);
            const field = findChild(opened, "resourceFrameChoice");
            compare(field.value, opened.grid.frame_index);
            tryCompare(field.contentItem, "text", String(opened.grid.frame_index));
        }

        function test_wide_identity_tokens_never_use_numeric_conversion() {
            compare(view.sameIdentity("9007199254740992", "9007199254740993"), false);
            compare(view.sameIdentity("18446744073709551615", "18446744073709551615"), true);
            compare(view.scalar("18446744073709551615"), "18446744073709551615");
            compare(view.sameIdentity(null, null), false);
        }

        function test_constant_visual_object_budget_and_resize_data() {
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

        function test_constant_visual_object_budget_and_resize(data) {
            theme.dark = data.dark;
            const firstCount = visualItems(view);
            console.info("ResourceGrid visual items:", firstCount, "for 204 and 396 reported cells");
            verify(firstCount < constantVisualItemBudget);
            restoreOriginal(1);
            compare(visualItems(view), firstCount);
            compare(findChild(view, "resourceGridCanvas").children.length, 1);
            window.width = narrowWidth;
            window.height = narrowHeight;
            verify(dialog.openChecked());
            tryCompare(dialog, "opened", true);
            tryVerify(function () {
                return dialog.width <= window.width - dialog.windowMargin * 2;
            });
            tryVerify(function () {
                return dialog.height <= window.height - dialog.windowMargin * 2;
            });
            const scroller = dialog.contentItem;
            tryVerify(function () {
                return scroller.contentItem.contentHeight > scroller.height;
            });
            const scrollbar = scroller.ScrollBar.vertical;
            mouseDrag(scrollbar, scrollbar.width / 2, scrollbar.height / 5, 0, scrollbar.height / 2);
            verify(scroller.contentItem.contentY > 0);
            keyClick(Qt.Key_Escape);
            tryCompare(dialog, "opened", false);
        }

        function test_render_real_public_grid() {
            wait(renderSettleDelayMs);
            grabImage(view).save("upstream-resource-grid-dark.png");
            theme.dark = false;
            wait(renderSettleDelayMs);
            grabImage(view).save("upstream-resource-grid-light.png");
        }
    }
}
