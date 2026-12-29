# Unchecked-item review

For the current priorities and audit procedure see the [current reconciliation](#current-checklist-reconciliation).

Reviewed on 2026-11-08 against the current checkout. This is an evidence snapshot;
the [official checklist](checklist.md) remains the source of completion status.
This historical snapshot predates the complete RUN and ARCH-05/06/07 milestone; see the
[current checklist](checklist.md#configurable-duration-reference-run) for updates.
All30 originally unchecked parent items were reviewed at that baseline. None was found fully
complete under its existing requirement. Completed components inside seven
partial items are now explicit checked substeps, rather than hidden behind an
unchecked umbrella entry. Requirements and stable IDs are preserved.

This audit changes documentation only. It does not implement missing stages or
promote a short reference experiment into a duration-based channel runner.

## Architecture and simulation stages

| Item | Evidence already present | Why the parent stays open |
| --- | --- | --- |
| ARCH-05 | `simulation/test_points/{model,observer}.rs` provides typed events, stage/range selection and finite budgets; observer tests serialize selected events in test-owned sinks. | No maintained export adapter is exposed through the CLI or another application adapter. Test serialization is supporting evidence, not the missing export feature. |
| ARCH-06 | Pilot, PLC, waveform and payload observation tests compare retained values and stage history; payload tests include disabled, enabled, failed and exhausted callbacks. | Source/noise RNG stages have no common probe producer/invariance coverage. Generating seeded input before observing a downstream stage does not verify RNG observation. |
| ARCH-07 | `signal_processing/modulation/interleaving/mod.rs` exposes composed label encoding and inverse LLR permutation for16/256-QAM. | Parity, twist and demultiplexing remain combined in `build_permutation`; intermediate forward/reverse APIs are missing. |
| FEC-03 | `fec-codec/src/parameters.rs`, `concatenated.rs` and codec tests establish payload BCH14232/14400 and short16200 rate8/9 LDPC. NCP/PLC use separate control codecs. | Additional downstream payload modes and their shortening rules are not implemented. Separate control codecs do not complete this payload requirement. |
| QAM-02 | `signal_processing/modulation/qam.rs` maps label-ordered references; `soft_bits.rs` produces soft LLRs. | A standalone nearest-symbol hard slicer with explicit tie policy and distance/error results is absent. |
| QAM-03 | `interleaving/parameters.rs` supports short8/9 uniform16/256-QAM; mapping tables extend through16384-QAM. | Other orders still lack complete verified coding-bit rules, padding/shortening and placement. |
| QAM-04 | `profile/` supports analytical profile handling; uniform256-QAM transport is implemented. | Mixed per-carrier data transport and independent high-order interoperability vectors are missing. Analytical profiles do not supply this coding chain. |
| NCP-03 | `transmission/ncp/` supports real field FEC/CRC and receiver pointer discovery; payload admission checks live received configuration. | The fixed session rejects unsupported activation/profile changes instead of implementing dynamic switching. |
| LAYOUT-03 | `transmission/layout/physical.rs` validates caller-supplied additional continuous pilots. | Generation of those positions from the full PHY placement rules is absent; fixture positions remain explicit/synthetic. |
| WAVE-RX-05 | `signal_processing/receiver/{timing,equalization,extraction}.rs` supports known timing/response and actual received-bin extraction. | Known-reference compensation and noiseless recovery do not establish nonideal synchronization or channel estimation. |

The existing FEC-01/FEC-02, BITS-01, QAM-01, NCP-01/NCP-02 and waveform
completion marks already describe the implemented subset correctly. They were
not left unchecked. See [modulation scope](../reference/ofdm-support.md) for the
separation between available maps and a complete coding/placement chain.

## Duration-based channel runner

| Item | Evidence already present | Why the parent stays open |
| --- | --- | --- |
| RUN-01 | `simulation/payload/{transmitter,receiver,reference,link}.rs` and `simulation/waveform/` separate TX/RX state and bounded reference composition. | The duration-based runner/lifecycle owner under the planned `simulation/channel/` is not implemented. |
| RUN-02 | Continuous stateful stages, bounded sample blocks and `transmission/timing.rs::one_second_timing` exist. | The helper remains fixed to one second; there is no user-duration channel loop or checked64-bit duration plan. |
| RUN-03 | Payload collector/interleavers/PLC owners preserve history; PRBS tests verify chunk/codeword/period continuity; transport tests cross PHY resets and drain. | These components have not been composed and verified over duration-runner observation boundaries and longer intervals. |
| RUN-04 | The reference verifier preserves source/channel identities, warm-up/drain counts, recovered word comparisons and pending bits. | It rejects incomplete recovery; it does not provide the full duration-runner accounting for complete, incomplete and excluded payloads. |
| RUN-05 | `payload_waveform.rs` exercises both spacings with real NCP and waveform recovery. Four PRBS payloads per spacing yield56928 compared bits, zero errors and actual decoder outcomes/iterations. | No duration-based results/lifecycle exists in which to retain equivalent success/failure/incomplete accounting. |
| RUN-06 | Reference workloads and probe output are bounded. The older16-QAM coding runner supports cancellation/runtime budgets and completed-trial retention. | The waveform channel verifier does not implement that cancellation/partial-result lifecycle. The older coding runner is a different execution path. |
| RUN-07 | `run_payload_waveform_with_source` is a public bounded reference API; the CLI exposes the older `simulate` and `evaluate` commands. | No duration-channel API/CLI command with shared lifecycle results exists yet. |
| RUN-08 | The PRBS waveform example and source/transport design guides include repeatable settings, Mermaid and math. | They describe the short verifier, not a duration-based CLI path with a one-second default. |

The verified short example is a foundation for these items, not evidence that
its advertised512-symbol/16-payload workload supports arbitrary duration.
Completed constituent steps are checked under RUN-01, RUN-03, RUN-05 and RUN-08.

## Impairments, adapters and later scope

| Item | Evidence already present | Why the parent stays open |
| --- | --- | --- |
| MODEL-04 | `signal_processing/channel/reference.rs` supplies unity sample transfer; cell-domain AWGN exists in `signal_processing/noise/`. | Nonideal waveform channel models and their reference-plane validation are missing. |
| MODEL-05 | Scenario types preserve supplied channel observations; the waveform receiver accepts a known reference response. | A measurement-driven waveform channel/receiver-estimation path with verified residual-noise ownership is absent. |
| MODEL-06 | Analytical evaluation and measured per-carrier noise exist in the older coding experiment. | They are not the applied-profile, temporally associated full waveform/FEC channel run required here. |
| MODEL-07 | Temporal association preserves capture timing/grids. | No independently validated temporal/burst impairment generator is implemented. |
| QA-04 | The existing gate already discovers workspace tests and builds/smokes the current CLI. | Additional channel commands/export adapters do not yet exist to add their specific smoke tests and contracts. |
| QA-05 | Locally transcribed arithmetic/reference vectors and internal integration tests exist. | Independent externally produced full-channel interoperability vectors are not available. |
| QA-06 | Linux pinned-toolchain validation exists. | There is no Windows/macOS runtime validation or CI workflow in this checkout. |
| QA-07 | Version and guarded Git/release helpers exist. | There are no native installers or configured automatic publication workflow. |
| API-01 | Public Rust operations are designed for future adapters. | No optional Python binding crate or Python runtime tests exist. |
| UI-01 | Simulation modules remain independent of presentation. | No Qt presentation component exists; this is deliberately deferred. |
| LATER-01 | Downstream OFDM is the active scope. | OFDMA design/implementation is deliberately deferred. |
| LATER-02 | The current architecture models one fixed downstream channel. | Channel bonding, multi-channel simulation and FDX-specific operation require separate future design/validation. |

## Validation of this review

Evidence paths and original item coverage were checked. All19 focused Rust
tests passed, rechecking selection/budgets, payload observer invariance, stateful payload
transport, actual seeded/PRBS waveform recovery, PRBS vectors/continuity and bit
interleaving. These tests validate the cited foundations; they do not complete
the missing adapter, duration runner or broader PHY support. Documentation links,
code fences, original parent IDs/statuses and whitespace are checked separately.
Linux is the verified host; no new platform/runtime claim follows from this audit.

## Current checklist reconciliation

| Local performance study | Disposition |
| --- | --- |
| [CPU-FEC-01](checklist.md#task-cpu-fec-01), [CPU-FEC-02](checklist.md#task-cpu-fec-02), [CPU-FEC-03](checklist.md#task-cpu-fec-03), [CPU-FEC-04](checklist.md#task-cpu-fec-04), [CPU-FEC-05](checklist.md#task-cpu-fec-05), [CPU-FEC-06](checklist.md#task-cpu-fec-06), [CPU-FEC-07](checklist.md#task-cpu-fec-07), [CPU-FEC-08](checklist.md#task-cpu-fec-08), [CPU-FEC-09](checklist.md#task-cpu-fec-09), [CPU-FEC-10](checklist.md#task-cpu-fec-10), [CPU-FEC-11](checklist.md#task-cpu-fec-11), [CPU-FEC-12](checklist.md#task-cpu-fec-12) | The [study](features/cpu-fec/design.md) records each experiment. CPU-FEC-10 remains open for [53 historical mismatches](features/cpu-fec/data/differences.csv) shared by all three tested binaries. Report delivery and the final scope audit confer no release approval. |
| [US-AUDIT-01](checklist.md#task-us-audit-01), [US-AUDIT-02](checklist.md#task-us-audit-02), [US-AUDIT-03](checklist.md#task-us-audit-03), [US-AUDIT-04](checklist.md#task-us-audit-04), [US-AUDIT-05](checklist.md#task-us-audit-05), [US-AUDIT-06](checklist.md#task-us-audit-06), [US-AUDIT-07](checklist.md#task-us-audit-07), [US-AUDIT-08](checklist.md#task-us-audit-08), [US-AUDIT-09](checklist.md#task-us-audit-09), [US-AUDIT-10](checklist.md#task-us-audit-10) | [Investigation](features/upstream-audit/design.md) follows the open CPU-FEC-10 archive gate. Causality and qualification are separate. |

Audited the committed master tree at `8b23dca6` on December 1, 2026. The official checklist contained 381 top-level tasks and 60 substeps. Of those, 345 tasks and 57 substeps were checked. The historical [downstream backfill](features/downstream-requirements/traceability.json) links 290 distinct official task anchors to the existing owners, tests, records and coverage gaps. The remaining 91 use their direct canonical records. Nested steps inherit their parent route. Stable anchors disambiguate the two historical UI-DOC-02 labels and distinguish the Windows implementation from its native verification. These counts describe the reviewed revision.

**Previously open items with existing acceptance evidence.** Six parent tasks and two substeps meet their original criteria. This brings the reviewed inventory to 351 checked parents, 30 open parents, 59 checked substeps and one open substep. The changes below record earlier runs. See the [hosted job results, asset identities and scope](features/security-checks/design.md#patch-051-hosted-acceptance) for release commit `31a67e63`.

| Checklist item | Evidence used for the change |
| --- | --- |
| [QA-06](checklist.md#task-qa-06) and its hosted-run substep | The pinned workflows ran science and CLI checks successfully on Ubuntu 22.04, 24.04 and 26.04 x64. |
| [REQ-DS-SEC-HOSTED-01](checklist.md#task-req-ds-sec-hosted-01) | The required Rust CodeQL analyze/upload job and the four dependency audits passed. The release record retains the existing maintenance warning. |
| [CI-DESKTOP-QA-01](checklist.md#task-ci-desktop-qa-01) | Master and Release passed, including APT installation, DEB reinstall/removal, Windows MSI repair/removal and publication of eight assets. The historical Windows interactive upgrade has its own gate. |
| [UBUNTU-COMPAT-01](checklist.md#task-ubuntu-compat-01) | The original Ubuntu 22.04 wheel and desktop package installed and executed on both 24.04 and 26.04. |
| [REQ-DS-PY-INSTALL-HOST-01](checklist.md#task-req-ds-py-install-host-01), [REQ-DS-PY-INSTALL-CI-01](checklist.md#task-req-ds-py-install-ci-01) | All four native source-installer jobs passed across Ubuntu and Windows. Both release wheels also executed the installed API example. |
| [UI-03, channel/RX SA taps](checklist.md#task-ui-03) | The [receiver data](ui-checklist.md#task-ui-sa-05-detail-2) and [channel output](ui-checklist.md#task-ui-03-detail-2) already feed the shared native instrument. The broader waveform-trace parent remains open. |

### Active delivery in dependency order

[US-RXMER-VIEW-01](checklist.md#task-us-rxmer-view-01) passed the native input and CMTS full-channel Designer checks. The [viewer evidence](features/upstream-synthetic-rxmer/viewer.md#validation) records both numerologies, test scope and image review.

[US-RXMER-EDIT-01](checklist.md#task-us-rxmer-edit-01) passed the selected-source editing, native project round trip and two closed-loop receiver checks. See the [source-edit receipts and native image review](features/upstream-synthetic-rxmer/viewer.md#editing-an-associated-source).


[WB-US-RXMER-EXPORT-01](checklist.md#task-wb-us-rxmer-export-01) passed native configured-source export validation and remains open for user implementation review.

[US-CMTS-RX-UI-01](checklist.md#task-us-cmts-rx-ui-01) passed [native receiver validation](features/ofdma/receiver.md#native-receiver-review) and received user approval in the selectable-IUC brief. [WB-US-IUC-SELECT-01](checklist.md#task-wb-us-iuc-select-01) passed [native selector and scientific validation](features/profile-performance/full-width-validation.md#selectable-iuc-master-projects) before its inline interaction was superseded. [WB-US-CONTROLS-01](checklist.md#task-wb-us-controls-01) now owns the joint setup interaction and remains open for user implementation review.

[WB-US-TEST-01](checklist.md#task-wb-us-test-01), [WB-US-TEST-02](checklist.md#task-wb-us-test-02), [WB-US-TEST-03](checklist.md#task-wb-us-test-03), [WB-US-TEST-04](checklist.md#task-wb-us-test-04), [WB-US-TEST-05](checklist.md#task-wb-us-test-05), [WB-US-TEST-06](checklist.md#task-wb-us-test-06), [WB-US-TEST-07](checklist.md#task-wb-us-test-07) passed the [ten-run local full-width validation](features/profile-performance/full-width-validation.md). User implementation review is pending. [API-US-THIRDPARTY-01](checklist.md#task-api-us-thirdparty-01) passed standalone Rust and installed-wheel validation and remains open for user implementation review.

[IUC-PERF-COMPARE](checklist.md#task-iuc-perf-compare) was deferred during single-run acceptance. Its [historical comparison record](features/profile-performance/iuc-validation.md#compare) tracks the bounded archive, scientific compatibility and native five-IUC experiments. The [single-IUC acceptance task](checklist.md#task-iuc-perf-accept) tracks the [final local checks and manual visual review](features/profile-performance/iuc-validation.md#accept).

[US-PILOT-SPEC](checklist.md#task-us-pilot-spec), [US-PILOT-API](checklist.md#task-us-pilot-api), [US-PILOT-SCI](checklist.md#task-us-pilot-sci), [US-PILOT-QT](checklist.md#task-us-pilot-qt), [US-PILOT-NAV](checklist.md#task-us-pilot-nav), [US-PILOT-VIS](checklist.md#task-us-pilot-vis), [US-PILOT-ACCEPT](checklist.md#task-us-pilot-accept) passed the [local scientific, API, Qt and native graphical checks](features/simplified-ofdma/pilot-viewer-validation.md). The user visual-design review is pending.

[DEV-ARC-01](checklist.md#task-dev-arc-01) passed its local governance tests. The [execution record](features/checklist-audit/validation.md#arc-governance) also identifies a pre-existing example-inventory failure in broader testing.

The subsequent [EXEC-US-LONG](checklist.md#task-exec-us-long) extension passed. The native Qt run independently verified all 100 MiB across 424,525 upstream grants. Its [acceptance record](features/simulation-control/validation.md#long-finite-upstream-execution) also covers partial work and bounded grant detail.

These dispositions describe the audit snapshot. Subsequent [directional science acceptance](features/simulation-control/validation.md#directional-scientific-acceptance-evidence) closes the first three rows. [Native client acceptance](features/simulation-control/validation.md#client-acceptance) closes the fourth. The linked official checklist records all four completions. After this December 2 acceptance, 355 of 381 top-level tasks and 59 of 60 substeps are checked. The remaining roadmap and platform gates are listed below.

| Priority and owner | Current implementation and evidence | Remaining criterion |
| --- | --- | --- |
| 1. [PRBS-LENGTH-01](checklist.md#task-prbs-length-01), exact source | Common Rust/Python quantity validation and continuous source prefix are committed. Both engines execute finite payloads. | Verify DS source observation at the partial BCH boundary, file/fill and independent prefix comparison. |
| 2. [EXEC-PLAN](checklist.md#task-exec-plan), directional Rust packers | Downstream uses eligible carriers and selected profile. Upstream uses the admitted grant, IUC and FEC configuration. Actual 25/50 kHz and fixed-MAP rejection have focused tests. | Finish DS planner bounds and cancellation checks alongside plan versus physical output. Record the 1 MiB upstream resource rejection explicitly. |
| 3. [EXEC-RESULTS](checklist.md#task-exec-results), native runtime | Final payload counts exist. The [execution matrix](features/simulation-control/design.md#execution-traceability) identifies the report owners and direct tests. | Verify partial DS interleaved transmission, receiver attribution, pause/resume and early stop in both directions. |
| 4. [EXEC-CLIENTS](checklist.md#task-exec-clients), Qt, Python and project adapters | Upstream Rust/Python preview and policy persistence have scoped results. Main-shell work was uncommitted at the audit revision. | Verify both native clients, Save/Open, original example replays and shipped payload examples, plus inspected native renders at supported viewport sizes. |

### Other partial, blocked and deferred work

| Tasks | Disposition and next acceptance criterion |
| --- | --- |
| [PY-TYPES-01](checklist.md#task-py-types-01) | Accepted on Ubuntu CPython 3.10. [Strict diagnostics and installed native results](features/high-level-api/validation.md#python-type-adoption). [IUC history contract](features/high-level-api/design.md#python-type-adoption). |
| [PY-SWQA-02](checklist.md#task-py-swqa-02) | Accepted locally. The QA driver, coverage and installed typing passed. [Execution evidence](features/high-level-api/validation.md#python-lint-coverage-and-installed-typing). |
| [PY-SWQA-01](checklist.md#task-py-swqa-01) | Accepted locally. Python QA enforcement and checkout-local installation were verified. [Validation scope and results](features/high-level-api/validation.md#python-software-qa). |
| [PY-TYPES-02](checklist.md#task-py-types-02) | The [source inventory](../../tools/validation/python_style.py), strict public declarations and installed native suite pass locally. [Strict adoption in development tools and test harnesses](checklist.md#py-types-tools-and-test-harnesses) remains open. [Scope and evidence](features/high-level-api/validation.md#python-type-adoption). |
| [WB-TX-RX-ACTIVITY-01](checklist.md#task-wb-tx-rx-activity-01) | Planned. Review the [proposed separate TX/RX indicators](features/unified-qt-workbench/design.md#tx-and-rx-activity-indicators), counter semantics and placement before implementation. |
| [PLATFORM-LIFECYCLE-01](checklist.md#platform-lifecycle-01) | Pending supported package installation and hosted platform acceptance. |
| [RUST-TOOLCHAIN-01](checklist.md#rust-toolchain-01) | Pending native CI on the verified compiler candidate, including Windows desktop and installed-wheel consumers. |
| [PY-ABI3-01](checklist.md#py-abi3-01) | Pending cross-platform stable ABI consumer validation. |
| [WB-PNM-DROP-01](checklist.md#task-wb-pnm-drop-01) | Pending native Windows Explorer drag-and-drop and user implementation review. [Linux and automated evidence](features/pnm-drop/validation.md). |
| [US-CHANNEL-WB-01](checklist.md#task-us-channel-wb-01) | Pending user implementation review of the [channel workbench](features/unified-qt-workbench/validation.md#upstream-channel-workbench-validation). |
| [QAM-TYPES-01](checklist.md#task-qam-types-01) | Accepted locally. Both PHYs use shared reference and error types. The [verification record](features/qam-mer/design.md#scientific-type-ownership) includes compile-time operand protection, numerical tests, installed Python parity and native Qt readouts. |
| [RUST-TYPES-01](checklist.md#task-rust-types-01) | Accepted locally. The [inventory](../../tools/validation/rust_domain_types.py) verified definitions on 1,450 declarations across 1,181 first-party Rust files. [Ownership, workspace results and retry evidence](features/qam-mer/design.md#repository-coverage). |
| [QAM-MER-01](checklist.md#task-qam-mer-01) | The [cross-direction QAM readout](features/qam-mer/design.md#cross-direction-qam-readout) passed scientific, API and native Qt checks. The [verification record](features/qam-mer/design.md#cross-direction-implementation-and-verification) includes the DS receiver and both upstream spacings. |
| [WB-SPECTRUM-WINDOW-01](checklist.md#task-wb-spectrum-window-01) | Accepted eight periodic windows, independent calibration, directional persistence and native presentation. [Window validation](features/transmitter-spectrum/validation.md#window-selection). |
| [WB-SPECTRUM-RBW-01](checklist.md#task-wb-spectrum-rbw-01) | Shared Hann-default acquisition, bandwidth and footer popup. [Numerical and desktop evidence](features/transmitter-spectrum/validation.md#workbench-spectrum-acquisition). |
| [US-PREEQ-PLAY-01](checklist.md#task-us-preeq-play-01) | Local scientific and native checks are recorded in the [measured-playback evidence](features/pnm-measurement-inputs/upstream.md#measured-channel-6-playback). User implementation review remains open. |
| [US-PREEQ-VIEW-01](checklist.md#task-us-preeq-view-01) | [CM Pre-Eq viewer validation](features/pnm-measurement-inputs/upstream.md#cm-pre-eq-response-viewer) records the scientific and native checks. User visual review remains open. |
| [UI-01](checklist.md#task-ui-01), [UI-02](checklist.md#task-ui-02) | Partial historical workspace and input gates. Unified sessions, PRBS/file source and independent recovery are accepted. Remaining details are [OCD pilot/timing configuration](ui-checklist.md#task-ui-01-detail-5), [input-role picker coverage](ui-checklist.md#task-ui-02-detail-3) and [next-run replacement](ui-checklist.md#task-ui-02-detail-10). |
| [UI-03](checklist.md#task-ui-03), [UI-04](checklist.md#task-ui-04) | Partial. Separate the outstanding [raw I/Q trace](ui-checklist.md#task-ui-03) from the accepted spectrum taps. Broad UI-04 still requires a criterion-by-criterion account of observation invariance, accessibility and native platform coverage. The [unified Qt completion record](features/unified-qt-workbench/completion-report.md) establishes the scoped UIU gates. |
| [FEC-BENCH-WIN](checklist.md#task-fec-bench-win) | Accepted 2026-12-19. [Hosted Windows and Ubuntu replay](features/fec-benchmark/design.md#hosted-replay-acceptance) passed at 8cf87f39. |
| [US-TAB-EDIT-01](checklist.md#task-us-tab-edit-01) | Accepted locally on Linux. [Tab editing validation](features/upstream-cmts-wizard/design.md#tab-editing-validation) covers both grids, profile identity and protected inputs. |
| [US-SYMBOL-TIMING-01](checklist.md#task-us-symbol-timing-01) | Accepted locally on Linux. [Timing and echo protection validation](features/upstream-cmts-wizard/design.md#upstream-timing-validation) covers both upstream grids, scaled UI and downstream parity. |
| [US-OBW-01](checklist.md#task-us-obw-01) | Accepted locally on Linux. [Bandwidth lock and closest settings](features/upstream-cmts-wizard/design.md#bandwidth-lock) passed keyboard entry, cancellation, native admission and save/reopen at both spacings. |
| [US-FM-01](checklist.md#task-us-fm-01) | Accepted locally on Linux. [Guarded FM tests and native review](features/upstream-cmts-wizard/design.md#fm-validation-on-linux) cover both spacings and identify the separate startup theme diagnostic. |
| [DS-CED-PNM](checklist.md#task-ds-ced-pnm) | Deferred. The local designer milestones have [final acceptance evidence](features/ds-channel-designer/design.md#final-validation-and-delivery). Synthetic coefficient binary export requires verified encoding rules and independent wire vectors. |
| [UI-FREQ-UNITS-01](checklist.md#task-ui-freq-units-01) | Pending. The downstream CMTS wizard is the first consumer. Existing downstream editors and upstream allocation editors require their own adoption and tests. |
| [INSTALL-EXAMPLES-01](checklist.md#task-install-examples-01), [QA-07](checklist.md#task-qa-07) including its open installer-lifecycle substep | Partial. The [workbench staging and hash checks](features/workbench-examples/design.md) and release installation jobs exist. Record installed Open/offline restore and relocation on each desktop, then the missing cross-version interactive upgrade cases. |
| [UI-DEB-02](checklist.md#task-ui-deb-02), [UI-UPDATE-QA-01](checklist.md#task-ui-update-qa-01) | Blocked on real installed Ubuntu desktop interaction. Capture the VM UI, authenticated upgrade, cancellation/failure and recovery/restart using the [desktop design](features/ubuntu-desktop/design.md). |
| [UI-MSI-10](checklist.md#task-ui-msi-10) | The package handoff and checksum checks passed locally. Hosted Windows installation and retry of the same artifact are pending the next explicit MSI review or tag. [Validation](features/windows-desktop/validation.md#retrying-windows-installer-validation). |
| [UI-MSI-09](checklist.md#task-ui-msi-09), [UI-WIN-UPDATE-02](checklist.md#task-ui-win-update-02), [WIN-UPDATE-03 native verification](checklist.md#task-req-ds-win-update-verify-01) | Blocked on an interactive installed Windows host. The [Windows contract](features/windows-desktop/design.md) requires the wizard, pickers, native UAC handoff, cancellation, failure reports and recovery. Hosted repair/uninstall proves the narrower packaging lifecycle. |
| [DEV-03](checklist.md#task-dev-03) | Blocked on pristine development hosts for Ubuntu 22.04/24.04/26.04. Run the complete developer provisioning path and verify its dependencies. Source Python installation on those releases has separate evidence. |
| [RAVEN-RXMER-01](checklist.md#task-raven-rxmer-01), [02](checklist.md#task-raven-rxmer-02), [03](checklist.md#task-raven-rxmer-03), [04](checklist.md#task-raven-rxmer-04) | The [codec report](features/raven-upstream-rxmer/validation.md) records 0.8.8 implementation and regression coverage. Final platform acceptance remains open. The [0.6.0 review](features/raven-upstream-rxmer/review.json) is historical. |
| [CH-EST-PLAYBACK-01](checklist.md#task-ch-est-playback-01) | Deferred. The [multiple-estimate design](features/workbench-examples/design.md#ch-est-playback-01-multiple-channel-estimate-inputs-deferred) requires associated varying H captures and verified playback before enabling the reserved case. |
| [RF-POWER-01](checklist.md#task-rf-power-01), [REQ-DS-FIELD-FEC-01](checklist.md#task-req-ds-field-fec-01) | Partial scientific scope. [Scalar RF conditioning](features/rf-power-budget/design.md) is available. Subband loading/overload and calibration need implementation and vectors. Field FEC additionally requires profile-relative counts, matched capture scope and an independent field denominator. |
| [BUILD-01](checklist.md#task-build-01), [02](checklist.md#task-build-02), [03](checklist.md#task-build-03), [04](checklist.md#task-build-04) | Deferred [cache proposal](features/build-cache/design.md). Dependencies run from content fingerprints to reusable verified artifacts, affected-consumer mapping, then reproducible invalidation/concurrency and measured warm-run savings. Existing nextest parallelism addresses a different criterion. |
| [INT-DEFER-01](checklist.md#int-defer-01), [LATER-01](checklist.md#task-later-01), [LATER-02](checklist.md#task-later-02) | Historical roadmap and deferred science. [Unified backend acceptance](checklist.md#int-accept-01) and UIU cover the admitted single-channel upstream backend and GUI. Wider acquisition, ranging/probing, upstream finite-file transport, bonding and FDX require separate design, scope and evidence. |

The [simplified OFDMA validation](features/simplified-ofdma/validation.md) records the approved configuration milestones, including M0 planning and M1–M9 delivery. The previously proposed burst-profile UI supplies historical design input. Downstream has an accepted [Receiver Profile Performance instrument](features/profile-performance/design.md) and [dialog](../../apps/qt/qml/downstream/instruments/profile_performance/ProfilePerformanceDialog.qml). The upstream [profile view](../../apps/qt/qml/upstream/OfdmaProfileView.qml) and [burst profiles dialog](../../apps/qt/qml/upstream/BurstProfilesDialog.qml) display configured allocations. No upstream *receiver Profile Performance* operation, result contract or approved delivery task was found. A future request for that instrument needs a scientific observation contract before any UI implementation.

| Wizard task | Current disposition |
| --- | --- |

| Designer overlay milestones | Current disposition |
| --- | --- |
| [B](checklist.md#task-rxmer-overlay-b) · [C](checklist.md#task-rxmer-overlay-c) · [D](checklist.md#task-rxmer-overlay-d) · [E](checklist.md#task-rxmer-overlay-e) | Accepted locally through the [scientific, persistence and native graphical checks](features/rxmer-designer/validation.md#configured-modulation-in-the-rxmer-designers). |
| [F](checklist.md#task-rxmer-overlay-f) | Implemented shared-axis Shannon minimum. See the [scoped validation record](features/rxmer-designer/validation.md#shannon-minimum-overlay) for the current disposition. |


## Repeatable audit

Use the existing official checklist and requirement register as owners. The backfill retains the original marks and coverage gaps at its historical revision. Current acceptance and dated superseding receipts belong to the owning checklist item. The full-document validator traverses local Markdown links and anchors, the historical routes, task/requirement return links and the current dispositions. The integration validator also checks the pinned source inventory, implementation evidence and OFCFG contracts. Presence of a record alone cannot establish the scientific result recorded in it.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
python3 tools/validation/integration_traceability.py &&
python3 tools/validation/feature_documentation.py &&
python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'
```

For a new or changed milestone, verify affected modules, exact test cases, executed command, revision and outcome. Link the record from both the requirement and the task. State what remains pending and why. The lead reviews specialist evidence, actual Qt renders, normative clauses, applicable examples and consumer regressions before changing an acceptance state. Preserve superseded results, accepted states and uncovered historical assertions with their original scope.

For functional acceptance, pass `--arc-base <pre-planning-commit>` to the existing `tools/validation/feature_documentation.py` command. Include all planning, implementation and evidence commits in that range. The default gate compares stable ARC records with the integrated first-parent Git history from `381fe796`; CI and local audits need that history available. The lead determines which behavior changed, verifies the meaning of the linked records and confirms the applicable tests actually ran. Scientific and release gates retain their existing scope.
