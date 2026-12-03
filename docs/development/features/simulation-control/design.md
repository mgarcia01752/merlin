# Workbench Simulation Control

[Architecture](../../../architecture.md#requested-prbs-payload-length) · [Requirements](../../../requirements.md#req-prbs-length-01) · [Implementation checklist](../../checklist.md#task-prbs-length-01)

## Contracts and ownership

| Owner | Input and responsibility |
| --- | --- |
| Common Rust API in `crates/phy-api` | An execution policy of `{"mode":"allocation"}` or `{"mode":"payload","requested_bits":12000}`. Only the latter has a length. Positive integer bits are canonical. Units, including binary KiB and MiB, are entry/display choices. Reject zero, fractions, overflow and unsupported policies. |
| Downstream full-loop request, source and symbol packer in `crates/ofdm` | Count the accepted profile’s varying modulation and actual eligible cell positions. Use the packer’s pilot mask, control reservations and codeword boundaries. Plan each independently executed profile. Keep useful bits, transport fill, FEC and physical-symbol accounting distinct. Exact files retain every byte. Explicit file/fill targets and a user-selected payload length must agree. |
| Upstream simulation, resource grid and grant plan in `crates/ofdma` | Retain the admitted geometry, IUC loading, pilot families, coding and timing. Select enough synthetic repetitions under execution limits. An actual MAP or other unsupported schedule retains its existing admission error. Measured UCD or RxMER alone does not identify a captured MAP. |
| Direction-specific runtime controls and reports | Generate one continuous source prefix. Account meaningful generated, transmitted, recovered, compared, erroneous and outstanding bits independently. Padding never enters BER. Record completed physical units. Represent unavailable observations explicitly. |
| Direction project owners in `crates/pnm-input` | Store the policy under runtime options. Omitted policy defaults to allocation. Preserve original scientific documents, attachments and unknown-version rejection. Validate exported and reloaded requests before execution. |
| Qt main shell and native Python bindings | Use the direction-specific facade operations for validation, previews, lifecycle and results. Keep one policy per direction. The main workbench owns editable length and shows planned versus actual quantities. PRBS-TX retains its original source controls. |

The planning result describes the scope of its duration and carries only bounded scalar totals. Air time is distinct from wall time. Throughput uses meaningful bits and the stated modeled time interval. Unavailable metrics stay unavailable. Retention and scratch limits apply to calculated workloads before a run starts. Options are adopted only after admission; an invalid draft must prevent accidental execution of an older accepted amount.

### Continuous execution

The existing DS finite request, finite US batch, result reservations and finite source/project contracts assume a bounded end. Continuous execution requires streaming counters and bounded retention across batches, continuity of PRBS and physical timing, explicit finite-file exhaustion, and cancellable chunk admission. Track that as a separate milestone. A selectable finite mode must never imply continuous operation.

## Scientific references

The [upstream compliance matrix](../simplified-ofdma/compliance.md#compliance-matrix) maps PHYv3.1 I20 §§7.4.3, 7.4.5–7, 7.4.11, 7.4.16 and 8.2 and MULPIv3.1 I25 §§6.4.3–5 to mixed visits, shortening, padding and synthetic schedules. The [source register](../simplified-ofdma/compliance.md#source-register) identifies the applicable PHYv4.0 I07 delegation and the limits of MULPI issue verification. Downstream PHYv3.1 I20 §§7.5.5.5.1–2, 7.5.14.4 and 8.3.4.2–3 define the [packer’s pilot and NCP reservations](../symbol-packing/architecture.md#evidence). §7.5.4 Table 23 identifies the full downstream BCH/LDPC geometry. PHYv4.0 I07 §§7.2.5.4 and 7.3.5.4 delegate FEC to the 3.1 clause. MERLIN's [waveform transport](../../../user/payload-transport/README.md) can send a partial source using padding in a full information word. The separate [shortening codec](../fec-shortening/design.md#scope-and-pinned-evidence) is independently validated, and remains outside this waveform path. A request for a single meaningful bit does not imply a one-bit PHY codeword. OSSI capture semantics remain with the existing measurement adapters. Requested useful length, zero-length rejection and repeated simulator grants are simulator policies. Acceptance is bounded by the PHY modes actually admitted by MERLIN.

Qt presents actual progress before the calculated per-profile previews in the expanded panel. Downstream actual codewords count completely transmitted words, while upstream actual codewords count receiver decisions. A no-transmission opportunity can complete a scheduled grant. Keep these scopes visible in the workbench and native receipt.

## Validation

For each PHY check 0, 1, 7, 8, 12,000 and 8,388,608 meaningful bits, exact capacity, multiple words and symbols/grants and a final partial allocation. Verify valid requests against native emitted and independently compared data. For configurations exceeding a named execution limit check the explicit rejection. Include mixed loading, unavailable or immutable schedules, both upstream spacings, source seed and continuous prefix, finite file/fill agreement, pause/resume and early stop. Compare actual error count and denominator, treating zero comparisons as unavailable BER. Count BCH/LDPC, source fill, backend information fill and final transport padding only in their applicable scope.

Run Rust, installed Python and Qt on matching workbenches. Check direction isolation, new and legacy saved projects, original capture hashes and dedicated payload examples alongside all existing runnable examples. Exercise main-shell entry, invalid input, planned and actual totals, both themes and minimum viewport. Run formatting, applicable Clippy and the Qt public API boundary. Record actual commands/results and deferred suites before checking the associated official tasks.

## Execution traceability

The rows share the [execution architecture](../../../architecture.md#requested-prbs-payload-length). Acceptance remains with the [official checklist](../../checklist.md#task-prbs-length-01). The table preserves implementation status at the December 1 audit. The later [directional science receipts](validation.md#directional-scientific-acceptance-evidence) and [client receipts](validation.md#client-acceptance) record the subsequent implementation and validation.

| Architecture | Requirement | Checklist | Source | Tests | Evidence at the December 1 audit | Status |
| --- | --- | --- | --- | --- | --- | --- |
| Source and units | [REQ-PRBS-LENGTH-01](../../../requirements.md#req-prbs-length-01) | [PRBS-LENGTH-01](../../checklist.md#task-prbs-length-01) | [shared policy](../../../../crates/phy-api/src/execution.rs), [DS source](../../../../crates/ofdm/src/simulation/source/selection.rs), [US framer](../../../../crates/ofdma/src/transmitter/framing.rs) | [unit conversions](../../../../bindings/python/tests/test_execution_policy.py), [DS real loop](../../../../crates/ofdm/tests/api_full_loop.rs), [US real loop](../../../../crates/ofdma/tests/execution_policy.rs) | `3e2d7ef6` holds validation and retention accounting. `4ba6c895` adds native quantity conversion. | Partial. Verify source observation and finite file/fill. |
| Allocation planning | [REQ-EXEC-PLAN](../../../requirements.md#req-exec-plan) | [EXEC-PLAN](../../checklist.md#task-exec-plan) | [DS packer/plan](../../../../crates/ofdm/src/simulation/channel/execution.rs), [US plan](../../../../crates/ofdma/src/simulation/payload.rs) | [per-profile DS](../../../../crates/ofdm/tests/api_full_loop.rs), [spacing and fixed-map cases](../../../../crates/ofdma/tests/execution_policy.rs) | `c71c222c`, `62666cec`. In the 12,000-bit ideal US cases the 25 kHz configuration needs three grants and the 50 kHz configuration needs seven. The admitted resource bounds reject 1 MiB upstream. | Partial. Finish bounded DS preview and integrated consumer checks. |
| Runtime and independent comparison | [REQ-EXEC-RESULTS](../../../requirements.md#req-exec-results) | [EXEC-RESULTS](../../checklist.md#task-exec-results) | [DS runner](../../../../crates/ofdm/src/simulation/channel/runner.rs), [US report](../../../../crates/ofdma/src/simulation/report.rs) | [DS real loop](../../../../crates/ofdm/tests/api_full_loop.rs), [US independent transmitted prefix](../../../../crates/ofdma/tests/execution_policy.rs) | Native reports and focused vectors landed in the two directional commits above. | Partial. Integrate partial DS word/interleaving evidence and verify lifecycle counters. |
| Clients and saved projects | [REQ-EXEC-CLIENTS](../../../requirements.md#req-exec-clients) | [EXEC-CLIENTS](../../checklist.md#task-exec-clients) | [US Rust session](../../../../crates/ofdma/src/api/session.rs), [project](../../../../crates/pnm-input/src/project/upstream.rs), [native conversion](../../../../bindings/python/src/execution.rs) | [project round trips](../../../../crates/pnm-input/tests/project.rs), [native Python](../../../../bindings/python/tests/test_upstream_execution_policy.py) | `8b23dca6` exposes upstream policy to native Python. At this revision the main-shell control is still work in progress. | Partial. Both directions require installed API parity, Save/Open and real Qt execution and visual evidence. |

## EXEC-CLIENTS and EXEC-PLAN payload entry correction

A 1,000,000-bit request on the original upstream ideal 50 kHz project requires 507 grants at 1,976 meaningful bits per grant. At `6308b885` the Rust preview rejected it at the 256-grant **allocation-mode** limit before checking the workload. The same error appeared in the editor, detailed plan and run status. The repair belongs to [execution planning](../../checklist.md#task-exec-plan) and [workbench clients](../../checklist.md#task-exec-clients).

| Owner | Change and verification |
| --- | --- |
| [Upstream planner](../../../../crates/ofdma/src/simulation/request.rs) | Separate explicit allocation count admission from payload-generated scheduling. Preserve sample, demapper, decision, timeout and retained-report bounds. Compare the actual one-million-bit result to the request through the public API. |
| [Shared editor](../../../../apps/qt/qml/shell/directions/SimulationControl.qml) and [shell](../../../../apps/qt/qml/Main.qml) | Report each rejected submission once, keep its editable amount/unit and allow a corrected Apply. Distinguish prior results from the draft. Check immediate and worker failures, dismissal and subsequent polling in both directions. |
| [Upstream Qt adapter](../../../../apps/qt/src/upstream/workbench/execution_control.rs) | Use typed public planner errors to explain which resource prevented execution. Keep scientific capacity and accepted policy in Rust. Exercise the production window with the original upstream configuration. |

The [architecture](../../../architecture.md#requested-prbs-payload-length), [planning requirement](../../../requirements.md#req-exec-plan) and [client requirement](../../../requirements.md#req-exec-clients) govern this correction. It changes simulator admission and presentation. The existing scientific reference planes and modulation, FEC and scheduling geometry continue to apply.

## Long finite upstream payloads

[EXEC-US-LONG](../../checklist.md#task-exec-us-long) extends [REQ-EXEC-PLAN](../../../requirements.md#req-exec-plan) and [REQ-EXEC-RESULTS](../../../requirements.md#req-exec-results) under the [existing execution architecture](../../../architecture.md#requested-prbs-payload-length). The 100 MiB acceptance case uses the shipped ideal 50 kHz project. Native Rust owns the schedule, counters and results consumed by Qt and Python.

| Owner | Contract |
| --- | --- |
| [Planner](../../../../crates/ofdma/src/simulation/request.rs) | Calculate the required grants and totals without enumerating the schedule. Bound a single grant's scientific work. Preserve smaller explicit user budgets, fixed MAP admission, and checked arithmetic for source, sample epochs, grant identities and duration. |
| [Grant loop](../../../../crates/ofdma/src/simulation/run.rs) | Keep one source/verifier pair and control handle across grants. Accumulate progress, FEC flags and actual BER from every decoded word. Free detailed grant results past the retained prefix. Bound unstarted-grant detail on Stop. Preserve complete detail and prior timeouts on previously admitted schedules. Long schedules use a grant watchdog. |
| [Report reservation](../../../../crates/ofdma/src/simulation/report_retention.rs) and [recovery instruments](../../../../crates/ofdma/src/instruments/recovery.rs) | Distinguish whole-run totals from the bounded prefix. Bound future result storage before first transmission and report omitted detail explicitly. |
| [Qt execution view](../../../../apps/qt/src/upstream/workbench/execution_view.rs) and [native Python acceptance](../../../../bindings/python/tests/test_upstream_execution_policy.py) | Apply exact MiB input using the existing Rust API. Exercise Save/Open, complete totals, retained detail, Stop and oversized integer diagnostics. |

The scientific grant geometry, padding rules, receiver and independent verifier remain those in [scientific references](#scientific-references). Extending a finite payload changes simulator scheduling and result retention. It adds no new DOCSIS operating mode.

## Plan and progress popup

[EXEC-CLIENTS](../../checklist.md#task-exec-clients) · [REQ-EXEC-CLIENTS](../../../requirements.md#req-exec-clients) · [Execution architecture](../../../architecture.md#requested-prbs-payload-length)

The existing side button opens a read-only workbench popup for its direction. Preview opens the same window after successful planning. Apply accepts an edit without opening results. The desktop frame shows payload input, actions and the [live operational status](../../../architecture.md#workbench-block-readiness-rules) of the selected run. It clears live counters and the clock at terminal. The popup reads the active direction's backend snapshot, including elapsed time, calculated profile allocations and whole-run counters. Closing it discards its presentation copy. Reopening retrieves the backend's current or last result for the loaded session. Switching direction or loading a project dismisses the previous view. PRBS-RX and FEC remain the detailed recovery instruments.

## Upstream Simulation Setup

[WB-US-CONTROLS-01](../../checklist.md#task-wb-us-controls-01) updates the upstream presentation of the [finite execution policy](../../../architecture.md#upstream-simulation-setup). The footer uses the upstream session’s actual workbench identity to gate Setup. The startup placeholder, an explicitly created blank workbench, and a configured workbench are distinct. The editor shares the downstream payload fields and the direction-owned Plan / Progress viewer. It retains only tentative input and the bounded native preview.

The existing upstream preparation worker stages the complete IUC and policy against the same session and generation. Preview holds a separate plan. Apply commits the staged project and plan after checking the global simulation slot under the session lock. A cancelled, stale or rejected edit preserves the accepted state. Only an actual configuration change dirties the workbench and invalidates previous observations. [Requirement](../../../requirements.md#req-wb-us-controls-01) · [Native owner](../../../../apps/qt/src/upstream/workbench/simulation_setup.rs) · [Dialog](../../../../apps/qt/qml/shell/directions/UpstreamSimulationSetup.qml).

### Shared startup controls

[WB-RUN-CONTROLS-01](../../checklist.md#task-wb-run-controls-01) extends the upstream footer to both directions. Reuse DirectionRunControls, the setup dialog, ConfigurationRow, SimulationControl, ApplyCancelFooter and ExecutionDetailsDialog. Give each tab its own setup instance and native adapter. Open the policy editor in one action from the footer. Bind downstream to the existing native profile planning operation and keep the draft scoped to its session. Preserve the upstream joint IUC/policy transaction. [Architecture](../../../architecture.md#shared-workbench-run-controls).
