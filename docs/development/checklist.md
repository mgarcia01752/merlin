# Implementation checklist

This is the official progress and TODO list for MERLIN. Read it
with the [architecture](../architecture.md) and the concise
[development status](status.md). The [development workspace](README.md) links
ongoing plans and historical feature records. Update both when adding a stage,
changing ownership, exposing a test point or extending signal-processing support.
Review both at feature completion and before supplying each commit message;
update affected sections and retain unchecked status for partial work.

Checked means present in the current checkout with supporting validation; it does
not mean committed, released or externally interoperable. Unchecked means work
remains. Detailed limitations stay in the stage guides rather than being hidden
by a broad “implemented” claim.

The downstream backfill preserves historical checked marks when a specific
execution record is incomplete, but explicitly flags the requirement and adds
a separate open acceptance task. Such a mark is retained history, not a newly
verified pass; see [evidence gaps](#downstream-requirements-and-acceptance-gaps).

The [unchecked-item review](checklist-review.md) records source/test evidence for
the remaining items. Checked substeps show finished components inside an open
parent requirement; they do not imply that the full parent is complete.

Checklist IDs use the owning component or work area's prefix and a stable local
number: `PLC-01` for PLC work, `WAVE-TX-01` for waveform transmission,
`WAVE-RX-01` for waveform reception and `RX-CONFIG-01` for receiver
configuration. `WAVE-CH` owns the connecting channel; `WAVE-QA` owns shared
waveform observation and integration checks. Use this pattern for new groups instead of a temporary
`NEXT` prefix. Keep IDs stable when status or scheduling changes; numbering is
local to a component, not a global execution order. Select the next unfinished
item by the documented dependencies and current implementation priority.

New or materially revised scope follows the
[development workflow](../../skills/development-workflow/SKILL.md#linked-requirements-and-tasks):
direct requirement and architecture links, explicit prerequisite IDs, acceptance
evidence and reverse requirement-to-task navigation. Preserve existing IDs/history
and declared status owners rather than duplicating or renumbering old tasks.

The [current audit and priority review](checklist-review.md#current-checklist-reconciliation) distinguishes active delivery, inherited acceptance gaps, hosted evidence and deferred work. Recheck the full chain at each milestone. Execution in another worktree is recorded separately from integrated acceptance.

## Platform lifecycle adoption

<a id="rust-toolchain-01"></a>
- [x] **RUST-TOOLCHAIN-01** — Reconcile the stable compiler and all native
  consumers. [REQ-RUST-TOOLCHAIN-01](../requirements.md#req-rust-toolchain-01) ·
  [Architecture](../architecture.md#platform-runtime-lifecycle).
  Dependencies: none.
  Implementation: [toolchain](../../rust-toolchain.toml) and [workspace](../../Cargo.toml).
  Tests: [platform declarations](../../tools/development/tests/test_platform_policy.py),
  [SW-QA](../../tools/validation/sw_qa.py), [parity command limits](../../tools/testing/test_native_api.py),
  [bounded output parity](../../bindings/python/tests/test_bounded_session_outputs.py),
  [Unicode instrument parity](../../bindings/python/tests/test_measured_input_views.py),
  [configuration byte identity](../../bindings/python/tests/test_project.py)
  and [native matrix](../../.github/workflows/ci.yml).
  Acceptance: Local Rust, DS/US science, installed wheels, Qt and licensing
  checks pass. Supported native CI jobs pass on the candidate revision.
  Evidence: [Compiler verification](features/platform-lifecycle/design.md#rust-toolchain-verification) and [tagged native acceptance](features/platform-lifecycle/design.md#v067-hosted-acceptance).

<a id="platform-lifecycle-01"></a>
- [x] **PLATFORM-LIFECYCLE-01** — Gate development provisioning, native release
  builds, Python installation and updater selection on the approved targets.
  Verify retired, supported and future-version cases, package and CI declarations,
  and original package installation on both supported Ubuntu versions.
  [REQ-PLATFORM-LIFECYCLE-01](../requirements.md#req-platform-lifecycle-01) ·
  [Architecture](../architecture.md#platform-runtime-lifecycle) ·
  Dependencies: none.
  Implementation: [admission](../../tools/development/platform_policy.py).
  VM follow-up (2026-12-18) — Verify machine-local 22.04 setup, default rejection, expiry and release rejection.
  Tests: [platform and build contracts](../../tools/development/tests/test_platform_policy.py)
  and [installed and missing development packages](../../tools/development/tests/test_setup.py).
  Acceptance: Verify supported and retired hosts and retained hosted lifecycle receipts.
  Evidence: [Adoption and evidence](features/platform-lifecycle/design.md) and [native package lifecycles](features/platform-lifecycle/design.md#v067-hosted-acceptance).

<a id="py-abi3-01"></a>
- [x] **PY-ABI3-01** — Build one verified stable-ABI wheel per target, test
  those same bytes across supported runtimes and reproduce the published OFDM
  and OFDMA outcomes. Depends on platform admission. Record release evidence
  for each native build and interpreter.
  [REQ-PY-ABI3-01](../requirements.md#req-py-abi3-01) ·
  [Architecture](../architecture.md#platform-runtime-lifecycle) ·
  Dependencies: [platform support](#platform-lifecycle-01).
  Implementation: [native extension](../../bindings/python/Cargo.toml).
  Tests: [wheel validation](../../tools/python/test_wheel_tools.py).
  Acceptance: The identical native archive passes all three CPython minors per OS.
  Evidence: [Evidence](features/platform-lifecycle/design.md) and [tested wheel identities and runtime matrix](features/platform-lifecycle/design.md#v067-hosted-acceptance).

## Terminology

**Cell = QAM symbol**: one complex I/Q point on one subcarrier during one OFDM
symbol period. An **OFDM symbol** contains the complete set of subcarrier points
for that period. A256-QAM cell carries eight coded bits; pilot/control cells may
instead use BPSK or QPSK. Read cell interleaving as modulation-symbol interleaving,
distinct from bit interleaving. Introduce the term as **QAM symbol (cell)**; see
the [architecture definition](../architecture.md#terminology-cell-and-symbol).

## Engineering guidance

<a id="task-dev-guide-01"></a>
- [x] **DEV-GUIDE-01** Incorporate reviewed foundation clarifications additively.
  Requirements: [GUIDE-R1](features/engineering-guidance/design.md#guide-r1-preserve-local-contracts),
  [GUIDE-R2](features/engineering-guidance/design.md#guide-r2-traceable-planning-and-reuse),
  [GUIDE-R3](features/engineering-guidance/design.md#guide-r3-review-and-evidence),
  [GUIDE-R4](features/engineering-guidance/design.md#guide-r4-self-contained-discovery),
  [GUIDE-R5](features/engineering-guidance/design.md#guide-r5-candidate-provenance-and-truthful-validation).
  Architecture/file plan: [guidance owners](features/engineering-guidance/design.md#architecture-and-ownership).
  Dependencies: none; existing engineering documentation is the reviewed baseline.
  Acceptance: preserve all prior instruction lines and local contracts, resolve
  added file/fragment/discovery links, validate skill metadata and identify the
  dirty source candidate. Evidence: [validation record](features/engineering-guidance/validation.md).

  Requirements: [DEV-GUIDE-01](../requirements.md#ds-dev-guide-01), [REQ-COM-TRACE-01](../requirements.md#req-com-trace-01). The [current review](checklist-review.md#current-checklist-reconciliation) extends the existing guidance to all functional changes.


<a id="task-dev-arc-01"></a>
- [x] **DEV-ARC-01** Enforce append-preserving governance in the original ARC.
  Requirements: [REQ-COM-TRACE-01](../requirements.md#req-com-trace-01).
  Architecture: [engineering guidance ownership](../architecture.md#engineering-guidance-ownership).
  Dependencies: [DEV-GUIDE-01](#task-dev-guide-01).
  Implementation: [workflow skill](../../skills/development-workflow/SKILL.md), [checklist audit](../../tools/validation/checklist_traceability.py), [history checks](../../tools/validation/arc_history.py). See the [design](features/checklist-audit/plan.md#dev-arc-01-governance-audit).
  Tests: [canonical routes and governance regressions](../../tools/validation/test_checklist_traceability.py).
  Acceptance: validate both navigation directions, dependency cycles, retirement, historical preservation and observed acceptance. Run the repository audit and isolated negative fixtures.
  Evidence: [governance acceptance](features/checklist-audit/validation.md#arc-governance).

<a id="task-dev-commands-01"></a>
- [x] **DEV-COMMANDS-01** Maintain commonly requested shell commands.
  Requirements: [REQ-DEV-COMMANDS-01](../requirements.md#req-dev-commands-01).
  Dependencies: DEV-GUIDE-01, MAINT-CLEAN-01.
  Architecture: [guidance ownership](../architecture.md#engineering-guidance-ownership).
  Owner/acceptance: [command page and skill](features/engineering-guidance/design.md#dev-commands-01-commonly-requested-commands).
  Evidence: [validation](features/engineering-guidance/design.md#dev-commands-01-validation):
  eight Bash examples parse; metadata/discovery, links and traceability pass.
  Current display/runtime checks pass; no GUI launch or cache deletion performed.

## Upstream skill migration

<a id="task-skill-us-01"></a>
- [x] **SKILL-US-01** Migrate pinned upstream guidance into existing MERLIN skills.
  Requirements: [SKILL-US-R1](features/upstream-skills/design.md#skill-us-r1-pinned-and-scoped-migration),
  [SKILL-US-R2](features/upstream-skills/design.md#skill-us-r2-direction-correct-scientific-guidance),
  [SKILL-US-R3](features/upstream-skills/design.md#skill-us-r3-paired-apis-and-compatibility),
  [SKILL-US-R4](features/upstream-skills/design.md#skill-us-r4-local-resources-and-attribution).
  Architecture/files: [local guidance owners](features/upstream-skills/design.md#architecture-and-destination-files).
  Dependency: DEV-GUIDE-01; baseline local guidance is already incorporated.
  Acceptance: map all 20 source skills, preserve local/source work and notices,
  adapt upstream science/testing/API references, validate metadata/navigation and
  retain existing runtime support boundaries. Evidence: [validation](features/upstream-skills/validation.md).

  Requirements: [SKILL-US-01](../requirements.md#ds-skill-us-01).


## Downstream requirements and acceptance gaps

The [detailed requirements](../requirements.md#detailed-downstream-contract-register)
and [backfill design](features/downstream-requirements/design.md) add traceability
to existing acceptance history. Links added to historical tasks preserve all
original IDs, nested criteria and checkbox states. Checked tasks with incomplete
records keep their marks and gain separate targeted acceptance tasks below.
The machine index is a frozen evidence snapshot; this checklist remains the
completion owner. Older review/validation snapshots do not override later states.

<a id="ds-req-01"></a>
- [x] **DS-REQ-01** Backfill downstream requirements and bidirectional traceability.
  Requirements: [REQ-COM-DOC-01](../requirements.md#req-com-doc-01),
  [existing downstream contracts](../requirements.md#detailed-downstream-contract-register)
  and [original API clauses](../requirements.md#individual-api-handoff-requirements).
  Architecture: [requirement/evidence ownership](../architecture.md#requirements-and-historical-evidence-ownership).
  Dependency: INT-DOC-01.
  Acceptance: preserve all original official/UI tasks and API clauses; resolve
  requirement/task/architecture/module/test/record links; distinguish historical,
  current, superseded and pending scope; record missing evidence as open tasks.
  Evidence: [documentation validation](features/downstream-requirements/validation.md).
  This closes backfill documentation, not the gaps or unified runtime acceptance.

<a id="ds-gap-01"></a>
- [x] **DS-GAP-01** Resolve the historical source-organization compatibility gap.
  Requirement: [ARCH-02](../requirements.md#ds-arch-02).
  Architecture: [module boundaries](../architecture.md#modules-and-stage-boundaries).
  Owners: `crates/{ofdm,fec-codec,cli}/src/`.
  Dependency: DS-REQ-01.
  Acceptance: locate an attributable executed compatibility record or run focused
  `public_paths`/`concatenated` tests and bounded fixed-seed CLI JSON checks for
  retained imports, standalone codec use, schemas and seeded behavior. Record
  exact commands/results and scope; do not manufacture an old pre-refactor pass.
  [Evidence gap](features/downstream-requirements/design.md#targeted-evidence-gaps).
  Evidence: [pre-import baseline](features/unified-backend/baseline.md).

<a id="ds-gap-02"></a>
- [x] **DS-GAP-02** Resolve incomplete early numerical-stage execution records.
  Requirements: [FEC-01](../requirements.md#ds-fec-01),
  [FEC-02](../requirements.md#ds-fec-02), [QAM-01](../requirements.md#ds-qam-01),
  [RAND-01](../requirements.md#ds-rand-01), [CFG-01](../requirements.md#ds-cfg-01).
  Architecture: [FEC/DSP boundaries](../architecture.md#modules-and-stage-boundaries)
  and [waveform settings](../architecture.md#waveform-direction-and-configuration).
  Owners: `crates/fec-codec/src/`, `crates/ofdm/src/signal_processing/` and
  `crates/ofdm/src/transmission/settings.rs`.
  Dependency: DS-REQ-01.
  Acceptance: recover attributable results or execute existing independent
  `codec`, `normative`, `concatenated`, `qam_mapping`, `qam_reference_tables`,
  `cell_randomizer` and `transmission` cases covering actual failures/corrections,
  label/LLR signs, reset/clocking and timing limits. Record selected commands,
  results and limitations in MERLIN; no full historical-process replay required.
  [Evidence gap](features/downstream-requirements/design.md#targeted-evidence-gaps).
  Evidence: [pre-import baseline](features/unified-backend/baseline.md).

<a id="ds-gap-03"></a>
- [x] **DS-GAP-03** Resolve DPD preview/full-view acceptance specificity.
  Requirements: [UI-DPD-VIEW-01](../requirements.md#ds-ui-dpd-view-01),
  [UI-DPD-VIEW-02](../requirements.md#ds-ui-dpd-view-02).
  Architecture: [profile input](../architecture.md#downstream-profile-input-dialog).
  Owner: Qt profile-input adapters, plot providers and QML under `apps/qt/`.
  Dependency: DS-REQ-01.
  Acceptance: identify a valid record covering these exact contracts or run
  focused adapter/QML cases for binary/JSON DPD agreement, preserved physical
  grids/roles, bounded plotting and full-view controls. Use Qt scoped checks;
  record actual results and build the latest executable if UI code changes.
  Existing native/installed lifecycle tasks retain their separate open states.
  [Evidence gap](features/downstream-requirements/design.md#targeted-evidence-gaps).
  Evidence: [dedicated DPD viewer acceptance](features/pnm-measurement-inputs/profile-view.md).

## Unified backend integration

These are integration tasks in the unified MERLIN workspace, not copied source
checkmarks. [Canonical architecture](../architecture.md#unified-backend-integration),
[requirements](../requirements.md) and [source/document inventory](features/unified-backend/source-review.md)
govern scope. The baseline and standalone FEC gates have local acceptance below;
later DSP, PHY, input and adapter gates remain open. INT-DOC-01 is design consolidation;
INT-DOC-02 is the final ten-condition documentation acceptance after runtime tests.
Existing downstream and SKILL-US-01 statuses remain unchanged. Each task's
architecture owner identifies concrete implementation/test paths and dispositions.

<a id="int-doc-01"></a>
- [x] **INT-DOC-01** Consolidate architecture, requirements, checklists and source records.
  Requirements: [REQ-COM-DOC-01](../requirements.md#req-com-doc-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-backend-integration).
  Depends on: SKILL-US-01.
  Acceptance: Complete all source document/requirement/task dispositions, preserve downstream IDs/statuses/API clauses, resolve local links and dependency/coverage checks. The [source disposition record](features/unified-backend/source-inventory.json) and [documentation validation](features/unified-backend/validation.md) record this documentation gate. Final runtime correspondence belongs to INT-DOC-02.

<a id="doc-org-01"></a>
- [x] **DOC-ORG-01** Establish functional feature-documentation ownership.
  Requirements: [DOC-R3](../requirements.md#ds-doc-r3), [REQ-COM-DOC-01](../requirements.md#req-com-doc-01).
  Architecture/owners: [documentation ownership](../architecture.md#requirements-and-historical-evidence-ownership).
  Depends on: DS-REQ-01, INT-DOC-01.
  Design: [approved mapping](features/unified-backend/feature-documentation-plan.md), [current functional records](features/unified-backend/source-review.md#functional-ownership-after-doc-org-01).
  Acceptance: Account for all 170 originals; preserve 151 Keep and 12 Archive hashes, seven reviewed adaptations, all requirement IDs and historical checkbox states/aliases. Add nine functional records with direct canonical/task/module/evidence links; resolve Markdown/fragments, current locators, inventories, navigation and skills; keep dependencies acyclic and scientific/UI implementations unchanged.
  Evidence: [structural acceptance](features/unified-backend/validation.md#doc-org-01-functional-documentation-acceptance).

<a id="int-base-01"></a>
- [x] **INT-BASE-01** Establish reproducible unified-workspace regression baseline.
  Requirements: [REQ-DS-PHY-01](../requirements.md#req-ds-phy-01), [REQ-COM-SYS-05](../requirements.md#req-com-sys-05).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-acceptance-and-final-documentation-gate).
  Depends on: INT-DOC-01, DS-REQ-01.
  Acceptance: Record exact source/target/toolchain/locks and run the existing MERLIN regression/analysis-only/examples/native API baselines. Source results stay separately labeled; no invented external interoperability.
  Evidence: [pre-import baseline](features/unified-backend/baseline.md).

<a id="int-license-01"></a>
- [x] **INT-LICENSE-01** Review scientific source rights, notices and dependency contracts.
  Requirements: [REQ-COM-NFR-02](../requirements.md#req-com-nfr-02), [REQ-DS-DELIVERY-01](../requirements.md#req-ds-delivery-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-crate-ownership).
  Depends on: INT-DOC-01.
  Acceptance: Inventory each imported file/resource and transitive dependency with source/version/license/notices/modifications and artifact obligations; preserve Apache/MIT science and GPL Qt boundary. Resolve actual reuse permissions before import; retain both lock audits and pins.
  Evidence: [pre-import review](features/unified-backend/reuse-review.md).

<a id="int-reuse-01"></a>
- [x] **INT-REUSE-01** Audit function-level DSP/FEC reuse and final leaf placement.
  Requirements: [REQ-COM-SYS-03](../requirements.md#req-com-sys-03), [REQ-COM-REUSE-01](../requirements.md#req-com-reuse-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-shared-dsp-and-fec).
  Depends on: INT-BASE-01, INT-LICENSE-01.
  Acceptance: Map exact source/target symbols as SHARE/REUSE/ADAPT/SEPARATE/DEFER, check every numerical convention and consumer, settle concrete file/test paths, record compatibility/performance baselines and architecture-review decisions before scientific migration.
  Evidence: [pre-import review](features/unified-backend/reuse-review.md).
  Feature records: [signal-processing/design.md](features/signal-processing/design.md).

<a id="int-fec-01"></a>
- [x] **INT-FEC-01** Integrate independently source-checked upstream LDPC families.
  Requirements: [REQ-COM-SYS-05](../requirements.md#req-com-sys-05), [REQ-US-TX-02](../requirements.md#req-us-tx-02), [REQ-US-RX-08](../requirements.md#req-us-rx-08), [REQ-DS-FEC-01](../requirements.md#req-ds-fec-01), [REQ-COM-REUSE-01](../requirements.md#req-com-reuse-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-shared-dsp-and-fec).
  Depends on: INT-REUSE-01.
  Acceptance: All three families pass original row/edge/frozen-parity, shortening, failed-decision/iteration/known-zero/truth cases in fec-codec; all downstream BCH/LDPC/NCP/PLC regressions pass. No BCH on ordinary upstream data, no regenerated golden expectations.
  Evidence: [MERLIN codec and regression results](features/unified-backend/fec-validation.md).
  Feature records: [fec/design.md](features/fec/design.md), [ofdma/transmitter.md](features/ofdma/transmitter.md), [ofdma/receiver.md](features/ofdma/receiver.md).

<a id="int-plan-01"></a>
- [x] **INT-PLAN-01** Reconcile the current backend master prompt before code migration.
  Requirements: [REQ-COM-API-07](../requirements.md#req-com-api-07), [REQ-COM-API-08](../requirements.md#req-com-api-08), [REQ-COM-API-09](../requirements.md#req-com-api-09), [REQ-COM-TRACE-01](../requirements.md#req-com-trace-01), [REQ-COM-TRACE-02](../requirements.md#req-com-trace-02).
  Architecture/owners/tests: [traceability ownership](../architecture.md#requirements-and-historical-evidence-ownership).
  Depends on: DOC-ORG-01, INT-FEC-01.
  Acceptance: Preserve the complete new prompt; map every heading to canonical requirements, architecture and tasks; inspect existing Rust/Python exports; record a namespace proposal, operation-matrix coverage gaps, fourteen-field evidence contract and automation gaps. Verify links, dependencies, original task history and prompt integrity. This accepts preflight documentation only; namespace approval and runtime/API delivery remain open.
  Feature records: [master prompt review](features/unified-backend/master-prompt-review.md), [API compatibility matrix](features/high-level-api/compatibility-matrix.md).
  Evidence: [preflight verification](features/unified-backend/master-prompt-review.md#preflight-verification).

<a id="int-api-map-01"></a>
- [x] **INT-API-MAP-01** Finalize the literal unified Rust/Python namespace mapping.
  Dependencies: [INT-PLAN-01](#int-plan-01).
  Implementation: [compiler inventory](../../tools/validation/rust_api_inventory.py), [reference generator](../../tools/python/build_api_reference.py) and [acceptance validator](../../tools/validation/integration_traceability.py).
  Tests: [compiler signatures](../../tools/validation/test_rust_api_inventory.py), [owner resolution](../../tools/validation/test_implementation_evidence.py), [matrix](../../tools/validation/test_api_operation_matrix.py) and [generated links](../../tools/python/test_api_reference.py).
  Evidence: [0.9.0 qualification](features/high-level-api/qualification.md#public-contract-and-generated-references).
  Requirements: [REQ-COM-API-07](../requirements.md#req-com-api-07), [REQ-COM-API-08](../requirements.md#req-com-api-08), [REQ-COM-API-09](../requirements.md#req-com-api-09).
  Architecture/owners/tests: [API ownership](../architecture.md#unified-rust-python-and-cli-apis).
  Depends on: INT-PLAN-01.
  Acceptance: Document exact facade/common/PHY Cargo package and library names, acyclic dependencies, public re-exports, preserved downstream type/import/behavior compatibility, one real Python package/extension layout and named installed-wheel/isolation/parity acceptance. This is a design decision only; export/runtime gates remain open.
  Feature records: [selected namespace design](features/high-level-api/namespace-design.md), [single operation matrix](features/high-level-api/compatibility-matrix.md).

<a id="int-dsp-01"></a>
- [x] **INT-DSP-01** Consolidate proven common numerical kernels.
  Requirements: [REQ-COM-REUSE-01](../requirements.md#req-com-reuse-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-shared-dsp-and-fec).
  Depends on: INT-FEC-01, INT-REUSE-01, INT-PLAN-01, INT-API-MAP-01.
  Acceptance: Prove FFT/bin/normalization, QAM/LLR, PRBS continuity, channel/noise equivalence for each extracted kernel; benchmark changed hot paths, preserve re-exports and downstream results. Create dsp only if justified; a documented direct-reuse/no-new-crate decision must pass the same equivalence checks.
  Evidence: [shared kernels and downstream validation](features/signal-processing/validation.md).
  Feature records: [fec/design.md](features/fec/design.md), [signal-processing/design.md](features/signal-processing/design.md).

<a id="int-us-config-01"></a>
- [x] **INT-US-CONFIG-01** Register upstream PHY, typed configuration, grants and source.
  Requirements: [REQ-US-CFG-01](../requirements.md#req-us-cfg-01), [REQ-US-CFG-02](../requirements.md#req-us-cfg-02), [REQ-US-CFG-03](../requirements.md#req-us-cfg-03), [REQ-US-CFG-04](../requirements.md#req-us-cfg-04), [REQ-US-CFG-05](../requirements.md#req-us-cfg-05), [REQ-US-CFG-06](../requirements.md#req-us-cfg-06), [REQ-US-PRBS-01](../requirements.md#req-us-prbs-01), [REQ-US-PRBS-02](../requirements.md#req-us-prbs-02), [REQ-US-PRBS-03](../requirements.md#req-us-prbs-03), [REQ-US-PRBS-04](../requirements.md#req-us-prbs-04).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-upstream-configuration-and-source).
  Depends on: INT-DSP-01.
  Acceptance: Local module registration, supported/domain-valid distinctions, complete source-field coverage and typed idle session foundation pass. Independent grant capacities, all three codeword families, fill/pad/source bookkeeping, PRBS phase/period/seed/range and rejection atomicity pass before waveform use.
  Progress: typed configuration, grants/resources and continuous source are registered;
  [typed foundation evidence](features/ofdma/design.md#validation) covers this unit only.
  Full document admission, source-field coverage and typed session acceptance now pass locally.
  Public exports follow the [selected exact mapping](features/high-level-api/namespace-design.md); initial typed upstream stage APIs precede final facade convergence. No empty namespace scaffold.
  Feature records: [ofdma/configuration.md](features/ofdma/configuration.md).
  Acceptance evidence: [83 local cases and 40 exact chains](features/ofdma/design.md#session-and-core-acceptance).

<a id="int-us-tx-01"></a>
- [x] **INT-US-TX-01** Migrate all eight upstream transmitter boundaries.
  Requirements: [REQ-US-TX-01](../requirements.md#req-us-tx-01), [REQ-US-TX-03](../requirements.md#req-us-tx-03), [REQ-US-TX-04](../requirements.md#req-us-tx-04), [REQ-US-TX-05](../requirements.md#req-us-tx-05), [REQ-US-TX-06](../requirements.md#req-us-tx-06), [REQ-US-TX-07](../requirements.md#req-us-tx-07), [REQ-US-TX-08](../requirements.md#req-us-tx-08).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-upstream-processing-order).
  Depends on: INT-US-CONFIG-01.
  Acceptance: Each US-TX-01..08 typed boundary passes independent source/order/label/pilot/permutation/Pre-Eq/transform/window vectors for both numerologies and declared supported orders/patterns, including chunk/state/invalid-input cases and exact source accounting.
  Progress: [typed TX implementation unit](features/ofdma/design.md#int-us-tx-01-transmitter-implementation-unit)
  and combined configuration/TX acceptance now pass locally.
  Feature records: [ofdma/transmitter.md](features/ofdma/transmitter.md), [ofdma/pre-equalization.md](features/ofdma/pre-equalization.md).
  Acceptance evidence: [83 local cases and 40 exact chains](features/ofdma/design.md#session-and-core-acceptance).

<a id="int-us-ch-01"></a>
- [x] **INT-US-CH-01** Migrate unity and supported upstream channel models.
  Requirements: [REQ-US-CH-01](../requirements.md#req-us-ch-01), [REQ-US-CH-02](../requirements.md#req-us-ch-02), [REQ-US-CH-03](../requirements.md#req-us-ch-03), [REQ-US-CH-04](../requirements.md#req-us-ch-04), [REQ-US-CH-05](../requirements.md#req-us-ch-05), [REQ-US-CH-06](../requirements.md#req-us-ch-06).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-channel-and-measurement-reference-planes).
  Depends on: INT-US-TX-01.
  Acceptance: Unity is bitwise exact including signed zero/metadata/no-RNG; causal FIR, AWGN, restricted RxMER residual, integer delay/phase/CFO pass independent samples/powers, chunk/seed/observation/drain and whole-schedule rejection tests. Preserve source composition restrictions.
  Progress: [channel implementation unit](features/ofdma/design.md#int-us-ch-01-channel-implementation-unit)
  and full-schedule/observer acceptance now pass locally.
  Feature records: [ofdma/channel.md](features/ofdma/channel.md).
  Acceptance evidence: [83 local cases and 40 exact chains](features/ofdma/design.md#session-and-core-acceptance).

<a id="int-us-rx-01"></a>
- [x] **INT-US-RX-01** Migrate all nine received-only upstream receiver boundaries.
  Requirements: [REQ-US-RX-01](../requirements.md#req-us-rx-01), [REQ-US-RX-02](../requirements.md#req-us-rx-02), [REQ-US-RX-03](../requirements.md#req-us-rx-03), [REQ-US-RX-04](../requirements.md#req-us-rx-04), [REQ-US-RX-05](../requirements.md#req-us-rx-05), [REQ-US-RX-06](../requirements.md#req-us-rx-06), [REQ-US-RX-07](../requirements.md#req-us-rx-07), [REQ-US-RX-09](../requirements.md#req-us-rx-09).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-upstream-processing-order).
  Depends on: INT-US-CH-01, INT-US-TX-01.
  Acceptance: US-RX-01..09 pass configured timing/window/FFT, FrameFlatLs/FramePilotLinear, inverse resources, finite MaxLog, soft mask, shortening/LDPC and information coverage tests without hidden TX/H/C/source truth; missing data never compacts positions.
  Progress: [received-only RX and direct loop](features/ofdma/design.md#int-us-rx-01-received-only-receiver-implementation-unit)
  and combined configuration/session acceptance now pass locally.
  Feature records: [ofdma/receiver.md](features/ofdma/receiver.md).
  Acceptance evidence: [83 local cases and 40 exact chains](features/ofdma/design.md#session-and-core-acceptance).

<a id="int-us-loop-01"></a>
- [x] **INT-US-LOOP-01** Accept bounded upstream loop, observations and lifecycle locally.
  Requirements: [REQ-US-SYS-01](../requirements.md#req-us-sys-01), [REQ-US-SYS-02](../requirements.md#req-us-sys-02), [REQ-US-SYS-04](../requirements.md#req-us-sys-04), [REQ-COM-OBS-01](../requirements.md#req-com-obs-01), [REQ-COM-OBS-02](../requirements.md#req-com-obs-02), [REQ-COM-LIFE-01](../requirements.md#req-com-life-01), [REQ-COM-LIFE-02](../requirements.md#req-com-life-02), [REQ-COM-LIFE-03](../requirements.md#req-com-life-03), [REQ-COM-NFR-01](../requirements.md#req-com-nfr-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-rust-python-and-cli-apis).
  Depends on: INT-US-RX-01.
  Acceptance: Actual MERLIN source→TX→channel→RX recovers independently compared meaningful bits for both numerologies and supported loading; retain real FEC failure/partial/coverage outcomes. Execute through the initial public Rust upstream session developed alongside the stages; final API convergence remains INT-RUST-01. Cancellation precedes pause acceptance; test state preservation, deterministic science, passive metrics/taps and bounded aggregate/retained work.
  Feature records: [high-level-api/upstream.md](features/high-level-api/upstream.md).
  Acceptance evidence: [83 local cases and 40 exact chains](features/ofdma/design.md#session-and-core-acceptance).

<a id="int-pnm-01"></a>
- [x] **INT-PNM-01** Integrate source-derived upstream capture inspectors and decoders.
  Requirements: [REQ-US-PNM-01](../requirements.md#req-us-pnm-01), [REQ-US-PNM-02](../requirements.md#req-us-pnm-02), [REQ-US-PNM-03](../requirements.md#req-us-pnm-03).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-pnm-and-capture-admission).
  Depends on: INT-US-LOOP-01.
  Acceptance: Reuse verified pinned parser capabilities; UCD multipart/envelope, CCAP RxMER and applied/last-update Pre-Eq pass source-derived independent length/offset/scaling/sentinel/flag/overflow/original-byte tests locally. Unknown metadata remains inspectable; no guessed association.
  Feature records: [ofdma/pre-equalization.md](features/ofdma/pre-equalization.md), [pnm-measurement-inputs/upstream.md](features/pnm-measurement-inputs/upstream.md).
  Acceptance evidence: [15 decoder cases and downstream input regressions](features/pnm-measurement-inputs/upstream.md#decoder-acceptance).

<a id="int-pnm-02"></a>
- [x] **INT-PNM-02** Integrate explicit measured association and playback.
  Requirements: [REQ-US-PNM-01](../requirements.md#req-us-pnm-01), [REQ-US-PNM-02](../requirements.md#req-us-pnm-02), [REQ-US-PNM-03](../requirements.md#req-us-pnm-03), [REQ-US-PNM-04](../requirements.md#req-us-pnm-04).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-pnm-and-capture-admission).
  Depends on: INT-PNM-01, INT-US-CONFIG-01, INT-US-CH-01.
  Acceptance: Complete-plan UCD/CM/CCAP-interface/grid/time mapping, source coverage, power-domain selection/average/hold/interpolation and corresponding-probe Set/Adjust schedules pass. Validate later events before consumption; actual captured-plan runs preserve originals and reject incompatible C/H/RxMER combinations atomically.
  Feature records: [ofdma/channel.md](features/ofdma/channel.md), [ofdma/pre-equalization.md](features/ofdma/pre-equalization.md), [pnm-measurement-inputs/upstream.md](features/pnm-measurement-inputs/upstream.md).
  Acceptance evidence: [23 input cases and 83 core regressions](features/pnm-measurement-inputs/upstream.md#measured-association-acceptance).

<a id="task-us-preeq-play-01"></a>
- [ ] **US-PREEQ-PLAY-01** Validate packed full-bank snapshots and multipart ranging playback. USER IMPLEMENTATION REVIEW REQUIRED.
  Requirements: [REQ-US-PNM-03](../requirements.md#req-us-pnm-03), [REQ-US-PNM-04](../requirements.md#req-us-pnm-04), [REQ-UIU-13](../requirements.md#req-uiu-13).
  Architecture: [Measured Pre-Eq playback](../architecture.md#measured-pre-eq-playback). Dependencies: [INT-PNM-02](#int-pnm-02).
  Implementation: [capture association](../../crates/pnm-input/src/upstream/association.rs), [effective banks](../../crates/ofdma/src/measurements/pre_eq.rs), [measured project](../../crates/pnm-input/src/project/upstream.rs).
  Tests: [scientific and rejection cases](../../crates/pnm-input/tests/measured_pre_eq_playback.rs), [Python API](../../bindings/python/tests/test_measured_pre_eq_playback.py), [Qt project review](../../apps/qt/tests/pre_eq_playback_review.py).
  Acceptance: Validate sanitized alias and byte inventories, 1,900 contiguous July coefficients, six 1,867-coefficient packed banks, independent residuals, transactional failure cases, the visible correction-bank selector and native idle/open/run/save/reopen. User acceptance remains open pending review.
  Evidence: [capture, numerical and native Qt results](features/pnm-measurement-inputs/upstream.md#measured-channel-6-playback).

<a id="task-us-preeq-view-01"></a>
- [ ] **US-PREEQ-VIEW-01** Present CM transmit correction and RAVEN group delay in the shared measurement layout. USER VISUAL REVIEW REQUIRED. Local scientific checks and native visual validation passed.
  Requirements: [REQ-US-PREEQ-VIEW-01](../requirements.md#req-us-preeq-view-01). Architecture: [Measured Pre-Eq playback](../architecture.md#measured-pre-eq-playback). Dependencies: implemented bank selection under [US-PREEQ-PLAY-01](#task-us-preeq-play-01).
  Implementation: [RAVEN adapter](../../crates/pnm-input/src/upstream/pre_eq_response.rs), [Python binding](../../bindings/python/src/upstream/simulation/rxmer.rs), [Qt CM Pre-Eq](../../apps/qt/qml/upstream/PreEqualizationDialog.qml).
  Tests: [physical-grid and source cases](../../crates/pnm-input/tests/measured_pre_eq_playback.rs), [Python parity](../../bindings/python/tests/test_measured_pre_eq_playback.py), [native Qt review](../../apps/qt/qml/validation/PreEqPlaybackReviewProbe.qml), [Qt session and zoom](../../apps/qt/src/upstream/workbench/instrument_view/tests.rs), [wide and narrow selectors](../../apps/qt/tests/upstream/tst_pre_eq_view.qml).
  Acceptance: scientific delay vectors and gap handling, both measured workbenches, immediate selector and zoom updates, dark/light and narrow native inspection, Rust/Python parity.
  Evidence: [CM Pre-Eq response viewer](features/pnm-measurement-inputs/upstream.md#cm-pre-eq-response-viewer).

<a id="int-rust-01"></a>
- [x] **INT-RUST-01** Converge typed Rust APIs without downstream breakage.
  Requirements: [REQ-US-API-01](../requirements.md#req-us-api-01), [REQ-COM-API-03](../requirements.md#req-com-api-03), [REQ-COM-API-06](../requirements.md#req-com-api-06), [REQ-DS-API-01](../requirements.md#req-ds-api-01), [REQ-COM-API-07](../requirements.md#req-com-api-07), [REQ-COM-API-09](../requirements.md#req-com-api-09).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-rust-python-and-cli-apis).
  Depends on: INT-US-LOOP-01, INT-PNM-02.
  Acceptance: Public upstream operations and common lifecycle/error/provenance semantics pass native Rust tests, idle/Busy/ownership/bounds/unsupported/versioned-schema checks. Preserve every downstream import/entrypoint/report, optional analysis-only support and Rust-only independence. Approve namespace-to-crate mapping before compatibility-sensitive edits; accept explicit direction imports/aliases with every exported Rust operation in the authoritative matrix.
  Feature records: [high-level-api/upstream.md](features/high-level-api/upstream.md).
  Progress: [implemented facade/common contracts and passing compatibility checks](features/high-level-api/namespace-design.md#namespace-implementation-validation); [complete operation coverage](features/high-level-api/upstream.md#rust-api-acceptance) now passes compiler-export and executed Rust case checks.

<a id="int-py-01"></a>
- [x] **INT-PY-01** Expose upstream through the existing native Python distribution.
  Requirements: [REQ-US-API-02](../requirements.md#req-us-api-02), [REQ-COM-API-04](../requirements.md#req-com-api-04), [REQ-COM-API-05](../requirements.md#req-com-api-05), [REQ-DS-API-01](../requirements.md#req-ds-api-01), [REQ-COM-API-08](../requirements.md#req-com-api-08), [REQ-COM-API-09](../requirements.md#req-com-api-09).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-rust-python-and-cli-apis).
  Depends on: INT-RUST-01.
  Acceptance: Actual native extension exports/types/errors/owned results and independently executed Rust/Python runs agree, including configuration/captures/cancel/pause/Busy/interpreter-lock release. Both languages document the same supported behavior; preserve existing workbench recipes and old Python imports. Verify direct downstream/upstream imports, discovery, typing and installed wheels on declared Python 3.10+ environments; attributes alone do not satisfy submodule import acceptance.
  Feature records: [high-level-api/upstream.md](features/high-level-api/upstream.md).

  Acceptance: [native namespace implementation unit](features/high-level-api/python-evidence.json)
  passes 46 installed Linux/CPython 3.10 cases, including fresh direct Rust parity,
  original downstream workbenches/Designer recipes and common-token cancellation.
  One-extension wheel/discovery/typing/legal payload and both legacy FEC examples
  pass. [Complete native operation coverage](features/high-level-api/python-operation-evidence.json)
  matches all 373 installed entries and 88 directional/common class exports;
  all 59 legacy root exports/signatures/defaults are preserved. Two additional
  native conversion cases close targeted gaps (48 native cases total across the
  recorded runs). Other interpreter/platform runtime and final regression gates
  remain separate.

<a id="int-cli-01"></a>
- [x] **INT-CLI-01** Add upstream commands to the existing CLI.
  Requirements: [REQ-COM-IDENTITY-01](../requirements.md#req-com-identity-01), [REQ-DS-API-01](../requirements.md#req-ds-api-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-rust-python-and-cli-apis).
  Depends on: INT-RUST-01.
  Acceptance: All existing commands/output schemas still pass; new upstream commands use canonical Rust operations, bounded JSON/I/O and create-new export behavior. No parallel executable or algorithm implementation.
  Feature records: [high-level-api/upstream.md](features/high-level-api/upstream.md).
  Acceptance evidence: [exact candidate and requirement records](features/high-level-api/cli-evidence.json),
  [32 executed CLI cases](features/high-level-api/cli-test-results.json): all 23
  original downstream cases plus nine upstream cases pass. Both numerologies,
  measured/raw provenance, idle preview, direct Rust parity, failed recovery,
  actual Linux Ctrl-C and protected input/output limits pass; CLI Clippy/fmt pass.

<a id="int-tools-01"></a>
- [x] **INT-TOOLS-01** Reconcile dependency, example and delivery inventories.
  Requirements: [REQ-COM-NFR-03](../requirements.md#req-com-nfr-03), [REQ-DS-DELIVERY-01](../requirements.md#req-ds-delivery-01), [REQ-COM-TRACE-02](../requirements.md#req-com-trace-02).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-normative-evidence-and-exclusions).
  Depends on: INT-LICENSE-01, INT-PY-01, INT-CLI-01.
  Acceptance: Validate local manifests/locks/version/pins/notices, examples and package member inventories without silently changing toolchains, two CI entrypoints or native target scope. Preserve caches and generated Python-guide policy; installed/hosted claims require separate actual evidence. Close every [traceability automation gap](features/unified-backend/master-prompt-review.md#automated-validation-gaps), including exact symbols/cases, executed evidence and actual native Rust/Python export coverage.
  Feature record: [executed traceability design](features/unified-backend/design.md#int-tools-01-executed-implementation-traceability).
  Acceptance evidence: [candidate/requirement records](features/unified-backend/tooling-evidence.json)
  and [190 tool cases plus 48 fresh installed native cases](features/unified-backend/tooling-test-results.json).
  Exact compiler/native/compiled-case acceptance, all three unchanged third-party
  lock inventories, twelve example targets, real CLI archive and three wheel
  smokes pass locally. Historical formats/states remain preserved; hosted and
  final regression/documentation/backend gates remain separate.

<a id="int-reg-01"></a>
- [x] **INT-REG-01** Pass unified downstream and upstream backend regressions.
  Requirements: [REQ-DS-FEC-01](../requirements.md#req-ds-fec-01), [REQ-DS-PHY-01](../requirements.md#req-ds-phy-01), [REQ-DS-RUN-01](../requirements.md#req-ds-run-01), [REQ-DS-INPUT-01](../requirements.md#req-ds-input-01), [REQ-DS-API-01](../requirements.md#req-ds-api-01), [REQ-DS-UI-01](../requirements.md#req-ds-ui-01).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-acceptance-and-final-documentation-gate).
  Depends on: INT-TOOLS-01, INT-PNM-02, INT-FEC-01, INT-DSP-01,
  DS-GAP-01, DS-GAP-02, DS-GAP-03.
  Acceptance: Run full required MERLIN Rust tests/Clippy/format/analysis-only/doctests/examples plus actual Python/CLI/PNM compatibility and applicable Qt integration checks. Record deterministic values separately from elapsed time, all failures/omissions and exact candidate. Source-only passes are insufficient.
  Acceptance evidence: [final source/case records](features/unified-backend/regression-evidence.json)
  and [complete local regression](features/unified-backend/validation.md#int-reg-01-complete-unified-workspace-regression).
  605 workspace, 4 preparation and 139 analysis-only cases plus 12 workflows pass;
  static, native parity and existing downstream Qt compatibility pass. Three
  ignored benchmarks, empty doctest phases, maintenance advisory and local-only
  platform/installer boundaries remain explicit. Subsequent final documentation
  acceptance is recorded below.

<a id="int-doc-02"></a>
- [x] **INT-DOC-02** Complete final documentation and skill correspondence.
  Requirements: [REQ-COM-DOC-01](../requirements.md#req-com-doc-01), [REQ-COM-TRACE-01](../requirements.md#req-com-trace-01), [REQ-COM-API-09](../requirements.md#req-com-api-09).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-acceptance-and-final-documentation-gate).
  Depends on: INT-REG-01, DS-REQ-01, DOC-ORG-01.
  Acceptance: Meet all ten user documentation completion conditions: one architecture/requirements/checklist; complete requirement/task evidence; resolving links; skills name actual final modules; no obsolete user-facing branding; docs match implemented support and every newly accepted capability has local integrated evidence. The master prompt crosswalk, complete operation matrix and fourteen-field requirement records must match actual exported symbols and executed cases.
  Acceptance evidence: [ten-condition review](features/unified-backend/validation.md#int-doc-02-final-documentation-correspondence)
  and [exact documentation requirement chains](features/unified-backend/documentation-evidence.json).
  All 520 IDs, 59 source clauses, 430 downstream task mappings, 12 skills and
  24 discovery links remain intact. Strict references cover 147 native class
  imports; 80 tool cases and fresh export/compiled-case acceptance pass.

<a id="int-accept-01"></a>
- [x] **INT-ACCEPT-01** Accept the unified backend within declared supported scope.
  Requirements: [REQ-COM-NFR-04](../requirements.md#req-com-nfr-04), [REQ-COM-DOC-01](../requirements.md#req-com-doc-01), [REQ-DS-DELIVERY-01](../requirements.md#req-ds-delivery-01), [REQ-COM-TRACE-01](../requirements.md#req-com-trace-01), [REQ-COM-TRACE-02](../requirements.md#req-com-trace-02).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-acceptance-and-final-documentation-gate).
  Depends on: INT-DOC-02, INT-REG-01, INT-TOOLS-01.
  Acceptance: Review complete requirement/acceptance and numerical/performance/provenance/license matrices for both independently executable directions. All mandatory children pass locally; retain limitations, deferred scope and native/hosted boundaries. No merge, release, publication or push is authorized by acceptance.
  Acceptance evidence: [final supported-scope review](features/unified-backend/validation.md#int-accept-01-final-backend-acceptance)
  and [exact requirement/candidate records](features/unified-backend/acceptance-evidence.json).
  All 22 mandatory integration tasks pass their local gates; the 832-file runtime
  manifest still matches current bytes. Final 85 tool cases and fresh strict
  compiler/native/compiled-case acceptance pass. INT-DEFER-01, broader platform
  and installed/hosted boundaries remain explicit; no publication is implied.

<a id="int-defer-01"></a>
- [ ] **INT-DEFER-01** Retain explicit future UI, wider PHY and ranging designs.
  Requirements: [REQ-US-OBS-03](../requirements.md#req-us-obs-03), [REQ-US-OBS-04](../requirements.md#req-us-obs-04).
  Architecture/owners/tests: [canonical placement](../architecture.md#unified-normative-evidence-and-exclusions).
  Depends on: none; explicitly deferred outside current delivery.
  Acceptance: Deferred outside this backend migration: upstream GUI, wider acquisition/confidence, fractional timing/phase noise, broad C/H/RxMER synthesis, finite-file transport and ranging/probe execution. Preserve detailed designs and evidence; require separate approval, source checks and implementation tests before exposure. This is not a dependency for backend acceptance.
  Feature records: [ofdma/receiver.md](features/ofdma/receiver.md), [ofdma/channel.md](features/ofdma/channel.md).

## Unified Qt Workbench delivery

All 21 UIU tasks are accepted in this checkout. The [completion report](features/unified-qt-workbench/completion-report.md)
records task commits and executed validation. Earlier per-unit pending/next-step
statements below preserve their historical checkpoints.

New UI scope; completion is recorded per task. [Canonical requirements](../requirements.md#unified-qt-workbench-requirements)
and [architecture](../architecture.md#unified-qt-workbench) own behavior/design.
The [full inventory and migration plan](features/unified-qt-workbench/migration-plan.md)
refine file ownership. [API gaps](features/unified-qt-workbench/api-gap-matrix.md)
are prerequisites, not permission for Qt to use private science. Prior backend,
FEC and UI-ORG acceptance/history are unchanged. The user accepted initial serial
execution and per-active-direction Save. [Continuous execution](features/unified-qt-workbench/execution-authorization.md)
now authorizes local task commits and continuation without routine approval pauses.
The [user-approved upstream layout](features/unified-qt-workbench/upstream-startup-layout.md)
satisfies UIU-US-01's visual-input prerequisite (2026-11-22). Its implemented shell/configuration acceptance is recorded under UIU-SHELL-01
and UIU-US-01 below; the original planning checkpoint remains historical.

Apply the [three-level testing strategy](features/unified-qt-workbench/testing-strategy.md)
to subsequent focused commits and acceptance gates. Before checking an official
UIU task, run complete relevant feature/crate, affected Qt/QML, compatibility and
traceability checks (Level 2); major milestones and final acceptance retain full
applicable regressions (Level 3). Level 1 subunit passes do not complete a parent.
The strategy's risk expansion applies to every level; preserve all criteria below.

<a id="task-uiu-plan-01"></a>
- [x] **UIU-PLAN-01** Agree the UI planning baseline, full inventory, ownership/API gaps and migration design.
  Requirements: [REQ-UIU-01](../requirements.md#req-uiu-01), [REQ-UIU-04](../requirements.md#req-uiu-04), [REQ-UIU-26](../requirements.md#req-uiu-26), [REQ-UIU-27](../requirements.md#req-uiu-27).
  Dependencies: accepted backend checkpoint; user agreement on this UI plan.
  Architecture/files: [baseline owner](../architecture.md#unified-qt-workbench), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Review 178 tracked paths/hashes, master-clause coverage, requirement/task links, dependency graph and preserved history. The user accepted the plan by authorizing all 21 delivery tasks.
  Evidence: [planning acceptance](features/unified-qt-workbench/validation.md#uiu-plan-01-accepted-planning-baseline); 178 hashes, 27 requirement IDs, 21 tasks and 31 acyclic dependency edges pass. Historical downstream/backend states remain intact.

<a id="task-uiu-base-01"></a>
- [x] **UIU-BASE-01** Establish a fresh downstream Qt baseline before moving source.
  Requirements: [REQ-UIU-01](../requirements.md#req-uiu-01), [REQ-UIU-08](../requirements.md#req-uiu-08), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UIU-PLAN-01](#task-uiu-plan-01).
  Architecture/files: [baseline owner](../architecture.md#unified-qt-workbench), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Record exact candidate/toolchain, existing Qt Rust and QML results, native build/startup and current DS/project smoke. Prior backend evidence is historical context.
  Evidence: [fresh baseline acceptance](features/unified-qt-workbench/validation.md#uiu-base-01-fresh-qt-baseline-accepted) and [exact cases/source hashes](features/unified-qt-workbench/baseline-evidence.json): format/Clippy/build, 87 Rust tests, 89 QML checks, four project validators and two XCB startup smokes pass. All 178 application hashes are unchanged; Windows/installed lifecycle remains unverified.

<a id="task-uiu-bound-01"></a>
- [x] **UIU-BOUND-01** Enforce the public-API boundary before migration.
  Requirements: [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-03](../requirements.md#req-uiu-03), [REQ-UIU-24](../requirements.md#req-uiu-24).
  Dependencies: [UIU-BASE-01](#task-uiu-base-01).
  Architecture/files: [api owner](../architecture.md#unified-qt-public-api-boundary), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Add Cargo identity/source guard and negative alias/direct-call cases, reviewed finite legacy-site list with sunset tasks; no new scientific exceptions.
  Evidence: [boundary acceptance](features/unified-qt-workbench/validation.md#uiu-bound-01-public-api-boundary-accepted): 16 independent boundary cases, all 73 validation-tool cases, seven development-tool cases, actual locked metadata/source audit and shell checks pass. Three direct dependencies/45 source files remain explicit migration debt, not final Qt acceptance.

<a id="task-uiu-api-01"></a>
- [x] **UIU-API-01** Expose compatible input/editor/preview admission through the facade.
  Requirements: [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-09](../requirements.md#req-uiu-09), [REQ-UIU-13](../requirements.md#req-uiu-13), [REQ-UIU-22](../requirements.md#req-uiu-22), [REQ-UIU-24](../requirements.md#req-uiu-24).
  Dependencies: [UIU-BOUND-01](#task-uiu-bound-01).
  Architecture/files: [api owner](../architecture.md#unified-qt-public-api-boundary), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Specify exact typed extensions, native-input re-exports and parity; preserve independent builds and editor/Designer/provenance behavior. Core/API plus installed-wheel tests precede Qt adoption.
  Evidence: [input admission](features/unified-qt-workbench/validation.md#uiu-api-01-input-admission-unit), [original previews](features/unified-qt-workbench/validation.md#uiu-api-01-original-measurement-preview-unit), [measured sequences](features/unified-qt-workbench/validation.md#uiu-api-01-measured-sequence-unit), [Designer admission](features/unified-qt-workbench/validation.md#uiu-api-01-designer-admission-unit), [profile inspection](features/unified-qt-workbench/validation.md#uiu-api-01-profile-inspection-unit), [channel preview](features/unified-qt-workbench/validation.md#uiu-api-01-channel-preview-unit) and [idle TX/public admission acceptance](features/unified-qt-workbench/validation.md#uiu-api-01-public-admission-accepted) pass scoped core/native-input and installed-wheel checks (latest 76 cases), complete Rust validation (635 workspace/139 analysis cases, examples/doctests), Clippy and exact operation/execution traceability. Original rows/history remain intact; Qt adoption is still UIU-DS-01.

<a id="task-uiu-api-02"></a>
- [x] **UIU-API-02** Complete downstream controlled jobs and retained public observations.
  Requirements: [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-07](../requirements.md#req-uiu-07), [REQ-UIU-09](../requirements.md#req-uiu-09), [REQ-UIU-16](../requirements.md#req-uiu-16), [REQ-UIU-17](../requirements.md#req-uiu-17), [REQ-UIU-18](../requirements.md#req-uiu-18), [REQ-UIU-19](../requirements.md#req-uiu-19), [REQ-UIU-20](../requirements.md#req-uiu-20), [REQ-UIU-24](../requirements.md#req-uiu-24).
  Dependencies: [UIU-API-01](#task-uiu-api-01).
  Architecture/files: [api owner](../architecture.md#unified-qt-public-api-boundary), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Typed full-loop request/control/result contracts reuse existing owners; validate pause/cancel/progress, immutable bounded observations, PSD/MER/FEC/PRBS and old outputs plus Python parity. Commit before matching Qt calls migrate.
  Evidence: [controlled requests](features/unified-qt-workbench/validation.md#uiu-api-02-controlled-request-unit), [typed retention](features/unified-qt-workbench/validation.md#uiu-api-02-retained-stage-unit), [passive numerical queries](features/unified-qt-workbench/validation.md#uiu-api-02-passive-numerical-query-unit), [TX messages](features/unified-qt-workbench/validation.md#uiu-api-02-retained-plc-message-unit) and [receiver cells](features/unified-qt-workbench/validation.md#uiu-api-02-selected-receiver-cell-unit) retain scoped acceptance and alias-history corrections. [Slicer reference/soft views](features/unified-qt-workbench/validation.md#uiu-api-02-slicer-reference-and-soft-view-unit) pass 15 integration/scientific, 22 library, 139 analysis and 99 installed native cases, Clippy and exact API tracing. The retained-stage unit also passes legacy Qt 87 Rust/89 QML checks. [Physical-bin/transmitted-role views](features/unified-qt-workbench/validation.md#uiu-api-02-physical-bin-and-transmitted-role-unit) pass 17 API/layout, 28 library, 139 analysis and 102 installed native cases, Clippy and exact API tracing. [Ordered frame-stage spectra and numeric audit](features/unified-qt-workbench/validation.md#uiu-api-02-ordered-frame-stage-spectrum-unit) pass 20 API/scientific, 31 library, 139 analysis and 104 installed native cases, Clippy and exact tracing; original contiguous queries/defaults remain compatible. [Calibrated channel/amplifier views](features/unified-qt-workbench/validation.md#uiu-api-02-calibrated-channel-and-amplifier-unit) pass 25 integration/scientific, 34 library, 139 analysis and 107 installed native cases, Clippy and exact tracing. [Complete catalog/sweep admission](features/unified-qt-workbench/validation.md#uiu-api-02-complete-catalog-and-bounded-sweep-unit) and [final API-02 backend acceptance](features/unified-qt-workbench/validation.md#uiu-api-02-public-full-loop-and-observations-accepted) pass all 687 workspace cases, four fixture-generator cases, 12 API example processes, 139 analysis cases, doctests, 110 installed native cases, Clippy and exact 520/503 operation tracing. Full Rust validation takes 628 seconds. Original Qt sources and boundary debt remain unchanged; Qt adoption stays UIU-DS-01.

<a id="task-uiu-api-03"></a>
- [x] **UIU-API-03** Add bounded idle upstream resource-grid observation.
  Requirements: [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-14](../requirements.md#req-uiu-14), [REQ-UIU-24](../requirements.md#req-uiu-24).
  Dependencies: [UIU-BOUND-01](#task-uiu-bound-01).
  Architecture/files: [api owner](../architecture.md#unified-qt-public-api-boundary), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Finalize grid request/snapshot fields/budgets, reuse ResourcePlan and literal coordinate vectors, all accepted patterns/numerologies, no hidden run/mutation and installed-wheel parity. Commit before viewer work.
  Evidence: [exact API fields, owner map and budgets](features/unified-qt-workbench/design.md#uiu-api-03-idle-upstream-resource-grid-observation) and [backend acceptance](features/unified-qt-workbench/validation.md#uiu-api-03-idle-upstream-resource-grid-accepted): 88 upstream and 16 facade cases, 114 installed native cases, core/native Clippy and 77 tooling cases pass. Independent edge/body/zero/exclusion coordinates, every admitted pattern/frame size, noisy-run invariance, Busy/cancel and separate-process parity pass. All previous matrix rows/history and 178 Qt files remain intact; viewer acceptance remains UIU-US-04.

<a id="task-uiu-api-04"></a>
- [x] **UIU-API-04** Close only actual upstream instrument API gaps.
  Requirements: [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-12](../requirements.md#req-uiu-12), [REQ-UIU-16](../requirements.md#req-uiu-16), [REQ-UIU-17](../requirements.md#req-uiu-17), [REQ-UIU-18](../requirements.md#req-uiu-18), [REQ-UIU-19](../requirements.md#req-uiu-19), [REQ-UIU-20](../requirements.md#req-uiu-20), [REQ-UIU-24](../requirements.md#req-uiu-24).
  Dependencies: [UIU-BOUND-01](#task-uiu-bound-01).
  Architecture/files: [api owner](../architecture.md#unified-qt-public-api-boundary), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Map every required window to existing/new typed observations; validate real stage/tap/response/soft/FEC data, bounds, reference planes, unsupported modes and Python parity before Qt exposure. The [actual received-pilot retention contract](features/unified-qt-workbench/design.md#uiu-api-04-received-pilot-estimate-retention-unit) preserves disabled defaults and aggregate bounds. The [actual receiver soft-metric contract](features/unified-qt-workbench/design.md#uiu-api-04-actual-receiver-soft-metric-retention-unit) keeps raw/derandomized cells and complete LDPC input separate.
  Evidence: [instrument audit and exact recovery-view contract](features/unified-qt-workbench/design.md#uiu-api-04-upstream-instrument-gaps-and-report-views); [bounded recovery views](features/unified-qt-workbench/validation.md#uiu-api-04-bounded-recovery-view-unit) pass 95 upstream, 16 facade and 119 installed native cases, Clippy, 77 tooling cases and exact 525/508 operation tracing. Original flags/decisions, independent family/shortening/source offsets, paging limits and actual cancelled/failed outcomes are preserved. [Configured response/periodic impulse acceptance](features/unified-qt-workbench/validation.md#uiu-api-04-configured-response-and-periodic-impulse-unit) passes 103 upstream, 16 facade and 124 installed native cases, Clippy, 77 tooling cases and exact 527/510 tracing; the initial existing pause timeout and successful retry remain recorded. [Actual received-pilot retention](features/unified-qt-workbench/validation.md#uiu-api-04-actual-received-pilot-estimate-unit) passes 23 scoped upstream, 17 facade and 10 installed observation/namespace cases, scoped Clippy and exact 533/516 operation tracing. Full regressions remain the final integration gate. [Actual soft observations](features/unified-qt-workbench/validation.md#uiu-api-04-actual-receiver-soft-observation-unit) pass 41 scoped upstream, 18 facade and 20 installed native cases, scoped Clippy and exact 539/522 tracing. [Display/pairing acceptance](features/unified-qt-workbench/validation.md#uiu-api-04-qam-pairing-and-received-response-display-unit) passes 22 scoped upstream, 19 facade and 19 installed native cases, scoped Clippy and exact 541/524 tracing. The [final backend gate](features/unified-qt-workbench/validation.md#uiu-api-04-upstream-instrument-backend-accepted) passes 732 workspace cases, four fixture-generator cases, twelve API example processes, 139 analysis-only cases and 139 installed native cases. All 178 Qt hashes remain unchanged. API-04 backend acceptance is complete; Qt adoption stays with its direction/shared tasks.

<a id="task-uiu-api-05"></a>
- [x] **UIU-API-05** Define and implement direction-aware public project admission.
  Requirements: [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-13](../requirements.md#req-uiu-13), [REQ-UIU-22](../requirements.md#req-uiu-22), [REQ-UIU-23](../requirements.md#req-uiu-23), [REQ-UIU-24](../requirements.md#req-uiu-24).
  Dependencies: [UIU-API-01](#task-uiu-api-01), [UIU-API-04](#task-uiu-api-04).
  Architecture/files: [api owner](../architecture.md#unified-qt-public-api-boundary), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Finalize schema 3 field/version/aggregate budget design; retain schema 1/2 DS semantics; validate original inputs, both direction load/run/serialize and Rust/Python/UI fixture parity before Qt consumer changes.
  Evidence: [selected project schema, ownership, reuse and acceptance design](features/unified-qt-workbench/design.md#uiu-api-05-direction-aware-public-project-admission); [saved full-loop prerequisite acceptance](features/unified-qt-workbench/validation.md#uiu-api-05-saved-downstream-full-loop-unit) preserves file/fill, playback, independent response tolerance and old loader behavior. [direction-project backend acceptance](features/unified-qt-workbench/validation.md#uiu-api-05-project-backend-accepted) passes legacy/schema-3 DS/US round trips, actual scientific runs, original-source and input-aggregate admission. Full Rust747/analysis139/14examples/4fixture and installed native150 pass; scoped Clippy/formatting/strict563Rust/536native tracing pass. Qt file/dirty/recovery adoption remains in its dependent tasks.

<a id="task-uiu-org-01"></a>
- [x] **UIU-ORG-01** Move proven generic shell/theme/dialog infrastructure by inventory.
  Requirements: [REQ-UIU-04](../requirements.md#req-uiu-04), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UIU-BOUND-01](#task-uiu-bound-01).
  Architecture/files: [organization owner](../architecture.md#unified-qt-source-ownership), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Focused moves with notices, explicit registrations/imports/resources, all bridge entries together, same module/entry/executable; matching Qt checks and native build. Do not pre-accept scientific instruments as shared.
  Evidence: [accepted generic presentation organization](features/unified-qt-workbench/validation.md#uiu-org-01-generic-presentation-accepted) and [exact move/build/native record](features/unified-qt-workbench/organization-evidence.json): 15 byte-identical moves, 82 unique QML registrations, 87 Qt Rust/89 QML cases, optimized build and six native XCB/Fusion smokes. Current owner/skill links resolve; coupled shell views and scientific API migration remain separate tasks.

<a id="task-uiu-ds-01"></a>
- [x] **UIU-DS-01** Organize downstream owners and migrate legacy scientific calls.
  Requirements: [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-03](../requirements.md#req-uiu-03), [REQ-UIU-04](../requirements.md#req-uiu-04), [REQ-UIU-08](../requirements.md#req-uiu-08), [REQ-UIU-09](../requirements.md#req-uiu-09), [REQ-UIU-07](../requirements.md#req-uiu-07), [REQ-UIU-17](../requirements.md#req-uiu-17), [REQ-UIU-19](../requirements.md#req-uiu-19), [REQ-UIU-20](../requirements.md#req-uiu-20), [REQ-UIU-22](../requirements.md#req-uiu-22), [REQ-UIU-24](../requirements.md#req-uiu-24), [REQ-UIU-25](../requirements.md#req-uiu-25), [REQ-UIU-27](../requirements.md#req-uiu-27), [REQ-UIU-16](../requirements.md#req-uiu-16), [REQ-UIU-18](../requirements.md#req-uiu-18), [REQ-UIU-21](../requirements.md#req-uiu-21).
  Dependencies: [UIU-ORG-01](#task-uiu-org-01), [UIU-API-02](#task-uiu-api-02).
  Architecture/files: [organization owner](../architecture.md#unified-qt-source-ownership), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Adopt validated facade operations, remove matching legacy guard entries, preserve existing presentation/readiness/instruments/results, tests and project semantics; build latest Qt executable and preserve stable-profile resource freshness with real source-file watches.
  Current acceptance: the [receiver/dependency exit](features/unified-qt-workbench/validation.md#uiu-ds-01-receiver-public-api-and-dependency-exit) completes downstream adoption with zero direct scientific dependencies/frozen exceptions. Level 2 and downstream milestone Level 3 pass: 105 Qt Rust/91 QML, 784 workspace/four fixture-generator/14 API example/139 analysis cases and doctests, 179 installed-native tests, Clippy, package/boundary checks and six native probes. Earlier frontier counts below remain historical. Continue with UIU-SESSION-01; unified session/shell/upstream and final numeric acceptance remain separate.
  Evidence: [accepted placement prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-downstream-placement-prerequisite-accepted), [exact source/case/native record](features/unified-qt-workbench/downstream-placement-evidence.json). 104 moves preserve values, operations and existing 87 Rust/89 QML cases; 16 boundary cases, optimized build and six native smokes pass. The [OFDM settings facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-ofdm-settings-facade-accepted) adds public configuration/timing adoption with 88 Qt Rust/89 QML cases, 16 boundary cases, optimized build and six native smokes passing. The [decision-region facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-decision-region-facade-accepted) removes Qt clipping through the accepted public query; scoped geometry/QML/boundary, Clippy and native build/smokes pass. The confidence histogram still awaits result-backed adoption. The [lifecycle/receiver contract unit](features/unified-qt-workbench/validation.md#uiu-ds-01-adapter-contracts-facade-accepted) adopts public configuration/stage contracts and separate named receiver-option/OCD limits; scoped Rust/QML, boundary, Clippy and native checks pass. The [verification chart contract unit](features/unified-qt-workbench/validation.md#uiu-ds-01-verification-contract-facade-accepted) uses the public report and one named display cap, with exact source-preservation/scoped Qt/boundary/native acceptance. The [source-catalog OCD compatibility prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-source-profile-compatibility-api-accepted) passes 11 Rust/13 installed native cases, Clippy and exact 564/537 operation tracing; Qt adoption remains pending. The [idle replay-capacity prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-idle-replay-capacity-api-accepted) passes six Rust/13 installed native cases, Clippy and exact 565/538 operation tracing before Qt adoption. The [minimum-window timing prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-minimum-observation-timing-api-accepted) passes ten Rust/14 installed native cases, Clippy and exact 566/539 operation tracing before Qt timing-help adoption. The [relative channel-power prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-relative-channel-power-api-accepted) passes ten Rust/12 installed native cases, with separate Rust process parity and all 566/539 operation rows unchanged, before idle preview adoption. The [unnamed file-source compatibility prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-unnamed-file-source-api-accepted) passes 20 Rust/16 installed native cases and exact 567/540 operation tracing before restoring the idle TX consumer. The [idle TX facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-idle-transmitter-preview-facade-accepted) passes 11 targeted Rust/89 QML cases, 16 boundary regressions, Clippy, optimized build and six native checks. Original source/file-label/timing/spectrum behavior is retained through public operations and named presentation policies. Three scientific dependencies and 37 frozen files remain; the [resource build-cache follow-up](features/unified-qt-workbench/validation.md#uiu-ds-01-resource-build-cache-accepted) passes real Cargo cache/invalidation checks, 20 boundary regressions, Clippy and six native checks. The [public progress-phase prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-public-progress-phase-accepted) passes four Rust/ten installed native compatibility cases and exact operation tracing; its earlier fresh-source-wheel claim is corrected in the evidence, with new-artifact revalidation in the worker prerequisite. The [wall-time facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-wall-time-adapter-facade-accepted) passes three Rust cases, targeted elapsed/pause/completion QML, 20 boundary cases, Clippy and six native checks with named shared clock units. The [worker budget/progress-age prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-worker-budget-and-progress-age-accepted) passes six Rust/twelve exact-archive installed native cases, 38 metadata cases, root/native Clippy and strict 569/542 operation tracing before worker adoption. Earlier phase-wheel provenance is explicitly corrected; all prior cases and receipts are preserved. The [typed diagnostic prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-structured-engine-diagnostic-accepted) passes ten Rust/thirteen exact-archive native cases, 38 metadata cases, root/native Clippy and strict 570/544 tracing before help/worker consumption. The [controlled worker facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-controlled-worker-facade-accepted) replaces direct engine/probe execution with public typed requests, serial controls and actual bounded stage queries. Its focused acceptance includes original scientific/instrument assertions, file recovery, pause/cancellation, stale-result rejection, independent H tolerance and saved-project admission. Four full source exceptions retire; the single Designer regression update preserves every production/other-test byte and leaves its remaining debt frozen. After that worker unit, 33 frozen files/105 reference sites remained. The [transmitted PLC message viewer unit](features/unified-qt-workbench/validation.md#uiu-ds-01-transmitted-plc-message-viewer-facade-accepted) replaces private frame/MAC/descriptor and completion-time decoding with public typed inspection, preserving labels, original byte coordinates and explicit unsupported presentation states. Shared hex formatting and purpose-specific byte-layout/display policies replace duplicate literals. Existing backend tests retain the retired Qt boundary/overflow oracles; focused Qt/API/QML checks pass. Two further entries retired, leaving 31 files/103 sites. The [pre-channel physical-bin scatter unit](features/unified-qt-workbench/validation.md#uiu-ds-01-pre-channel-physical-bin-scatter-facade-accepted) now uses actual public physical-bin I/Q/frequency/role metadata and public selector admission, preserving independent range/measurement oracles and named drawing policies. One more whole entry retires: 30 frozen files/102 reference sites/three scientific dependencies remain. Physical-power/spectrum consumers remain frozen pending their own compatibility gates. The [spectrum sample-budget prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-spectrum-sample-budget-api-accepted) adds one passive public Rust/native capacity operation, preserving the existing query shape/defaults and scientific window-count owner. Independent boundaries, actual long-CP retained-prefix compatibility, exact-archive installed native parity and complete operation tracing precede Qt adoption. No frozen entry retires in this API unit. The [retained TX stage/physical-power unit](features/unified-qt-workbench/validation.md#uiu-ds-01-retained-transmitter-views-facade-accepted) replaces Qt power/interleaver reconstruction with public actual observations while preserving stage pages, graph/rare-role assertions and backend numerical anchors. Three whole-file entries retire, leaving 27 files/96 sites/three dependencies; the two TX spectrum functions are preserved byte-for-byte under a focused review and remain frozen pending ordered-frame electrical calibration. The [calibrated ordered-frame API prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-calibrated-ordered-frame-api-accepted) composes existing normalized metadata and calibrated power through one estimate with ten focused Rust/eleven exact-wheel native cases and additive export tracing. Qt adoption remains separate for that API prerequisite. The [TX spectrum facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-tx-spectrum-facade-accepted) now uses accepted sequence/continuous spectra and named legacy sample budgets, preserving actual three-/seven-average and zoom/power/error behavior. Level 1 targeted Qt checks/build pass; one whole entry retires, leaving 26 files/94 sites/three dependencies. The [RxMER animation preview unit](features/unified-qt-workbench/validation.md#uiu-ds-01-rxmer-animation-preview-facade-accepted) uses the existing public immutable measurement owner while preserving sparse order, exact source/frame/hash metadata and bounded chart output. Level 1 targeted Rust/QML, Clippy, boundary, build and traceability checks pass; one whole exception retires, leaving 25 files/93 sites/three dependencies. The [source-verified FEC recovery prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-source-verified-fec-recovery-api-accepted) adds a paired immutable whole-run query before Qt adoption. Six Rust/eight exact-wheel native cases, scoped Clippy and strict additive inventories pass; the five-word independent oracle and all prior rows/history remain intact. Qt boundary debt is unchanged for this API unit. The [FEC monitor facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-fec-monitor-recovery-facade-accepted) formats the accepted backend recovery counts, preserving original chart/partial/retention behavior and the backend classification oracle. Four targeted Qt Rust/two QML behavior cases, Clippy, boundary, build and traceability pass. One complete exception retires, leaving 24 files/91 sites/three dependencies. The [profile plot facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-profile-plot-inspection-facade-accepted) replaces Qt scientific profile summaries/Shannon/extrema with authoritative public inspection. Five Rust/three QML behaviors, Clippy, boundary, build and traceability pass; raw byte IDs, original values/markers and separate named drawing policies remain compatible. One whole entry retires; a test-only neighbor review preserves all production/other-test bytes and original assertions. The boundary retains 23 files/88 sites/three dependencies. The [source-file admission prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-source-file-admission-api-accepted) adds paired limits/metadata and shared-buffer fill replacement before source-editor adoption. Six Rust/ten exact-wheel native cases, scoped Clippy and complete additive inventories pass; original byte/fill policies and every previous row/history remain intact. No Qt boundary entry retires in this API unit. The [source editor facade unit](features/unified-qt-workbench/validation.md#uiu-ds-01-source-editor-admission-facade-accepted) adopts public source admission/limits/counts/shared fill and typed accepted snapshots. Six Qt Rust/one QML behavior, two Rust/two reused-artifact native saved-project cases, Clippy, boundary, build and traceability pass. Exact export/default/dormant/byte-buffer behavior is retained; two whole entries retire and a source-type-only session review leaves all other bytes/private sites frozen. The boundary retains 21 files/85 sites/three dependencies. This parent and the final numeric audit stay open.

  The [raw source-catalog prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-raw-source-catalog-api-accepted) records paired passive frame/measurement/response/Designer acceptance before Qt adoption. Existing run-ID limits and original input/provenance semantics remain unchanged; parent acceptance remains incomplete.

  The [profile input owner facade](features/unified-qt-workbench/validation.md#uiu-ds-01-profile-input-owner-facade-accepted) records shared-catalog/public decoder/geometry/tree adoption and targeted Qt/QML/persistence acceptance. Two whole exceptions retire, leaving 19 files/79 sites/three dependencies; the parent remains unchecked.

  The [original measurement-frame prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-original-measurement-frame-api-accepted) records the additive channel observation/data aliases and paired native ownership/provenance acceptance before measured-input adoption. Parent Level 2 and final Level 3 remain pending.

  The [ordinary measurement admission facade](features/unified-qt-workbench/validation.md#uiu-ds-01-ordinary-measurement-admission-facade-accepted) records public loader/frame adoption with the exact legacy Designer route retained. Focused Qt/QML/project and Rust/native persistence evidence passes; 19 files/77 sites/three dependencies remain frozen, including the remaining coarse Designer detection site in this owner.

  The [profile-performance observation prerequisite](features/unified-qt-workbench/validation.md#uiu-ds-01-profile-performance-observation-api-accepted) records paired actual-carrier/ideal-capacity and scoped report projection before Qt adoption, with existing classic report compatibility. Parent Level 2 and final Level 3 stay incomplete.

  The [profile-performance viewer facade](features/unified-qt-workbench/validation.md#uiu-ds-01-profile-performance-viewer-facade-accepted) retires its complete private-science boundary entry through the accepted public observation. The remaining migration inventory is 18 files/75 sites/three dependencies; parent acceptance remains pending.

  The [channel/RX observations facade](features/unified-qt-workbench/validation.md#uiu-ds-01-channel-and-receiver-observations-facade-accepted) retires four further files and the private response calculation. Inventory at that accepted checkpoint: 14 files/66 sites, comprising measurement/Designer/channel-configuration/session owners (54 sites) and bounded receiver QAM/soft-history owners (12 sites), then removal of the three scientific dependencies. These are remaining UIU-DS-01 owners, not new parent tasks. Full downstream acceptance precedes UIU-SESSION-01 and the dual-tab shell.

  The [measured-input prerequisite contracts](features/unified-qt-workbench/validation.md#uiu-ds-01-measured-input-prerequisite-apis-accepted) add explicit synthetic-unity views and authoritative Designer domain reports before Qt adoption. Frozen inventory and parent acceptance stay unchanged.

<a id="task-uiu-session-01"></a>
- [x] **UIU-SESSION-01** Make direction sessions explicit and serialize initial dispatch.
  Requirements: [REQ-UIU-03](../requirements.md#req-uiu-03), [REQ-UIU-06](../requirements.md#req-uiu-06), [REQ-UIU-07](../requirements.md#req-uiu-07).
  Dependencies: [UIU-DS-01](#task-uiu-ds-01).
  Architecture/files: [shell owner](../architecture.md#unified-qt-session-and-file-lifecycle), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Remove implicit input/latest-result routing, identify session/generation/run callbacks, keep isolated stores and aggregate retention budgets; test Busy/paused ownership, stale callbacks, cancel/destruction and no cross-tab overwrite. Enforce the [approved retention contract](features/unified-qt-workbench/retention-contract-decision.md) across payload bytes, ordered-container entries and shared roots, including pre-production bounds and queued/old aliases. The [2026-11-24 approved clarification](features/unified-qt-workbench/retention-contract-decision.md#approved-presentation-and-channel-boundaries) requires logical QML UTF-16/entry/view limits and explicit standard-channel/slot populations while excluding private synchronization bookkeeping. Both approved contracts have concrete current consumer acceptance in C1–C6.
  Current acceptance: [C6 integrated evidence](features/unified-qt-workbench/validation.md#uiu-session-01-integrated-acceptance) closes all six frozen conditions. Current full workspace/doctests/example/analysis, 203 installed native tests and 25 packaging contracts pass; complete C5 Qt Rust/QML/native pressure and current executable evidence is reused after exact hash verification. Earlier unit frontiers below are checkpoint history. No SESSION blocker remains; UIU-SHELL-01 follows without reopening completed owners.
  Closure scope: [C1–C6](features/unified-qt-workbench/session-closure.md) freezes the existing required blockers, exact owners and minimum acceptance checks. No new requirements or owner categories; tabs/actions and final numeric review stay with their existing tasks. All conditions are now closed; immediately continue UIU-SHELL-01.
  Evidence: [explicit ownership foundation](features/unified-qt-workbench/validation.md#uiu-session-01-explicit-ownership-foundation) accepts the reviewed pure application coordinator with 16 focused tests, Clippy/format and boundary checks. It is not registered in the executable. At that checkpoint, actual downstream store/worker migration, two real direction consumers, aggregate accounting and [complete session acceptance](features/unified-qt-workbench/validation.md#shell) remained pending. Subsequent progress is recorded below; keep this parent unchecked.
  The [explicit downstream context migration](features/unified-qt-workbench/validation.md#uiu-session-01-explicit-downstream-context-migration) removes all six unbound scientific data stores and propagates actual owner handles through downstream adapters and instruments. Existing worker assertions and independent scientific values are preserved. Shared callback identities, terminal dispatch, real upstream ownership and aggregate accounting remain the finite next acceptance scope; this context unit does not complete the parent.
  The [terminal transport](features/unified-qt-workbench/validation.md#uiu-session-01-terminal-worker-transport) adds genuine-token bounded callbacks and known-completion lease disposal, tested across real threads, panic, spawn failure and destroyed GUI owners. It is not yet wired into direction workers; real consumer and aggregate-byte acceptance remain pending.
  The [accepted-edit cancellation transitions](features/unified-qt-workbench/validation.md#uiu-session-01-accepted-edits-during-cancellation) preflight candidate ownership/revision exhaustion before cancel/adoption and preserve the old worker's terminal lease. At that checkpoint, actual adapter wiring and the retention-contract decision remained open; that unit did not change accounting wording or acceptance state. The user has since [approved the bounded payload/container/root contract](features/unified-qt-workbench/retention-contract-decision.md); its implementation gates remain open.
  The [actual upstream controller preparation](features/unified-qt-workbench/validation.md#uiu-session-01-actual-upstream-controller-preparation) passes 37 combined primary-checkout ownership/public-API cases, including ten real upstream controller cases. Genuine controls, actual report provenance and charged alias disposal are tested; fixture accounting ticks are not byte estimates. Canonical host wiring, public resource metadata, aggregate admission and Qt/Level 2 acceptance remain pending.
  The [multidimensional admission primitive](features/unified-qt-workbench/validation.md#uiu-session-01-approved-multidimensional-retention-admission) passes 45 combined ownership/controller cases, including independent byte/entry/root limit and overflow, concurrent admission and final-drop tests. The approved contract is recorded; scientific root metadata/pre-production bounds and actual aggregate host/runtime acceptance remain pending.
  The [public retained-root metadata unit](features/unified-qt-workbench/validation.md#uiu-session-01-public-retained-root-metadata) adds passive upstream Rust/native metadata through the shared contract, including actual private caches/capacities/decoder and observation ownership. Nine common, 137 upstream, 25 facade and 20 installed native cases pass; one existing opt-in benchmark stays ignored. Downstream roots, pre-production bounds and real host/Qt aggregate admission remain pending; no task completion is inferred.
  The [downstream retained-root metadata unit](features/unified-qt-workbench/validation.md#uiu-session-01-downstream-retained-root-metadata) accepts the four existing request/sweep/result/archive owners in Rust/native Python. It passes 103 Rust cases/doctests, 34 exact-wheel native cases and strict additive 606/579 operation tracing. Historical archive statistics and downstream behavior remain unchanged. The [output-construction boundary](features/unified-qt-workbench/retention-contract-decision.md#output-construction-boundary-requiring-clarification) is now approved: retained copy source/target and candidate owners are aggregated; temporary construction and numerical scratch have separate finite limits. Pre-production bounds, separate input/presentation charges and real host/Qt aggregate admission remain pending.
  The [independent input/idle-preview closure](features/unified-qt-workbench/design.md#independent-input-and-idle-preview-owner-closure) identifies seven live downstream owners and one PNM Designer owner outside those four roots. Its [primary metadata acceptance](features/unified-qt-workbench/validation.md#uiu-session-01-independent-input-and-preview-metadata) passes 84 Rust and 47 exact-wheel native cases, with additive 615/585 operation tracing. Current input/preview/Designer roots are covered; pre-production output/copy bounds and all application DTO/JSON/copy/queue charges remain separate host work.

  The [pre-production archive pair](features/unified-qt-workbench/validation.md#uiu-session-01-pre-production-detached-archive-bounds) passes 79 Rust/28 installed native cases and 24 direct reference cases. Exact target capacities and every pre-copy limit are enforced; legacy statistics/queries remain compatible. Additive 617/588 operation tracing passes. Full-run DS/US bounds, host charges/wiring and complete session acceptance remain pending.
  The [session-output pairs](features/unified-qt-workbench/validation.md#uiu-session-01-pre-production-session-output-bounds) accept full-loop, upstream-report and idle-TX target bounds/bounded operations with 115 unique Rust/48 installed-native cases, 18 direct reference cases and additive 623/594 operation tracing. Final capacities and pre-production rejection are verified; actual Qt adoption, application owner charges, shared host/registration and complete Level 2 acceptance remain pending. No parent completion is inferred.

  The [downstream Qt target adoption](features/unified-qt-workbench/validation.md#uiu-session-01-downstream-qt-retained-target-adoption) passes 18 Qt Rust cases, four QML behavior cases/two fixture hooks, Clippy, final boundary, fresh optimized build and six native probes. The actual full-loop/preview/history consumers use bounded operations; shared host reservations and complete session acceptance remain pending.
  The [upstream controller target admission](features/unified-qt-workbench/validation.md#uiu-session-01-upstream-controller-target-admission) passes 48 combined ownership/public-upstream cases, including 13 actual controller cases. Real scientific/wrapper charges and exact-session prepared report targets replace caller-asserted quantities; bounded dispatch preserves lease, partial reports and final-alias retention. Outer app/control/transport/DTO charges, canonical host wiring/registration and complete Level 2 acceptance remain pending.
  The [actual downstream host/terminal adoption](features/unified-qt-workbench/validation.md#uiu-session-01-actual-downstream-host-and-terminal-adoption) passes 75 unique Cargo-native Rust cases, four QML behavior cases, all-target Clippy, fresh optimized build and six desktop probes. Context/Model now uses canonical generation/run identities and genuine global leases; real DS/US tests prove paused/cancelling exclusion, Busy preserving old results, rebind/stale rejection and terminal disposal. Fixed readiness metadata is charged; full scientific/application retained-owner closure and upstream QObject wiring remain open. Keep this parent unchecked.
  The [registered upstream session adapter](features/unified-qt-workbench/validation.md#uiu-session-01-upstream-qobject-and-background-preparation) passes 59 unique Rust cases, 91 QML runner cases, all-target Clippy, optimized build and six native probes. Off-GUI Apply/target preparation preserves accepted owners and uses canonical guards; Stop suppresses pending dispatch, actual pause/cancel retains the lease until terminal. Main constructs the thin QObject on the shared host. Full retained-owner closure and Level 2/milestone acceptance remain open; persistent tabs and upstream user controls stay in dependent tasks.

  The [downstream request/plan owner admission](features/unified-qt-workbench/validation.md#uiu-session-01-downstream-request-and-plan-owner-admission) passes 87 primary-worktree Rust cases, all-target Clippy, formatting/boundary, optimized build and six native probes. Valid candidate rejection covers all three aggregate dimensions; old worker/final aliases and pre-reserved cross-host rebind are tested using actual roots and reports. Per-profile working requests, result/DTO/input/preview/history/infrastructure owners and complete Level 2/milestone gates remain open.

  The [existing observation-query envelope](features/unified-qt-workbench/validation.md#uiu-session-01-existing-observation-query-copy-envelope) passes 93 scoped Rust/25 installed-native cases, four QML behaviors, Clippy, fresh optimized build and six native probes. Exact final capacities let each existing stage/inventory Rust return fit the source result payload, without new operations or changed values/errors. Individual queries, concatenated observations and JSON/native presentation owners remain separately charged; SESSION acceptance stays open.

  The [downstream backend-result target](features/unified-qt-workbench/validation.md#uiu-session-01-downstream-backend-result-target-admission) passes 93 Rust cases, four QML behaviors, all-target Clippy, fresh optimized build and six desktop probes. Exact public target/wrapper admission occurs before execution, preserves queued/old aliases and keeps the previous report on rejected replacement. Dynamic projections, working requests and independent input/preview/history/infrastructure owners remain open; this is not SESSION acceptance.

  The [per-profile execution request unit](features/unified-qt-workbench/validation.md#uiu-session-01-per-profile-execution-request-admission) records 95 unique selected Rust passes across the initial run and corrected seven-case rerun, four QML behaviors, Clippy, fresh optimized build and six desktop probes. Final narrowed candidates use existing current-root admission; intermediate copies release before execution. Test-only zero-entry and cancel-lifetime corrections retain the failed initial logs. Working requests are now covered; dynamic projections, inputs, preview/history and infrastructure remain open.

  The [stored observation/capture unit](features/unified-qt-workbench/validation.md#uiu-session-01-stored-observation-and-capture-admission) passes 107 selected Rust cases, one focused final diagnostic confirmation, four QML behaviors, all-target Clippy, fresh optimized build and six desktop probes. Query overlap and exact typed/JSON targets are pre-admitted; real-worker rejection preserves completed science, static warnings and final-alias charges. Independent instrument/transport, input/editor/project, preview/history and infrastructure owners remain open; SESSION stays unchecked.


  The [idle transmitter-preview unit](features/unified-qt-workbench/validation.md#uiu-session-01-idle-transmitter-preview-owner-admission) passes 23 selected Rust cases, four QML behaviors, all-target Clippy, optimized build and six desktop probes. Prepared requests/layouts share charged immutable owners; the actual queued/current product is pre-admitted. Cross-host rebind precedes live cancellation/replacement. The failed initial fixture assertion and corrected source-host lifetime check are retained. Input/history, independently escaping presentation/transport and infrastructure owners remain open; SESSION stays unchecked.

  The [detached receiver-history unit](features/unified-qt-workbench/validation.md#uiu-session-01-detached-receiver-history-admission) passes 29 selected Rust cases, four QML behaviors, Clippy, optimized build and six desktop probes. Public target admission includes the actual Snapshot wrapper/root before copy; the archive moves without an extra clone and selected old aliases retain their charge. Host rejection preserves existing history/science. Performance, input/editor/project, independent instrument/transport and outer infrastructure owners remain open; SESSION stays unchecked.

  The [copied performance unit](features/unified-qt-workbench/validation.md#uiu-session-01-copied-receiver-performance-admission) records 71 unique selected Rust passes across the wider run and corrected 15-case rerun, four QML behaviors, Clippy, optimized build and six desktop probes. Final normalized Entry storage is admitted before adoption; initial catalog failure preserves both histories and returns the unstarted lease. Completed science survives later display rejection. Three historical fixtures now include actual initial/cache reservations; failed initial logs remain. Input/editor/project, registry/query/transport and infrastructure owners remain open; SESSION stays unchecked.

  The [atomic input/document unit](features/unified-qt-workbench/validation.md#uiu-session-01-atomic-accepted-input-and-saved-document-admission) records 115 unique Rust passes across retained initial failures and targeted reruns, six installed-native saved-project cases, four QML behaviors, final Clippy/format/boundary, optimized build and six desktop probes. Matching inputs/sections publish once before editor acceptance; read/Save aliases retain their owner. Queued Open inputs reject foreign/stale canonical keys and intervening accepted-owner changes before target/path publication. Prepared editor/Designer and all-target receiver/preview readiness, other registry/query/transport/infrastructure owners and complete SESSION gates remain open; keep this parent unchecked.


  The [prepared-project target preflight](features/unified-qt-workbench/validation.md#uiu-session-01-prepared-project-target-preflight) admits receiver request/plan and transmitter inputs against the destination budget before project publication. Guarded readiness commits under the original accepted-owner lock; GUI attachment reuses the genuine key and existing reservations. Successful edits invalidate older unconsumed transfers. Focused evidence and retained failed attempts are linked there; editor/Designer, independently retained transport/infrastructure and complete SESSION acceptance remain pending. Keep this parent unchecked.

  The [retained editor candidate unit](features/unified-qt-workbench/validation.md#uiu-session-01-retained-editor-candidates-and-prepared-transfer) passes 95 unique Rust cases, six installed-native saved-project cases, eight QML behaviors, all-target Clippy, optimized build and six desktop probes. Source/profile/measurement candidates admit before replacement; queued Open/New transfers reuse those guards. New preflights all resets before changing the project or Save path, and untouched measurement defaults borrow unchanged static text. Initial compile and Clippy failures remain recorded. Designer sessions/workers/exports, registry/presentation/infrastructure owners and complete SESSION gates remain open; keep this parent unchecked.

  The [receiver registry unit](features/unified-qt-workbench/validation.md#uiu-session-01-receiver-registry-storage) admits QAM slot/status capacities before replacement and normalizes performance buffers to occupied, already charged slots. Both initial catalogs admit before either replaces old history. Focused evidence preserves the initial fixture-baseline failures and corrected passes; fixed infrastructure, Designer, retained presentation and full SESSION gates remain open. Keep this parent unchecked.

  The [Designer Session input unit](features/unified-qt-workbench/validation.md#uiu-session-01-retained-designer-session-copies) admits actual GUI sessions and both independent generation/export Session copies, preserving guards through worker completion and rejected replacement. Existing document ceilings have separate named purposes. Focused runtime evidence and the remaining direct prior-Ready export regression gap are linked there. Worker envelopes/output queues, export products, retained presentation/fixed infrastructure and full SESSION gates remain pending; keep this parent unchecked.

  The [export-product unit](features/unified-qt-workbench/validation.md#uiu-session-01-retained-export-products-and-ready-state-rollback) admits complete immutable Prepared frames/JSON before queueing and shares their guard through Ready/save aliases. Working preserves previous Ready until terminal failure/cancellation/disconnection; direct real-state input/product rejection and prepare/save spawn-failure tests close the previous coverage gap. Saved/error envelopes, other worker/queue data, retained presentation/fixed infrastructure and full SESSION gates remain pending; keep this parent unchecked.

  The [generated capture-batch unit](features/unified-qt-workbench/validation.md#uiu-session-01-retained-designer-capture-batches) admits actual original/frame/Origin capacities before queueing. Its staging reservation survives until independent editor admission; cancellation, stale completion and all three target-limit rejections preserve the old editor. Focused runtime and initial fixture-baseline correction are recorded there. Worker envelopes, retained presentation/fixed infrastructure and full SESSION acceptance remain pending; keep this parent unchecked.

  The [worker-input unit](features/unified-qt-workbench/validation.md#uiu-session-01-retained-designer-worker-inputs) independently admits parsed recipe/selection data and persistent generation snapshots before thread publication. Input guards survive detached completion and output admission; later input rejection preserves the prior Ready owner. Source/actual-consumer evidence and remaining terminal/presentation/infrastructure gates are linked there. Keep this parent unchecked.

  The [worker-error unit](features/unified-qt-workbench/validation.md#uiu-session-01-retained-worker-error-completions) admits actual message/private diagnostic storage before generation/export queueing, preserving detailed responses and previous accepted owners. A rejected error publishes only a fixed fallback after dropping unadmitted data. Focused execution and remaining Saved/presentation/fixed-infrastructure acceptance are linked there; keep this parent unchecked.

  The [save-completion unit](features/unified-qt-workbench/validation.md#uiu-session-01-retained-save-completion-data) admits queued Value/JSON capacity and preserves actual publication status if details are rejected. Real public-API JSON file, null/grid/value/time preservation, cancellation and existing-output no-overwrite cases support the focused unit. Remaining control/transport/closure/fixed infrastructure, retained presentation and full SESSION gates remain pending; keep this parent unchecked. Earlier unit frontier descriptions remain checkpoint history.

  The [fixed Context Store unit](features/unified-qt-workbench/validation.md#uiu-session-01-canonical-fixed-downstream-stores) admits all five shared Store pointees/roots on the canonical budget. Detached project Stores remain independent; explicit construction and boxed editors preserve acyclic ownership and separate charges. Boundary/rollback/final-alias, complete affected Qt/QML and compatibility evidence are linked there. Fixed host/control/transport, other metadata, persistent presentation and full SESSION acceptance remain pending; keep this parent unchecked.

  The [canonical fixed host unit](features/unified-qt-workbench/validation.md#uiu-session-01-canonical-fixed-application-host) admits Accounting/gate/Sessions storage without double-counting inline readiness. Lease aliases preserve gate admission after host destruction; generic counters keep zero baselines. All321 Qt Rust cases, exact fixed-boundary/rollback/drop evidence and fresh native probes pass. Control metadata, concrete worker/transport, other metadata, persistent presentation and complete SESSION gates remain open; keep this parent unchecked.

  [Scientific control metadata](features/unified-qt-workbench/validation.md#uiu-session-01-scientific-control-allocation-metadata) now passes paired acceptance for exactly three existing Qt consumers: 50 distinct Rust cases plus two direction-feature executions, 20 installed native cases, 17 Qt cases and six fresh desktop probes. Old inventories are preserved; no scientific mode or completed milestone changes. Commit this API prerequisite before actual Qt control/wrapper/worker admission. Other metadata, transport/QML policy and complete SESSION acceptance remain pending; keep the parent unchecked.

  [Concrete control admission](features/unified-qt-workbench/validation.md#uiu-session-01-concrete-scientific-control-admission) passes 92 distinct affected Qt Rust cases, 51 Workbench QML checks and six fresh rebuilt-desktop probes. Two old request-owner fixtures initially omitted the newly admitted controls; both pass after exact accounting corrections, with scientific assertions preserved. Final execution aliases retain their charge; foreign upstream controls reject before claim. Timing, outer worker/transport, other metadata and QML remain separate; no policy answer is assumed. Keep SESSION unchecked pending complete acceptance.

  [Concrete run-timing admission](features/unified-qt-workbench/validation.md#uiu-session-01-concrete-run-timing-admission) passes 85 distinct affected Qt Rust cases and six fresh rebuilt-desktop probes. Exact capacity, clock epoch, overlapping old/candidate reservations, transactional Start rejection and final aliases are covered. Existing QML/native evidence is explicitly reused without a rerun claim. Outer runtime/transport, errors/paths/help and persistent presentation remain separate; SESSION stays unchecked.

  [Admitted worker failure payloads](features/unified-qt-workbench/validation.md#uiu-session-01-admitted-worker-failure-payloads) pass 127 distinct affected Qt Rust cases and six fresh desktop probes. One new stale-terminal fixture initially expected success; its corrected assertion verifies the existing StaleCallback and released lease. Existing Designer fallback, downstream old results and upstream category/controller remain. Payload, envelope and later GUI-copy acceptance remain distinct; SESSION stays unchecked and no channel policy answer is assumed.

  [Offline help catalog lifetime](features/unified-qt-workbench/validation.md#uiu-session-01-offline-help-catalog-lifetime) passes 14 distinct Qt Rust cases (one strengthened exact-source boundary rerun) and six fresh desktop probes. The permanent parsed heap cache is removed; original help output, numeric context and retained Diagnostic accounting remain. The separately recorded queued-failure integration is now validated; other owners and complete SESSION acceptance remain pending.

  [Original source-path ownership](features/unified-qt-workbench/validation.md#uiu-session-01-original-source-path-ownership) passes all 359 Qt Rust cases and six fresh desktop probes. Exact registry/record capacities, fourth-root constructor rollback, unchanged three-root core, actual symlink imports, protected Save and direction-local successful Open/New pass. Previous results, original bytes and project schema remain; other paths/metadata and full SESSION acceptance stay open.

  [Persistent direction-model metadata / C1](features/unified-qt-workbench/validation.md#uiu-session-01-persistent-direction-model-metadata) passes 369 distinct Qt Rust cases across the complete affected run and two corrected pressure-fixture reruns, plus six fresh desktop probes. Actual error/options guards, strict host rollback, queued moves and unchanged help/status semantics pass. Compile/fixture failures remain recorded; original scientific assertions/budgets are preserved. Five frozen conditions C2–C6 remain; keep SESSION unchecked.

  [Concrete fixed runtime owners / C2](features/unified-qt-workbench/validation.md#uiu-session-01-fixed-runtime-owners) pass 378 distinct Qt Rust cases across one complete run and twelve corrected fixed-owner fixture reruns, plus six fresh desktop probes. Three admitted model Boxes, same-host queued transfer, unavailable/retry controls, real preview non-overlap and original-controller/slot final aliases pass. Original scientific boundaries/assertions remain; failed initial fixtures are retained. Four frozen conditions C3–C6 remain; SESSION stays unchecked.

  [Concrete worker transport / C3](features/unified-qt-workbench/validation.md#uiu-session-01-concrete-worker-transport) passes 392 distinct Qt Rust cases across the complete affected run and corrected feature reruns, plus six fresh desktop probes, Clippy/format and API-boundary checks. Actual closure/control/frame storage and independent channel/slot populations survive queued/received/stale/disconnected final owners. Original scientific gates still execute after transport admission; exact cleanup replaces obsolete terminal-receipt assumptions. Initial compile/fixture failures remain recorded. Three frozen conditions C4–C6 remain; SESSION stays unchecked.

  [Project paths and metadata / C4](features/unified-qt-workbench/validation.md#uiu-session-01-project-paths-and-metadata) pass all 36 affected Qt Rust cases (14 new), actual UI-saved Rust/installed-Python parity, ten existing installed saved-input cases, six fresh desktop probes, Clippy/format and boundary checks. Exact original path/JSON capacities, guarded loader/adoption moves, stale/foreign/cancelled disposal, Save rejection before writes and borrowed-path reuse pass. One old lifetime ledger and a fixture-only dead-code boundary were corrected; failed attempts remain recorded. Two frozen conditions C5/C6 remain; SESSION stays unchecked.

  The independent [bridge Apply-help owner](features/unified-qt-workbench/validation.md#uiu-session-01-apply-help-owner) passes 18 affected Qt Rust cases and six fresh desktop probes. Original message/help and receiver state remain; exhausted detail admission uses the existing static fallback. At that checkpoint core Model metadata was pending; C1 above now closes it. Complete SESSION acceptance remains open; native Apply-pressure interaction is not claimed from owner/helper or startup probes.

  [Persistent presentation admission / C5](features/unified-qt-workbench/validation.md#uiu-session-01-persistent-presentation-admission) passes all 416 Qt Rust cases, eleven QML suites (163 pass records including init/cleanup), optimized build, six current native probes and actual receiver Apply/Help under held pressure plus recovery. Original observations, native validation and scientific limits remain. One frozen condition remains: C6 integrated acceptance; SESSION stays unchecked. Earlier unit frontier/count descriptions are checkpoint history.

<a id="task-uiu-shell-01"></a>
- [x] **UIU-SHELL-01** Build persistent direction tabs and scoped shell actions.
  Requirements: [REQ-UIU-05](../requirements.md#req-uiu-05), [REQ-UIU-06](../requirements.md#req-uiu-06), [REQ-UIU-07](../requirements.md#req-uiu-07), [REQ-UIU-08](../requirements.md#req-uiu-08), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UIU-SESSION-01](#task-uiu-session-01).
  Architecture/files: [shell owner](../architecture.md#unified-qt-session-and-file-lifecycle), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Preserve File/Settings/About/update and DS workbench, remove internal canvas title, retain controls/focus; test switching during idle/run/pause, selections, separate dirty states and second Start rejection.
  Evidence: [SHELL acceptance](features/unified-qt-workbench/validation.md#uiu-shell-01-persistent-tabs-and-scoped-actions) passes all 421 Qt Rust cases, fourteen QML suites (198 pass records including init/cleanup), Clippy/format/final boundary, optimized build, six native startup/project probes, actual idle/run/pause/menu/control routing and receiver Apply/Help pressure/recovery. Twenty-five packaging resource contracts pass. Unchanged backend/native milestone evidence is explicitly reused; US editing/instruments, unified File/recovery and installed-platform acceptance remain separate. Continue UIU-US-01.

<a id="task-uiu-us-01"></a>
- [x] **UIU-US-01** Implement approved upstream startup layout and configuration drill-ins.
  Requirements: [REQ-UIU-10](../requirements.md#req-uiu-10), [REQ-UIU-11](../requirements.md#req-uiu-11), [REQ-UIU-27](../requirements.md#req-uiu-27).
  Dependencies: [UIU-SHELL-01](#task-uiu-shell-01).
  Architecture/files: [upstream owner](../architecture.md#unified-qt-upstream-scientific-presentation), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Implement the [approved startup layout](features/unified-qt-workbench/upstream-startup-layout.md), then verify Qt rendering, block/drill-in interactions, connector roles, keyboard/focus and resize behavior. Visual-input approval is satisfied; keep CM→channel→CMTS samples separate from controls, H/C/C×H/RxMER labels, typed Apply/Cancel and supported-mode admission; no inferred wider support.
  Evidence: [integrated configuration acceptance](features/unified-qt-workbench/validation.md#uiu-us-01-integrated-configuration-acceptance): all 446 Qt Rust cases, fifteen relevant QML suites (247 pass records), affected-suite reruns and the new actual-host pressure suite (13 pass records), Clippy/format/final boundary, optimized build, six native startup/project probes and actual seven-editor/native chooser acceptance pass. Existing downstream native idle/run/pause/menu/control regression and 25 packaging resource cases pass. Exact imported provenance and all previous checklist states remain preserved; unchanged backend/Python milestone evidence is explicitly reused. Continue UIU-US-02; measured input, instruments and upstream project persistence retain their existing tasks.

<a id="task-uiu-us-02"></a>
- [x] **UIU-US-02** Connect upstream execution and direction lifecycle.
  Requirements: [REQ-UIU-03](../requirements.md#req-uiu-03), [REQ-UIU-07](../requirements.md#req-uiu-07), [REQ-UIU-12](../requirements.md#req-uiu-12), [REQ-UIU-27](../requirements.md#req-uiu-27).
  Dependencies: [UIU-US-01](#task-uiu-us-01), [UIU-API-04](#task-uiu-api-04).
  Architecture/files: [upstream owner](../architecture.md#unified-qt-upstream-scientific-presentation), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Only public API worker; actual bounded runs/progress/cancel/partial results, direction-owned controls and results, responsive Qt and downstream isolation. No internal engine access.
  Evidence: [integrated execution acceptance](features/unified-qt-workbench/validation.md#uiu-us-02-integrated-execution-acceptance): all 453 Qt Rust cases, 49 final affected-case reruns, sixteen QML suites (260 pass records), Clippy/format/final boundary, optimized build, actual native upstream pause/resume/switch/foreign-control/cancellation/completion/PRBS-RX, all seven configuration editors, downstream shell and six startup/project probes pass. Cancellation retains 76 completed grants and 150176 compared bits; the later 256-grant run verifies all 505856 source bits with zero errors. Twenty-five packaging resource cases pass. Unchanged scientific/backend/Python milestone evidence is explicitly reused; synthetic and constructed-only evidence remain distinguished. Continue UIU-US-03.

<a id="task-uiu-us-03"></a>
- [x] **UIU-US-03** Integrate upstream native PNM inputs and viewers.
  Requirements: [REQ-UIU-13](../requirements.md#req-uiu-13), [REQ-UIU-21](../requirements.md#req-uiu-21).
  Dependencies: [UIU-US-01](#task-uiu-us-01), [UIU-API-01](#task-uiu-api-01).
  Architecture/files: [upstream owner](../architecture.md#unified-qt-upstream-scientific-presentation), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Actual UCD/RxMER/Pre-Eq binary/JSON, exact original evidence/association, supported residual restrictions, explicit errors and no changed accepted state on failure.
  Evidence: [integrated native input acceptance](features/unified-qt-workbench/validation.md#uiu-us-03-integrated-native-input-acceptance): complete 478-case Qt Rust suite, final 69 affected-case reruns, seventeen QML suites (280 pass records), Clippy/format/boundary and optimized build pass. Actual native pickers admit all three binary/source-JSON families, preserve original evidence on Cancel/rejection, page original RxMER records, and match the installed native Python observations. Both complete measured plans preserve all seven read-only editors and complete independent recovery (50 kHz: 1976 bits; 25 kHz: 4216 bits). Actual synthetic editors, downstream shell, six startup/project probes and twenty-five packaging checks pass. The independently committed [capture-source prerequisite](features/unified-qt-workbench/validation.md#uiu-us-03-lossless-capture-source-api-prerequisite) remains separately scoped; no session/framework expansion. Continue UIU-US-04.

<a id="task-uiu-us-04"></a>
- [x] **UIU-US-04** Render authoritative upstream allocation/pilot grid.
  Requirements: [REQ-UIU-14](../requirements.md#req-uiu-14).
  Dependencies: [UIU-US-01](#task-uiu-us-01), [UIU-API-03](#task-uiu-api-03).
  Architecture/files: [upstream owner](../architecture.md#unified-qt-upstream-scientific-presentation), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Symbol-X/physical-carrier-Y, actual metadata and counts, bounded batched drawing with zoom/pan/inspection/grant selection; geometry/data tests and target-Qt responsiveness/object-budget evidence.
  Evidence: [integrated native resource-grid acceptance](features/unified-qt-workbench/validation.md#uiu-us-04-integrated-native-resource-grid-acceptance): all 493 Qt Rust cases, final 84 affected-case reruns, eighteen QML suites (305 pass records), Clippy/format/final boundary and optimized build pass. Actual native 50/25 kHz controls produce twelve viewports matching every public installed-native cell/metadata field; one Canvas and 71 visual objects cover 1024–4096 cells. Inspection, zoom/pan/frame changes, passive owner preservation, independent tabs, seven-editor and downstream-shell regressions, six startup/project probes and 25 packaging checks pass. The independent Qt viewport policy preserves the larger public/aggregate limits; earlier rejected-state evidence and observed timings remain explicit. Continue UIU-SHARED-01.

<a id="task-uiu-shared-01"></a>
- [x] **UIU-SHARED-01** Extract proven shared QAM/spectrum/response/measurement presentation.
  Requirements: [REQ-UIU-15](../requirements.md#req-uiu-15), [REQ-UIU-16](../requirements.md#req-uiu-16), [REQ-UIU-17](../requirements.md#req-uiu-17), [REQ-UIU-18](../requirements.md#req-uiu-18), [REQ-UIU-21](../requirements.md#req-uiu-21).
  Dependencies: [UIU-DS-01](#task-uiu-ds-01), [UIU-US-02](#task-uiu-us-02), [UIU-US-03](#task-uiu-us-03).
  Architecture/files: [instruments owner](../architecture.md#unified-qt-shared-instruments), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Each extracted scientific renderer needs two real API-backed direction consumers and tests. Keep direction semantics/units/taps/overlays and unavailable states explicit; no numerical science in Qt.
  Implementation: [shared QAM viewport](../../apps/qt/qml/shared/instruments/QamPlot.qml), [upstream analyzer](../../apps/qt/qml/upstream/UpstreamQamDialog.qml), [downstream receiver](../../apps/qt/qml/downstream/instruments/qam/ReceiverQamDialog.qml).
  Tests: [square aspect, anchors and selection](../../apps/qt/tests/tst_qam_plot.qml), [native tap and gesture checkpoints](../../apps/qt/tests/channel_workbench_review.py).
  Refinement: [US-CHANNEL-WB-01](#task-us-channel-wb-01) tracks the shared constellation viewport and interaction regressions.
  Evidence: [channel and QAM refinement](features/unified-qt-workbench/validation.md#channel-direction-and-qam-viewport), [integrated shared-instrument acceptance](features/unified-qt-workbench/validation.md#uiu-shared-01-integrated-shared-instrument-acceptance): all 512 Qt Rust cases, 23 affected QML suites (374 pass records), Clippy/format/final boundary, optimized build and 25 packaging checks pass. Actual 50/25 kHz QAM/PSD/response views match 28 installed-public-API queries; actual DS 22 QAM/12 spectrum/5 response/5 original-measurement views preserve upstream state. Five original RxMER plots match public decoding, including nulls, zoom/Full Source and polling hover; both measured runs recover independently. Native seven-editor, shell and six startup/project regressions pass. Artifact/reuse scopes, resolved failures, guides and dark screenshots remain explicit. Continue UIU-SHARED-02.

<a id="task-uiu-shared-02"></a>
- [x] **UIU-SHARED-02** Share compatible FEC/verification presentation.
  Requirements: [REQ-UIU-15](../requirements.md#req-uiu-15), [REQ-UIU-19](../requirements.md#req-uiu-19), [REQ-UIU-20](../requirements.md#req-uiu-20).
  Dependencies: [UIU-SHARED-01](#task-uiu-shared-01).
  Architecture/files: [exact decoder/presentation design](features/unified-qt-workbench/design.md#uiu-shared-02-actual-decoder-and-independent-verification-consumers), [instruments owner](../architecture.md#unified-qt-shared-instruments), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Actual DS and US results, correct code families, iterations/LLR bounds, partial outcomes, PRBS identity and BER denominator; two real consumers per extraction and unchanged DS behavior.
  Evidence: [integrated decoder/verification acceptance](features/unified-qt-workbench/validation.md#uiu-shared-02-integrated-decoder-and-verification-acceptance): all 522 Qt Rust cases, 113 affected upstream cases, seventeen QML suites (313 pass records), Clippy/format/final boundary, optimized build and 25 packaging checks pass. Twenty-eight actual 50/25 kHz and cancelled decoder views match original public API values; genuine Pause/Stop preserves completed work and incomplete source coverage. Actual DS FEC filters and both verification charts retain original semantics; sixteen dark/light renderer comparisons are byte-identical. Native policy instrument/capture/measured, seven-editor, shell and startup/project regressions pass. Initial owner-watchdog and scrollbar failures, unchanged assertions, successful reruns and final whitespace-only artifact scopes remain explicit. Continue UIU-FILE-01.

<a id="task-prbs-ui-tx"></a>
- [x] **PRBS-UI-TX** Share the PRBS15 seed editor and preserve each direction’s source capabilities. Verify authoritative seeds, keyboard, editable/read-only inputs, feedback, Apply/Cancel and downstream exact file/fill. [Architecture](../architecture.md#shared-prbs-transmit-and-recovered-data-dialogs) · [Requirement](../requirements.md#req-prbs-ui-01).
  The [shared editor](../../apps/qt/qml/shared/components/Prbs15Editor.qml) showed downstream seed 32767, upstream seed 1, and the measured upstream seed read-only. Keyboard replacement and invalid input, Cancel, Apply, native Save As and fresh-process Open passed. Reopened seeds were 1777 downstream and 2777 upstream. The downstream file case preserved 8 original bytes, with 37 additional PRBS15 bits for a 101-bit target. [Seed grid](../images/workbench/prbs-tx-dark.png) · [File and fill](../images/workbench/prbs-tx-file-dark.png).

<a id="task-prbs-ui-rx"></a>
- [x] **PRBS-UI-RX** Share recovered-data metrics and charts. Verify comparison policy, absent and zero counts, full and partial outcomes, scopes and FEC navigation against the direction reports. [Architecture](../architecture.md#shared-prbs-transmit-and-recovered-data-dialogs) · [Requirement](../requirements.md#req-prbs-ui-01).
  The [shared panel](../../apps/qt/qml/shared/instruments/RecoveredDataPanel.qml) matched the native totals on the downstream single-profile example (1,779,000 bits), upstream ideal 25 kHz and measured 25 kHz (4,216 each), and upstream ideal 50 kHz (1,976). Each had zero errors. Both directions opened the existing FEC instrument directly. Both showed unavailable counts before a run and unavailable BER at zero compared bits. A real upstream Stop retained 3,952 compared bits with zero errors and incomplete reference recovery. The empty downstream file completed with zero compared bits. [Downstream results](../images/workbench/verification-results-dark.png) · [Measured upstream](../images/workbench/upstream-example-verification-dark.png) · [Cancelled upstream](../images/workbench/upstream-prbs-partial-light.png). See the [native validation probe](../../apps/qt/qml/validation/PrbsReviewProbe.qml) and [cross-direction validation results](#task-prbs-ui-qa).

<a id="task-prbs-ui-details"></a>
- [x] **PRBS-UI-DETAILS** Move detailed recovered-data rows to a separate popup for both directions.
  Requirements: [REQ-PRBS-UI-02](../requirements.md#req-prbs-ui-02).
  Architecture: [Shared PRBS dialogs](../architecture.md#shared-prbs-transmit-and-recovered-data-dialogs).
  Dependencies: [PRBS-UI-RX](#task-prbs-ui-rx).
  Implementation: [Shared window](../../apps/qt/qml/shared/instruments/RecoveredDataDialog.qml) and [detail rows](../../apps/qt/qml/shared/instruments/RecoveredDataDetailsDialog.qml).
  Tests: [Qt interaction](../../apps/qt/tests/tst_prbs_recovered.qml) and [native review](../../apps/qt/qml/validation/PrbsReviewProbe.qml).
  Acceptance: Open and close the details from either report, verify exact rows and empty-state behavior, and preserve summary, charts and FEC navigation.
  Evidence: [Recovered-data report details](features/unified-qt-workbench/validation.md#recovered-data-report-details).

<a id="task-prbs-ui-qa"></a>
- [x] **PRBS-UI-QA** After [TX](#task-prbs-ui-tx) and [RX](#task-prbs-ui-rx), compare actual downstream and both upstream numerologies against their native reports, verify independent source vectors, Save/Open and cross-direction isolation. Inspect native screenshots in both themes including the minimum viewport. [Architecture](../architecture.md#shared-prbs-transmit-and-recovered-data-dialogs) · [Requirement](../requirements.md#req-prbs-ui-01) · [Scientific contract](../requirements.md#req-uiu-20).
  Passed 23 scientific tests including [independent literal histories](../../crates/dsp/tests/equivalence.rs), seed/bit order, exact bytes and finite fill. Passed 87 affected Qt Rust tests, 511 QML checks, Qt formatting, all-target Clippy, the API boundary and optimized build. The native two-direction file test passed 28 checkpoints using 12 picker actions with both projects configured. The original input files retained their hashes.
  Inspected 18 rendered cases at 1600×900 or 960×640 logical at 125% (1200×800 pixels). The seed fields, chart scopes and footers remained readable. Long receipt details scroll inside the result panel. The [native probe](../../apps/qt/qml/validation/PrbsReviewProbe.qml) accepts `--workbench <project> --prbs-review <case> <new.png>`, for example `upstream-rx-light-narrow` with the shipped 50 kHz workbench. Per-case PNGs are under `docs/development/local/ui-review/prbs-*.png`. Native totals and screenshot paths are in `local/prbs-ui/inspected-captures.txt` relative to this checklist, with run, persistence and test logs in the same local directory. Python wheels, packaging and hosted OS suites were outside this Qt-only change. Public simulation APIs, on-disk project formats and scientific algorithms were unchanged.

<a id="task-prbs-length-01"></a>
- [x] **PRBS-LENGTH-01** Establish shared execution policy and quantity conversions. Verify each direction supplies exactly the meaningful source prefix through the real loop, including finite file/fill. [Architecture](../architecture.md#requested-prbs-payload-length) · [REQ-PRBS-LENGTH-01](../requirements.md#req-prbs-length-01) · [Acceptance](features/simulation-control/design.md#validation).
  The [DS source-probe regression](features/simulation-control/validation.md#downstream-meaningful-source-observation) records exact PRBS and binary-file observation after excluding coding padding. The [DS full-loop test](../../crates/ofdm/tests/api_full_loop.rs) passed zero-length rejection plus 1, 7, 8, 13, 12,000, 14,232 and 14,237 meaningful bits through real TX/RX for each positive request.
  Accepted with the [directional science runs](features/simulation-control/validation.md#directional-scientific-acceptance-evidence).

<a id="task-exec-plan"></a>
- [x] **EXEC-PLAN** Validate DS packer and US grant previews against actual allocations and limits. Verify represented fixed MAP inputs preserve admission rules. [Architecture](../architecture.md#requested-prbs-payload-length) · [REQ-EXEC-PLAN](../requirements.md#req-exec-plan) · [Acceptance](features/simulation-control/design.md#validation).
  Acceptance depends on [PRBS-LENGTH-01](#task-prbs-length-01). See the [DS 1 MiB run](features/simulation-control/validation.md#one-mib-downstream-execution-under-load). The [US zero-capacity grant regression](../../crates/ofdma/tests/report_retention.rs) passed for preview and apply. A positive payload on an empty grant returns the specific capacity error and preserves the original allocation-driven session. That session transmits zero bits and reports unavailable BER.
  Accepted with the [directional science runs](features/simulation-control/validation.md#directional-scientific-acceptance-evidence).

<a id="task-exec-results"></a>
- [x] **EXEC-RESULTS** Validate meaningful runtime counters, BER, pause, cancellation and separate physical overhead in both directions. [Architecture](../architecture.md#requested-prbs-payload-length) · [REQ-EXEC-RESULTS](../requirements.md#req-exec-results) · [Acceptance](features/simulation-control/design.md#validation).
  Acceptance depends on [EXEC-PLAN](#task-exec-plan).
  Accepted with the [directional science runs](features/simulation-control/validation.md#directional-scientific-acceptance-evidence).

<a id="task-exec-clients"></a>
- [x] **EXEC-CLIENTS** Integrate main-workbench controls, public Rust and native Python, direction-specific Save/Open and examples. Exercise legacy examples and compare real reports and native renders. [Architecture](../architecture.md#requested-prbs-payload-length) · [REQ-EXEC-CLIENTS](../requirements.md#req-exec-clients) · [Acceptance](features/simulation-control/design.md#validation).
  Acceptance depends on [EXEC-RESULTS](#task-exec-results). The [shipped payload workbenches](features/simulation-control/validation.md#shipped-exact-payload-examples) have passed native Save/Open and independent comparison.
  Accepted on local Linux with [native Qt, installed Python, Rust and saved-project results](features/simulation-control/validation.md#client-acceptance). Both workbenches independently compared all 12,000 requested bits. The [operation receipt](features/simulation-control/operation-test-results.json) maps the public methods and functions to their executed tests.
  The [payload entry correction](features/simulation-control/design.md#exec-clients-and-exec-plan-payload-entry-correction) passed its [native one-million-bit run, popup dismissal and retry regressions](features/simulation-control/validation.md#payload-amount-and-error-popup-regression).
  Follow-up for [REQ-EXEC-CLIENTS](../requirements.md#req-exec-clients): the side button and Preview open the [Plan / progress popup](features/simulation-control/design.md#plan-and-progress-popup) in both directions. [Native renders and QML tests](features/simulation-control/validation.md#plan-and-progress-popup-on-the-desktop) verify retrieval and the main-frame layout.

<a id="task-exec-us-long"></a>

- [x] **EXEC-US-LONG** Extend finite synthetic upstream schedules to the requested amount with bounded working data and grant detail. Verify 1 and 100 MiB planning and execution, continuous source verification, partial results, saved policy, and previously admitted detailed reports. Depends on [EXEC-PLAN](#task-exec-plan), [EXEC-RESULTS](#task-exec-results) and [EXEC-CLIENTS](#task-exec-clients). [Architecture](../architecture.md#requested-prbs-payload-length) · [Plan requirement](../requirements.md#req-exec-plan) · [Results](../requirements.md#req-exec-results) · [Design](features/simulation-control/design.md#long-finite-upstream-payloads). [Execution evidence](features/simulation-control/validation.md#long-finite-upstream-execution).

<a id="task-uiu-file-01"></a>
- [x] **UIU-FILE-01** Wire per-direction project Save/Open and dirty guards.
  Requirements: [REQ-UIU-22](../requirements.md#req-uiu-22), [REQ-UIU-24](../requirements.md#req-uiu-24).
  Dependencies: [UIU-API-05](#task-uiu-api-05), [UIU-SHELL-01](#task-uiu-shell-01), [UIU-US-03](#task-uiu-us-03).
  Architecture/files: [native file design](features/unified-qt-workbench/design.md#uiu-file-01-direction-projects-and-guarded-native-file-operations), [persistence owner](../architecture.md#unified-qt-session-and-file-lifecycle), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Implementation: [upstream project source](../../apps/qt/src/upstream/session/source.rs).
  Tests: [idle inspection and project export](../../apps/qt/src/upstream/session/source_tests.rs).
  Acceptance: Legacy DS plus new DS/US round trips and Rust/Python load/run, direction routing and target-tab dirty guard, cancel/failure preservation, safe writes and both-tab close behavior.
  Evidence: [Upstream Save during status polling](features/unified-qt-workbench/validation.md#upstream-save-during-status-polling), [persistence acceptance plan](features/unified-qt-workbench/validation.md#persistence), [edited-configuration prerequisite](features/unified-qt-workbench/design.md#uiu-file-01-edited-configuration-provenance-prerequisite), [native source/write unit](features/unified-qt-workbench/validation.md#uiu-file-01-native-source-and-safe-write-unit); [native routing/dirty acceptance](features/unified-qt-workbench/validation.md#uiu-file-01-native-routing-and-dirty-transactions) passes 610 Qt Rust cases plus the explicit actual-GUI artifact gate, six affected QML suites (177 records), eight installed native parity cases and 28 real Main file checkpoints. Independent paths, target-tab Save/Discard/Cancel, protected originals, both dirty Close cancellations and actual Start after aborted Close pass; declared native clean Close succeeds. Startup false-dirty and probe-only binding failures remain recorded. Continue UIU-RECOVERY-01.

<a id="task-wb-open-01"></a>
- [x] **WB-OPEN-01** Match upstream and downstream saved-workbench entry.
  Requirements: [REQ-WB-OPEN-01](../requirements.md#req-wb-open-01), [REQ-UIU-22](../requirements.md#req-uiu-22).
  Dependencies: [UIU-FILE-01](#task-uiu-file-01), [OFCFG-M5](#task-ofcfg-m5).
  Architecture: [Opening a workbench from either tab](../architecture.md#opening-a-workbench-from-either-tab).
  Implementation: [shell routing](../../apps/qt/qml/Main.qml), [shared entry dialog](../../apps/qt/qml/shell/WorkbenchEntryDialog.qml), [direction dispatch](../../apps/qt/qml/shell/directions/DirectionShellHost.qml), [configuration import](../../apps/qt/src/upstream/workbench/preparation.rs).
  Tests: [downstream entry](../../apps/qt/tests/tst_workbench.qml), [direction dispatch](../../apps/qt/tests/shell/tst_shell_host.qml), [upstream workspace](../../apps/qt/tests/upstream/tst_ofdma_workspace.qml), [native import](../../apps/qt/src/upstream/workbench/acquisition/tests.rs).
  Acceptance: From either empty tab use Configure → Open Existing and File → Open. Verify real DS/US restoration, Create New, active-project Configure, cancellation, dirty-target isolation and one corrective popup on a misplaced saved project.
  Evidence: [Qt entry, native picker and dirty-target verification](features/unified-qt-workbench/validation.md#wb-open-01-shared-workbench-entry).

<a id="task-wb-combined-01"></a>
- [x] **WB-COMBINED-01** Open, execute, save and restore one complete downstream/upstream Workbench.
  Requirements: [REQ-WB-COMBINED-01](../requirements.md#req-wb-combined-01).
  Architecture: [Combined Workbench projects](../architecture.md#combined-workbench-projects).
  Dependencies: [UIU-FILE-01](#task-uiu-file-01), [UIU-RECOVERY-01](#task-uiu-recovery-01), [IUC-PERF-COMPARE](#task-iuc-perf-compare).
  Implementation: [public admission](../../crates/pnm-input/src/project), [native Python](../../bindings/python/src/project.rs), [paired native adoption](../../apps/qt/src/bridge/workbench_file/recovery.rs), [File menu](../../apps/qt/qml/shell/WorkbenchMenuBar.qml).
  Tests: [native admission and receivers](../../crates/pnm-input/tests/combined_project.rs), [installed Python](../../bindings/python/tests/test_combined_project.py), [dirty/restart/rollback](../../apps/qt/src/bridge/workbench_file/recovery_tests.rs) and [desktop acceptance](../../apps/qt/tests/combined_project_review.py).
  Status: Complete on the local Linux desktop and installed native wheel.
  Acceptance: verify both scientific configurations, original inputs, independent execution and failure isolation with actual Rust, installed Python and Qt.
  Evidence: [executed paired project validation](features/unified-qt-workbench/validation.md#wb-combined-01-paired-project-acceptance).

<a id="task-uiu-recovery-01"></a>
- [x] **UIU-RECOVERY-01** Preserve both direction projects across application restart/update.
  Requirements: [REQ-UIU-23](../requirements.md#req-uiu-23).
  Dependencies: [UIU-FILE-01](#task-uiu-file-01).
  Architecture/files: [persistence owner](../architecture.md#unified-qt-session-and-file-lifecycle), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Bounded private recovery bundle of independently API-valid projects and active-tab/UI state, atomic restore/failure tests and source-install guards; no installed lifecycle claim without native evidence.
  Implementation: [recovery path admission](../../apps/qt/src/shell/input_paths/recovery.rs).
  Tests: [paired recovery](../../apps/qt/src/shell/application/recovery_tests.rs), [project admission](../../apps/qt/src/downstream/workbench/project_load/admission_tests.rs) and [original captures](../../apps/qt/src/upstream/workbench/captures/tests.rs).
  Evidence: [native path fixtures](features/unified-qt-workbench/validation.md#native-original-path-fixtures) and [dual-project native restart acceptance](features/unified-qt-workbench/validation.md#uiu-recovery-01-dual-project-restart-acceptance): complete 642-case Qt run plus final affected error/recovery cases, 187 QML records, Clippy/format/boundary and optimized build pass. Actual independent processes preserve both edited projects, normal paths, dirty flags, selected tab and theme, then complete a restored upstream run. Relative CLI paths survive changed restart cwd; originals remain unchanged. Exact nested documents pass the explicit Rust artifact gate and three installed-native Python parity cases. Atomic rejection, private-path collision, prior-format migration and queued-install failure guards pass. Installed platform lifecycles remain unverified. Continue UIU-QA-01.

<a id="task-uiu-qa-01"></a>
- [x] **UIU-QA-01** Accept unified Qt functionality and reconcile final correspondence.
  Requirements: [REQ-UIU-01](../requirements.md#req-uiu-01), [REQ-UIU-02](../requirements.md#req-uiu-02), [REQ-UIU-03](../requirements.md#req-uiu-03), [REQ-UIU-04](../requirements.md#req-uiu-04), [REQ-UIU-05](../requirements.md#req-uiu-05), [REQ-UIU-06](../requirements.md#req-uiu-06), [REQ-UIU-07](../requirements.md#req-uiu-07), [REQ-UIU-08](../requirements.md#req-uiu-08), [REQ-UIU-09](../requirements.md#req-uiu-09), [REQ-UIU-10](../requirements.md#req-uiu-10), [REQ-UIU-11](../requirements.md#req-uiu-11), [REQ-UIU-12](../requirements.md#req-uiu-12), [REQ-UIU-13](../requirements.md#req-uiu-13), [REQ-UIU-14](../requirements.md#req-uiu-14), [REQ-UIU-15](../requirements.md#req-uiu-15), [REQ-UIU-16](../requirements.md#req-uiu-16), [REQ-UIU-17](../requirements.md#req-uiu-17), [REQ-UIU-18](../requirements.md#req-uiu-18), [REQ-UIU-19](../requirements.md#req-uiu-19), [REQ-UIU-20](../requirements.md#req-uiu-20), [REQ-UIU-21](../requirements.md#req-uiu-21), [REQ-UIU-22](../requirements.md#req-uiu-22), [REQ-UIU-23](../requirements.md#req-uiu-23), [REQ-UIU-24](../requirements.md#req-uiu-24), [REQ-UIU-25](../requirements.md#req-uiu-25), [REQ-UIU-26](../requirements.md#req-uiu-26), [REQ-UIU-27](../requirements.md#req-uiu-27).
  Dependencies: [UIU-US-04](#task-uiu-us-04), [UIU-SHARED-02](#task-uiu-shared-02), [UIU-RECOVERY-01](#task-uiu-recovery-01).
  Architecture/files: [acceptance owner](../architecture.md#unified-qt-acceptance), [inventory/destinations](features/unified-qt-workbench/source-inventory.json), [API/file plan](features/unified-qt-workbench/api-gap-matrix.md).
  Acceptance: Both actual direction runs, independent API/wheel/CLI regressions as affected, zero scientific boundary entries, complete inventory disposition/licensing, Qt/native build/launch, scientific presentation and persistence checks, final guides/skills/links/evidence and focused commit report. Record every remaining platform/mode limitation. Complete a line-by-line numeric audit of the integration changes across production code, defaults, examples and tests; centralize genuinely shared definitions in common constants owners, name independent policies separately and document retained mathematical/specification/test anchors. Link the reviewed file inventory and acceptance evidence before checking this task.
  Implementation: [Qt test profile](../../apps/qt/Cargo.toml).
  Tests: [worker retention](../../apps/qt/src/downstream/simulation/closed_loop/request_retention/tests.rs), [upstream control lifecycle](../../apps/qt/src/upstream/workbench/execution_view/tests.rs) and [Qt desktop check](../../scripts/qt-desktop.sh).
  Evidence: [full-loop worker watchdog validation](features/unified-qt-workbench/testing-strategy.md#full-loop-worker-watchdog-validation), [final runtime and correspondence record](features/unified-qt-workbench/validation.md#uiu-qa-01-final-unified-acceptance), [all-task commit/validation report](features/unified-qt-workbench/completion-report.md), [reviewed numeric scope](features/unified-qt-workbench/final-numeric-review.json) and [final source destinations](features/unified-qt-workbench/final-source-inventory.json). Level 3 runtime, source/constant/licensing review and preliminary documentation checks pass; the final state audit records the 21-task closeout. Native/hosted/installed platform limitations remain explicit.

## Simplified OFDMA delivery

This checklist owns delivery status. M0/M1 accept the reviewed baseline only.
The [design and owner assignments](features/simplified-ofdma/design.md) and
[execution evidence](features/simplified-ofdma/validation.md) distinguish current
results from future tests. Each later lead acceptance requires integrated
evidence for its own scope. Report a separate local commit message for each
completed checklist ID, including the executed checks. Record its SHA once saved.
Each graphical gate requires lead inspection and presentation of actual renders under the [continuous implementation authorization](features/simplified-ofdma/execution-authorization.md).

<a id="task-ofcfg-m0"></a>
- [x] **OFCFG-M0** Audit the current implementation and preserved proposal.
  Requirements: [REQ-OFCFG-01](../requirements.md#req-ofcfg-01), [REQ-OFCFG-07](../requirements.md#req-ofcfg-07).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: Existing accepted upstream backend and UIU-QA-01.
  Owners and acceptance: Lead, A and C/E. Inspect source/worktrees, original request and halted changes, map parser/planner/UI owners and classify all upstream examples. Verify original/fixture identity, run representative native loaders, controls rejection, generator and source recovery checks.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m0), [Baseline and owners](features/simplified-ofdma/design.md#existing-owners-and-reuse-decisions), [inventory](features/simplified-ofdma/examples.json), [executed checks](features/simplified-ofdma/compatibility.md#executed-m0-checks).

<a id="task-ofcfg-m1"></a>
- [x] **OFCFG-M1** Freeze the architecture and traceability baseline.
  Requirements: [REQ-OFCFG-01](../requirements.md#req-ofcfg-01), [REQ-OFCFG-02](../requirements.md#req-ofcfg-02), [REQ-OFCFG-10](../requirements.md#req-ofcfg-10).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M0.
  Owners and acceptance: Lead with A and C/E. Reconcile reuse and evidence, freeze input/engine/presentation ownership, record exact frequency decision, pin or identify missing normative sources, publish bidirectional requirements, implementation/test owners, independent oracles and approval gates. Acceptance covers this design baseline.
  Status: Complete. [Decision and lead review](features/simplified-ofdma/validation.md#executed-ofcfg-m1), [scientific matrix](features/simplified-ofdma/compliance.md#compliance-matrix).

<a id="task-ofcfg-m2"></a>
- [x] **OFCFG-M2** Freeze the simplified JSON and public contracts.
  Requirements: [REQ-OFCFG-02](../requirements.md#req-ofcfg-02), [REQ-OFCFG-03](../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../requirements.md#req-ofcfg-05), [REQ-OFCFG-06](../requirements.md#req-ofcfg-06), [REQ-OFCFG-10](../requirements.md#req-ofcfg-10).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M1.
  Owners and acceptance: B, A, E and lead. Add strict schema, versioned template field ledger, exact origin/interval/override policies, structured errors, scientific scope, API signatures and persistence evolution. Validate two independent spacing examples, the invalid prompt example, Table 31 groups, one-CM assignment, limits and legacy/unsupported inputs. Close scope-specific ambiguities before implementation.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m2), [Basic contract](features/simplified-ofdma/m2-contract.md), [canonical field ledger](features/simplified-ofdma/m2-field-ledger.md). Production conversion and consumer acceptance belong to M3.

<a id="task-ofcfg-m3"></a>
- [x] **OFCFG-M3** Implement the Rust builder and paired public entry points.
  Requirements: [REQ-OFCFG-02](../requirements.md#req-ofcfg-02), [REQ-OFCFG-03](../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../requirements.md#req-ofcfg-05), [REQ-OFCFG-06](../requirements.md#req-ofcfg-06), [REQ-OFCFG-10](../requirements.md#req-ofcfg-10).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M2.
  Owners and acceptance: B implements typed conversion and shared geometry. Lead integrates facade, wheel, CLI and persistence. Exercise both spacings, masks/holes, independent mixed-IUC and pilot/FEC oracles, timings, negative and bound cases, deterministic waveform recovery and atomic admission. Compare native Python/Rust/CLI results and errors.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m3) and [implementation evidence](features/simplified-ofdma/implementation.md#basic-builder-and-projects).

<a id="task-ofcfg-m4"></a>
- [x] **OFCFG-M4** Accept the example workflows and compatibility manifest.
  Requirements: [REQ-OFCFG-06](../requirements.md#req-ofcfg-06), [REQ-OFCFG-07](../requirements.md#req-ofcfg-07).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M3.
  Owners and acceptance: C and E. Add validated Basic examples including a desktop-shipped starter and automated independent inventory enumeration. Recheck the two repaired ideal-bundle README digests during package staging. Exercise each documented loader, runnable examples, canonical/controls/measurement inputs, native bounds, output planes and existing saved round trips. Track new GUI views separately through M5–M9.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m4) and [curated example inventory](features/simplified-ofdma/examples.json).

<a id="task-ofcfg-m5"></a>
- [x] **OFCFG-M5** Deliver the Basic and Advanced Qt workspace.
  Requirements: [REQ-OFCFG-02](../requirements.md#req-ofcfg-02), [REQ-OFCFG-06](../requirements.md#req-ofcfg-06), [REQ-OFCFG-08](../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../requirements.md#req-ofcfg-09).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M4.
  Owners and acceptance: D and lead. Reuse the direction shell. Test native load/wrong loader, viewed vs scheduled IUC, input readiness, Advanced JSON, effective policies, stale/failed/canceled Apply, project persistence, accessible controls and direction isolation. Verify public API boundary. Capture dark/light and validation-state PNGs and record the lead’s visual inspection.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m5).

<a id="task-ofcfg-m6"></a>
- [x] **OFCFG-M6** Deliver the UCD frequency-plan graphic.
  Requirements: [REQ-OFCFG-03](../requirements.md#req-ofcfg-03), [REQ-OFCFG-08](../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../requirements.md#req-ofcfg-09).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M5 including rendered visual review.
  Owners and acceptance: D and E. Render full native physical geometry at both spacings. Test bounds, active/extents, mandatory vs user exclusions, unused bands, reference availability, pan/zoom/fit, tooltip and selected carrier. Inspect actual PNGs and record the lead’s visual inspection.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m6).

<a id="task-ofcfg-m7"></a>
- [x] **OFCFG-M7** Deliver the IUC modulation graphic.
  Requirements: [REQ-OFCFG-04](../requirements.md#req-ofcfg-04), [REQ-OFCFG-08](../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../requirements.md#req-ofcfg-09).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M6 including rendered visual review.
  Owners and acceptance: D and E. Test independent IUC selection, native loading/group boundaries, split physical spans, zero-load and pilot/complementary roles on real grants, available/absent original overrides and bounded viewport. Inspect actual mixed-IUC PNGs and record the lead’s visual inspection.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m7).

<a id="task-ofcfg-m8"></a>
- [x] **OFCFG-M8** Deliver the synthetic MAP allocation graphic.
  Requirements: [REQ-OFCFG-05](../requirements.md#req-ofcfg-05), [REQ-OFCFG-08](../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../requirements.md#req-ofcfg-09).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M7 including rendered visual review.
  Owners and acceptance: D and E. Reuse the existing public grid. Check grant IUC/identity, frame timing, granted vs unallocated positions, exclusions and unused overlays, known pilot roles and request bounds against the snapshot. Inspect actual allocation PNGs and record the lead’s visual inspection.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m8). The [schedule overview follow-up](features/simplified-ofdma/validation.md#whole-schedule-grant-map) checks accepted payload counts, advertised unscheduled profiles and optional base-grant navigation.

<a id="task-ofcfg-m9"></a>
- [x] **OFCFG-M9** Accept the integrated workflow.
  Requirements: [REQ-OFCFG-01](../requirements.md#req-ofcfg-01), [REQ-OFCFG-02](../requirements.md#req-ofcfg-02), [REQ-OFCFG-03](../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../requirements.md#req-ofcfg-05), [REQ-OFCFG-06](../requirements.md#req-ofcfg-06), [REQ-OFCFG-07](../requirements.md#req-ofcfg-07), [REQ-OFCFG-08](../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../requirements.md#req-ofcfg-09), [REQ-OFCFG-10](../requirements.md#req-ofcfg-10).
  Architecture: [Architecture](../architecture.md#simplified-upstream-ofdma-configuration). Dependencies: OFCFG-M8 including rendered visual review.
  Owners and acceptance: Lead, E and F. Meet both specification and integrated numerical gates for each supported mode. Verify every documented example through its intended load/inspect/run/Save/Open path. Run full applicable workspace, CLI, installed native Python, Qt/QML, downstream and packaging regressions. Check delivered examples, guides, skills, links and platform limitations. Present the inspected final rendered PNGs.
  Status: Complete. [Executed results](features/simplified-ofdma/validation.md#executed-ofcfg-m9).

<a id="upstream-iuc-designer"></a>
The [original IUC checklist](features/upstream-burst-profile-designer/retired-baseline.md#upstream-iuc-designer)
retains the six retired milestones below. The user replaced that proposal before
implementation. None earned graphical acceptance.

<a id="task-iuc-ui-01"></a>IUC-UI-01 ·
<a id="task-iuc-ui-02"></a>IUC-UI-02 ·
<a id="task-iuc-ui-03"></a>IUC-UI-03 ·
<a id="task-iuc-ui-04"></a>IUC-UI-04 ·
<a id="task-iuc-ui-05"></a>IUC-UI-05 ·
<a id="task-iuc-ui-06"></a>IUC-UI-06.

### Upstream OFDMA pilot visualization

<a id="task-us-pilot-spec"></a>
- [x] **US-PILOT-SPEC** Review pinned DOCSIS geometry and existing owners.
  Requirements: [REQ-US-PILOT-VIEW-01](../requirements.md#req-us-pilot-view-01).
  Architecture: [pilot viewer](../architecture.md#upstream-ofdma-pilot-pattern-viewer).
  Dependencies: OFCFG-M9.
  Implementation: [pilot masks](../../crates/ofdma/src/resources/pilot_patterns.rs).
  Tests: [independent figure vectors](../../crates/ofdma/tests/pilot_viewer_vectors.rs).
  Acceptance: Verify geometry, profile families, edge context, exclusive mask dispositions and applicable 4.0 scope against original figures.
  Evidence: [local validation](features/simplified-ofdma/pilot-viewer-validation.md#spec).

<a id="task-us-pilot-api"></a>
- [x] **US-PILOT-API** Project a selected IUC without changing its assignment.
  Requirements: [REQ-US-PILOT-VIEW-01](../requirements.md#req-us-pilot-view-01).
  Architecture: [pilot viewer](../architecture.md#upstream-ofdma-pilot-pattern-viewer).
  Dependencies: US-PILOT-SPEC.
  Implementation: [public upstream session](../../crates/ofdma/src/api/session.rs), [bounded projection](../../crates/ofdma/src/resources/pilot_view.rs).
  Tests: [independent figure vectors](../../crates/ofdma/tests/pilot_viewer_vectors.rs).
  Acceptance: Bound every returned viewport. Distinguish configured geometry from the admitted base grant, preserve physical coordinates, source data and optional identities.
  Evidence: [local validation](features/simplified-ofdma/pilot-viewer-validation.md#api).

<a id="task-us-pilot-sci"></a>
- [x] **US-PILOT-SCI** Validate the projection with independent figures and inputs.
  Requirements: [REQ-US-PILOT-VIEW-01](../requirements.md#req-us-pilot-view-01).
  Architecture: [pilot viewer](../architecture.md#upstream-ofdma-pilot-pattern-viewer).
  Dependencies: US-PILOT-API.
  Implementation: [upstream resources](../../crates/ofdma/src/resources/pilot_patterns.rs).
  Tests: [independent figure vectors](../../crates/ofdma/tests/pilot_viewer_vectors.rs).
  Acceptance: Verify literal pilot locations at both spacings, exclusions, zero loading, unselected resources, group changes, limits and missing RF alignment.
  Evidence: [local validation](features/simplified-ofdma/pilot-viewer-validation.md#sci).

<a id="task-us-pilot-qt"></a>
- [x] **US-PILOT-QT** Render the passive native pilot instrument.
  Requirements: [REQ-US-PILOT-VIEW-02](../requirements.md#req-us-pilot-view-02).
  Architecture: [pilot viewer](../architecture.md#upstream-ofdma-pilot-pattern-viewer).
  Dependencies: US-PILOT-API.
  Implementation: [whole-channel view](../../apps/qt/qml/upstream/OfdmaPilotView.qml), [exact minislot chart](../../apps/qt/qml/upstream/PilotMinislotChart.qml).
  Tests: [fitted plots and navigation](../../apps/qt/tests/upstream/tst_pilot_view.qml), [exact-cell interaction](../../apps/qt/tests/upstream/tst_pilot_minislot.qml).
  Acceptance: Fit every FFT carrier and frame symbol together with the exact square-cell minislot, all controls and the legend at 960×640 without scrolling. Exercise selection and bounded aggregate rendering.
  Evidence: [local validation](features/simplified-ofdma/pilot-viewer-validation.md#qt).

<a id="task-us-pilot-nav"></a>
- [x] **US-PILOT-NAV** Connect profile, UCD and MAP inspection to the viewer.
  Requirements: [REQ-US-PILOT-VIEW-02](../requirements.md#req-us-pilot-view-02).
  Architecture: [pilot viewer](../architecture.md#upstream-ofdma-pilot-pattern-viewer).
  Dependencies: US-PILOT-QT.
  Implementation: [workspace](../../apps/qt/qml/upstream/OfdmaWorkspace.qml).
  Tests: [workspace tests](../../apps/qt/tests/upstream/tst_ofdma_workspace.qml), [accepted session and IUC identity](../../apps/qt/src/upstream/workbench/instrument_view/tests.rs).
  Acceptance: Reuse the viewed IUC, reject mismatched grants, preserve the accepted session and support idle frame, fit, reset, zoom and pan controls.
  Evidence: [local validation](features/simplified-ofdma/pilot-viewer-validation.md#nav).

<a id="task-us-pilot-vis"></a>
- [x] **US-PILOT-VIS** Inspect actual native pilot-view screenshots.
  Requirements: [REQ-US-PILOT-VIEW-02](../requirements.md#req-us-pilot-view-02).
  Architecture: [pilot viewer](../architecture.md#upstream-ofdma-pilot-pattern-viewer).
  Dependencies: US-PILOT-NAV.
  Implementation: [native probe](../../apps/qt/qml/validation/OfdmaWorkspaceProbe.qml).
  Tests: [native rendering probe](../../apps/qt/qml/validation/OfdmaWorkspaceProbe.qml).
  Acceptance: Inspect real dark/light renders at both spacings including mixed, unscheduled, scheduled, mask, exact and minimum-size views.
  Evidence: [local validation](features/simplified-ofdma/pilot-viewer-validation.md#vis).

<a id="task-us-pilot-accept"></a>
- [x] **US-PILOT-ACCEPT** Verify public consumers, regressions and traceability.
  Requirements: [REQ-US-PILOT-VIEW-02](../requirements.md#req-us-pilot-view-02).
  Architecture: [pilot viewer](../architecture.md#upstream-ofdma-pilot-pattern-viewer).
  Dependencies: [US-PILOT-SCI](#task-us-pilot-sci), [US-PILOT-VIS](#task-us-pilot-vis).
  Implementation: [upstream session](../../crates/ofdma/src/api/session.rs), [Qt worker](../../apps/qt/src/upstream/workbench/instruments/workspace.rs).
  Tests: [installed Python pilot parity](../../bindings/python/tests/test_upstream_pilot_pattern.py), [Python resource consumer](../../bindings/python/tests/test_upstream_resource_grid.py), [Qt integration](../../apps/qt/tests/upstream/tst_ofdma_workspace.qml).
  Acceptance: Verify Rust, installed Python, native Qt and downstream compatibility, run ARC gates and present the milestone for manual visual review.
  Evidence: [local validation](features/simplified-ofdma/pilot-viewer-validation.md#accept) and [installed pilot guide navigation](features/simplified-ofdma/pilot-viewer-validation.md#installed-pilot-guide-navigation).
  The [desktop packaging smoke](../../tools/packaging/desktop_smoke.py) checks the installed guide, its diagrams and its local navigation.

### Upstream IUC Performance

<a id="task-iuc-perf-contract"></a>
- [x] **IUC-PERF-CONTRACT** Define the upstream receiver performance contract.
  Requirements: [REQ-IUC-PERF-01](../requirements.md#req-iuc-perf-01).
  Architecture: [CMTS Receiver instrument](../architecture.md#upstream-iuc-performance).
  Dependencies: US-PILOT-ACCEPT.
  Implementation: [received data metric](../../crates/ofdma/src/instruments/metrics.rs).
  Tests: [receiver measurement and decoder vectors](../../crates/ofdma/tests/iuc_performance.rs).
  Acceptance: Verify receiver plane, independent reference, native decoder flags, result identity and public consumers.
  Evidence: [validation](features/profile-performance/iuc-validation.md#contract).

<a id="task-iuc-perf-sci"></a>
- [x] **IUC-PERF-SCI** Accumulate actual per-carrier MER and decoder statistics.
  Requirements: [REQ-IUC-PERF-01](../requirements.md#req-iuc-perf-01).
  Architecture: [CMTS Receiver instrument](../architecture.md#upstream-iuc-performance).
  Dependencies: IUC-PERF-CONTRACT.
  Implementation: [scientific run owner](../../crates/ofdma/src/simulation/run.rs).
  Tests: [physical carrier and decoder checks](../../crates/ofdma/tests/iuc_performance.rs), [retention](../../crates/ofdma/tests/report_retention.rs).
  Acceptance: Verify ideal and impaired measurements at both spacings, physical masks, whole-run decoder classes, BER and bounded retention.
  Evidence: [validation](features/profile-performance/iuc-validation.md#sci).

<a id="task-iuc-perf-api"></a>
- [x] **IUC-PERF-API** Expose the immutable run projection to Rust and Python.
  Requirements: [REQ-IUC-PERF-02](../requirements.md#req-iuc-perf-02).
  Architecture: [CMTS Receiver instrument](../architecture.md#upstream-iuc-performance).
  Dependencies: IUC-PERF-SCI.
  Implementation: [Rust projection](../../crates/ofdma/src/instruments/iuc_performance/projection.rs), [Python report](../../bindings/python/src/upstream/reports/recovery.rs).
  Tests: [installed-wheel contracts](../../bindings/python/tests/test_upstream_iuc_performance.py), [direct Rust comparison](../../crates/ofdma/examples/upstream_iuc_performance.rs).
  Acceptance: Verify namespace parity, original grant and IUC identity, bounds, independent report lifetime and identical numerical results.
  Evidence: [validation](features/profile-performance/iuc-validation.md#api).

<a id="task-iuc-perf-nav"></a>
- [x] **IUC-PERF-NAV** Gate the action in the CMTS Receiver window.
  Requirements: [REQ-IUC-PERF-03](../requirements.md#req-iuc-perf-03).
  Architecture: [CMTS Receiver instrument](../architecture.md#upstream-iuc-performance).
  Dependencies: IUC-PERF-API.
  Implementation: [CMTS Receiver](../../apps/qt/qml/upstream/ReceiverDialog.qml).
  Tests: [native run identity and reopen](../../apps/qt/src/upstream/workbench/instrument_view/tests.rs), [receiver navigation and presentation](../../apps/qt/tests/upstream/tst_iuc_performance.qml).
  Acceptance: Enable only for usable immutable receiver results. Exercise failed decoding, partial runs, editing, opening projects and direction switching.
  Evidence: [validation](features/profile-performance/iuc-validation.md#nav).

<a id="task-iuc-perf-view"></a>
- [x] **IUC-PERF-VIEW** Plot receiver MER and separately aligned IUC loading.
  Requirements: [REQ-IUC-PERF-03](../requirements.md#req-iuc-perf-03).
  Architecture: [CMTS Receiver instrument](../architecture.md#upstream-iuc-performance).
  Dependencies: IUC-PERF-NAV.
  Implementation: [instrument dialog](../../apps/qt/qml/upstream/UpstreamIucPerformanceDialog.qml), [carrier plot](../../apps/qt/qml/upstream/IucPerformancePlot.qml).
  Tests: [receiver navigation and presentation](../../apps/qt/tests/upstream/tst_iuc_performance.qml).
  Acceptance: Verify the single-run IUC step line against original carrier spans, including modulation transitions, zero loading and allocation gaps. Verify carrier inspection, available configured references, distinct FEC and source outcomes, both themes and minimum window.
  Evidence: [validation](features/profile-performance/iuc-validation.md#view), [scheduled IUC loading line](features/profile-performance/iuc-validation.md#scheduled-iuc-loading-line).

<a id="task-iuc-perf-accept"></a>
- [x] **IUC-PERF-ACCEPT** Validate IUC Performance with real receiver runs.
  Requirements: [REQ-IUC-PERF-03](../requirements.md#req-iuc-perf-03).
  Architecture: [CMTS Receiver instrument](../architecture.md#upstream-iuc-performance).
  Dependencies: IUC-PERF-SCI, IUC-PERF-API, IUC-PERF-VIEW.
  Implementation: [CMTS Receiver](../../apps/qt/qml/upstream/ReceiverDialog.qml).
  Tests: [native review probe](../../apps/qt/qml/validation/IucPerformanceReviewProbe.qml), [installed Python](../../bindings/python/tests/test_upstream_iuc_performance.py).
  Acceptance: Cross-check real Qt captures with original Rust and installed Python results, downstream regression and ARC history. Present the native feature for manual review.
  Evidence: [validation](features/profile-performance/iuc-validation.md#accept).

<a id="task-iuc-perf-compare"></a>
- [x] **IUC-PERF-COMPARE** Compare independent historical IUC receiver reports.
  Revision: 2026-12-03 — Activated after the original single-run milestone deferred history.
  Requirements: [REQ-IUC-PERF-04](../requirements.md#req-iuc-perf-04), [REQ-IUC-PERF-05](../requirements.md#req-iuc-perf-05).
  Architecture: [CMTS Receiver instrument](../architecture.md#upstream-iuc-performance).
  Dependencies: IUC-PERF-ACCEPT.
  Implementation: [scientific projection](../../crates/ofdma/src/instruments/iuc_performance), [native Python](../../bindings/python/src/upstream), [Qt host](../../apps/qt/src/upstream/workbench), [receiver dialog](../../apps/qt/qml/upstream/UpstreamIucPerformanceDialog.qml).
  Tests: [Rust admission and compatibility](../../crates/ofdma/tests/iuc_history.rs), [Qt project lifecycle](../../apps/qt/src/upstream/workbench/history.rs), [installed Python](../../bindings/python/tests/test_upstream_iuc_history.py), [two native five-IUC experiments](../../apps/qt/tests/iuc_selection_review.py).
  Acceptance: Verify immutable complete/partial history, count/byte rejection, separate numerologies, incompatible settings, lifecycle isolation, API parity and both five-IUC full-width native comparisons against original reports. Inspect marker-free traces in both views and test missing, isolated and zero-error carriers.
  Evidence: [original deferral](features/profile-performance/iuc-validation.md#compare) and [executed scientific, API and native Qt checks](features/profile-performance/iuc-validation.md#historical-comparison-implementation).

### Full-width upstream workbench experiment

<a id="task-wb-us-test-01"></a>
- [x] **WB-US-TEST-01** Admit the nominal high-split envelope and both physical carrier grids.
  Requirements: [REQ-WB-US-TEST-01](../requirements.md#req-wb-us-test-01).
  Architecture: [Full-width experiment](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: OFCFG-M9.
  Implementation: [Basic geometry](../../crates/ofdma/src/configuration/builder/geometry.rs) and [bounded max-log reduction](../../crates/ofdma/src/signal_processing/demapping.rs).
  Tests: [geometry](../../crates/ofdma/tests/basic_geometry.rs), [independent LLR partitions](../../crates/ofdma/tests/qam_mapping.rs), [full-width inputs](../../crates/pnm-input/examples/full_width_iuc_inputs.rs).
  Acceptance: Independently verify the 96 MHz nominal envelope, legal encompassed span, complete minislots, advertised loading and pilots at both spacings.
  Evidence: [experiment record](features/profile-performance/full-width-validation.md#case-01).

<a id="task-wb-us-test-02"></a>
- [x] **WB-US-TEST-02** Generate and decode the two calibrated synthetic CMTS RxMER captures.
  Requirements: [REQ-WB-US-TEST-01](../requirements.md#req-wb-us-test-01).
  Architecture: [Full-width experiment](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: WB-US-TEST-01.
  Implementation: [owner](../../crates/pnm-input/src/upstream/synthetic_rxmer.rs).
  Tests: [acceptance checks](../../crates/pnm-input/tests/upstream_synthetic_rxmer.rs), [full-width PNM fixtures](../../crates/pnm-input/examples/full_width_iuc_inputs.rs).
  Acceptance: Check deterministic 32 dB mean, 0.5 dB population residual SD, −4 dB active-band tilt, quarter-dB deviations, physical grid, provenance and hashes.
  Evidence: [experiment record](features/profile-performance/full-width-validation.md#case-02).

<a id="task-wb-us-test-03"></a>
- [x] **WB-US-TEST-03** Serialize and reopen ten independent measured upstream projects.
  Requirements: [REQ-WB-US-TEST-02](../requirements.md#req-wb-us-test-02).
  Architecture: [Full-width experiment](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: WB-US-TEST-02.
  Implementation: [owner](../../crates/pnm-input/src/project/mod.rs).
  Tests: [acceptance checks](../../crates/pnm-input/tests/directional_workbench_examples.rs), [desktop exporter](../../apps/qt/src/upstream/session/project_tests.rs) and [native File/Open](../../apps/qt/tests/full_width_review.py).
  Acceptance: Each file independently opens with all five advertised IUCs, its selected IUC, embedded measurement and 8,388,608-bit request ready for Start.
  Evidence: [experiment record](features/profile-performance/full-width-validation.md#case-03).

<a id="task-wb-us-test-04"></a>
- [x] **WB-US-TEST-04** Execute all ten independent 1 MiB runs through the native upstream worker.
  Requirements: [REQ-WB-US-TEST-02](../requirements.md#req-wb-us-test-02).
  Architecture: [Full-width experiment](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: WB-US-TEST-03.
  Implementation: [owner](../../apps/qt/src/upstream/workbench/mod.rs).
  Tests: [finite payload admission](../../crates/ofdma/tests/execution_policy.rs), [independent demapper reference](../../crates/ofdma/tests/qam_mapping.rs), [ten native executions](../../apps/qt/tests/full_width_review.py).
  Scientific owner: [max-log demapper](../../crates/ofdma/src/signal_processing/demapping.rs) and [work admission](../../crates/ofdma/src/simulation/request.rs).
  Acceptance: Verify exact LLRs and resource rejection at every supported order. Record every real terminal outcome and actual meaningful-bit coverage. Preserve impairments, loading, pilot and decoder settings across profiles.
  Evidence: [experiment record](features/profile-performance/full-width-validation.md#case-04).

<a id="task-wb-us-test-05"></a>
- [x] **WB-US-TEST-05** Verify the receiver measurements, LDPC, meaningful BER and run identities.
  Requirements: [REQ-WB-US-TEST-03](../requirements.md#req-wb-us-test-03).
  Architecture: [Full-width experiment](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: WB-US-TEST-04.
  Implementation: [owner](../../crates/ofdma/src/instruments/iuc_performance/projection.rs).
  Tests: [acceptance checks](../../crates/ofdma/tests/iuc_performance.rs), [native report reconciliation](../../tools/validation/full_width_iuc_evidence.py).
  Acceptance: Match the actual selected IUC, RF grid, observed MER, FEC partition, iterations and independently compared bits for every native run.
  Evidence: [experiment record](features/profile-performance/full-width-validation.md#case-05).

<a id="task-wb-us-test-06"></a>
- [x] **WB-US-TEST-06** Validate the native file and instrument workflow for the full-width collection.
  Requirements: [REQ-WB-US-TEST-03](../requirements.md#req-wb-us-test-03).
  Architecture: [Full-width experiment](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: WB-US-TEST-03.
  Implementation: [owner](../../apps/qt/qml/upstream/UpstreamIucPerformanceDialog.qml).
  Tests: [acceptance checks](../../apps/qt/tests/upstream/tst_iuc_performance.qml), [native dialogs and file handling](../../apps/qt/qml/validation/FullWidthProjectReview.qml).
  Acceptance: Use real File/Open, Save As/reopen, Start/Stop, configuration and result views. Inspect captures in light/dark themes and at minimum viewport.
  Evidence: [experiment record](features/profile-performance/full-width-validation.md#case-06).

<a id="task-wb-us-test-07"></a>
- [x] **WB-US-TEST-07** Reconcile local full-width acceptance and compatibility evidence.
  Requirements: [REQ-WB-US-TEST-03](../requirements.md#req-wb-us-test-03).
  Architecture: [Full-width experiment](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: WB-US-TEST-04, WB-US-TEST-05, WB-US-TEST-06.
  Implementation: [owner](../../apps/qt/src/upstream/workbench/mod.rs).
  Tests: [acceptance checks](../../tools/validation/feature_documentation.py), [installed project admission regressions](../../bindings/python/tests/test_full_width_workbenches.py).
  Acceptance: Exercise invalid inputs, stale state and downstream compatibility, validate ARC history and report actual pass, partial and blocked cases.
  Evidence: [experiment record](features/profile-performance/full-width-validation.md#case-07).

<a id="task-us-rxmer-view-01"></a>
- [x] **US-RXMER-VIEW-01** Show the accepted project input directly in a downstream-style upstream RxMER viewer.
  Requirements: [REQ-US-RXMER-VIEW-01](../requirements.md#req-us-rxmer-view-01), [REQ-US-RXMER-DESIGN-02](../requirements.md#req-us-rxmer-design-02).
  Architecture: [Workbench RxMER input viewers](../architecture.md#workbench-rxmer-input-viewers).
  Dependencies: [WB-US-TEST-06](#task-wb-us-test-06), [US-RXMER-DESIGN-01](#task-us-rxmer-design-01).
  Implementation: [upstream dialog](../../apps/qt/qml/upstream/RxmerDialog.qml), [instrument projection](../../apps/qt/src/upstream/workbench/instruments/rxmer_input.rs), [Designer grid owner](../../apps/qt/src/upstream/workbench/drafts/fields.rs), [Designer layout](../../apps/qt/qml/upstream/UpstreamRxmerDesignerDialog.qml).
  Tests: [input navigation](../../apps/qt/tests/upstream/tst_upstream_rxmer_input.qml), [CMTS grid and exceptions](../../apps/qt/src/upstream/workbench/captures/designer/tests.rs), [installed Python](../../bindings/python/tests/test_configured_rxmer.py), [native viewer review](../../apps/qt/qml/validation/ConfigurationGridProbe.qml).
  Acceptance: Open both full-width measured projects before Start, exercise the navigation controls and the empty state, verify source values and direction isolation, and inspect real desktop screenshots alongside downstream. Verify blank Designer geometry against the effective CMTS UCD at 25 and 50 kHz, including narrower grants, interior exclusions, initial preview and zoom/reset. Verify standalone overrides and rejection of changes to a configured grid. Future CM Pre-Eq Designer acceptance must exercise the same ownership rule.
  Evidence: [viewer validation](features/upstream-synthetic-rxmer/viewer.md#validation) and [configured grid ownership](features/upstream-synthetic-rxmer/viewer.md#configured-grid-ownership).

<a id="task-us-rxmer-edit-01"></a>
- [x] **US-RXMER-EDIT-01** Preload and edit an accepted upstream RxMER.
  Requirements: [REQ-US-RXMER-EDIT-01](../requirements.md#req-us-rxmer-edit-01), [REQ-US-RXMER-DESIGN-02](../requirements.md#req-us-rxmer-design-02).
  Architecture: [editing a loaded upstream RxMER](../architecture.md#editing-a-loaded-upstream-rxmer).
  Dependencies: US-RXMER-VIEW-01.
  Implementation: [measured inputs](../../crates/pnm-input/src/upstream/association.rs), [native draft](../../apps/qt/src/upstream/workbench/drafts.rs), [Designer](../../apps/qt/qml/upstream/UpstreamRxmerDesignerDialog.qml).
  Tests: [source-bound preview](../../apps/qt/src/upstream/workbench/captures/designer/tests.rs), [native project round trip](../../apps/qt/src/upstream/workbench/saved_draft_policy_tests.rs), [input fidelity](../../crates/pnm-input/tests/upstream_loaded_rxmer_design.rs), [installed Python](../../bindings/python/tests/test_loaded_rxmer_design.py), [Designer interactions](../../apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml).
  Acceptance: Open real loaded and blank projects, edit and preview one source, apply, save and reopen. Verify values, missing bins, original capture integrity, other sources, stale/cancel behavior and the README screenshots. Verify live deviation and seed changes on loaded captures, deterministic replay and unchanged nulls.
  Evidence: [validation record](features/upstream-synthetic-rxmer/viewer.md#editing-an-associated-source).

<a id="task-wb-us-rxmer-export-01"></a>
- [ ] **WB-US-RXMER-EXPORT-01** Export one accepted upstream CMTS RxMER source from the viewer.
  Requirements: [REQ-WB-US-RXMER-EXPORT-01](../requirements.md#req-wb-us-rxmer-export-01).
  Architecture: [Configured RxMER export](../architecture.md#upstream-configured-rxmer-export).
  Dependencies: [US-RXMER-EDIT-01](#task-us-rxmer-edit-01), [US-RXMER-SYN-01](#task-us-rxmer-syn-01).
  Implementation: [configured source export](../../crates/pnm-input/src/upstream/synthetic_rxmer/configured.rs), [guarded publication](../../crates/pnm-input/src/rxmer_export/files.rs), [Python adapter](../../bindings/python/src/upstream/configured_rxmer_export.rs), [viewer](../../apps/qt/qml/upstream/RxmerDialog.qml), [Qt export worker](../../apps/qt/src/upstream/workbench/configured_rxmer_export.rs).
  Tests: [Rust binary and provenance checks](../../crates/pnm-input/tests/configured_rxmer_export.rs), [installed Python](../../bindings/python/tests/test_configured_rxmer_export.py), [native desktop round trips](../../apps/qt/tests/configured_rxmer_export_review.py).
  Acceptance: Decode both masters and an applied edit, compare each reading, missing marker, coordinate and digest, exercise cancellation, invalid destinations, Save/Open, IUC and payload changes, and inspect dark, light and compact native renders.
  Evidence: [Decoded binaries, hashes, native receipts and screenshots](features/upstream-synthetic-rxmer/design.md#configured-export-validation). Implementation and automated acceptance passed. User implementation review remains open.

<a id="task-us-rxmer-live-01"></a>
- [x] **US-RXMER-LIVE-01** Update the upstream Designer chart as the engineer edits.
  Requirements: [REQ-US-RXMER-LIVE-01](../requirements.md#req-us-rxmer-live-01).
  Architecture: [live upstream RxMER editing](../architecture.md#live-upstream-rxmer-editing).
  Dependencies: [US-RXMER-EDIT-01](#task-us-rxmer-edit-01).
  Implementation: [Designer](../../apps/qt/qml/upstream/UpstreamRxmerDesignerDialog.qml), [shell adapter](../../apps/qt/qml/shell/directions/DirectionShellHost.qml).
  Tests: [Designer interactions](../../apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml), [error routing](../../apps/qt/tests/shell/tst_shell_host.qml), [native screenshot probe](../../apps/qt/qml/validation/ConfigurationGridProbe.qml).
  Acceptance: Exercise editing during calculation, invalid input, close, Apply and Save. Inspect the real updated Qt graph on a loaded project.
  Evidence: [live Designer checks](features/upstream-synthetic-rxmer/viewer.md#live-designer-checks).

<a id="task-api-us-thirdparty-01"></a>
- [ ] **API-US-THIRDPARTY-01** Validate independent third-party upstream Rust and Python consumers.
  Requirements: [REQ-API-US-THIRDPARTY-01](../requirements.md#req-api-us-thirdparty-01).
  Architecture: [Standalone scope](../architecture.md#full-width-upstream-workbench-experiment).
  Dependencies: [WB-US-TEST-07](#task-wb-us-test-07), established IUC Performance and measured-source contracts.
  Implementation: [project loader](../../crates/pnm-input/src/project/mod.rs), [Rust consumer](../../examples/api/third-party-upstream-rust/src/main.rs), [native Python consumer](../../examples/api/python/run_third_party_upstream.py), [Python exports](../../bindings/python/python/merlin/upstream.py).
  Tests: [independent clients](../../tools/validation/third_party_upstream_runs.py), [receiver comparisons](../../tools/validation/third_party_upstream_evidence.py), [installed-wheel tests](../../bindings/python/tests/test_third_party_upstream.py).
  Acceptance: Exercise public construction and saved-project execution from a standalone Rust application and a fresh installed wheel, both numerologies, all fixture admissions, exact 1 MiB runs, lifecycle, inputs and immutable receiver reports against native Qt.
  The standalone fixture retention limits are checked against all ten individual projects and both master projects.
  Evidence: [effective retention options](features/profile-performance/third-party-api.md#effective-retention-options), [original deferral](features/profile-performance/full-width-validation.md#third-party), [standalone validation](features/profile-performance/third-party-api.md) and [forty independent executions](features/profile-performance/third-party-results.json). Implementation and local automated acceptance passed; user implementation review remains open.

## Unified Qt presentation refinements

<a id="task-qam-mer-01"></a>
- [x] **QAM-MER-01** Show calculated MER for the selected population in every DS and US QAM analyzer. Local acceptance passed for downstream and for both upstream spacings.
  Requirements: [REQ-QAM-MER-01](../requirements.md#req-qam-mer-01). Architecture: [Shared scientific instruments](../architecture.md#unified-qt-shared-instruments).
  Dependencies: [UI-QAM-RUNS-02](#task-ui-qam-runs-02), [UIU-SHARED-01](#task-uiu-shared-01).
  Implementation: [DS retained-cell query](../../crates/ofdm/src/api/full_loop/cells/queries.rs), [US QAM readout](../../crates/ofdma/src/instruments/qam_mer.rs), [US MER accumulator](../../crates/ofdma/src/instruments/metrics.rs), [US cell pairing](../../crates/ofdma/src/instruments/pairing.rs), [US QAM presentation](../../apps/qt/src/upstream/workbench/instruments/qam.rs).
  Tests: [DS MER vectors](../../crates/ofdm/tests/constellation_mer.rs), [US QAM queries](../../crates/ofdma/tests/api_qam_views.rs), [installed Python QAM views](../../bindings/python/tests/test_upstream_qam_views.py) and [native analyzer review](../../apps/qt/tests/channel_workbench_review.py).
  Acceptance: Verify a known pooled result, unequal group sizes, wrong decisions, empty and perfect selections, different tap gains, mixed loading, and retained versus rendered counts. Check DS and US native readouts, including IUC selection and both upstream spacings. Changing only the LLR scale or plot zoom must preserve MER for identical I/Q pairs. Verify colocated Avg MER and RMS EVM, perfect and unavailable readings, and equivalent energy normalization across directions.
  Evidence: [Original cross-direction plan and DS coverage](features/qam-mer/design.md#cross-direction-qam-readout), [cross-direction implementation and verification](features/qam-mer/design.md#cross-direction-implementation-and-verification).

<a id="task-rust-types-01"></a>
- [x] **RUST-TYPES-01** Apply the type-definition and reuse rule to the full repository.
  Requirements: [REQ-RUST-TYPES-01](../requirements.md#req-rust-types-01), [REQ-012](../requirements.md#req-012). Architecture: [repository-wide ownership](../architecture.md#repository-domain-types).
  Dependencies: [QAM-TYPES-01](#task-qam-types-01).
  Implementation: [coding style](../../skills/coding-style/SKILL.md#primitive-representation-and-readable-domain-types) and project-owned Rust source, including tests and adapters.
  Tests: [Repository-wide declaration and discovery checks](../../tools/validation/test_rust_domain_types.py).
  Acceptance: Inspect the full Rust source inventory for missing summaries and duplicate vocabulary. Verify applicable API, science and tooling gates.
  Evidence: [Scientific type ownership](features/qam-mer/design.md#scientific-type-ownership).

<a id="task-qam-types-01"></a>
- [x] **QAM-TYPES-01** Centralize and document the scientific domain types in the 27 Rust files from `7e94d854` and their direct owners.
  Requirements: [REQ-QAM-TYPES-01](../requirements.md#req-qam-types-01), [REQ-011](../requirements.md#req-011), [REQ-012](../requirements.md#req-012). Architecture: [QAM domain types](../architecture.md#qam-domain-types).
  Dependencies: [QAM-MER-01](#task-qam-mer-01), [QAM-DECISION-GRID-01](#task-qam-decision-grid-01).
  Implementation: [shared DSP](../../crates/dsp/src/qam.rs), [DS accumulator](../../crates/ofdm/src/signal_processing/modulation/mer.rs), [US matched pairs](../../crates/ofdma/src/instruments/metrics.rs).
  Tests: [DS analytical cases](../../crates/ofdm/tests/constellation_mer.rs), [US paired cases](../../crates/ofdma/tests/api_qam_views.rs), [cross-direction geometry](../../crates/merlin/tests/qam_decision_grid.rs).
  Acceptance: Audit the full file inventory, reject swapped sums at compile time, and verify scientific, Rust, Python and Qt compatibility.
  Evidence: [Type ownership and validation](features/qam-mer/design.md#scientific-type-ownership).

<a id="task-ds-tx-qam-select-01"></a>
- [x] **DS-TX-QAM-SELECT-01** Select a data modulation in downstream TX constellation views.
  Requirements: [REQ-DS-TX-QAM-SELECT-01](../requirements.md#req-ds-tx-qam-select-01).
  Architecture: [Shared instruments](../architecture.md#unified-qt-shared-instruments).
  Dependencies: [QAM-DECISION-GRID-01](#task-qam-decision-grid-01).
  Implementation: [public TX cells](../../crates/ofdm/src/api/full_loop/transmit_cells.rs), [TX projection](../../apps/qt/src/downstream/instruments/transmitter/views.rs), [Stage Inspector](../../apps/qt/qml/downstream/instruments/stages/TransmitterStageDialog.qml) and [TX QAM Analyzer](../../apps/qt/qml/downstream/instruments/qam/TransmitterQamDialog.qml).
  Tests: [mixed-order closed loops](../../crates/ofdm/tests/api_full_loop_observations.rs), [native adapter](../../apps/qt/src/downstream/simulation/closed_loop/tests.rs), [QML selectors](../../apps/qt/tests/tst_workbench.qml), [installed native Python](../../bindings/python/tests/test_physical_views.py).
  Acceptance: verify both range and skip assignments, cell identity, isolation from NCP, matching geometry and empty retained selections.
  Evidence: [TX data modulation acceptance](features/unified-qt-workbench/validation.md#downstream-tx-data-modulation).

<a id="task-qam-decision-grid-01"></a>
- [x] **QAM-DECISION-GRID-01** Display the selected nominal decision grid across all constellation analyzers.
  Requirements: [REQ-QAM-DECISION-GRID-01](../requirements.md#req-qam-decision-grid-01).
  Architecture: [Shared scientific instruments](../architecture.md#unified-qt-shared-instruments).
  Dependencies: [UIU-SHARED-01](#task-uiu-shared-01).
  Implementation: [upstream mapper](../../crates/ofdma/src/signal_processing/qam.rs), [downstream mapper](../../crates/ofdm/src/signal_processing/modulation/qam.rs), [shared QAM plot](../../apps/qt/qml/shared/instruments/QamPlot.qml).
  Tests: [mapper distance verification](../../crates/merlin/tests/qam_decision_grid.rs), [native Python geometry](../../bindings/python/tests/test_qam_decision_grid.py), [QAM presentation](../../apps/qt/tests/tst_qam_plot.qml), [native workbenches](../../apps/qt/tests/channel_workbench_review.py).
  Evidence: [mapper, Qt and native acceptance](features/unified-qt-workbench/validation.md#qam-decision-grids-and-centered-iq-axes) and [installed Python aliases](features/unified-qt-workbench/validation.md#installed-qam-boundary-exports).
  Acceptance: Verify supported square, cross and special mappings against symbol distances, scaled references and original plane selection, and verify unlabelled clipped drawing under navigation for both workbenches. Verify the grid stops at the occupied footprint and both axes omit numeric ticks.

<a id="task-us-channel-wb-01"></a>
- [ ] **US-CHANNEL-WB-01** Deliver the graphical upstream Channel Simulator Workbench.
  Requirements: [REQ-US-CHANNEL-WB-01](../requirements.md#req-us-channel-wb-01).
  Architecture: [Upstream Channel Simulator Workbench](../architecture.md#upstream-channel-workbench).
  Dependencies: [UIU-US-01](#task-uiu-us-01), [UIU-US-04](#task-uiu-us-04), [WB-SPECTRUM-WINDOW-01](#task-wb-spectrum-window-01).
  Implementation: [graphical workbench](../../apps/qt/qml/upstream/UpstreamChannelWorkbench.qml), [channel editor](../../apps/qt/qml/upstream/ChannelDialog.qml), [draft admission](../../apps/qt/src/upstream/workbench/drafts.rs), [instrument routing](../../apps/qt/src/upstream/workbench/instruments/request.rs).
  Tests: [drafts](../../apps/qt/src/upstream/workbench/drafts/tests.rs), [Qt navigation](../../apps/qt/tests/upstream/tst_upstream_workbench.qml), [native review](../../apps/qt/tests/channel_workbench_review.py), [scientific recovery](../../crates/ofdma/tests/experiment.rs), [paired project round trips](../../crates/pnm-input/tests/project_configuration_edits.rs).
  Acceptance: Verify synthetic and measured behavior at 25 and 50 kHz, retained input/output and configured response planes, safe draft admission, persistence and native dark/light/960×640 review. User implementation review required.
  Visual refinement: Verify right-to-left stage and test-point navigation, shared chooser artwork and [REQ-UIU-16](../requirements.md#req-uiu-16) cursor anchoring, bounded pan, fit, equal axes and measured native plot area at both desktop sizes.
  Evidence: [validation record](features/unified-qt-workbench/validation.md#upstream-channel-workbench-validation), [graphical refinement](features/unified-qt-workbench/validation.md#channel-direction-and-qam-viewport). User implementation review pending.

<a id="task-us-cmts-rx-ui-01"></a>
- [x] **US-CMTS-RX-UI-01** Present the graphical CMTS receiver and observed stages.
  Requirements: [REQ-US-CMTS-RX-UI-01](../requirements.md#req-us-cmts-rx-ui-01).
  Architecture: [CMTS Receiver Workbench](../architecture.md#upstream-cmts-receiver-workbench).
  Dependencies: [US-CM-TX-UI-01](#task-us-cm-tx-ui-01), [UIU-US-04](#task-uiu-us-04).
  Implementation: [receiver workbench](../../apps/qt/qml/upstream/CmtsReceiverWorkbench.qml), [public report adapter](../../apps/qt/src/upstream/workbench/instruments/receiver.rs).
  Tests: [navigation](../../apps/qt/tests/upstream/tst_upstream_workbench.qml), [adapter tests](../../apps/qt/src/upstream/workbench/instruments/receiver_tests.rs).
  Acceptance: Inspect real full-width runs at both spacings, clean and high-UFEC outcomes, partial history, replacement, stage routes, native dark/light and compact screenshots. User implementation review required.
  Revision: 2026-12-02. Verify a single right-to-left row, physical arrow-key navigation, compact pre-run state and aligned observation cards at 960 px and the reviewed intermediate width.
  Revision: 2026-12-10. Exercise return from receiver instruments and readable measurement fields.
  Evidence: [receiver navigation and reports](features/ofdma/receiver.md#receiver-navigation-and-reports), [stage mapping](features/ofdma/receiver.md#graphical-cmts-receiver) and [native results](features/ofdma/receiver.md#native-receiver-review). The [single-row revision](features/ofdma/receiver.md#single-row-receiver-layout-revision) tracks the updated visual checkpoint. User approved the receiver implementation in the WB-US-IUC-SELECT-01 brief.

<a id="task-wb-cmts-heading-01"></a>
- [x] **WB-CMTS-HEADING-01** Label the downstream OCD/DPD group CMTS Configuration.
  Requirements: [UI-SHELL-09](../requirements.md#ds-ui-shell-09).
  Architecture: [Directional configuration heading](../architecture.md#downstream-cmts-configuration-heading).
  Dependencies: none.
  Implementation: [downstream workbench](../../apps/qt/qml/downstream/DownstreamWorkbench.qml).
  Tests: [native heading assertion](../../apps/qt/tests/tst_workbench.qml).
  Acceptance: Both startup groups identify CMTS ownership, with the downstream heading visible at desktop size.
  Evidence: [Native downstream heading](features/visual-workspace/validation.md#downstream-cmts-group-heading).

<a id="task-wb-spectrum-window-01"></a>
- [x] **WB-SPECTRUM-WINDOW-01** Extend both analyzers to eight periodic windows.
  Requirements: [REQ-WB-SPECTRUM-WINDOW-01](../requirements.md#req-wb-spectrum-window-01).
  Architecture: [Window ownership](../architecture.md#shared-spectrum-windows).
  Dependencies: [WB-SPECTRUM-RBW-01](#task-wb-spectrum-rbw-01).
  Implementation: [shared DSP](../../crates/dsp/src/spectrum.rs), [project owner](../../crates/pnm-input/src/project/mod.rs), [shared Details](../../apps/qt/qml/shared/instruments/SpectrumPlot.qml), [native Python](../../bindings/python/src/lib.rs).
  Tests: [independent numerical vectors](../../crates/dsp/src/spectrum/window_vectors.rs), [Qt selection](../../apps/qt/tests/tst_spectrum_plot.qml), [project tests](../../crates/pnm-input/src/project/tests.rs).
  Acceptance: Verify periodic coefficients, gain, noise bandwidth, on-bin amplitude, scalloping, sidelobes and integrated noise. Exercise Rust/Python parity, native live refresh and directional, combined and legacy project persistence.
  Evidence: [Validation record](features/transmitter-spectrum/validation.md#window-selection).

<a id="task-wb-spectrum-rbw-01"></a>
- [x] **WB-SPECTRUM-RBW-01** Provide adjustable Hann RBW and one Details control in both Spectrum analyzers.
  Requirements: [REQ-WB-SPECTRUM-RBW-01](../requirements.md#req-wb-spectrum-rbw-01).
  Architecture: [Shared spectrum acquisition](../architecture.md#shared-spectrum-acquisition).
  Dependencies: [WB-SPECTRUM-SCALE-01](#task-wb-spectrum-scale-01).
  Implementation: [owner map and current behavior](features/transmitter-spectrum/design.md#shared-hann-rbw).
  Tests: [downstream PSD](../../crates/ofdm/tests/waveform_spectrum.rs), [upstream retained PSD](../../crates/ofdma/src/instruments/spectrum.rs), [shared plot](../../apps/qt/tests/tst_spectrum_plot.qml), [planned API and desktop cases](features/transmitter-spectrum/design.md#shared-hann-rbw).
  Acceptance: Exercise the main-panel RBW selector with Details closed and an insufficient recording. Exercise the default and another supported RBW on both sample clocks and PHY numerologies. Compare achieved bandwidth, tone and integrated power against independent vectors. Verify tap identity, error handling, existing API compatibility and both rendered Details dialogs. Check window selection and power normalization for each supported taper. Verify footer order, popup dismissal and absence of inline acquisition metadata.
  Revision: 2026-12-10. Verify labelled calibration and acquisition grids.
  Evidence: [main-panel RBW](features/transmitter-spectrum/validation.md#main-panel-rbw), [details grid](features/transmitter-spectrum/validation.md#spectrum-details-grid), [Acceptance cases and pending execution](features/transmitter-spectrum/design.md#shared-hann-rbw) (planning record). [Native DSP, Python and desktop acquisition results](features/transmitter-spectrum/validation.md#workbench-spectrum-acquisition).

<a id="task-wb-spectrum-scale-01"></a>
- [x] **WB-SPECTRUM-SCALE-01** Select linear or simulator-referenced dBmV spectrum density.
  Requirements: [REQ-WB-SPECTRUM-SCALE-01](../requirements.md#req-wb-spectrum-scale-01).
  Architecture: [Shared spectrum display scale](../architecture.md#shared-spectrum-display-scale).
  Dependencies: [US-CMTS-RX-UI-01](#task-us-cmts-rx-ui-01).
  Implementation: [shared density axes](../../apps/qt/src/shared/presentation/spectrum_axis.rs), [upstream projection](../../apps/qt/src/upstream/workbench/instruments/spectrum.rs), [downstream projection](../../apps/qt/src/shared/presentation/spectrum.rs), [shared plot](../../apps/qt/qml/shared/instruments/SpectrumPlot.qml).
  Tests: [upstream FFT comparison](../../apps/qt/src/upstream/workbench/instruments/tests.rs), [downstream calibrated buckets](../../apps/qt/src/downstream/simulation/closed_loop/tests.rs), [shared radio and cursor](../../apps/qt/tests/tst_spectrum_plot.qml), [receiver review](../../apps/qt/tests/cmts_receiver_review.py).
  Acceptance: verify mode switching, logarithmic ticks, reference scaling, exact zero, retained bin identity and zoom in both numerologies.
  Evidence: [spectrum scale validation](features/ofdma/receiver.md#spectrum-display-scales).

<a id="task-wb-run-controls-01"></a>
- [x] **WB-RUN-CONTROLS-01** Align both startup simulation footers with the upstream layout.
  Requirements: [REQ-WB-RUN-CONTROLS-01](../requirements.md#req-wb-run-controls-01).
  Architecture: [Shared startup simulation controls](../architecture.md#shared-workbench-run-controls).
  Dependencies: [EXEC-CLIENTS](#task-exec-clients). Reuse the existing upstream Setup presentation.
  Implementation: [shared footer](../../apps/qt/qml/shell/directions/DirectionRunControls.qml), [direction wiring](../../apps/qt/qml/Main.qml), [shared Setup dialog](../../apps/qt/qml/shell/directions/SimulationSetupDialog.qml), [policy fields](../../apps/qt/qml/shell/directions/SimulationControl.qml), [downstream plan owner](../../apps/qt/src/downstream/simulation/closed_loop/execution.rs).
  Tests: [shell geometry and keyboard](../../apps/qt/tests/shell/tst_shell_host.qml), [Setup draft and native dispatch](../../apps/qt/tests/shell/tst_upstream_simulation_setup.qml), [cancelled admission](../../apps/qt/src/downstream/simulation/closed_loop/session_tests.rs), [desktop review](../../apps/qt/qml/validation/ExecutionReviewProbe.qml).
  Acceptance: compare empty and configured footers, narrow and wide layouts, and Preview/Apply/Cancel, Plan / Progress and direction isolation with real projects.
  Evidence: [shared startup controls](features/simulation-control/validation.md#shared-startup-controls).

<a id="task-wb-us-controls-01"></a>
- [ ] **WB-US-CONTROLS-01** Consolidate upstream execution and IUC selection in Simulation Setup.
  Requirements: [REQ-WB-US-CONTROLS-01](../requirements.md#req-wb-us-controls-01).
  Architecture: [Upstream Simulation Setup](../architecture.md#upstream-simulation-setup).
  Dependencies: [WB-US-TEST-07](#task-wb-us-test-07).
  Historical: [WB-US-IUC-SELECT-01](#task-wb-us-iuc-select-01) supplied the accepted IUC selection transaction and master projects.
  Implementation: [combined transaction](../../apps/qt/src/upstream/workbench/simulation_setup.rs), [setup dialog](../../apps/qt/qml/shell/directions/UpstreamSimulationSetup.qml), [QObject](../../apps/qt/src/bridge/upstream_session.rs), [footer](../../apps/qt/qml/shell/directions/DirectionRunControls.qml), [policy fields](../../apps/qt/qml/shell/directions/SimulationControl.qml).
  Tests: [native transactions](../../apps/qt/src/upstream/workbench/simulation_setup_tests.rs), [shell controls](../../apps/qt/tests/shell/tst_shell_host.qml), [setup keyboard and draft](../../apps/qt/tests/shell/tst_upstream_simulation_setup.qml), [native desktop review](../../apps/qt/tests/simulation_setup_review.py).
  Acceptance: Verify empty-start disablement, enablement on admitted configurations and new workbenches, joint Preview/Cancel/Apply, invalid input, busy and paused inspection, live progress, receiver identity and Save As/Open at both full-width numerologies. Inspect native compact/light and desktop/dark rendering with keyboard navigation.
  Evidence: [Joint draft, lifecycle, project and native UI acceptance](features/simulation-control/validation.md#upstream-simulation-setup). User implementation review remains open.

<a id="task-wb-us-iuc-batch-01"></a>
- [x] **WB-US-IUC-BATCH-01** Run the checked upstream IUCs in order.
  Requirements: [REQ-WB-US-IUC-BATCH-01](../requirements.md#req-wb-us-iuc-batch-01).
  Architecture: [Upstream Simulation Setup](../architecture.md#upstream-simulation-setup).
  Dependencies: [WB-US-CONTROLS-01](#task-wb-us-controls-01).
  Implementation: [bounded run queue](../../apps/qt/src/upstream/workbench/iuc_batch.rs), [setup transaction](../../apps/qt/src/upstream/workbench/simulation_setup.rs), [project metadata](../../crates/pnm-input/src/project/upstream.rs), [checkboxes](../../apps/qt/qml/shell/directions/SimulationSetupDialog.qml).
  Tests: [native runs](../../apps/qt/src/upstream/workbench/simulation_setup_tests.rs), [Qt controls](../../apps/qt/tests/shell/tst_upstream_simulation_setup.qml).
  Acceptance: Verify default selection, subset, both payload scopes, exact odd-bit division, receiver history, cancellation and project restoration.
  Evidence: [checked upstream IUCs](features/simulation-control/validation.md#checked-upstream-iucs).


<a id="task-wb-us-iuc-select-01"></a>
- [ ] **WB-US-IUC-SELECT-01** Select one advertised IUC directly on the upstream workbench.
  Requirements: [REQ-WB-US-IUC-SELECT-01](../requirements.md#req-wb-us-iuc-select-01).
  Architecture: [Upstream transmitting IUC](../architecture.md#upstream-workbench-transmit-iuc).
  Dependencies: [WB-US-TEST-07](#task-wb-us-test-07), [US-CMTS-RX-UI-01](#task-us-cmts-rx-ui-01).
  Implementation: [one-CM grant edit](../../crates/ofdma/src/configuration/document.rs), [measured input edit](../../crates/pnm-input/src/upstream/association/derived.rs), [transaction](../../apps/qt/src/upstream/workbench/transmit_iuc.rs), [native bridge](../../apps/qt/src/bridge/upstream_session.rs), [run controls](../../apps/qt/qml/shell/directions/DirectionRunControls.qml).
  Tests: [adoption and rollback](../../apps/qt/src/upstream/workbench/transmit_iuc_tests.rs), [keyboard selection](../../apps/qt/tests/shell/tst_shell_host.qml), [native selector and receiver](../../apps/qt/tests/iuc_selection_review.py), [Python project admission](../../bindings/python/tests/test_full_width_workbenches.py).
  Acceptance: Drive the selector across all five IUCs at both spacings. Verify accepted assignment and preview, independent terminal evidence, rejected and busy selection, and Save As/Open at IUC 13 followed by Start.
  Evidence: [Native selector, receiver, persistence and scientific results](features/profile-performance/full-width-validation.md#selectable-iuc-master-projects). Implementation and automated acceptance passed. Only user implementation review remains open.
  Lifecycle: Superseded
  Reason: The jointly applied setup replaces the inline interaction. The two-master scientific and Save/Open receipts remain historical evidence.
  Change: WB-US-CONTROLS-01 on 2026-12-02.
  Successor: [WB-US-CONTROLS-01](#task-wb-us-controls-01).

<a id="task-us-cm-tx-ui-01"></a>
- [x] **US-CM-TX-UI-01** Present the CM transmitter stages and their actual observations.
  Requirements: [REQ-US-CM-TX-UI-01](../requirements.md#req-us-cm-tx-ui-01).
  Architecture: [CM Transmitter Workbench](../architecture.md#upstream-cm-transmitter-workbench).
  Dependencies: [UIU-US-01](#task-uiu-us-01), [UIU-US-04](#task-uiu-us-04), [UIU-SHARED-01](#task-uiu-shared-01).
  Implementation: [dialog](../../apps/qt/qml/upstream/TransmitterDialog.qml), [instrument requests](../../apps/qt/src/upstream/workbench/instruments/request.rs).
  Tests: [Qt navigation](../../apps/qt/tests/upstream/tst_upstream_workbench.qml), [actual upstream reports](../../apps/qt/src/upstream/workbench/instruments/tests.rs).
  Acceptance: Inspect real 25 and 50 kHz runs, correct-plane and missing observations, navigation, dark/light rendering and a narrow window.
  Evidence: [transmitter review](features/ofdma/transmitter.md#cm-transmitter-workbench-review).

<a id="task-ui-ds-labels-01"></a>
- [x] **UI-DS-LABELS-01** Identify downstream CMTS Transmitter and CM Receiver.
  Requirements: [REQ-UI-DS-LABELS-01](../requirements.md#req-ui-ds-labels-01),
  [UI-COPY-01](../requirements.md#ds-ui-copy-01).
  Dependencies: [UIU-SHELL-01](#task-uiu-shell-01).
  Architecture: [directional ownership](../architecture.md#unified-qt-source-ownership).
  Acceptance: existing routes/status retained, complete affected QML checks,
  native dark/light label fit and updated guides/screenshot; no science changes.
  Evidence: 55 QML checks, one focused Rust readiness case, Qt formatting/Clippy,
  final API boundary and documentation/traceability checks pass; optimized build
  and native dark/light label fit verified. Updated guides and dark screenshot.
  [Design/evidence](features/unified-qt-workbench/design.md#ui-ds-labels-01-directional-downstream-stage-names).

<a id="task-ui-ds-labels-02"></a>
- [x] **UI-DS-LABELS-02** Remove Downstream startup-block CM file notes.
  Requirements: [REQ-UI-DS-LABELS-01](../requirements.md#req-ui-ds-labels-01),
  [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: UI-DS-LABELS-01.
  Architecture: [block presentation](../architecture.md#workbench-block-readiness-rules).
  Owner/acceptance: [design](features/unified-qt-workbench/design.md#ui-ds-labels-02-consistent-startup-block-text).
  Acceptance: remove the three file-type notes, preserve shared block layout,
  routes and readiness; affected QML tests and native dark/light review pass;
  rebuild the optimized Qt executable and update the guide/screenshot.
  Evidence: [focused validation](features/unified-qt-workbench/design.md#ui-ds-labels-02-validation):
  55 QML checks, formatting, final API boundary and documentation checks pass;
  optimized build and native dark/light review pass. Guide screenshot refreshed.

<a id="task-us-run-indicators-01"></a>
- [x] **US-RUN-INDICATORS-01** Preserve upstream block readiness and align simulation status with downstream.
  Requirements: [REQ-US-RUN-INDICATORS-01](../requirements.md#req-us-run-indicators-01), [REQ-EXEC-CLIENTS](../requirements.md#req-exec-clients).
  Architecture: [block readiness](../architecture.md#workbench-block-readiness-rules), [session and footer design](features/unified-qt-workbench/design.md#upstream-block-readiness-and-live-run-controls).
  Dependencies: [UIU-US-02](#task-uiu-us-02).
  Implementation: [configuration presentation](../../apps/qt/src/upstream/workbench/configuration_view.rs), [execution presentation](../../apps/qt/src/upstream/workbench/execution_view.rs).
  Tests: [real worker lifecycle](../../apps/qt/src/upstream/workbench/execution_view/tests.rs), [curated project lifecycle](../../apps/qt/src/upstream/workbench/project_tests.rs), [startup canvas](../../apps/qt/tests/upstream/tst_upstream_workbench.qml), [shared footer](../../apps/qt/tests/shell/tst_shell_host.qml), [native footer capture](../../apps/qt/qml/validation/ExecutionReviewProbe.qml).
  Acceptance: Check accepted and blank projects, optional RxMER, automatic comparison, pause, resume, stop, completion, direction isolation and the native Qt controls. Verify the main footer updates actual active-run counters in both directions, hides terminal totals and formats both clocks consistently. Revision: 2026-12-05. Verify fixed footer geometry during real activity, a single live symbol or grant count, a separate run clock and full detail through Plan / Progress.
  Evidence: [run indicator checks](features/unified-qt-workbench/validation.md#upstream-run-indicator-checks), [revised footer and PRBS checks](features/unified-qt-workbench/validation.md#prbs-payload-activity-and-stable-run-footer).

<a id="task-wb-tx-rx-activity-01"></a>
- [ ] **WB-TX-RX-ACTIVITY-01** Show distinct TX/RX payload activity on the PRBS blocks in both workbenches.
  Requirements: [REQ-WB-TX-RX-ACTIVITY-01](../requirements.md#req-wb-tx-rx-activity-01). Architecture: [TX/RX activity](../architecture.md#workbench-tx-rx-activity).
  Dependencies: [US-RUN-INDICATORS-01](#task-us-run-indicators-01).
  Implementation: [WorkbenchBlock](../../apps/qt/qml/shared/components/WorkbenchBlock.qml), [DS worker progress](../../apps/qt/src/downstream/simulation/closed_loop.rs) and [US worker progress](../../apps/qt/src/upstream/workbench/presentation.rs) project native transmitted and recovered bits.
  Tests: Extend [shared shell tests](../../apps/qt/tests/shell/tst_shell_host.qml) and [native run probe](../../apps/qt/qml/validation/ExecutionReviewProbe.qml) with real DS/US runs, downstream comparison off and file input, stale polling, direction switch, pause/resume, cancellation and both themes.
  Acceptance: Review placement and signal ownership before implementing. Verify independent TX/RX activity on actual progress, idle appearance after pause/stop, accessible labels and unchanged block readiness.
  Evidence: [PRBS activity validation](features/unified-qt-workbench/validation.md#prbs-payload-activity-and-stable-run-footer). Both native directions and the zero-comparison display path exercised. The real downstream run with comparison off remains blocked by the existing Start guard. [Plan](features/unified-qt-workbench/design.md#tx-and-rx-activity-indicators).

<a id="task-ui-tabs-01"></a>
- [x] **UI-TABS-01** Present direction pages as connected folder-style tabs.
  Requirements: [REQ-UIU-05](../requirements.md#req-uiu-05), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UIU-SHELL-01](#task-uiu-shell-01).
  Architecture/files: [shared shell](../architecture.md#unified-qt-session-and-file-lifecycle); [design and owner map](features/unified-qt-workbench/design.md#ui-tabs-01-folder-style-direction-tabs).
  Acceptance: Content-sized tabs, rounded top corners, shared baseline and selected-page connection in both themes and narrow layouts; preserve pointer/keyboard switching, focus and persistent children. Run affected QML tests, native build/visual checks and documentation traceability; update the dark user-guide image.
  Evidence: [executed validation](features/unified-qt-workbench/design.md#ui-tabs-01-folder-style-direction-tabs) records 60 passing shell QML checks, Qt formatting/Clippy, final API boundary and documentation checks, optimized native build and real VM pointer switching. Updated dark guides/README show the simple Downstream/Upstream labels. Historical UIU task states remain unchanged.

<a id="task-ui-tabs-02"></a>
- [x] **UI-TABS-02** Indicate unsaved configuration on each workbench tab.
  Requirements: [REQ-UI-TABS-DIRTY-01](../requirements.md#req-ui-tabs-dirty-01).
  Architecture: [Shared shell and file lifecycle](../architecture.md#unified-qt-session-and-file-lifecycle).
  Dependencies: [UI-TABS-01](#task-ui-tabs-01).
  Implementation: [Folder tabs](../../apps/qt/qml/shell/directions/PersistentDirectionTabs.qml) consume the [native shell projection](../../apps/qt/src/shell/presentation.rs).
  Tests: [Direction tabs](../../apps/qt/tests/shell/tst_direction_tabs.qml).
  Acceptance: Check clean and independently modified tabs, acknowledged saves, cancelled actions, tab switching, accessible descriptions and stable layout in both themes.
  Evidence: [Unsaved direction tabs](features/unified-qt-workbench/validation.md#unsaved-direction-tabs).

<a id="task-ui-us-layout-01"></a>
- [x] **UI-US-LAYOUT-01** Match canvas framing and simplify upstream CMTS control routing.
  Requirements: [REQ-UIU-08](../requirements.md#req-uiu-08), [REQ-UIU-10](../requirements.md#req-uiu-10), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UIU-US-01](#task-uiu-us-01), [UIU-SHELL-01](#task-uiu-shell-01).
  Architecture/files: [upstream presentation](../architecture.md#unified-qt-upstream-scientific-presentation); [design and owners](features/unified-qt-workbench/design.md#ui-us-layout-01-shared-canvas-framing-and-implicit-cmts-control).
  Acceptance: Share the unchanged downstream canvas margins; omit the explicit receiver control branch while preserving the transmitter/configuration route, scientific reference planes, separate drill-ins, focus, resize and scrolling. Pass affected QML checks, native optimized build/rendering and documentation traceability; refresh actual dark images.
  Evidence: [executed validation](features/unified-qt-workbench/design.md#ui-us-layout-01-shared-canvas-framing-and-implicit-cmts-control) records 179 upstream, 55 downstream and 60 shell passing QML records plus the three-record spacing follow-up, formatting, final boundary and traceability checks, optimized build and native VM captures. The downstream capture remains byte-identical; updated upstream images show no receiver control branch.

<a id="task-ui-us-layout-02"></a>
- [x] **UI-US-LAYOUT-02** Reverse upstream canvas orientation and connect CMTS control to its receiver.
  Requirements: [REQ-UIU-08](../requirements.md#req-uiu-08), [REQ-UIU-10](../requirements.md#req-uiu-10), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UI-US-LAYOUT-01](#task-ui-us-layout-01).
  Architecture/files: [upstream presentation](../architecture.md#unified-qt-upstream-scientific-presentation); [design and owners](features/unified-qt-workbench/design.md#ui-us-layout-02-reversed-canvas-and-receiver-side-control).
  Acceptance: Show CMTS Receiver ← Channel Simulator ← CM Transmitter; route configuration/grants to the receiver, retaining CM-originated sample flow, C before H and received C×H labels. Preserve drill-ins, keyboard/focus, both themes and narrow scrolling; pass affected QML, documentation/boundary checks, optimized native build and actual VM rendering. Refresh dark guide images.
  Evidence: [executed validation](features/unified-qt-workbench/design.md#ui-us-layout-02-reversed-canvas-and-receiver-side-control) records 13 startup-view and 60 shell QML passes, formatting, final API boundary and traceability checks, optimized native build and actual VM captures. Updated dark guide/README images show leftward sample flow and receiver-side control; downstream pixels are unchanged. Previous refinement acceptance remains historical.

<a id="task-ui-us-layout-03"></a>
- [x] **UI-US-LAYOUT-03** Match upstream and downstream diagram presentation.
  Requirements: [REQ-UIU-08](../requirements.md#req-uiu-08), [REQ-UIU-10](../requirements.md#req-uiu-10), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UI-US-LAYOUT-02](#task-ui-us-layout-02).
  Architecture/files: [upstream presentation](../architecture.md#unified-qt-upstream-scientific-presentation); [design and owners](features/unified-qt-workbench/design.md#ui-us-layout-03-consistent-direction-diagrams).
  Acceptance: Reuse solid muted arrows, common block/grid/group styling and row geometry. Connect the internal CMTS junction directly to the adjacent receiver without a lower detour; preserve leftward upstream samples, distinct scientific planes, all drill-ins, keyboard access, themes and narrow scrolling. Pass affected direction/shell QML, formatting, API boundary and documentation checks, optimized native build and actual VM comparison; refresh dark screenshots.
  Evidence: [executed validation](features/unified-qt-workbench/design.md#ui-us-layout-03-consistent-direction-diagrams) records 13 upstream startup, 55 downstream and 60 shell QML passes, formatting, final API boundary/documentation checks, optimized build and actual VM comparison. Dark guide/README screenshots show the consistent layout and direct receiver connection; downstream pixels remain unchanged. Historical refinement states are preserved.

<a id="task-ui-us-layout-04"></a>
- [x] **UI-US-LAYOUT-04** Remove upstream inline scientific notes.
  Requirements: [REQ-UIU-10](../requirements.md#req-uiu-10), [REQ-UIU-25](../requirements.md#req-uiu-25).
  Dependencies: [UI-US-LAYOUT-03](#task-ui-us-layout-03).
  Architecture/files: [upstream presentation](../architecture.md#unified-qt-upstream-scientific-presentation); [design and validation](features/unified-qt-workbench/design.md#ui-us-layout-04-remove-inline-canvas-notes).
  Acceptance: Remove only the three inline C/H/C×H notes and unused caption constants; preserve stage blocks, routes, drill-ins and scientific reference planes. Pass the complete changed startup QML file, formatting/boundary and documentation checks, optimized native build and actual VM review; refresh affected dark images.
  Evidence: [executed validation](features/unified-qt-workbench/design.md#ui-us-layout-04-remove-inline-canvas-notes) records 13 passing startup-view QML checks, formatting, final API boundary/documentation checks, optimized native build and actual VM confirmation. Updated dark guide/README images omit the notes; blocks/routes and downstream pixels are unchanged. Earlier task history is preserved.

## Architecture and module rules

<a id="task-arch-01"></a>
- [x] **ARCH-01** Maintain one canonical architecture and this checklist.

  Requirements: [ARCH-01](../requirements.md#ds-arch-01).

<a id="task-arch-02"></a>
- [x] **ARCH-02** Separate codec, DSP, transmission, simulation and adapter ownership.

  Requirements: [ARCH-02](../requirements.md#ds-arch-02).

<a id="task-arch-03"></a>
- [x] **ARCH-03** Record stage test-point IDs, metadata and bounded observation design.

  Requirements: [ARCH-03](../requirements.md#ds-arch-03).

<a id="task-arch-04"></a>
- [x] **ARCH-04** Implement the common typed test-point model and opt-in observer.

  Requirements: [ARCH-04](../requirements.md#ds-arch-04).

<a id="task-arch-05"></a>
- [x] **ARCH-05** Implement bounded stage/range selection and export through an adapter.

  Requirements: [ARCH-05](../requirements.md#ds-arch-05).

  - [x] Select registered stages, element ranges and source/channel symbol ranges
    with finite event/element budgets in `simulation/test_points/`.
  - [x] Deliver the bounded versioned JSONL writer and channel CLI adapter;
    preserve original selected metadata and reject byte/I/O failures explicitly.
<a id="task-arch-06"></a>
- [x] **ARCH-06** Prove probes do not change RNG draws, state, outputs or decisions.

  Requirements: [ARCH-06](../requirements.md#ds-arch-06).

  - [x] Verify available pilot/PLC/waveform/payload producers, including retained
    state and disabled/enabled/failed/exhausted observer cases where supported.
  - [x] Cover actual source and preexisting coding-noise producers: enabled,
    exhausted and failed observers preserve source/next-noise draws and outcomes.
<a id="task-arch-07"></a>
- [x] **ARCH-07** Expose parity, twist and demultiplexing as separately callable stages,
  including reverse boundaries, while preserving the existing bit-processing API.

  Requirements: [ARCH-07](../requirements.md#ds-arch-07).

  - [x] Provide the composed16/256-QAM permutation and soft inverse (`BITS-01`).
  - [x] Expose independently callable parity/twist/demultiplexing forward and
    soft-inverse modules; compose those same mapping owners in the legacy facade.

Every new algorithm gets a focused module, typed output and independent tests.
Stateful stages own their state; runners only connect stages. Direct stage outputs
remain usable independently of the observer. ARCH-04 currently registers the four
pilot stages, seven PLC stages, physical bins and thirteen waveform TX/channel/RX
boundaries plus ten payload/NCP TX/RX producers and source/legacy-noise outputs.
ARCH-05 now includes bounded JSONL/CLI export; ARCH-06 covers current stateful/RNG
producers; ARCH-07 supplies independent bit-processing boundaries. Future producers
must preserve the same limits and invariance requirements.

## Payload source

Guide: [Source design](../user/simulation/source.md).

<a id="task-src-01"></a>
- [x] **SRC-01** Deterministic seeded payload source, separate from codecs.

  Requirements: [SRC-01](../requirements.md#ds-src-01).

<a id="task-src-02"></a>
- [x] **SRC-02** PRBS source with explicit polynomial, seed, ordering and continuity.

  Requirements: [SRC-02](../requirements.md#ds-src-02).

<a id="task-src-03"></a>
- [x] **SRC-03** Independent PRBS recurrence vectors, full-period tests and
  recovered-stream comparison through actual waveform samples at both spacings.
  [PRBS design](../user/simulation/prbs.md) records seed/bit order, bounds and
  the distinction between mathematical and external interoperability evidence.

  Requirements: [SRC-03](../requirements.md#ds-src-03).


<a id="task-src-04"></a>
- [x] **SRC-04** Add a bounded exact-byte text/binary source beside PRBS15, with an
  explicit bit order and cursor; preserve PRBS/noise behavior.

  Requirements: [SRC-04](../requirements.md#ds-src-04).

<a id="task-src-05"></a>
- [x] **SRC-05** Define send-once EOF, final-codeword padding and meaningful-length
  accounting; support explicit total-bit targets with opt-in PRBS15 append-to-fill.
  Independently compare file/fill bits, exclude padding and preserve original bytes.

  Requirements: [SRC-05](../requirements.md#ds-src-05).

<a id="task-src-06"></a>
- [x] **SRC-06** Expose source selection through shared Rust/CLI configuration;
  test text/binary byte preservation, size checks, optional PRBS fill, empty/oversized
  inputs, EOF, truncation and cancellation; keep noise/source state independent.
  See the [file-source design](../user/simulation/file-source/README.md),
  [task design](features/file-payload-source/design.md),
  [implementation and tests](features/file-payload-source/implementation.md) and
  [source/workspace plan](features/visual-workspace/plan.md).

  Requirements: [SRC-06](../requirements.md#ds-src-06).


Automatic channel-derived minimum/alignment/target rules remain a deferred policy
decision. The implemented file source uses bounded arbitrary bytes and an optional
explicit target; completing SRC-04..06 does not implement the Qt controls.

## Forward error correction

Guide: [FEC codec](../user/fec-codec.md).

<a id="task-fec-01"></a>
- [x] **FEC-01** Rust BCH14232/14400 and short16200 rate8/9 LDPC encode/decode.

  Requirements: [FEC-01](../requirements.md#ds-fec-01).

<a id="task-fec-02"></a>
- [x] **FEC-02** Concatenated codec results, payload truth comparison and actual
  LDPC iterations, with correction/failure and zero-error tests.

  Requirements: [FEC-02](../requirements.md#ds-fec-02).

<a id="task-fec-03"></a>
- [x] **FEC-03** Implement PHY-verified downstream shortened codeword lengths and
  effective rates using the short16200-bit rate8/9 mother code; retain all BCH/LDPC
  parity and verify both TX/RX shortening boundaries independently.

  Requirements: [FEC-03](../requirements.md#ds-fec-03).

  - [x] Verify local PHY I20 Table23/Figures46–47 and4.0 FEC delegation; normal64800
    downstream frames and other mother rates are not introduced.
  - [x] Expose validated lengths, independent stage outputs, known-zero restoration,
    consistency checks, actual decoder statuses/iterations and payload comparison.
  - [x] Validate independent parity/coordinate oracles, varied lengths, noiseless
    recovery, correction/failure boundaries and full-mode compatibility.
  See the [task design](features/fec-shortening/design.md),
  [validation](features/fec-shortening/validation.md) and
  [component guides](../user/fec-shortening/README.md). QAM-03 now connects
  explicit shortened words through bit processing, received NCP boundaries and waveform.

## Codeword bit processing

Guide: [Bit-processing flow](../user/qam256-coding-loop.md).

<a id="task-bits-01"></a>
- [x] **BITS-01** Uniform16/256-QAM parity/twist/demux and soft inverse.

  Requirements: [BITS-01](../requirements.md#ds-bits-01).

<a id="task-bits-02"></a>
- [x] **BITS-02** Non-shortened mixed24-column parity/twist ordering, bypassed
  demultiplexing and independently transcribed full-matrix permutation tests.

  Requirements: [BITS-02](../requirements.md#ds-bits-02).


## QAM mapping and soft demapping

Guide: [QAM mapping](../user/qam-mapping.md).

<a id="task-qam-01"></a>
- [x] **QAM-01** Embedded label-ordered mapping and max-log LLRs through16384-QAM.

  Requirements: [QAM-01](../requirements.md#ds-qam-01).

<a id="task-qam-02"></a>
- [x] **QAM-02** Standalone hard slicer with deterministic ties, nearest label,
  reference I/Q and error/distance output; keep LDPC soft inputs unchanged.

  Requirements: [QAM-02](../requirements.md#ds-qam-02).

<a id="task-qam-03"></a>
- [x] **QAM-03** Complete coding/placement support beyond uniform16/256-QAM,
  including verified per-order padding, shortening and non-square rules.

  Requirements: [QAM-03](../requirements.md#ds-qam-03).

  - [x] Implement all full uniform orders through16384-QAM from pinned tables.
  - [x] Implement shortened24-column holes, soft inverse and final-cell grouping.
  - [x] Discover shortened lengths from received NCP boundaries with odd-byte admission.
  - [x] Validate uniform and explicit shortened words through live PLC/NCP and waveform
    at both spacings, retaining actual failed decisions and original-length test points.
  See the [task design](features/qam-completion/design.md) and
  [component guides](../user/qam-processing/README.md). General SRC/file jobs retain
  full-word EOF padding; shortened traffic is an explicit API/reference experiment.
<a id="task-qam-04"></a>
- [x] **QAM-04** Validate full/shortened/mixed QAM within MERLIN's closed loop.

  Requirements: [QAM-04](../requirements.md#ds-qam-04).

  - [x] Implement frozen mixed ProfileA transport, variable-width cells, zero loading
    and final-cell padding through actual PLC/NCP/waveform/FEC at both spacings.
  - [x] Check all32720 data labels against pinned PyPNM text rows, source hashes
    and normative scaling; verify selected inverse-soft-bit signs.
  - [x] Verify supported uniform orders through16K and shortened/mixed recovery
    with original-bit comparisons and actual decoder outcomes.
  Scope clarified2026-11-09: external coding-chain interoperability is not part
  of minimum acceptance. This does not claim external vectors were executed.
  See [closed-loop acceptance](features/closed-loop-validation/design.md).

## Data and NCP randomization

Guide: [Cell randomization](../user/cell-randomizer.md).

<a id="task-rand-01"></a>
- [x] **RAND-01** Stateful data/NCP cell randomization and soft inverse, including
  pilot skipping, zero-loaded clocking and128-symbol reset tests.

  Requirements: [RAND-01](../requirements.md#ds-rand-01).


## Codeword packing

Guide: [Symbol packing](../user/symbol-packing.md).

<a id="task-pack-01"></a>
- [x] **PACK-01** Bounded256-QAM queue, continuation, filler and NCP reservations.

  Requirements: [PACK-01](../requirements.md#ds-pack-01).

<a id="task-pack-02"></a>
- [x] **PACK-02** Bounded coded-bit packing against inverse-frequency profiles,
  variable-width mapping, zero loading and last-cell padding without TX IDs in RX.

  Requirements: [PACK-02](../requirements.md#ds-pack-02).


<a id="task-pack-03"></a>
- [x] **PACK-03** Gate simulation-only packer state in analysis builds;
  validate without warning suppression.
  [Design](features/symbol-packing/design.md).

  Requirements: [PACK-03](../requirements.md#ds-pack-03).


## Next Codeword Pointer signaling

Guide: [NCP signaling](../user/ncp.md).

<a id="task-ncp-01"></a>
- [x] **NCP-01** Real NCP messages, CRC-24-D, separate control LDPC and QAM grouping.

  Requirements: [NCP-01](../requirements.md#ds-ncp-01).

<a id="task-ncp-02"></a>
- [x] **NCP-02** CRC-accepted receiver pointer discovery without transmitter IDs.

  Requirements: [NCP-02](../requirements.md#ds-ncp-02).

<a id="task-ncp-03"></a>
- [x] **NCP-03** Opt-in bounded data/NCP generation switching: received DPD bank,
  C-selected data profiles0..15, exact128-symbol U announcement and N-selected
  positive uniform NCP changes. Preserve codeword/randomizer/interleaver state;
  verify real PLC DPD recovery and crossing-word payload recovery at both spacings.
  Same-parity generation replacement requires reacquisition; OPT tagging and dynamic
  shortened words are excluded. The duration CLI remains fixed-profile.
  Guide: [dynamic profiles](../user/ncp-profiles/README.md).

  Requirements: [NCP-03](../requirements.md#ds-ncp-03).


## Fixed channel and cell transport

<a id="task-cfg-01"></a>
- [x] **CFG-01** Fixed25/50kHz numerology, up-to192MHz setup, prefix/roll-off validation
  and integer one-second timing calculations.

  Requirements: [CFG-01](../requirements.md#ds-cfg-01).

<a id="task-layout-01"></a>
- [x] **LAYOUT-01** Explicit physical PLC/continuous/scattered/excluded roles.

  Requirements: [LAYOUT-01](../requirements.md#ds-layout-01).

<a id="task-layout-02"></a>
- [x] **LAYOUT-02** Reduced-domain association and128-symbol inverse pilot reference.

  Requirements: [LAYOUT-02](../requirements.md#ds-layout-02).

<a id="task-layout-03"></a>
- [x] **LAYOUT-03** Generate additional continuous pilots using PHY I20 density,
  merged spectrum, PLC/poor-bin avoidance, edge guards, isolated-region coverage
  and reproducible bounded disturbance. Validate both spacings and invalid inputs.
  Guide: [pilot placement](../user/carrier-placement.md).

  Requirements: [LAYOUT-03](../requirements.md#ds-layout-03).

<a id="task-int-01"></a>
- [x] **INT-01** Frequency permutation and inverse, full/partial columns and both NI limits.

  Requirements: [INT-01](../requirements.md#ds-int-01).

<a id="task-int-02"></a>
- [x] **INT-02** Stateful time interleaving and inverse at all supported depths,
  including dummy padding, M-1 pair delay, startup/drain and rejected-call atomicity.

  Requirements: [INT-02](../requirements.md#ds-int-02).

<a id="task-int-03"></a>
- [x] **INT-03** Physical pilot-reference alignment over the complete128-symbol cycle.

  Requirements: [INT-03](../requirements.md#ds-int-03).

<a id="task-cell-01"></a>
- [x] **CELL-01** Integration tests recovering real NCP and payloads at both spacings,
  maximum time depth and the randomizer reset, with zero payload bit errors.

  Requirements: [CELL-01](../requirements.md#ds-cell-01).

<a id="task-cell-02"></a>
- [x] **CELL-02** Promote test-only data/NCP/filler assembly and receive orchestration
  into reusable production modules with selected test points.

  Requirements: [CELL-02](../requirements.md#ds-cell-02).


CELL-02 now supplies reusable assembly, TX/RX stream owners, received-configuration
checks, NCP hypotheses and bounded payload collection. Its
[actual payload waveform proof](../user/payload-transport/reference-experiment.md)
adds sample-domain recovery; the earlier CELL-01 fixture remains a cell-only test. Guides:
[transmission](../user/transmission.md), [layout](../user/carrier-layout.md),
[cell interleaving](../user/cell-interleaving.md).

## Pilot and PLC signal stages

Start here before moving to IFFT. Develop each component separately and keep its
input, output, phase and normalization available for tests. Typed pilot results
and bounded test points are now implemented in separate modules. The [pilot guide](../user/pilot-signals.md) records the verified sequence,
scaling and example. The [PLC message guide](../user/plc-messages.md) now covers
the timestamp/MC framing and FEC-input boundary. [PLC coding](../user/plc-coding.md)
now recovers those inputs. [PLC block interleaving](../user/plc-interleaving.md)
adds tested permutation/inverse stages and bounded label observations.
[PLC randomization](../user/plc-randomization.md) now adds separate TX/RX state,
frame resets and a sign-only soft inverse, with direct typed snapshots.
The [complete fixed PLC path](../user/plc-channel.md) now includes acquisition
packets, repetition/segmentation, preamble, mapping, physical-bin assembly and
bounded observations. **RX-CONFIG-01** now builds receiver-owned configuration
from those decoded messages. The first waveform TX/channel/RX milestone is now
implemented below. **CELL-02 / WAVE-RX-06** now add actual fixed256-QAM
payload/NCP waveform transport. **SRC-02 / SRC-03: PRBS** are now complete,
with independent recurrence vectors and actual recovered-stream comparison.
The complete RUN group now includes source-window accounting, cancellation,
partial jobs, CLI delivery and probe export. The subsequent MODEL-04/INPUT-01
group now adds waveform impairments and fixed-profile measured operation;
MODEL-05/06/07 now add supported pilot estimation, temporal epochs and mixed
profiles below; WAVE-RX-05 now verifies bounded integer-CFO/numerology acquisition.

<a id="task-plc-01"></a>
- [x] **PLC-01** Confirm local PHY3.1 I20 section7.5.15 pilot requirements and
  section7.5.13 PLC requirements; record endpoint, sequence/bit order, scaling,
  phase and exact section/page evidence. Check PHY4.0 delegation where applicable.

  Requirements: [PLC-01](../requirements.md#ds-plc-01).

<a id="task-plc-02"></a>
- [x] **PLC-02** Define typed pilot sequence/value and PLC stage results, with
  shared test-point metadata and bounded optional observation.

  Requirements: [PLC-02](../requirements.md#ds-plc-02).

<a id="task-plc-03"></a>
- [x] **PLC-03** Implement shared pilot sequence logic in its own module and
  verify independent sequence/phase vectors.

  Requirements: [PLC-03](../requirements.md#ds-plc-03).

<a id="task-plc-04"></a>
- [x] **PLC-04** Implement continuous-pilot signal generation separately from
  additional-pilot placement; expose signs, I/Q, boost and locations.

  Requirements: [PLC-04](../requirements.md#ds-plc-04).

<a id="task-plc-05"></a>
- [x] **PLC-05** Implement scattered-pilot signal generation separately, using
  the existing physical pattern and correct PLC-aligned phase after interleaving.

  Requirements: [PLC-05](../requirements.md#ds-plc-05).

<a id="task-plc-06"></a>
- [x] **PLC-06** Implement shared pilot power/boost conversion with explicit
  reference energy; test signs, levels and collisions with protected roles.

  Requirements: [PLC-06](../requirements.md#ds-plc-06).

<a id="task-plc-07a"></a>
- [x] **PLC-07A** Implement validated timestamp/MC message blocks, exact frame
  capacity and consecutive MSB-first36-byte/288-bit FEC inputs.

  Requirements: [PLC-07A](../requirements.md#ds-plc-07a).

<a id="task-plc-07"></a>
- [x] **PLC-07** Complete fixed-setting PLC acquisition messages: OCD, Profile A
  and NCP DPD MAC packets, packet CRCs, segmentation and repetition scheduling.

  Requirements: [PLC-07](../requirements.md#ds-plc-07).

<a id="task-plc-08"></a>
- [x] **PLC-08** Implement verified PLC coding as a separate stage; reuse a codec
  only where the PHY parameters match, otherwise add a focused Rust primitive.

  Requirements: [PLC-08](../requirements.md#ds-plc-08).

<a id="task-plc-09"></a>
- [x] **PLC-09** Implement PLC block interleaving in its own module with
  independent permutation vectors and a coded-to-interleaved test point.

  Requirements: [PLC-09](../requirements.md#ds-plc-09).

<a id="task-plc-10"></a>
- [x] **PLC-10** Implement PLC randomization with independent state and its own
  phase/reset tests; do not reuse data/NCP randomizer state.

  Requirements: [PLC-10](../requirements.md#ds-plc-10).

<a id="task-plc-11"></a>
- [x] **PLC-11** Implement the PLC preamble in its own module with phase/sign tests.

  Requirements: [PLC-11](../requirements.md#ds-plc-11).

<a id="task-plc-12"></a>
- [x] **PLC-12** Implement PLC QAM mapping separately with label/scale vectors.

  Requirements: [PLC-12](../requirements.md#ds-plc-12).

<a id="task-plc-13"></a>
- [x] **PLC-13** Implement physical-bin assembly that combines interleaved cells,
  pilot values and PLC without moving protected bins or replacing placeholders early.

  Requirements: [PLC-13](../requirements.md#ds-plc-13).

<a id="task-plc-14"></a>
- [x] **PLC-14** Add selectable outputs for pilot values, PLC bytes/coded bits/IQ
  and complete physical frequency bins; test with observation on and off.

  Requirements: [PLC-14](../requirements.md#ds-plc-14).

<a id="task-plc-15"></a>
- [x] **PLC-15** Add module tests, a bounded example, integration tests and a user
  guide with equations/diagram. Mark this stage complete only after these pass.

  Requirements: [PLC-15](../requirements.md#ds-plc-15).


Pilot and PLC evidence for PLC-01 is recorded in [PLC evidence](../reference/plc-evidence.md)
and the stage guides. Tables48/49, Figure68 and the block-interleaving figures
were verified against the local PHY PDF. Acquisition management fields, assignments,
MC segmentation and repeat intervals use pinned MULPI I25 text. The supported
fixed subset has single-part OCD/ProfileA/NCP messages; arbitrary profiles,
list/vector TLVs, multipart MMMs and EM/TR modes are not claimed.

PLC-14/PLC-15 now include selectable message bytes, transmitted coded bits, labels,
PLC data/preamble I/Q and full physical grids, with independent module tests,
both-spacing multi-frame FEC/QAM/CRC integration and a bounded example. RX diagnostics
remain directly accessible; additional RX common-observer producers remain
future work, while the shared JSONL writer/CLI export is now implemented. QA-05 now records closed-loop acceptance; external interoperability is optional;
the initial known-reference waveform validation is now covered by WAVE-QA-02.

Planned paths and test-point IDs are in the architecture. Resolve any missing
normative behavior using the [pilot/PLC development record](features/pilot-plc-signals/architecture.md)
and private evidence under `docs/development/local/pilot-plc-signals/` before implementing it.
Do not create empty source files merely to make the planned tree appear complete.

## Receiver configuration from PLC

<a id="task-rx-config-01"></a>
- [x] **RX-CONFIG-01** Add receiver-owned state that consumes CRC-validated,
  reassembled OCD/ProfileA/NCP DPD descriptors and applies a consistent channel
  configuration. Preserve channel/profile/change identities; validate required
  descriptors before data/NCP recovery. Derive layout, interleaving and modulation
  from received signaling rather than copying transmitter settings. Keep supplied
  PLC bootstrap knowledge explicit. Test missing/corrupt/inconsistent messages,
  configuration readiness and unchanged valid state after rejection.

  Requirements: [RX-CONFIG-01](../requirements.md#ds-rx-config-01).


Separate channel/profile/collection/configuration/state modules now validate
received settings and expose a complete immutable snapshot behind a readiness
gate. The acquisition composition receives actual PLC I/Q and messages; consumers
can build physical/pilot/interleaver settings from received data alone. Tests cover
all descriptor orders, independent counters, missing/corrupt/conflicting input,
profile precedence and multi-frame transport. Fixed payload recovery now consumes
these settings under WAVE-RX-06; opt-in dynamic activation is documented under NCP-03. See the
[receiver configuration design](../user/receiver-configuration/README.md).

## Waveform direction and completion scope

Waveform work covers the **transmitter, connecting channel and receiver**.
TX converts physical frequency-bin I/Q into time-domain samples. RX processes
received samples back into frequency-bin I/Q and recovers the carried signals.
Each direction has separate component IDs, modules, tests and design guides.
Shared numerical primitives keep one implementation; direction labels do not
require duplicate algorithms.

```mermaid
flowchart LR
    GRID["TX: assembled frequency bins"] --> TX["WAVE-TX: IFFT, prefix, window and overlap-add"]
    TX --> CH["WAVE-CH: time-domain channel"]
    CH --> RX["WAVE-RX: framing, prefix removal and FFT"]
    RX --> SIGNAL["WAVE-RX: pilots, PLC and data recovery"]
    SIGNAL --> QA["WAVE-QA: compare recovered signals with independent TX truth"]
```

The first noiseless milestone now includes TX stages, their matched RX
primitives, the unity channel, known-reference framing/extraction, bounded
observations and actual PLC waveform integration. Each completed item links
to its subsystem guide in the [waveform index](../user/waveform/README.md).
Bounded nonideal synchronization is now available under WAVE-RX-05. WAVE-RX-06 now
implements production transport for the explicitly supported fixed256-QAM
subset; it does not imply dynamic or every-order payload support. The one-second runner has its own RUN group below.

## Waveform transmitter: IFFT

Design: [TX IFFT](../user/waveform/tx-ifft.md).

<a id="task-wave-tx-01"></a>
- [x] **WAVE-TX-01** Convert the complete physical frequency grid to time-domain
  I/Q in a separate IFFT module. Specify bin ordering, amplitude normalization,
  sample clock and sample indices. Verify independent impulse/tone and energy
  vectors at both FFT sizes, alongside the matched WAVE-RX-01 transform.

  Requirements: [WAVE-TX-01](../requirements.md#ds-wave-tx-01).


## Waveform transmitter: cyclic-prefix insertion

Design: [TX prefix insertion](../user/waveform/tx-prefix.md).

<a id="task-wave-tx-02"></a>
- [x] **WAVE-TX-02** Insert the selected cyclic prefix in a focused TX operation.
  Users choose a PHY-permitted length before the run; validate and retain that
  configuration for the run. Copy the useful symbol's trailing samples to its
  front without changing the useful samples. Test every permitted prefix,
  invalid settings, output lengths and symbol boundaries at both spacings.

  Requirements: [WAVE-TX-02](../requirements.md#ds-wave-tx-02).


A fixed prefix is a per-run setting, not a hard-coded user restriction.
Changing it requires a newly configured run/session. The transmitter advertises
it in OCD; the receiver uses decoded settings after acquisition, with initial
PLC bootstrap knowledge kept explicit. WAVE-RX-02 owns the inverse operation.

## Waveform transmitter: windowing and overlap-add

Design: [TX windowing](../user/waveform/tx-window.md) and [TX overlap-add](../user/waveform/tx-overlap.md).

<a id="task-wave-tx-03"></a>
- [x] **WAVE-TX-03** Keep TX windowing and stateful overlap-add in separate
  modules. Apply the selected roll-off and cyclic extension using pinned PHY
  rules. Verify taper samples, energy, continuity, symbol cadence, startup/drain
  tails and state across block boundaries. Roll-off must not add to symbol cadence.

  Requirements: [WAVE-TX-03](../requirements.md#ds-wave-tx-03).


## Waveform channel: reference connection

Design: [Unity channel](../user/waveform/channel.md).

<a id="task-wave-ch-01"></a>
- [x] **WAVE-CH-01** Connect TX time samples to RX time samples through a
  reference/noiseless channel module. Document input/output reference planes,
  sample clock, timing and gain. Verify unity transfer and block continuity;
  impairments remain separate MODEL work.

  Requirements: [WAVE-CH-01](../requirements.md#ds-wave-ch-01).


## Waveform receiver: FFT

Design: [RX FFT](../user/waveform/rx-fft.md).

<a id="task-wave-rx-01"></a>
- [x] **WAVE-RX-01** Convert a useful received time-domain symbol to physical
  frequency-bin I/Q in a separate FFT module. Match the documented TX ordering
  and normalization. Test independent vectors and IFFT/FFT recovery at both
  sizes; a round trip alone is insufficient validation.

  Requirements: [WAVE-RX-01](../requirements.md#ds-wave-rx-01).


## Waveform receiver: cyclic-prefix removal

Design: [RX prefix removal](../user/waveform/rx-prefix.md).

<a id="task-wave-rx-02"></a>
- [x] **WAVE-RX-02** Remove the configured prefix from a correctly framed RX
  symbol, preserving exactly the useful FFT input. Check input length, boundaries
  and every permitted prefix at both spacings. Keep prefix removal separate
  from timing acquisition and from TX prefix insertion.

  Requirements: [WAVE-RX-02](../requirements.md#ds-wave-rx-02).


## Waveform receiver: timing and symbol framing

Design: [RX known-reference framing](../user/waveform/rx-framing.md).

<a id="task-wave-rx-03"></a>
- [x] **WAVE-RX-03** Recover symbol windows from the received stream using
  explicit known-reference timing first. Compose framing, prefix removal and
  FFT recovery without borrowing transmitter buffers or payload truth. Verify
  offsets, arbitrary input block splits, partial symbols and windowed boundaries.
  Known timing does not establish blind synchronization.

  Requirements: [WAVE-RX-03](../requirements.md#ds-wave-rx-03).


## Waveform receiver: signal extraction and equalization

Design: [RX extraction](../user/waveform/rx-extraction.md) and [equalization](../user/waveform/rx-equalization.md).

<a id="task-wave-rx-04"></a>
- [x] **WAVE-RX-04** Extract pilots and PLC from recovered bins and apply
  known-reference equalization first. Preserve frequency/role associations and
  amplitude units; feed actual received PLC cells into the existing decoder and
  receiver-configuration owner. Keep bootstrap settings explicit.

  Requirements: [WAVE-RX-04](../requirements.md#ds-wave-rx-04).


## Waveform receiver: nonideal acquisition and payload recovery

Design: [Known-reference waveform](../user/waveform/README.md) and
[fixed payload transport](../user/payload-transport/README.md).

<a id="task-wave-rx-05"></a>
- [x] **WAVE-RX-05** Complete bounded nonideal acquisition verification for the
  minimum single-channel engine, retaining explicit bootstrap/search assumptions.

  Requirements: [WAVE-RX-05](../requirements.md#ds-wave-rx-05).

  - [x] Received-only CP timing, fractional CFO and held-out pilot-phase scoring.
  - [x] Select25/50kHz spacing from supplied bootstrap hypotheses and recover
    signed integer-carrier CFO, with two-symbol phase scoring for narrow channels.
  - [x] Verify24/90/192MHz, reflected paths and noise, continuous correction,
    ambiguity/resource rejection and actual zero-error BCH/LDPC block recovery.
  CP/RP/maps remain supplied possibilities; the channel CLI retains known timing.
  This finite acquisition model does not certify arbitrary RF acquisition or
  independent full-channel interoperability; that is outside minimum QA-05 scope.
  Guide: [WAVE-RX acquisition](../user/waveform/rx-acquisition.md).
  Design: [WAVE-RX-05](features/receiver-acquisition/design.md).
<a id="task-wave-rx-06"></a>
- [x] **WAVE-RX-06** Connect physical data extraction, inverse cell interleaving,
  source-phase inverse randomization, NCP discovery and data decoding in production.
  Use received configuration; preserve the separate control/payload codec paths.
  The original fixed uniform256-QAM ProfileA and positive uniform QPSK/16-QAM/64-QAM NCP
  now have live readiness checks, source/channel identities, explicit startup
  filler and M-1 drain, terminal rejection diagnostics and ten bounded test points.
  Tests include actual PLC acquisition then real sample-domain payload recovery
  at both spacings, all three NCP orders in cell transport, reset-crossing words,
  CRC/profile/continuation errors and observer invariance. Dynamic switching,
  mixed/zero DPD loading and blind acquisition remain outside this fixed subset.

  Requirements: [WAVE-RX-06](../requirements.md#ds-wave-rx-06).


## Waveform validation: observations

Design: [Waveform test points](../user/waveform/observations.md).

<a id="task-wave-qa-01"></a>
- [x] **WAVE-QA-01** Add direction-tagged test points at each TX, channel and RX
  boundary, with explicit sample/bin units, finite block/range limits and direct
  library access. Prove observation does not change outputs or stage state.

  Requirements: [WAVE-QA-01](../requirements.md#ds-wave-qa-01).


## Waveform validation: noiseless integration

Design: [Actual waveform reference experiment](../user/waveform/reference-experiment.md).

<a id="task-wave-qa-02"></a>
- [x] **WAVE-QA-02** Connect TX waveform generation, the noiseless channel and
  matched known-reference RX using real pilot/PLC signals. Verify recovered
  frequency bins numerically and actual decoded PLC information with zero bit
  errors at both spacings. Include prefix/window/overlap boundaries and retain
  decoder diagnostics. Document which payload/runner stages remain unfinished.

  Requirements: [WAVE-QA-02](../requirements.md#ds-wave-qa-02).


Completed waveform validation includes independent centered/unitary vectors,
all permitted CP/RP combinations at both spacings, shifted-window sums,
partial/offset stream framing, rejection invariance and actual two-frame PLC
recovery. Integration exercises a192MHz configured cap and wide active grid
with synthetic exclusions, complete FFT-bin comparisons, actual decoder
iterations, zero information-bit errors and observation invariance. This is
reference PLC/pilot verification. The separate CELL-02/WAVE-RX-06 proof adds
actual encoded payload/NCP recovery; the separate RUN group now validates
the duration-based lifecycle rather than inferring it from either bounded example. [Evidence](../reference/waveform-evidence.md).

## Configurable-duration reference run

Design: [Channel runner](../user/channel-runner/README.md),
[timing](../user/channel-runner/timing.md), [session](../user/channel-runner/session.md)
and [results](../user/channel-runner/results.md). All RUN items are implemented
for fixed-profile noiseless operation. See [accounting](../user/channel-runner/accounting.md),
[job lifecycle](../user/channel-runner/job.md), [CLI](../user/channel-runner/cli.md)
and [the later impairment reference](impairment-reference.md).

<a id="task-run-01"></a>
- [x] **RUN-01** Separate transmitter, receiver and runner modules; avoid moving
  numerical algorithms into a large orchestration function.

  Requirements: [RUN-01](../requirements.md#ds-run-01).

  - [x] Separate reusable payload/waveform TX and RX state owners; compose them
    in the bounded reference verifier without duplicating stage mathematics.
  - [x] Add the symbol-stepping duration-runner owner around those existing stages.
<a id="task-run-02"></a>
- [x] **RUN-02** Stream a user-configured duration of one fixed channel, initially
  defaulting to one simulated second. Use checked64-bit sample accounting and
  bounded buffers for longer runs; never reset stage state at second boundaries.
  Keep acquisition, observation, queue completion, cell drain and final tail
  separate. `duration_timing`/`sample_timing` now provide64-bit plans; the legacy
  one-second helper delegates to them without changing its result contract.

  Requirements: [RUN-02](../requirements.md#ds-run-02).

<a id="task-run-03"></a>
- [x] **RUN-03** Preserve partial codewords, interleaver history, PLC phase and
  sequence state across buffer boundaries; no per-codeword state resets.

  Requirements: [RUN-03](../requirements.md#ds-run-03).

  - [x] Verify these stateful foundations in payload/waveform/PLC tests and
    continuous PRBS chunk, codeword and period tests.
  - [x] Verify their joint lifecycle in the duration runner, including longer
    intervals and observation boundaries without reseeding or phase resets.
<a id="task-run-04"></a>
- [x] **RUN-04** Use source-symbol/sample identities for comparison and report
  complete, incomplete and excluded warm-up/drain payloads separately.
  Whole-word source-window classification retains crossing/outside counts, late
  contained recoveries, received incomplete starts and generated-unrecovered words.
  Window BER/rate use only contained comparisons; final rate is null for partial jobs.

  Requirements: [RUN-04](../requirements.md#ds-run-04).

<a id="task-run-05"></a>
- [x] **RUN-05** Zero noiseless payload errors with actual NCP discovery; retain
  LDPC iterations, BCH outcomes, codeword errors and the number of compared bits.

  Requirements: [RUN-05](../requirements.md#ds-run-05).

  - [x] Recover four real payloads through waveform samples at both spacings;
    compare56928 PRBS bits per spacing with zero errors and retain decoder results.
  - [x] Retain per-step received comparisons, genuine iterations/BCH flags and
    bounded cumulative totals in duration runs. A1.01-second50kHz release run
    recovered8950 words/127376400 bits with zero payload or PLC errors.
    RUN-04 now adds independent observation-window incomplete/excluded accounting.
<a id="task-run-06"></a>
- [x] **RUN-06** Bound memory/runtime/probe output, support cancellation and retain
  completed simulation results, including an explicit partial status.

  Requirements: [RUN-06](../requirements.md#ds-run-06).

  - [x] Keep waveform/queue/history storage bounded independently of duration;
    expose completed step results and close failed sessions explicitly.
  - [x] Add cooperative token/runtime checks, progress, bounded retained details
    and Complete/Cancelled/RuntimeExceeded/Failed results preserving completed science.
<a id="task-run-07"></a>
- [x] **RUN-07** Expose the channel runner through one public Rust API and a thin
  CLI command with shared typed JSON results; preserve the earlier coding mode.

  Requirements: [RUN-07](../requirements.md#ds-run-07).

  - [x] Expose `ChannelRun`, settings, duration plans and typed step/summary JSON.
  - [x] Add `ofdm-fec channel` with versioned requests, shared typed JSON and
    bounded optional JSONL probes; preserve older coding commands and no-clobber output.
<a id="task-run-08"></a>
- [x] **RUN-08** Provide a reproducible PRBS-based example, math, assumptions and
  CLI/user documentation for the duration-based path and its initial one-second default.

  Requirements: [RUN-08](../requirements.md#ds-run-08).

  - [x] Provide bounded and duration-based PRBS waveform examples and
    per-component guides with Mermaid, timing, recurrence and comparison math.
  - [x] Provide the one-second default request, quick probe-export request and
    subsystem guides with Mermaid/math, bounds and partial-result meanings.

## Impairments and measurement-driven operation

<a id="task-input-01"></a>
- [x] **INPUT-01** Import current `pnm-decode` JSON for RxMER, downstream channel
  estimates and applied modulation profiles into the shared typed scenario model.
  Keep binary decoding external and direct Rust API inputs available; preserve
  source grids, nulls, timestamps and provenance. The CLI currently requires this
  repository's scenario JSON; `import-pnm` converts current decoder range-scheme
  documents using explicit timestamp tolerance and SHA-256 of the exact JSON inputs.

  Requirements: [INPUT-01](../requirements.md#ds-input-01).

  - [x] Prepare three current decoded single-capture fixtures with provenance,
    original local binaries and reproducible Rust-generated RxMER alternatives.
    Document timestamp differences and retain the parent importer TODO.
  - [x] Add a Rust LTE-inspired10MHz downlink fixture with linear residual-power
    combination, exact identity/grid/coverage rejection and an alignment sidecar.
    Keep the rectangular notch and record no additional thermal floor/apply-once
    policy. Fixture preparation alone does not establish waveform/FEC behavior.
  - [x] Validate/import all three capture types, expand bounded profiles, preserve
    missing readings and provide standalone CLI plus direct typed Rust API tests.
<a id="task-req-ds-width-01"></a>
- [x] Validate synthetic24/90MHz inputs at25kHz with four captured-profile
  QAM orders, deterministic regeneration and eight noiseless waveform/FEC runs.
  See [width design](features/channel-widths/design.md); measured selection
  remains ProfileA only and external/native validation stays pending.

  Requirements: [REQ-DS-WIDTH-01](../requirements.md#ds-req-ds-width-01).

<a id="task-input-02"></a>
- [x] **INPUT-02** Explicit decoder contract revision1 pins pnm-decode0.3.6;
  request schema2 requires the producer declaration. Preserve legacy schema1,
  exact-byte hashes/nulls/grids and shared Rust validation. Test actual exports,
  additive display fields and rejection of unsupported producer/revision drift.
  Guide: [import contract](../user/impairments/pnm-import.md#explicit-decoder-contract-input-02).

  Dependencies: [INPUT-01](#task-input-01).
  Architecture: [measurement inputs](../architecture.md#pnm-measurement-input-direction).
  Implementation: [producer policy](../../crates/ofdm/src/scenario/pnm_json/contract.rs).
  Tests: [CLI import](../../crates/cli/tests/pnm_import.rs) and [saved workbench](../../bindings/python/tests/test_workbench.py).
  Evidence: [Initial production JSON baseline](features/raven-upstream-rxmer/validation.md#initial-production-json-baseline).
  Acceptance: Require 1.0.0 for declared producers, reject pre-release and unknown versions, and preserve accepted inputs after a failed replacement.
  Requirements: [INPUT-02](../requirements.md#ds-input-02).

<a id="task-model-01"></a>
- [x] **MODEL-01** Controlled cell AWGN and RxMER-derived residual noise in the
  original coding experiment, distinct from measured observations and screening.

  Requirements: [MODEL-01](../requirements.md#ds-model-01).

<a id="task-model-02"></a>
- [x] **MODEL-02** Scenario identity/grid/time association and protected-role profiles.

  Requirements: [MODEL-02](../requirements.md#ds-model-02).

<a id="task-model-03"></a>
- [x] **MODEL-03** Analytical temporal screening and gross useful-symbol capacity.

  Requirements: [MODEL-03](../requirements.md#ds-model-03).

<a id="task-model-04"></a>
- [x] **MODEL-04** Verified waveform channel/impairment models with test points and
  explicit reference planes; validate against the noiseless baseline first.

  Requirements: [MODEL-04](../requirements.md#ds-model-04).

  - [x] Seeded sample AWGN with chunk-invariant draws and unitary variance tests.
  - [x] Gaussian per-carrier residual synthesis through waveform samples, with
    independently transported per-cell LLR variances and no added thermal floor.
  - [x] Verify actual MER, PRBS/FEC outcomes, partial failure and protected narrow
    LTE sweep. This is a synchronized diagonal model, not general FIR multipath.
  - [x] Expose LTE interference strength and a separate data-only RxMER stress
    fixture for CLI error-boundary sweeps, keeping the PLC neighborhood unchanged.
  - [x] Export baseline and12/11/10/9dB binary PNM demos, preserving original
    headers and verifying all readings through the external decoder.

## Paired constellation before and after equalization

**Completed group: CONST-01 through CONST-05.** Uses supplied H and
matching1/H first. MODEL-05 now adds independent pilot estimation; the bounded nonideal acquisition model is documented under WAVE-RX-05.
The [feature plan](features/paired-constellation/plan.md) defines confirmed reuse,
profile/coordinate selection, reference planes, bounded collection and tests.
The [user design](../user/impairments/paired-constellation.md) explains the result.

<a id="task-const-01"></a>
- [x] **CONST-01** Define typed selection and payload-only coordinate attribution
  through interleaving/NCP; default to8192 total QAM pairs for a supported profile.

  Requirements: [CONST-01](../requirements.md#ds-const-01).

<a id="task-const-02"></a>
- [x] **CONST-02** Collect matched raw FFT/equalized I/Q with finite storage,
  exact carrier/time metadata, shared scaling and honest partial/exhausted status.

  Requirements: [CONST-02](../requirements.md#ds-const-02).

<a id="task-const-03"></a>
- [x] **CONST-03** Expose one Rust result through the public API and opt-in channel
  CLI JSON; preserve existing input contracts and no-clobber/output limits.

  Requirements: [CONST-03](../requirements.md#ds-const-03).

<a id="task-const-04"></a>
- [x] **CONST-04** Verify H/inverse reference planes, payload eligibility including
  failed words, startup/drain handling and unchanged simulation/RNG outcomes.

  Requirements: [CONST-04](../requirements.md#ds-const-04).

<a id="task-const-05"></a>
- [x] **CONST-05** Provide a reproducible8192-pair demo, user instructions and
  actual validation evidence; update design/status after implementation.

  Requirements: [CONST-05](../requirements.md#ds-const-05).


Implementation and Linux validation are recorded in the
[component record](features/paired-constellation/implementation.md). The full gate
passed, including release-mode measured capture with8192 pairs. Independent
estimation and nonideal timing remain unfinished below.

## Remaining receiver and measurement work

Notation: **Channel Estimation (CH-EST)** is the function; **Receiver Channel
Estimation (CH-EST-RX)** and **Transmitter Channel Estimation (CH-EST-TX)**
include direction. Use these prefixes for their respective task IDs.

<a id="task-model-05"></a>
- [x] **MODEL-05** Applied downstream channel-estimate model and receiver estimation/
  equalization with no double counting of post-equalization RxMER noise.

  Requirements: [MODEL-05](../requirements.md#ds-model-05). [CH-EST-RX-01..06](../requirements.md#feature-scoped-receiver-contracts).

  - [x] Apply supplied channel response H and independent known-reference1/H;
    verify complex gain and captured frequency response without duplicate residuals.
  - [x] Independently estimate H from pilots and validate noisy equalization;
    provide bounded CP timing acquisition with known numerology/PLC phase.
    Bounded WAVE-RX-05 acquisition is opt-in; the CLI retains known timing.

  - [x] **CH-EST-RX-01** Build receiver-owned known pilot references and per-pilot H-hat
    estimates, starting noiseless with explicit known timing/phase.
  - [x] **CH-EST-RX-02** Interpolate estimates across data/PLC carriers and apply1/H-hat
    independently of supplied H; test startup, coverage and near-zero policies.
  - [x] **CH-EST-RX-03** Add bounded separate continuous/scattered-pilot pre/post I/Q
    analyzers with sign/boost/phase metadata and in-fit/held-out interpretation.
  - [x] **CH-EST-RX-04** Add bounded separate PLC16-QAM and BPSK-preamble analyzers,
    observable during acquisition and retained on failed control/FEC outcomes.
  - [x] **CH-EST-RX-05** Validate reference-versus-estimated reception, noisy/noiseless
    behavior and independent errors/iterations, plus observation invariance.
  - [x] **CH-EST-RX-06** Export shared Rust/CLI results and actual pilot/PLC plots;
    update per-subsystem user guides and pass the full gate for supported scope.

The implemented MODEL-05 group is detailed in the
[pilot-estimation and analyzer plan](features/pilot-channel-estimation/plan.md).
WAVE-RX-05 now provides bounded nonideal acquisition. Bounded CP sample-offset search
is implemented independently; CLI operation retains known timing/PLC phase.
See the [implementation record](features/pilot-channel-estimation/implementation.md).

<a id="task-ch-est-rx-07"></a>
- [x] **CH-EST-RX-07** Define independent RX inputs, noise policy and bounded
  sample-filter contracts; audit all simulator-assisted receiver inputs.

  Requirements: [CH-EST-RX-07](../requirements.md#ds-ch-est-rx-07).

<a id="task-ch-est-rx-08"></a>
- [x] **CH-EST-RX-08** Add continuous synthetic echo/delay filtering with persistent
  sample history, explicit tail accounting and bounded efficient processing.

  Requirements: [CH-EST-RX-08](../requirements.md#ds-ch-est-rx-08).

<a id="task-ch-est-rx-09"></a>
- [x] **CH-EST-RX-09** Reconstruct a bounded causal filter from CM coefficients
  with explicit band/gap/delay policies and measured approximation errors.

  Requirements: [CH-EST-RX-09](../requirements.md#ds-ch-est-rx-09).

<a id="task-ch-est-rx-10"></a>
- [x] **CH-EST-RX-10** Validate/refine pilot estimation, timing, received-only
  reliability and deep-null policies against actual channel memory.

  Requirements: [CH-EST-RX-10](../requirements.md#ds-ch-est-rx-10).

<a id="task-ch-est-rx-11"></a>
- [x] **CH-EST-RX-11** Integrate shared Rust/CLI/WB settings and bounded applied-H
  versus estimated-H diagnostics without exposing truth to receiver decisions.
  MCE defaults to Off, with enablement/settings in Receiver Configuration;
  preserve saved modes and validate Apply/Cancel, persistence and next-run use.
  Hide the direct supplied-H diagram branch for MCE; retain channel paths.
  Label response Display choices using the retained MCE or legacy pilot result.
  Verify supplied H impairs both MCE states identically; Off uses reference
  correction and On uses received-pilot estimates without supplied H in RX.

  Requirements: [CH-EST-RX-11](../requirements.md#ds-ch-est-rx-11).

<a id="task-ch-est-rx-12"></a>
- [x] **CH-EST-RX-12** Verify analytic echoes, real waveform/FEC recovery, input
  isolation, resource limits and unchanged legacy modes; document scope.

  Requirements: [CH-EST-RX-12](../requirements.md#ds-ch-est-rx-12).


These bounded static-channel extensions preserve the MODEL-05 baseline. Full
Rust validation, 66 adapter tests, 57 QML checks, Clippy and native Ubuntu
dark/light views pass. See the [implementation/limits](features/independent-channel-estimation/implementation.md)
and the
[independent receiver and channel-memory plan](features/independent-channel-estimation/design.md).

<a id="task-model-06"></a>
- [x] **MODEL-06** Measurement-driven channel runs using the applied modulation
  profile, missing-carrier policy, temporal frames and actual FEC outcomes.

  Requirements: [MODEL-06](../requirements.md#ds-model-06).

  - [x] Select one captured frame/profile/response with explicit epoch tolerance,
    reject missing active samples and unsupported loading, and run real256-QAM FEC.
  - [x] Add explicit same-grid temporal epochs and frozen uniform16/256/mixed
    ProfileA modes through actual coding/waveform/FEC, including zero loading.
    This fixed subset rejects other selectors; NCP-03 provides opt-in dynamic full-word transport.
<a id="task-model-07"></a>
- [x] **MODEL-07** Validate any temporal/burst model independently; RxMER alone does
  not supply time correlation, impulse noise or modem implementation behavior.

  Requirements: [MODEL-07](../requirements.md#ds-model-07).

  - [x] State the piecewise-constant, independent Gaussian model; verify power/lag
    statistics and unchanged RNG/FEC when an identical epoch is inserted.
  - [x] Preserve original capture times and reject invalid/out-of-window/oversized
    schedules before work; do not infer a burst process from RxMER.

## Tooling, validation and later interfaces

### Project-local tooling

<a id="task-qa-01"></a>
- [x] **QA-01** Project-local Cargo wrapper, version source and Git/release helpers.

  Requirements: [QA-01](../requirements.md#ds-qa-01).


### Local validation and simulation regression

<a id="task-qa-02"></a>
- [x] **QA-02** Formatting, warnings-denied Clippy, workspace and analysis-only tests,
  release CLI build and smoke validation in the existing pre-push gate.

  Requirements: [QA-02](../requirements.md#ds-qa-02).
  Revision: 2026-12-09. Select a supported Python before the first gate check.
  Dependencies: [QA-01](#task-qa-01).
  Implementation: [push gate](../../scripts/check-before-push.sh).
  Tests: [interpreter selection regression](../../tools/git/tests/test_validation_options.py).
  Acceptance: Prefer the checkout QA interpreter when installed and validate the ambient interpreter otherwise. Preserve the checks selected by each [push mode](git.md#push).
  Evidence: [selection tests](features/run-infrastructure/validation.md#pre-push-python-selection).

<a id="task-qa-03"></a>
- [x] **QA-03** Deterministic numerical tests with pinned source evidence and
  independent fixed vectors where available.

  Requirements: [QA-03](../requirements.md#ds-qa-03).


### Rust logging and diagnostics

<a id="task-qa-08"></a>
- [x] **QA-08** Add standard Rust facade and CLI-owned stderr logging, explicit
  levels/error ownership and tests for filters, clean data output and simulation
  invariance; document the current instrumentation scope.

  Requirements: [QA-08](../requirements.md#ds-qa-08).


### CLI and test-point validation

<a id="task-qa-04"></a>
- [x] **QA-04** Extend the gate as new channel commands/test-point exports are added.
  Release-mode channel/JSONL smoke validation and actual CLI no-clobber/schema tests
  now accompany the existing coding CLI checks.

  Requirements: [QA-04](../requirements.md#ds-qa-04).


### Closed-loop end-to-end validation

<a id="task-qa-05"></a>
- [x] **QA-05** Validate MERLIN TX/channel/RX against the original source.

  Requirements: [QA-05](../requirements.md#ds-qa-05).

  - [x] Recover PRBS/file data through actual waveform, control and FEC stages;
    require positive compared bits and zero errors in supported noiseless tests.
  - [x] Verify impaired-channel decoder results, exact file/fill comparisons,
    actual control recovery, cancellation/partial outcomes and API/CLI consistency.
  - [x] Pass workspace/focused tests, Clippy, formatting and analysis-only checks.
  Scope clarified2026-11-09: another implementation is not required. Existing
  external-vector admission tooling stays optional and is not simulation evidence.
  Evidence: [closed-loop validation](features/closed-loop-validation/validation.md).

### Ubuntu builds and deferred cross-platform runtime

<a id="task-qa-06"></a>
- [x] **QA-06** Validate Ubuntu 22.04, 24.04 and 26.04 x64 in CI.
  The hosted Ubuntu run covered science and CLI on all three releases. Windows
  desktop acceptance has its own [installer gate](#task-ui-msi-09). macOS remains deferred.

  Accepted for release commit `31a67e63` from the [v0.5.1 hosted results](features/security-checks/design.md#patch-051-hosted-acceptance).
  Requirements: [QA-06](../requirements.md#ds-qa-06).

  - [x] Prepare lean preflight, science tests and CLI smoke jobs for all three
    Ubuntu releases with pinned Rust and separate caches.
  - [x] Push/run the workflows and retain actual native results for the three Ubuntu runners.
  Guide: [native validation and delivery](native-delivery.md).

### Native packaging and release automation

<a id="task-install-examples-01"></a>
- [ ] **INSTALL-EXAMPLES-01** Include the curated runnable WB inventory, PNM
  originals, hashes and notices in desktop installers; verify installed Open
  location, offline restore and relocation on each supported OS.
  [Design](features/workbench-examples/design.md).

  Requirements: [INSTALL-EXAMPLES-01](../requirements.md#ds-install-examples-01).
  Dependencies: [UI-OPEN-01](#task-ui-open-01) and [UI-MSI-02](#task-ui-msi-02).
  Implementation: [desktop resource staging](../../tools/packaging/desktop_payload.py) and [Windows installer](../../tools/packaging/windows_desktop.py).
  Tests: [installed lifecycle](../../scripts/windows/test-installed.ps1) and [native Open and Save As](../../scripts/windows/test-open-picker.ps1).
  Acceptance: Exercise the installed Windows Start menu shortcut. Launch both the
  installed and portable executables directly from an unrelated working directory.
  Confirm the exact initial folder on both Open routes from the Shell folder-change event,
  verify both direction folders are visible and retain the per-picker observation.
  Verify that the workbench responds to a native window message during Save As,
  then verify the native Save selection, restored copy contents and unchanged original.
  Evidence: [Accepted portable, installed shortcut and direct-launch picker checks](features/workbench-examples/design.md#native-windows-picker-acceptance-on-master) and [regression history](features/workbench-examples/design.md#windows-native-open-regression).

<a id="task-ch-est-playback-01"></a>
- [ ] **CH-EST-PLAYBACK-01** Define and validate varying channel-estimate
  collections before enabling the reserved multi-RxMER/multi-channel scenario.

  Requirements: [CH-EST-PLAYBACK-01](../requirements.md#ds-ch-est-playback-01).


<a id="task-qa-07"></a>
- [ ] **QA-07** Native packaging and release automation after core functionality.

  Requirements: [QA-07](../requirements.md#ds-qa-07).

  - [x] Prepare CLI archives, DEB/PKG/MSI builders, checksums, license/example staging,
    tag/version verification, tested-artifact publication and per-OS install guides.
  - [ ] Verify all native installers and their install/upgrade/uninstall lifecycles;
    run tag publication after the later workflow push.
  Guide: [installation](../user/install/README.md).

### Optional Python adapter

<a id="task-api-01"></a>
- [x] **API-01** Deliver optional Python access to the existing Rust simulation
  engine. The 2026-11-14 handoff supersedes the original `MerlinSimulation`
  sketch; implementation is tracked by API-RUST-01 and API-PY-01 below.
  [Current design](features/high-level-api/design.md),
  [historical proposal](features/python-adapter/design.md).

  Requirements: [API-01](../requirements.md#ds-api-01).


### Qt simulation workbench

<a id="task-ui-rf-02"></a>
- [x] **UI-RF-02** Expand the channel workbench to available window space with
  balanced edge margins, equal growing gaps and matching measurement branches.
  [Design](features/rf-power-budget/design.md#ui-rf-02-responsive-channel-workbench-spacing).

  Requirements: [UI-RF-02](../requirements.md#ds-ui-rf-02).


<a id="task-ui-rf-01"></a>
- [x] **UI-RF-01** Implement amplifier/attenuator dialogs, scalar Rust conditioning,
  shared TP SA/QAM, optional electrical calibration/independent receiver noise and
  versioned WB persistence. Scoped tests and native VM checks pass.
  [Design](features/rf-power-budget/design.md#ui-rf-01-implemented-scalar-conditioning-and-channel-instruments).

  Requirements: [UI-RF-01](../requirements.md#ds-ui-rf-01).


<a id="task-rf-power-01"></a>
- [ ] **RF-POWER-01** Complete RF-port loading/capability, per-subband electrical
  limits and physical receiver overload/AGC modeling. Scalar conditioning,
  optional reference/noise, calibrated TP Channel Power and WB persistence are
  implemented by UI-RF-01;60 dBmV is not a universal normative CMTS ceiling.
  [Design](features/rf-power-budget/design.md).

  Requirements: [RF-POWER-01](../requirements.md#ds-rf-power-01).


<a id="task-ui-org-02"></a>
- [x] **UI-ORG-02** Group all QObject bridges, input models, workbench state,
  simulation lifecycle and platform integration; decouple saved-input restoration
  from Qt bridges. [Design](features/qt-source-organization/design.md#ui-org-02-organize-the-remaining-rust-qt-adapter).

  Requirements: [UI-ORG-02](../requirements.md#ds-ui-org-02).


<a id="task-ui-org-01"></a>
- [x] **UI-ORG-01** Group QML windows/components and Rust instrument providers
  by responsibility; update registration, imports, resource references and
  coding-style guidance. [Design](features/qt-source-organization/design.md).

  Requirements: [UI-ORG-01](../requirements.md#ds-ui-org-01).


<a id="task-ui-instr-01"></a>
- [x] **UI-INSTR-01** Share one channel TP QAM presentation with tap-specific data
  providers. Instrument-folder organization is handled by UI-ORG-01. [Plan](features/rf-power-budget/design.md#shared-instrument-organization-proposal).

  Requirements: [UI-INSTR-01](../requirements.md#ds-ui-instr-01).


<a id="task-wave-ch-tilt-01"></a>
- [x] **WAVE-CH-TILT-01** Implement manual tilt and full additional cable loss
  with Rust-owned composition, bounded preview, explicit RxMER/correction policy
  and versioned workbench persistence. [Design](features/channel-tilt/design.md).

  Requirements: [WAVE-CH-TILT-01](../requirements.md#ds-wave-ch-tilt-01).

<a id="task-ui-ch-02"></a>
- [x] **UI-CH-02 / WAVE-CH-COMPOSE-01** Replace duplicate measurement controls
  with graphic loss/echo cards and an accepted combined-response preview.
  Compose diagonal loss with stateful echoes through one shared Rust plan;
  validate analytic response, actual samples, payload recovery and native UI.
  [Design](features/channel-workbench/design.md#ui-ch-02--wave-ch-compose-01-graphic-model-controls-and-composition).

  Requirements: [UI-CH-02](../requirements.md#ds-ui-ch-02).

<a id="task-ui-ch-01"></a>
- [x] **UI-CH-01** Implement Channel Input/Model/Output staging, direct measurement
  input frames and Spectrum/QAM chooser at each signal boundary.
  [Design](features/channel-workbench/design.md).

  Requirements: [UI-CH-01](../requirements.md#ds-ui-ch-01).


<a id="task-ui-doc-01"></a>
- [x] **UI-DOC-01** Refresh native user-guide captures, remove obsolete
  overview copies and reconcile stale instructions.
  [Audit record](features/user-guide-captures/design.md). Refresh the paired
  [README workspace images](features/user-guide-captures/design.md#readme-workspace-images)
  after canvas or shared control changes and verify each ready example.
  Architecture: [native shell](../architecture.md#ui-merlin-simulation-workbench).
  Dependencies: [UIU-QA-01](#task-uiu-qa-01) for the current unified overviews.
  Implementation: [workspace gallery](../../README.md), [Workbench guide](../user/workbench.md).
  Tests: [native ready-state capture](../../apps/qt/qml/validation/ExecutionReviewProbe.qml).
  Acceptance: open both documented examples, verify the selected direction and
  enabled Start, inspect both PNGs and resolve the README and guide links.
  Evidence: [native workspace captures](features/user-guide-captures/design.md#readme-workspace-images).

  Requirements: [UI-DOC-01](../requirements.md#ds-ui-doc-01).


<a id="task-ui-sa-07"></a>
- [x] **UI-SA-07** Place metadata inside the SA plot, run actions in the footer
  and cable echo context in a labeled grid.
  [Design](features/transmitter-spectrum/design.md#ui-sa-07-plot-metadata-footer-actions-and-cable-context).

  Requirements: [UI-SA-07](../requirements.md#ds-ui-sa-07).


<a id="task-ui-sa-06"></a>
- [x] **UI-SA-06** Use radio buttons for SA frequency axes and remove redundant
  caption/raw Tap text. [Design](features/transmitter-spectrum/design.md#ui-sa-06-concise-frequency-axis-controls).

  Requirements: [UI-SA-06](../requirements.md#ds-ui-sa-06).


<a id="task-req-ds-doc-terms-01"></a>
- [x] **UI-DOC-02** Add terminology Markdown and About menu online access.
  [Design](features/terminology/design.md).

  Requirements: [REQ-DS-DOC-TERMS-01](../requirements.md#ds-req-ds-doc-terms-01).

<a id="task-ui-tx-06"></a>
- [x] **UI-TX-06** Identify Source and Source Bits as originating in PRBS-TX.
  [Design](features/transmitter-workbench/design.md#ui-tx-06-source-stage-origin-label).

  Requirements: [UI-TX-06](../requirements.md#ds-ui-tx-06).


<a id="task-ui-tx-05"></a>
- [x] **UI-TX-05** Color Data/NCP QAM roles with a legend and retain actual
  TX role provenance through bounded observation/display selection.
  [Design](features/transmitter-workbench/design.md#ui-tx-05-qam-symbol-role-colors-and-legend).

  Requirements: [UI-TX-05](../requirements.md#ds-ui-tx-05).


<a id="task-ui-tx-04"></a>
- [x] **UI-TX-04** Replace message TLV buttons with a folding tree grid and
  registry-backed decoded fields, preserving exact packet bytes.
  [Design](features/transmitter-workbench/design.md#ui-tx-04-folding-descriptor-tree-grid).

  Requirements: [UI-TX-04](../requirements.md#ds-ui-tx-04).


<a id="task-ui-tx-03"></a>
- [x] **UI-TX-03** Implement the staged Transmitter workbench with
  test-point instruments and generated/emitted OCD/DPD message inspection.
  [Design and validation](features/transmitter-workbench/design.md).

  Requirements: [UI-TX-03](../requirements.md#ds-ui-tx-03).


<a id="task-ui-examples-01"></a>
- [x] **UI-EXAMPLES-01** Organize matching single/multi-RxMER bundles, each with
  a portable WB and original captures. [Design](features/workbench-examples/design.md).

  Requirements: [UI-EXAMPLES-01](../requirements.md#ds-ui-examples-01).

<a id="task-ui-examples-02"></a>
- [x] **UI-EXAMPLES-02** Add channel 193 `multi-rxmer-2`: 132 original RxMER
  files, companion DPD, flat response and bounded 256-file support.
  [Design](features/workbench-examples/design.md#ui-examples-02-channel-193-measured-rxmer-collection).

  Requirements: [UI-EXAMPLES-02](../requirements.md#ds-ui-examples-02).

<a id="task-ui-examples-03"></a>
- [x] **UI-EXAMPLES-03** Separate downstream/upstream workbench bundles and add
  runnable upstream 25/50 kHz ideal and synthetic measured-RxMER configurations.
  Requirements: [REQ-UI-EXAMPLES-03](../requirements.md#req-ui-examples-03).
  Architecture: [curated examples](../architecture.md#curated-workbench-examples-and-open-location).
  Depends on: UI-EXAMPLES-02, UIU-FILE-01, UIU-QA-01.
  Acceptance: unchanged downstream inputs, Rust/native Python saved-file execution
  parity, Qt Open/admission, packaging integrity and resolved references.
  [Design/evidence](features/workbench-examples/design.md#ui-examples-03-directional-bundles-and-runnable-upstream-projects).
  Evidence: [integrated Level 3 receipt](features/workbench-examples/directional-examples-evidence.json): 930/140 Rust, 648 Qt, 441 QML, 221 native Python, 29 optional facade and 102 decoder cases pass. All four upstream files run through the production Qt model; eight files pass native admission. Fresh GUI exports, CLI smokes, archive integrity and requirement links pass; original downstream bytes/history remain intact.

<a id="task-ui-examples-04"></a>
- [x] **UI-EXAMPLES-04** Verify every runnable example through execution and
  actual results, with truthful optional-input and awaiting-run indicators.
  Requirements: [REQ-UI-EXAMPLES-04](../requirements.md#req-ui-examples-04).
  Architecture: [curated examples](../architecture.md#curated-workbench-examples-and-open-location).
  Depends on: UI-EXAMPLES-03.
  Acceptance: all selected downstream profiles and all upstream examples run;
  documented scientific outcomes, native Qt readiness/results, reused native
  Python compatibility, affected crate/QML, boundary and documentation checks.
  [Design/evidence](features/workbench-examples/design.md#ui-examples-04-complete-example-execution-and-truthful-readiness).
  Evidence: [scenario acceptance](features/workbench-examples/scenario-acceptance.json):
  all 20 saved files admit; 24 downstream profile runs and four upstream runs
  match installed Python. Six upstream taps provide actual instruments without
  changing scientific outcomes. Complete Qt: 649 pass/one existing ignored GUI
  artifact gate; 236 affected QML and 26 packaging cases pass. Formatting,
  Clippy, boundary and links pass; native Open/Start verifies all 4,216 bits in
  the complete 25 kHz upstream example. Existing completed history is preserved.
  [VM follow-up](features/workbench-examples/readiness-review.json): rechecked
  all 20 native admissions, all four upstream Qt model runs/instruments and
  actual File/Open/Start; documented the current-checkout launch and block tour.

<a id="task-ui-open-01"></a>
- [x] **UI-OPEN-01** Default native Open to installed/source example resources,
  independently of the launch directory. [Design](features/workbench-examples/design.md).

  Requirements: [UI-OPEN-01](../requirements.md#ds-ui-open-01).
  Windows regression: verify the isolated native dialog opens the resolved
  folder from both [WB-OPEN-01](#task-wb-open-01) entries, with cancellation and
  writable Save As. Track installed acceptance in [INSTALL-EXAMPLES-01](#task-install-examples-01).
  Architecture: [curated example discovery](../architecture.md#curated-workbench-examples-and-open-location).
  Dependencies: [WB-OPEN-01](#task-wb-open-01).
  Implementation: [Windows Shell picker](../../apps/qt/src/platform/windows_file_picker.h) and [process handoff](../../apps/qt/src/platform/native_file_picker.rs).
  Tests: [directory resolution](../../apps/qt/src/platform/example_directory.rs), [Windows dialog](../../scripts/windows/test-open-picker.ps1) and [GTK dialog](../../tools/testing/gtk_workbench_open.py).
  Acceptance: Both routes display the curated root and open a relative example. Cancel preserves the loaded configuration and Save As writes to the chosen destination.
  Evidence: [regression and executed validation](features/workbench-examples/design.md#windows-native-open-regression).


Detailed tasks: [UI checklist](ui-checklist.md) and
[task design](features/visual-workspace/design.md). Develop left to right, starting
with OFDM Channel Descriptor (OCD). UI-01 is partial: diagram, section-preview dialogs and
theme/icon shell and Rust-validated OFDM tree editor exist. Other editors,
workbench persistence and bounded full-loop Rust jobs are now connected. PRBS-TX now accepts PRBS15
or exact-byte file/finite-fill configuration through shared Rust validation.
UI-SHELL-06 adds a shared circular X to every popup title while retaining footer
buttons and cancellation semantics; see the [design](features/popup-close-controls/design.md).
UI-SHELL-07 relocates RxMER above Channel Simulator, splits the DS Channel
Estimate input into channel/receiver branches and removes the top comparison
connector; verification behavior remains unchanged.
UI-SHELL-09 groups OCD/DPD inside Transmitter Configuration with a merged visual
TX input and revised branded diagram; each block retains independent readiness.
UI-SHELL-10 centers merge/split connectors, refines the header pulse/underline
and identifies OSSI PNM types inside the three capture-input cards.
UI-SHELL-11 removes the left gutter; UI-VERIFY-02 adds a structured recovered-data
panel with bounded payload recovery and per-payload bit-error charts.
UI-COPY-01 removes implementation commentary and stale development footnotes,
preserving actionable diagnostics and essential input/measurement information.
UI-RXMER-04 removes demo/notch actions from RxMER, retaining native file selection.
UI-ZOOM-01 replaces zoom buttons in TX/RX SA and measurement viewers with shared
mouse wheel/range navigation and Full Span; see the [design](features/mouse-zoom/design.md).
UI-SHELL-02/03 provide a standard top File | Settings | About menu, with appearance
under Settings → Global. UI-WB-JSON-01 now implements native Open/Save/Save As
for self-contained JSON with original inputs and accepted block settings.
UI-RXMER-01/02 and UI-RXMER-03 editor previews, with UI-CHANNEL-01 joint readiness,
are implemented. UI-RXMER-03 power playback and UI-QAM-01 supported payload/PLC observations
are now connected to the closed loop;
see the [review plan](features/rxmer-workbench/design.md).
Receiver navigation now has a [dedicated design](features/receiver-workbench/design.md):
UI-RX-WB-01 navigation, NCP/PLC/data-profile QAM selectors (UI-QAM-01) and an
independent RX SA test-point selector (UI-SA-05) are implemented. UI-RX-WB-02
adds aligned, equal-width rounded stage/instrument chips. Actual payload/NCP/PLC/pilot QAM, RX SA and full-loop results are connected.
UI-QAM-02 adds received NCP attribution; UI-QAM-01 exposes available profile,
modulation, bin and receive-symbol filters over retained observations.
UI-CH-EST-RX-01 / UI-SLICER-01 / UI-FEC-01 complete the response/echo, physical
decision/actual LLR and decoder-statistics views; see the
[receiver instrument design](features/receiver-instruments/design.md).
UI-RUN-01 / UI-RX-CONFIG-01 / UI-VERIFY-01 provide validated pre-run readiness,
independent comparison and cooperative Start/Stop/Pause/Resume; see the
[closed-loop design](features/qt-closed-loop/design.md).
UI-SA-03 removes lower SA bookkeeping text. UI-SA-04 fills that space with
Rust-derived symbol/window timing and nominal cable echo budgets. Actual IQ trace
inspection remains pending.
UI-TX-01/02 now add supported Transmitter readiness and a shared Spectrum Analyzer
using actual generated complex-baseband TX output. Full-loop dispatch now has
its own bounded worker and retained RX observations.
The DPD binary/JSON input
dialog accepts compatible profiles and drives DPD/OCD readiness. Remaining UI
work includes expanded waveform trace inspection and native validation on the
other initial Ubuntu targets.

<a id="task-ui-01"></a>
- [ ] **UI-01** Build the planned Qt system workspace after core APIs exist:
  clickable source/TX/channel/RX blocks with focused pop-up dialogs.
  Include persistent lower-right Start, Stop and Pause/Resume controls; define
  Rust pause lifecycle and runtime-budget behavior before implementing pause.
  Include the separate OFDM transmission settings panel from the
  [updated diagram guide](../architecture.md#updated-workspace-diagram-guide):
  cyclic prefix, roll-off/windowing, time-interleaver depth and pilot settings;
  validate through Rust and apply changes to the next run.

  Requirements: [UI-01](../requirements.md#ds-ui-01).

<a id="task-ui-02"></a>
- [ ] **UI-02** Add a role-based file panel and OS file picker; validate inputs
  before applying them to a new run, with clickable/editable PRBS15/text/binary
  source selection, size feedback and an explicit append-PRBS15 fill option.
  Implemented: PRBS-TX source editor with continuous PRBS15 or exact-byte File selection,
  explicit seeds and optional finite total-bit fill. Options and readiness are
  defined in the [architecture](../architecture.md#prbs-tx-source-configuration);
  source acceptance/readiness and [independent recovered-data runs](#task-prbs-ui-qa) are implemented. The [remaining input roles](ui-checklist.md#task-ui-02-detail-3) retain their own gate.

  Requirements: [UI-02](../requirements.md#ds-ui-02).

<a id="task-ui-03"></a>
- [ ] **UI-03** Present separate LDPC, BER, payload pre/post-CE, continuous/scattered
  pilot and PLC-data/preamble analyzers with shared bounded Rust results.

  Requirements: [UI-03](../requirements.md#ds-ui-03).

  - [x] **UI-TX-01/02** Shared Spectrum Analyzer at actual TX overlap-add samples,
    derived readiness, Rust FFT/averaging, bounded viewports and cancellable worker.
  - [x] Connect additional channel/RX SA taps. See the [retained sample test points](ui-checklist.md#task-ui-03-detail-2) and [RX sample and FFT acceptance](ui-checklist.md#task-ui-sa-05-detail-2).
  See [SA design](features/transmitter-spectrum/design.md).
<a id="task-ui-04"></a>
- [ ] **UI-04** Validate responsive jobs, cancellation, observation invariance and
  dark/light readability; add user guides and actual workspace screenshots.
  See the [starting diagram and interaction plan](features/visual-workspace/plan.md).
  All simulation computation stays in Rust. The shell alone does not complete
  UI-01 or the UI-04 validation milestone.

  Requirements: [UI-04](../requirements.md#ds-ui-04).


### Future DOCSIS scope

<a id="task-later-01"></a>
- [ ] **LATER-01** OFDMA architecture and implementation after downstream scope.
  Historical roadmap marker: supported backend delivery is now accepted under
  [INT-ACCEPT-01](#int-accept-01). Wider upstream scope remains
  [INT-DEFER-01](#int-defer-01); this original checkbox does not own integration
  progress or imply that the accepted backend is still unimplemented.

  Requirements: [LATER-01](../requirements.md#ds-later-01).

<a id="task-later-02"></a>
- [ ] **LATER-02** Channel bonding/multi-channel simulation or FDX-specific behavior
  only under a separate explicit design and validation scope.

  Requirements: [LATER-02](../requirements.md#ds-later-02).


The previously described “three major stages remaining” refers to the first
noiseless waveform milestone: pilots/PLC, waveform TX/RX, then one-second
integration. It does not mean all the broader product items above are complete.

### Pilot/PLC supplied-H reference evidence

<a id="task-req-ds-supplied-h-01"></a>
- [x] Provide a [noiseless measured-H demonstration](../user/impairments/pilot-plc-constellation.md)
  with separate continuous/scattered-pilot, PLC-data and preamble plots using
  existing probes; verify modulation geometry and Y=HZ in Rust. This does not
  itself complete CH-EST-RX-01..06. The later shared collector/estimator is now
  implemented and validated separately in the linked receiver implementation record.

  Requirements: [REQ-DS-SUPPLIED-H-01](../requirements.md#ds-req-ds-supplied-h-01).


### Repository introduction

<a id="task-doc-brand-06"></a>
- [x] **DOC-BRAND-06** Move README command/import examples into a linked
  getting-started guide and present smaller downstream/upstream workspace images
  side by side, preserving honest release/development captions and source pixels.
  Requirements: [DOC-BRAND-06](../requirements.md#doc-brand-06).
  Architecture: [workspace guide](../architecture.md#updated-workspace-diagram-guide).
  Depends on: DOC-BRAND-05.
  Acceptance: visual/image-integrity review, unchanged screenshot hashes,
  resolved documentation links, preserved command/API examples and traceability.
  [Design and evidence](features/readme-workbench-diagram/design.md#doc-brand-06-compact-workspaces-and-quick-start).
  Implementation: [Overview](../../README.md), [guide index](../README.md) and [validation guide](../user/validation/README.md).
  Tests: [Documentation audit](../../tools/validation/feature_documentation.py) and [release checks](../../tools/packaging/test_packaging.py).
  Evidence: [Engineering guide verification](features/readme-workbench-diagram/design.md#engineering-reading-paths).
  The original acceptance stands. For the v1.0 guide revision, verify both
  signal paths, native and JSON inputs, example and API routes, scientific
  denominators, image hashes, rendering, packaging boundaries and historical
  recovery against the [engineering reading paths](features/readme-workbench-diagram/design.md#engineering-reading-paths).
  This documentation review does not close [consumer acceptance](#task-raven-rxmer-04).

<a id="task-doc-brand-05"></a>
- [x] **DOC-BRAND-05** Refresh the native README overview/analyzers, add
  RxMER Designer, center gallery titles and remove obsolete image assets.
  [Design](features/readme-workbench-diagram/design.md#doc-brand-05-refresh-the-native-screenshot-gallery).

  Requirements: [DOC-BRAND-05](../requirements.md#ds-doc-brand-05).


<a id="task-doc-brand-04"></a>
- [x] **DOC-BRAND-04** Link current SA, QAM, response/echo and RxMER
  screenshots from a compact README analyzer gallery.
  [Design](features/readme-workbench-diagram/design.md#doc-brand-04-analyzer-gallery).

  Requirements: [DOC-BRAND-04](../requirements.md#ds-doc-brand-04).


<a id="task-doc-brand-03"></a>
- [x] **DOC-BRAND-03** Add a documentation index and UI, Rust API and
  planned Python guide entry points.
  [Design](features/readme-workbench-diagram/design.md#doc-brand-03-documentation-entry-points).

  Requirements: [DOC-BRAND-03](../requirements.md#ds-doc-brand-03).


<a id="task-doc-brand-02"></a>
- [x] **DOC-BRAND-02** Shorten README, describe the CMTS downstream PHY
  simulation directly and link existing flow/status documentation.
  [Design](features/readme-workbench-diagram/design.md#doc-brand-02-concise-repository-introduction).

  Requirements: [DOC-BRAND-02](../requirements.md#ds-doc-brand-02).


### Documentation-only push tooling

<a id="task-doc-push-01"></a>
- [x] **DOC-PUSH-01** Automatically skip the local build/test gate only for
  documentation-only outgoing branch commits; retain full checks for mixed/code
  changes, initial pushes and releases. Inspect merge parents and rename paths.
  Evidence: [design and validation](features/docs-only-push/design.md).

  Requirements: [DOC-PUSH-01](../requirements.md#ds-doc-push-01).


### Security workflows

<a id="task-sec-01"></a>
- [x] **SEC-01** Prepare Rust CodeQL and RustSec dependency-audit workflows,
  weekly/manual triggers, release gates, report retention and README badges.

  Requirements: [SEC-01](../requirements.md#ds-sec-01).

<a id="task-req-ds-sec-hosted-01"></a>
- [x] Verify CodeQL analysis/upload and dependency checks in GitHub Actions
  after pushing; resolve findings without treating successful scans as proof
  that the engine has no vulnerabilities.
  Evidence: [design and validation](features/security-checks/design.md).

  Accepted for release commit `31a67e63` from the [v0.5.1 hosted results](features/security-checks/design.md#patch-051-hosted-acceptance).
  Requirements: [REQ-DS-SEC-HOSTED-01](../requirements.md#ds-req-ds-sec-hosted-01).


### Development build and test cache (proposed)

Plan: [BUILD-01–04 design](features/build-cache/design.md). No implementation yet.

<a id="task-build-01"></a>
- [ ] **BUILD-01** Define content fingerprints and an explainable task planner.

  Requirements: [BUILD-01](../requirements.md#ds-build-01).

<a id="task-build-02"></a>
- [ ] **BUILD-02** Reuse verified build artifacts and separate successful check records.

  Requirements: [BUILD-02](../requirements.md#ds-build-02).

<a id="task-build-03"></a>
- [ ] **BUILD-03** Map affected crate/subdirectory tests and conservative consumers.

  Requirements: [BUILD-03](../requirements.md#ds-build-03).

<a id="task-build-04"></a>
- [ ] **BUILD-04** Validate invalidation, concurrency and actual warm-run savings.

  Requirements: [BUILD-04](../requirements.md#ds-build-04).


Local development scope only; existing push/release and security gates stay intact.

### Development setup

<a id="task-dev-01"></a>
- [x] **DEV-01** Add explicit Ubuntu x64 development setup with safe check/dry-run,
  pinned local Rust/Qt and required package declarations. Host syntax/control-flow
  checks pass; clean-machine provisioning remains unverified.

  Requirements: [DEV-01](../requirements.md#ds-dev-01).
  Verify GitHub CLI authentication, vi commit editing, identity preservation for shared defaults, full Git settings after registration, repeat installation
  and read-only modes against the [checkout contract](../architecture.md#development-checkout-environment).

  Dependencies: none.
  Implementation: [Ubuntu installer](../../scripts/install-development.sh) and [developer instructions](setup.md#local-picker-testing).
  Tests: [setup package and safe-mode regression](../../tools/development/tests/test_setup.py) and [Git configuration and login](../../tools/development/tests/test_github_auth.sh).
  Acceptance: Install missing picker prerequisites on supported Ubuntu x64 hosts. Check and dry-run identify missing packages without starting Wine or installing software.
  Evidence: [package resolution and installer tests](features/development-setup/design.md#dev-01-local-picker-prerequisites) and [Git setup validation](features/development-setup/design.md#optional-git-configuration), plus [GitHub access](features/development-setup/design.md#github-access).

  VM launch correction: [display and standalone references](features/development-setup/design.md#dev-01-correction-vm-display-and-standalone-launch-references).

<a id="task-dev-02"></a>
- [x] **DEV-02** Fetch the PNM decoder by exact Git/version pins into ignored
  Cargo storage; preserve notices without vendoring viewer source.

  Requirements: [DEV-02](../requirements.md#ds-dev-02).

<a id="task-dev-03"></a>
- [ ] **DEV-03** Validate complete provisioning on pristine Ubuntu 22.04/24.04/26.04.

  Requirements: [DEV-03](../requirements.md#ds-dev-03).


See [setup](setup.md) and [design](features/development-setup/design.md).

## Parallel local validation

<a id="task-dev-05"></a>
- [x] **DEV-05** Schedule independent Rust tests across local CPUs with a pinned
  runner, complete test-phase coverage and measured full-suite results.
  [Design](features/parallel-local-tests/design.md).

  Requirements: [DEV-05](../requirements.md#ds-dev-05).
  Architecture: [development build scheduling](../architecture.md#lifecycle-validation-and-future-interfaces).
  Dependencies: none.
  Implementation: [build launcher](../../tools/development/build_cpu.py), [Cargo entry](../../scripts/cargo-local.sh), [Qt entry](../../scripts/qt-desktop.sh) and [wheel builder](../../tools/python/build_wheel.py).
  Tests: [build CPU tests](../../tools/development/tests/test_build_cpu.py) and [Qt launcher tests](../../tools/development/tests/test_qt_display.py).
  Acceptance: Verify one, odd and even CPU counts, smaller job settings, child affinity, Qt runtime separation and warning-free downstream feature builds.
  Evidence: [build CPU and feature validation](features/parallel-local-tests/design.md#build-cpu-budget).



## Workbench file filtering

<a id="task-ui-wb-open-01"></a>
- [x] **UI-WB-OPEN-01** Filter main Open / Ctrl+O to workbench JSON in the
  OS-native chooser, preserving folders and input-block selection behavior.
  [Design](features/qt-closed-loop/design.md#ui-wb-open-01-main-open-file-filter).

  Requirements: [UI-WB-OPEN-01](../requirements.md#ds-ui-wb-open-01).


## DPD visual inspection

<a id="task-ui-dpd-view-01"></a>
- [x] **UI-DPD-VIEW-01** Add a read-only profile plot from DPD using the shared
  RAVEN-derived chart; hide filenames and document viewing/zoom behavior.
  [Design](features/pnm-measurement-inputs/profile-view.md).

  Requirements: [UI-DPD-VIEW-01](../requirements.md#ds-ui-dpd-view-01).
  Dependencies: none.
  Implementation: [profile dialog](../../apps/qt/qml/downstream/configuration/profile_input/ProfilePlotDialog.qml).
  Tests: [desktop regression](../../apps/qt/tests/tst_workbench.qml).
  Acceptance: Preserve the read-only profile plot and its RAVEN attribution.
  Evidence: [attribution audit](features/security-checks/design.md#raven-contributor-attribution).


## Ubuntu 22.04 desktop delivery

<a id="task-ui-deb-01"></a>
- [x] **UI-DEB-01** Build the amd64 Qt DEB with private runtime, examples,
  notices and local package validation. [Design](features/ubuntu-desktop/design.md).

  Requirements: [UI-DEB-01](../requirements.md#ds-ui-deb-01).

<a id="task-ui-update-01"></a>
- [x] **UI-UPDATE-01** Add background stable-release notification, About retry
  and global startup preference. [Design](features/ubuntu-desktop/design.md).

  Requirements: [UI-UPDATE-01](../requirements.md#ds-ui-update-01).

<a id="task-ui-deb-02"></a>
- [ ] **UI-DEB-02** Retain successful hosted Ubuntu 22.04 build and disposable
  installed/reinstall/remove results; verify this VM's interactive installed UI.

  Requirements: [UI-DEB-02](../requirements.md#ds-ui-deb-02).

<a id="task-ui-deb-03"></a>
- [x] **UI-DEB-03** Fix first-run scratch storage and SDK bootstrap failures;
  verify packaging tests in a fresh tracked checkout. Hosted rerun pending.

  Requirements: [UI-DEB-03](../requirements.md#ds-ui-deb-03).

<a id="task-dev-04"></a>
- [x] **DEV-04** Add explicit local `--skip-test` with retained non-simulation
  checks and Git guards. [Design](features/ubuntu-desktop/local-validation.md).

  Requirements: [DEV-04](../requirements.md#ds-dev-04).

<a id="task-security-deps-02"></a>
- [x] **SECURITY-DEPS-02** Patch rand/cxx advisories and audit both graphs
  without suppression. [Design](features/ubuntu-desktop/design.md).

  Requirements: [SECURITY-DEPS-02](../requirements.md#ds-security-deps-02).

<a id="task-security-deps-03"></a>
- [x] **SECURITY-DEPS-03** Patch the Qt URL dependency and verify all audits.
  Requirements: [REQ-SEC-URL-01](../requirements.md#req-sec-url-01).
  Architecture/owners: [security validation](../architecture.md#security-validation).
  Depends on: SECURITY-DEPS-02.
  Acceptance: pin patched `url` 2.5.9; pass core/Qt/Python/decoder audits without
  suppressions and existing Qt URL tests, compilation and Clippy. Preserve MSRV,
  notices and scientific behavior. Hosted results remain separate from local tests.
  [Design and evidence](features/security-checks/design.md#security-deps-03-patched-url-dependency).
  Accepted on `v0.5.1`: all four hosted audits and native Qt consumers pass;
  [hosted evidence](features/security-checks/design.md#patch-051-hosted-acceptance).


<a id="task-ui-dpd-view-02"></a>
- [x] **UI-DPD-VIEW-02** Adapt the full RAVEN modulation view with
  profile overlays, dB/bit loading, carrier filters/lanes and gross Profile BW.
  [Design](features/pnm-measurement-inputs/profile-view.md#ui-dpd-view-02-full-raven-profile-inspection).

  Requirements: [UI-DPD-VIEW-02](../requirements.md#ds-ui-dpd-view-02).
  Dependencies: [initial chart](#task-ui-dpd-view-01).
  Implementation: [profile chart](../../apps/qt/qml/downstream/configuration/profile_input/ProfileChart.qml).
  Tests: [desktop regression](../../apps/qt/tests/tst_workbench.qml).
  Acceptance: Preserve profile overlays, filters, units and RAVEN attribution.
  Evidence: [attribution audit](features/security-checks/design.md#raven-contributor-attribution).


## Receiver profile performance

<a id="task-rx-perf-01"></a>
- [x] **RX-PERF-01** Run all accepted DPD profiles as independent sequential
  experiments with common settings/seeds, bounded result retention, lifecycle
  controls and WB-persisted run mode. Preserve profile-specific failures/results.

  Requirements: [RX-PERF-01](../requirements.md#ds-rx-perf-01).

<a id="task-fec-counts-01"></a>
- [x] **FEC-COUNTS-01** Add actual TotalCW, CCW, UFEC and clean-word accounting,
  including LDPC-only correction evidence and observation-window semantics.

  Requirements: [FEC-COUNTS-01](../requirements.md#ds-fec-counts-01).

<a id="task-ui-rx-perf-01"></a>
- [x] **UI-RX-PERF-01** Add Receiver Profile Performance: measured MER and ideal
  profile minimum MER overlay, profile selection and matching FEC counters.

  Requirements: [UI-RX-PERF-01](../requirements.md#ds-ui-rx-perf-01).

<a id="task-ui-rx-perf-02"></a>
- [x] **UI-RX-PERF-02** Shade the selected result’s first-to-last PLC region
  behind both curves, clipping to the viewport. All 81 adapter and 74 QML
  checks pass; native dark/light and zoom verified with real run results.

  Requirements: [UI-RX-PERF-02](../requirements.md#ds-ui-rx-perf-02).


[Design](features/profile-performance/design.md). Core, Qt and native VM
validation are complete; the user guide includes the current dark capture.

## Automatic Ubuntu desktop updates

<a id="task-ui-update-02"></a>
- [x] **UI-UPDATE-02** Right-aligned Update chip and automatic Ubuntu
  download/verify/polkit install/restart with WB recovery. Local adapter/QML,
  package identity and native recovery checks pass.
  [Design](features/automatic-updates/design.md).

  Requirements: [UI-UPDATE-02](../requirements.md#ds-ui-update-02).

<a id="task-ui-update-qa-01"></a>
- [ ] **UI-UPDATE-QA-01** Validate a real installed upgrade, authentication
  cancellation, APT failure and automatic restart on disposable Ubuntu 22.04.

  Requirements: [UI-UPDATE-QA-01](../requirements.md#ds-ui-update-qa-01).


## Main workbench configuration and shared CI

<a id="task-ui-wb-config-01"></a>
- [x] **UI-WB-CONFIG-01** Main Configure WB with Run/Profiles tabs, explicit
  New/Open activation, subset persistence/migration and Receiver-only controls.
  Adapter/QML checks and native visual/Save As/Open verification pass.

  Requirements: [UI-WB-CONFIG-01](../requirements.md#ds-ui-wb-config-01).

<a id="task-ui-wb-config-02"></a>
- [x] **UI-WB-CONFIG-02** Explain Noise Seed on label/value hover and editor
  focus, with accessible help, terminology and native guide screenshot.

  Requirements: [UI-WB-CONFIG-02](../requirements.md#ds-ui-wb-config-02).

<a id="task-ci-consolidate-01"></a>
- [x] **CI-CONSOLIDATE-01** Implement two entry points sharing all validation,
  parallel native tests and release-only packages; static validation passes.

  Requirements: [CI-CONSOLIDATE-01](../requirements.md#ds-ci-consolidate-01).

<a id="task-ci-desktop-apt-01"></a>
- [x] **CI-DESKTOP-APT-01** Implement strict refresh, bounded retry and CI mirror
  preference; fake-command retry tests and shell validation pass.

  Requirements: [CI-DESKTOP-APT-01](../requirements.md#ds-ci-desktop-apt-01).

<a id="task-ci-desktop-qa-01"></a>
- [x] **CI-DESKTOP-QA-01** Verify shared hosted validation, successful APT setup,
  release packaging/installed lifecycle and publication on a new authorized tag.

  Accepted for release commit `31a67e63` from the [v0.5.1 hosted results](features/security-checks/design.md#patch-051-hosted-acceptance).
  Requirements: [CI-DESKTOP-QA-01](../requirements.md#ds-ci-desktop-qa-01).

<a id="task-ci-source-01"></a>
- [x] **CI-SOURCE-01** Make the complete PNM source/test closure repository-owned.
  Requirements: [REQ-CI-PNM-01](../requirements.md#req-ci-pnm-01).
  Architecture/owners: [shared validation](../architecture.md#shared-master-and-release-validation-ci-consolidate-01).
  Depends on: CI-CONSOLIDATE-01, API-INSTALL-03.
  Acceptance: unchanged imported hashes/tests, local consumer paths and package
  notices; extracted clean-source builds with empty caches/Git transport disabled;
  focused tests and actual hosted clean installer/native wheel passes.
  [Design and evidence](features/security-checks/design.md#ci-source-01-repository-owned-pnm-source-closure).
  Accepted on `v0.5.1`: extracted-source checks, original decoder tests,
  all four hosted installers, both native wheels and publication pass;
  [hosted evidence](features/security-checks/design.md#patch-051-hosted-acceptance).
  Implementation: [source inventory](../../third-party/raven/pnm/provenance.json).
  Tests: [source integrity](../../tools/development/tests/test_repository_sources.py), [package notices](../../tools/packaging/test_notices.py).
  Evidence: [vendored source layout](features/security-checks/design.md#vendored-source-layout), [MERLIN upstream contributor attribution](features/security-checks/design.md#merlin-upstream-contributor-attribution), [RAVEN attribution and distributed hashes](features/security-checks/design.md#raven-contributor-attribution).


<a id="task-ci-vendor-01"></a>
- [x] **CI-VENDOR-01** Group vendored source by upstream project and component.
  Requirements: [REQ-CI-VENDOR-01](../requirements.md#req-ci-vendor-01), [REQ-CI-PNM-01](../requirements.md#req-ci-pnm-01).
  Dependencies: [CI-SOURCE-01](#task-ci-source-01).
  Architecture: [vendored source](../architecture.md#vendored-source-by-upstream-project).
  Implementation: [source index](../../third-party/README.md), [source verifier](../../tools/development/check_sources.py), [package notices](../../tools/packaging/notices.py).
  Tests: [source identity and paths](../../tools/development/tests/test_repository_sources.py), [packaged notices](../../tools/packaging/test_notices.py).
  Acceptance: every pinned source digest verifies, both PHYs compile, the standalone decoder passes its tests, all consuming distributions package its notices, the locked dependency audits pass and the canonical references resolve.
  Evidence: [source layout validation](features/security-checks/design.md#vendored-source-layout).

[Design](features/workbench-configuration/design.md).

<a id="task-ci-notice-01"></a>
- [x] **CI-NOTICE-01** Maintain a consolidated license inventory and distribution notices.
  Requirements: [REQ-CI-NOTICE-01](../requirements.md#req-ci-notice-01).
  Architecture: [consolidated third-party notices](../architecture.md#consolidated-third-party-notices).
  Dependencies: [CI-VENDOR-01](#task-ci-vendor-01).
  Implementation: [Cargo collector](../../tools/packaging/notices.py), [Qt collector](../../tools/packaging/qt_notices.py) and [distribution inventory](features/security-checks/design.md#distribution-notice-inventory).
  Tests: [collector checks](../../tools/packaging/test_notices.py), [inventory verification](../../tools/packaging/test_license_inventory.py) and [MSI authoring](../../tools/packaging/test_windows_desktop.py).
  Acceptance: verify all locks and retained notices, deterministic regeneration, rejection of altered sources and package scope, staged contents, README links and focused QA.
  Evidence: [distribution notice validation](features/security-checks/design.md#distribution-notice-inventory).

<a id="task-ui-dialog-actions-01"></a>
- [x] **UI-DIALOG-ACTIONS-01** Share lower-right Apply then Cancel actions
  across all nine draft editors; simplify labels and preserve cancellation.
  [Design](features/workbench-configuration/design.md#ui-dialog-actions-01-consistent-editor-actions).

  Requirements: [UI-DIALOG-ACTIONS-01](../requirements.md#ds-ui-dialog-actions-01).


<a id="task-ui-fec-02"></a>
- [x] **UI-FEC-02** Implement the approved FEC overview, actual iteration bars,
  per-profile selection and separate control/codeword tabs. Adapter/QML checks
  and native simulation/visual checks pass; compiled Qt executable is ready.
  [Design](features/fec-monitor/design.md).

  Requirements: [UI-FEC-02](../requirements.md#ds-ui-fec-02).


<a id="task-ui-run-time-01"></a>
- [x] **UI-RUN-TIME-01** Show live/final wall elapsed time, per-profile timing,
  actual phase and recovery progress. Clock/lifecycle, adapter and QML checks
  pass; native bounded Profile3 timing/CPU sample and screenshots verified.
  [Design](features/run-elapsed-time/design.md).

  Requirements: [UI-RUN-TIME-01](../requirements.md#ds-ui-run-time-01).


<a id="task-ui-terms-02"></a>
- [x] **UI-TERMS-02** Define interleaver depth/drain in the About-linked guide
  and require technical UI definitions through the UI-design skill.
  [Design](features/run-elapsed-time/design.md#ui-terms-02-processing-terminology).

  Requirements: [UI-TERMS-02](../requirements.md#ds-ui-terms-02).


<a id="task-qam-perf-01"></a>
- [x] **QAM-PERF-01** Replace high-order exhaustive soft demapping with verified
  axis lookups and exact cross-QAM search; preserve labels and numerical results.
  Core/analysis and Qt checks pass; kernel benchmark and native Profile3 run
  measured. Compiled Qt executable is ready.
  [Design](features/qam-demapper-performance/design.md).

  Requirements: [QAM-PERF-01](../requirements.md#ds-qam-perf-01).


<a id="task-ui-wb-controls-01"></a>
- [x] **UI-WB-CONTROLS-01** Rounded main WB actions and idle Configure
  entry chooser: Create New/Open Existing continue only after activation; native
  cancellation/failure preserves state.
  [Design](features/workbench-configuration/design.md#ui-wb-controls-01-workbench-actions-and-entry-flow).

  Requirements: [UI-WB-CONTROLS-01](../requirements.md#ds-ui-wb-controls-01).


## Shared action buttons

<a id="task-ui-buttons-01"></a>
- [x] **UI-BUTTONS-01** Apply the approved shared rounded action style across
  all frames, including standard dialog and Apply/Cancel buttons. Preserve
  roles, keyboard behavior, themes and specialized diagram controls; require
  the component through the UI skill.
  [Design](features/workbench-configuration/design.md#ui-buttons-01-shared-action-buttons-across-the-desktop).

  Requirements: [UI-BUTTONS-01](../requirements.md#ds-ui-buttons-01).


<a id="task-ui-qam-dots-01"></a>
- [x] **UI-QAM-DOTS-01** Circular received-I/Q markers and channel-output
  display-limit note; preserve TX role shapes and actual sample coordinates.
  [Design](features/qam-markers/design.md#ui-qam-dots-01-received-iq-marker-shape).

  Requirements: [UI-QAM-DOTS-01](../requirements.md#ds-ui-qam-dots-01).


<a id="task-ui-help-01"></a>
- [x] **UI-HELP-01** Stable playback diagnostic, computed timing advice,
  hover/focus help and bundled offline FAQ. Unknown messages remain intact.
  [Design](features/contextual-help/design.md).

  Requirements: [UI-HELP-01](../requirements.md#ds-ui-help-01).

<a id="task-ui-sa-details-01"></a>
- [x] **UI-SA-DETAILS-01** Move acquisition metadata below spectrum axes
  with a Details checkbox; preserve chart data, warnings and power.
  [Design](features/contextual-help/design.md#ui-sa-details-01-spectrum-acquisition-readout).

  Requirements: [UI-SA-DETAILS-01](../requirements.md#ds-ui-sa-details-01).


<a id="task-release-msg-01"></a>
- [x] **RELEASE-MSG-01** Generate and verify the tagged release subject, detail
  and local test-mode line.
  Requirements: [RELEASE-MSG-01](../requirements.md#ds-release-msg-01) · [Architecture](../architecture.md#tagged-release-commit-identity).
  Dependencies: [RELEASE-RESUME-01](#task-release-resume-01).
  Implementation: [Release helper](../../tools/git/push-release.py).
  Tests: [Disposable Git release tests](../../tools/git/tests/test_release.py).
  Acceptance: Verify the tagged commit message for each local validation mode
  and detect interrupted releases with either the current or historical subject.
  Evidence: [Tagged release message tests](features/release-resume/design.md#tagged-release-message-tests).

<a id="task-release-resume-01"></a>
- [x] **RELEASE-RESUME-01** Explicit version-only interrupted-bump recovery
  with unchanged index, exact candidate validation and no second bump.
  [Design](features/release-resume/design.md).

  Requirements: [RELEASE-RESUME-01](../requirements.md#ds-release-resume-01).


<a id="task-release-resume-02"></a>
- [x] **RELEASE-RESUME-02** Print the exact recovery command for recognized
  pending candidates; retain original errors and show inspection for other work.
  [Design](features/release-resume/design.md#release-resume-02-actionable-failure-output).

  Requirements: [RELEASE-RESUME-02](../requirements.md#ds-release-resume-02).

<a id="task-dev-test-quick-01"></a>
- [x] **DEV-TEST-QUICK-01** Explicit local subset with reviewed sweep omissions,
  representative recovery cases, full default and unchanged hosted coverage.
  Verified 471 tests in 132.02 seconds; 21 named sweep cases omitted.
  [Design](features/quick-local-tests/design.md).

  Requirements: [DEV-TEST-QUICK-01](../requirements.md#ds-dev-test-quick-01).


<a id="task-release-asset-01"></a>
- [x] **RELEASE-ASSET-01** Shared canonical names, unchanged package IDs,
  legacy desktop updater compatibility and generic local APT instructions.
  Verified 14 packaging, 45 adapter and 46 QML tests; native Qt build passes.
  [Design](features/release-asset-names/design.md).

  Requirements: [RELEASE-ASSET-01](../requirements.md#ds-release-asset-01).
  Revision: 2026-12-19. [Release asset identity](../architecture.md#release-asset-identity) applies after native checks and collection.
  Dependencies: [API-WHEEL-01](#task-api-wheel-01).
  Implementation: [Generator](../../tools/packaging/release_notes.py), [template](../user/install/release-notes.md), [Release workflow](../../.github/workflows/release.yml) and [README](../../README.md#get-started).
  Tests: [Packaging](../../tools/packaging/test_packaging.py).
  Acceptance: Verify deterministic measured downloads, tagged installation and API examples, license links and rejection of missing or corrupted assets.
  Evidence: [Distribution selection](features/release-asset-names/design.md#distribution-selection).


<a id="task-ui-about-01"></a>
- [x] **UI-ABOUT-01** Simplify About, move manual updates into it, add report
  action and remove dropdown ellipses. Verified 45 adapter and 47 QML tests,
  native build and actual dark/light captures; manual update routing passes.
  [Design](features/about-menu/design.md).

  Requirements: [UI-ABOUT-01](../requirements.md#ds-ui-about-01).


## Responsive Open and RxMER selection

<a id="task-ui-wb-open-02"></a>
- [x] **UI-WB-OPEN-02** Background native Open/recovery, prepared-model adoption,
  loading stage/elapsed/Cancel, no repeated GUI imports; worker failure,
  cancellation and native responsiveness verified.
  [Design](features/responsive-workbench-open/design.md).

  Requirements: [UI-WB-OPEN-02](../requirements.md#ds-ui-wb-open-02).

<a id="task-ui-rxmer-select-01"></a>
- [x] **UI-RXMER-SELECT-01** Retain loaded originals and persist selected capture
  identities; Single Shot/Replay controls and CWB-derived capacity. Verify
  selection, legacy restore, strict boundaries and native layout.
  [Design](features/rxmer-selection/design.md).

  Requirements: [UI-RXMER-SELECT-01](../requirements.md#ds-ui-rxmer-select-01).

<a id="task-ui-rxmer-anim-01"></a>
- [x] **UI-RXMER-ANIM-01** RAVEN-style selected-capture animation,
  Play/Pause/step/slider/speed, bounded original viewports and lifecycle cleanup.
  [Design](features/rxmer-selection/design.md#ui-rxmer-anim-01--animated-capture-preview).

  Requirements: [UI-RXMER-ANIM-01](../requirements.md#ds-ui-rxmer-anim-01).
  Dependencies: [capture selection](#task-ui-rxmer-select-01).
  Implementation: [measurement dialog](../../apps/qt/qml/downstream/measurements/MeasurementInputDialog.qml).
  Tests: [desktop regression](../../apps/qt/tests/tst_workbench.qml).
  Acceptance: Preserve capture playback, cleanup and RAVEN attribution.
  Evidence: [attribution audit](features/security-checks/design.md#raven-contributor-attribution).


<a id="task-ui-tx-graph-01"></a>
- [x] **UI-TX-GRAPH-01** Graphical transmitter test-point cards and full stage
  graphs, optional exact Details, role legends and shared SA navigation.
  Verified bounded real graphs, missing history and native dark/light layouts;
  54 Rust adapter tests and 53 QML checks pass.
  [Design](features/transmitter-graphs/design.md).

  Requirements: [UI-TX-GRAPH-01](../requirements.md#ds-ui-tx-graph-01).


<a id="task-ui-wb-open-03"></a>
- [x] **UI-WB-OPEN-03** Show an animated loading activity bar and distinguish
  Time since Open from file progress and simulation time; retain current phase
  and cancellation. QML behavior, native rendering and build verified.
  [Design](features/responsive-workbench-open/design.md#ui-wb-open-03--clear-loading-activity).

  Requirements: [UI-WB-OPEN-03](../requirements.md#ds-ui-wb-open-03).


<a id="task-ui-ch-icon-01"></a>
- [x] **UI-CH-ICON-01** Shared graphical Spectrum Analyzer / QAM Analyzer choices
  for every channel input, output and amplifier TapPoint. Use matching graph
  cards with titles above and no TX Output caption. Verify equal icons,
  keyboard routing and native rendering; 53 QML checks pass.
  [Design](features/channel-workbench/design.md#ui-ch-icon-01--graphical-instrument-choices).

  Requirements: [UI-CH-ICON-01](../requirements.md#ds-ui-ch-icon-01).

<a id="task-ui-fec-table-01"></a>
- [x] **UI-FEC-TABLE-01** Compact Channel / Metric / Value grid for whole-run
  control statistics, with aligned values and bounded width.
  [Design](features/fec-monitor/design.md#ui-fec-table-01--compact-control-statistics).

  Requirements: [UI-FEC-TABLE-01](../requirements.md#ds-ui-fec-table-01).


<a id="task-ui-wb-open-04"></a>
- [x] **UI-WB-OPEN-04** Hide loading timing except --debug-ui; support startup
  workbench paths and redirected stdin through bounded background validation.
  Maintain debug-control documentation and lifecycle logging. Normal/debug
  rendering, startup, Save destinations, errors and cancellation verified;
  58 Rust tests, 53 QML checks and native Ubuntu launches pass.
  [Design](features/responsive-workbench-open/design.md#ui-wb-open-04--quiet-loading-and-command-line-workbenches).

  Requirements: [UI-WB-OPEN-04](../requirements.md#ds-ui-wb-open-04).


<a id="task-ui-sa-timing-02"></a>
- [x] **UI-SA-TIMING-02** Expand the compact timing plot into a resizable full
  two-symbol and overlap view. Distinguish overlap from usable guard and label
  CP end / FFT start. Use actual core window weights, stable time axes,
  explicit result/current-configuration source and accepted-setting refresh.
  Verified both FFTs, all CP/RP pairs, keyboard/resize and native dark/light UI;
  61 Rust tests, 54 QML checks, Clippy and native build pass.
  [Design](features/symbol-timing-popup/design.md).

  Requirements: [UI-SA-TIMING-02](../requirements.md#ds-ui-sa-timing-02).


<a id="task-ui-qam-mer-01"></a>
- [x] **UI-QAM-MER-01** Reuse RAVEN's MER in a typed core calculator,
  show separate raw/equalized estimates over every selected retained cell,
  and reduce channel/receiver QAM marker size. Numeric/reference tests, 62
  adapter tests, 54 QML checks, core/Qt Clippy and the native build pass.
  Actual Ubuntu dark/light views verify both reference planes.
  [Design](features/qam-mer/design.md).

  Requirements: [UI-QAM-MER-01](../requirements.md#ds-ui-qam-mer-01).
  Dependencies: [shared QAM instrument](#task-ui-instr-01).
  Implementation: [MER calculator](../../crates/ofdm/src/signal_processing/modulation/mer.rs).
  Tests: [reference vectors](../../crates/ofdm/tests/constellation_mer.rs).
  Acceptance: Preserve raw and equalized metrics and RAVEN attribution.
  Evidence: [attribution audit](features/security-checks/design.md#raven-contributor-attribution).


<a id="task-ui-input-restore-01"></a>
- [x] **UI-INPUT-RESTORE-01** Replace demo actions with Restore Workbench in
  DPD, Channel Estimate and RxMER; restore accepted data/options without Apply.
  Remove production demo invokables; verify drafts, empty states and WB reload.
  Qt Clippy, 62 Rust tests, 55 QML checks and native build pass; actual Ubuntu
  dark/light views verify restoration from an opened WB.
  [Design](features/restore-workbench-inputs/design.md).

  Requirements: [UI-INPUT-RESTORE-01](../requirements.md#ds-ui-input-restore-01).


<a id="task-ui-qam-runs-02"></a>
- [x] **UI-QAM-RUNS-02** Add captured Run Profile selection and bounded QAM
  history, keeping wire IDs distinct. Show matched TX-reference MER alongside
  nearest-point estimates; verify channel193 impairment, transport invariance,
  archive identity/bounds, missing states, filters and native dark/light views.
  14 scoped core cases, 65 adapter tests and 55 QML checks pass, with core/Qt
  Clippy, no-default-feature MER tests and the latest native build.
  [Design](features/qam-run-results/design.md).

  Requirements: [UI-QAM-RUNS-02](../requirements.md#ds-ui-qam-runs-02).


## RxMER Designer

<a id="task-rxmer-design-01"></a>
- [x] **RXMER-DESIGN-01** Bounded Rust recipe, immutable designed envelopes,
  profile-derived flat sequences, per-effect capture scopes, before/after preview,
  cancellable batch staging, WB roundtrip and continuous first-to-last PLC region
  in main RxMER and Designer charts. Full local Rust, 73 adapter and 63 QML
  checks pass, with core/Qt Clippy, the latest build and native dark/light
  inspection. Three native profiles compare 4,710,792 bits with zero errors.
  [Design](features/rxmer-designer/design.md) ·
  [Guide](../user/measurement-inputs/rxmer-designer.md).

  Requirements: [RXMER-DESIGN-01](../requirements.md#ds-rxmer-design-01).


<a id="task-rxmer-design-02"></a>
- [x] **RXMER-DESIGN-02** Connect Designer wheel/drag/keyboard zoom and Full
  Span, add Zoom to PLC and first/last frequency context in both RxMER views,
  and strengthen the true-width PLC shading. Qt Clippy, 74 adapter tests,
  64 QML checks and the latest native build pass; native zoom, capture
  changes and Home reset verified.
  [Design](features/rxmer-designer/design.md#rxmer-design-02-zoom-and-visible-plc-context).

  Requirements: [RXMER-DESIGN-02](../requirements.md#ds-rxmer-design-02).


<a id="task-rxmer-design-03"></a>
- [x] **RXMER-DESIGN-03** Add 1 dB tilt up/down buttons while retaining the
  editable field and fractional values. Verify keyboard steps, invalid drafts
  and existing limits; 65 QML checks and the native Qt build pass.
  [Design](features/rxmer-designer/design.md#rxmer-design-03-one-db-tilt-controls).

  Requirements: [RXMER-DESIGN-03](../requirements.md#ds-rxmer-design-03).


<a id="task-rxmer-design-04"></a>
- [x] **RXMER-DESIGN-04** Order tilt buttons low to high: decrease, then
  increase. Existing Designer QML checks and native build pass.
  [Design](features/rxmer-designer/design.md#rxmer-design-04-low-to-high-button-order).

  Requirements: [RXMER-DESIGN-04](../requirements.md#ds-rxmer-design-04).


<a id="task-rxmer-design-05"></a>
- [x] **RXMER-DESIGN-05** Add an explicit Flip button to reverse signed
  tilt while keeping magnitude, scope and zoom. Verify both directions,
  keyboard activation, fractional values, zero and invalid drafts;
  66 QML checks and the rebuilt native Qt application pass.
  [Design](features/rxmer-designer/design.md#rxmer-design-05-reverse-tilt-direction).

  Requirements: [RXMER-DESIGN-05](../requirements.md#ds-rxmer-design-05).


<a id="task-rxmer-design-06"></a>
- [x] **RXMER-DESIGN-06** Disable the tilt value, step/Flip actions and
  capture scope while RxMER tilt is unchecked; preserve drafts and keep
  other effects independent. All 67 QML checks and the native build pass.
  [Design](features/rxmer-designer/design.md#rxmer-design-06-disable-inactive-tilt-controls).

  Requirements: [RXMER-DESIGN-06](../requirements.md#ds-rxmer-design-06).


<a id="task-rxmer-design-07"></a>
- [x] **RXMER-DESIGN-07** Replace the tilt label and Flip action with a
  Low → High / Low ← High direction button before the signed dB field.
  Keep reversal, step controls and disabled guards; all 67 QML checks and
  the native build pass. Native direction changes verified.
  [Design](features/rxmer-designer/design.md#rxmer-design-07-direction-button-replaces-tilt-label).

  Requirements: [RXMER-DESIGN-07](../requirements.md#ds-rxmer-design-07).


<a id="task-rxmer-design-08"></a>
- [x] **RXMER-DESIGN-08** Stack small increase/decrease triangles beside
  the tilt field using the shared action style. Preserve input/shortcuts,
  bounds and disabled guards. All 80 adapter and 72 QML checks pass, with
  native dark/light verification and refreshed guide screenshots.
  [Design](features/rxmer-designer/design.md#rxmer-design-08-compact-stacked-tilt-arrows).

  Requirements: [RXMER-DESIGN-08](../requirements.md#ds-rxmer-design-08).


<a id="task-rxmer-design-09"></a>
- [x] **RXMER-DESIGN-09** Add shared stacked arrows for ripple depth
  (1 dB) and crest spacing (1 MHz), preserving fractional editing, keyboard,
  bounds and zoom. All 80 adapter and 74 QML checks pass; native dark/light
  verified and guide screenshots refreshed.
  [Design](features/rxmer-designer/design.md#rxmer-design-09-ripple-depth-and-spacing-steppers).

  Requirements: [RXMER-DESIGN-09](../requirements.md#ds-rxmer-design-09).


<a id="task-rxmer-design-10"></a>
- [x] **RXMER-DESIGN-10** Add stacked arrows to notch center, width,
  depth and edge, guarding capture-band and edge/width limits. Preserve
  editable values, keyboard and capture scope; same validation as above.
  [Design](features/rxmer-designer/design.md#rxmer-design-10-notch-field-steppers).

  Requirements: [RXMER-DESIGN-10](../requirements.md#ds-rxmer-design-10).


<a id="task-rxmer-design-11"></a>
- [x] **RXMER-DESIGN-11** Save PNM 1.0 binary or full-precision JSON with
  crate-owned encoding, independent Designer/Rust guards, explicit binary range
  conversion, metadata/provenance and bounded single/collection saves. Native
  format popup/pickers, Python adapters and no-overwrite publication are covered
  by 547 Rust, 82 Qt adapter and 76 QML checks; native dark/light and installed
  viewer decoding pass. Windows runtime remains unverified.
  [Plan](features/rxmer-designer/pnm-export-plan.md).

  Requirements: [RXMER-DESIGN-11](../requirements.md#ds-rxmer-design-11).


### Desktop build defaults

<a id="task-ui-build-release-01"></a>
- [x] **UI-BUILD-RELEASE-01** Default local build/run to optimized release,
  preserve explicit debug actions and opt-in diagnostics. Shell/routing checks
  and native release startup pass. Multi-RxMER UI completes three profiles in
  00:00:07; keep checks in the development profile. Windows is unverified.
  [Design](features/build-cache/design.md#ui-build-release-01-optimized-normal-desktop-launches).

  Dependencies: none.
  Implementation: [Qt build script](../../apps/qt/build.rs) and [downstream pilot layout](../../crates/ofdm/src/transmission/layout/physical.rs).
  Tests: [desktop launcher](../../scripts/qt-desktop.sh) and [CMTS planning tests](../../crates/pnm-input/tests/cmts_wizard.rs).
  Acceptance: Build and launch the optimized Linux desktop without linker warnings and check the downstream feature variants with warnings denied.
  Evidence: [Linux linker and feature checks](features/build-cache/design.md#linux-desktop-linker-and-feature-checks).
  Requirements: [UI-BUILD-RELEASE-01](../requirements.md#ds-ui-build-release-01).


### Windows desktop UI delivery

<a id="task-ui-msi-01"></a>
- [x] **UI-MSI-01** Implement Windows x64 desktop-only MSI staging and CI,
  conditional native adapter/pickers, embedded icon, WiX artwork, Start menu
  and unchecked optional desktop shortcut. Share public examples/notices;
  preserve Ubuntu/security gates and exclude Windows CLI/macOS artifacts.
  [Design](features/windows-desktop/design.md) ·
  [Local validation](features/windows-desktop/validation.md).

  Requirements: [UI-MSI-01](../requirements.md#ds-ui-msi-01).

<a id="task-ui-msi-02"></a>
- [x] **UI-MSI-02** Run native Windows build/MSI/lifecycle jobs and retain
  installer-byte reports/logs. v0.2.7 passes adapter/QML/build/MSI/default
  install/icon/runtime/repair/shortcut/uninstall and complete publication.
  [Hosted evidence](features/windows-desktop/validation.md#ui-msi-02-successful-native-release-validation).

  Requirements: [UI-MSI-02](../requirements.md#ds-ui-msi-02).
  Revision: 2026-12-03. Exercise the shipped directional and combined manifest entries in the Windows smoke-test fixture.
  Dependencies: [UI-MSI-01](#task-ui-msi-01).
  Implementation: [Windows staging and native smoke](../../tools/packaging/windows_desktop.py).
  Tests: [Windows packaging tests](../../tools/packaging/test_windows_desktop.py).
  Acceptance: The packaged checker opens every directional and combined manifest entry using the bundled runtime. The native job validates installation, launch, repair and removal.
  Evidence: [Combined project packaging preflight](features/windows-desktop/validation.md#combined-project-packaging-preflight).

<a id="task-ui-msi-10"></a>
- [ ] **UI-MSI-10** Independently retry Windows installer validation.
  Requirements: [UI-MSI-10](../requirements.md#ds-ui-msi-10).
  Architecture: [Windows desktop delivery](../architecture.md#ui-msi-01-windows-desktop-delivery).
  Dependencies: [UI-MSI-02](#task-ui-msi-02).
  Implementation: [Master workflow](../../.github/workflows/ci.yml) and [release collector](../../tools/packaging/collect_release.py).
  Tests: [Installed lifecycle](../../scripts/windows/test-installed.ps1) and [Windows packaging tests](../../tools/packaging/test_windows_desktop.py).
  Acceptance: Native installer validation consumes the producer's verified MSI for a tag or explicit review. A retry reuses the package with no recompile. All checks still gate publication.
  Evidence: [Local checks and pending hosted acceptance](features/windows-desktop/validation.md#retrying-windows-installer-validation).

<a id="task-ui-msi-11"></a>
- [x] **UI-MSI-11** Start Windows Qt validation alongside preflight and reuse compatible build dependencies.
  Requirements: [UI-MSI-11](../requirements.md#ds-ui-msi-11).
  Architecture: [Windows desktop delivery](../architecture.md#ui-msi-01-windows-desktop-delivery).
  Dependencies: [Native Windows validation](#task-ui-msi-02).
  Implementation: [Shared CI workflow](../../.github/workflows/ci.yml).
  Tests: [Windows workflow contracts](../../tools/packaging/test_windows_desktop.py).
  Acceptance: Verify independent scheduling, a cold and a warm Windows build with all checks, and the unchanged installer and publication dependencies. Record cache hits and actual hosted timings.
  Evidence: [Windows validation scheduling and caches](features/windows-desktop/validation.md#windows-validation-scheduling-and-caches).

<a id="task-ui-msi-09"></a>
- [ ] **UI-MSI-09** Interactively verify icons, wizard, native pickers and
  normal security prompts on Windows 11; verify upgrade/downgrade with user
  data preservation. CI repair does not establish these interactive outcomes.
  [Scope](features/windows-desktop/validation.md#ui-msi-09-remaining-interactive-and-upgrade-review).

  Requirements: [UI-MSI-09](../requirements.md#ds-ui-msi-09).


<a id="task-ui-msi-03"></a>
- [x] **UI-MSI-03** Normalize bundled FAQ line endings and verify all catalog
  sections under LF/CRLF after the first hosted Windows adapter failure.
  All six focused FAQ tests pass; native MSI/lifecycle passes in v0.2.7.
  [Design](features/windows-desktop/design.md#ui-msi-03-portable-offline-faq-lookup).

  Requirements: [UI-MSI-03](../requirements.md#ds-ui-msi-03).


<a id="task-ui-msi-04"></a>
- [x] **UI-MSI-04** Retain Windows QML text/JUnit/startup logs and exact exit
  status after run 43370737351 passes adapter tests but fails silently in QML.
  Verify file loggers with one local QML test; native cause remains pending.
  [Design](features/windows-desktop/design.md#ui-msi-04-retain-windows-qml-runner-diagnostics).

  Requirements: [UI-MSI-04](../requirements.md#ds-ui-msi-04).
  Dependencies: [UI-MSI-01](#task-ui-msi-01).
  Architecture: [Windows desktop delivery](../architecture.md#ui-msi-01-windows-desktop-delivery).
  Implementation: [Windows Qt runner](../../scripts/windows/qt-desktop.ps1).
  Tests: [font discovery](../../apps/qt/tests/tst_workbench.qml), [notch geometry](../../apps/qt/tests/tst_rxmer_designer.qml), [spectrum labels](../../apps/qt/tests/tst_spectrum_plot.qml) and [capture footer](../../apps/qt/tests/upstream/tst_upstream_captures.qml).
  Acceptance: Discover an installed font in the test process, retain failure diagnostics and exercise the original layout assertions.
  Evidence: [offscreen font discovery](features/windows-desktop/validation.md#offscreen-font-discovery) and [Windows build and QML diagnostics](features/windows-desktop/validation.md#windows-build-and-qml-diagnostics).


<a id="task-ui-msi-05"></a>
- [x] **UI-MSI-05** Fit About actions to text/padding with equal widths and
  responsive stacking; save QML screenshots relative to prepared output folders.
  Both focused layout/render checks pass, including larger fonts and themes.
  Hosted native MSI/lifecycle passes in v0.2.7; UI-MSI-09 remains open.
  [Design](features/windows-desktop/design.md#ui-msi-05-portable-about-layout-and-screenshot-output).

  Requirements: [UI-MSI-05](../requirements.md#ds-ui-msi-05).


<a id="task-ui-msi-06"></a>
- [x] **UI-MSI-06** Preserve reviewed license resource bytes under Windows
  autocrlf checkout and report failing file/expected/actual hashes. Verify
  collection and rejection of altered licenses with isolated Git checkouts.
  Hosted native MSI/lifecycle passes in v0.2.7; UI-MSI-09 remains open.
  [Design](features/windows-desktop/design.md#ui-msi-06-preserve-reviewed-notice-bytes-on-checkout).

  Requirements: [UI-MSI-06](../requirements.md#ds-ui-msi-06).


<a id="task-ui-msi-07"></a>
- [x] **UI-MSI-07** Use a filename-extension-bearing MSI icon identifier
  consistently for Installed apps and shortcuts. Preserve installed checks and
  record missing registry fields clearly; five focused packaging tests pass.
  Native lifecycle acceptance passes in v0.2.7 under UI-MSI-02.
  [Design](features/windows-desktop/design.md#ui-msi-07-cache-a-valid-installed-apps-icon).

  Requirements: [UI-MSI-07](../requirements.md#ds-ui-msi-07).


<a id="task-ui-msi-08"></a>
- [x] **UI-MSI-08** Verify the registered MSI ProductIcon through Windows
  Installer metadata and compare cached icon bytes with the branded source.
  Installed icon/hash and complete lifecycle checks pass in v0.2.7.
  [Design](features/windows-desktop/design.md#ui-msi-08-verify-the-registered-msi-product-icon).

  Requirements: [UI-MSI-08](../requirements.md#ds-ui-msi-08).


### Example organization

<a id="task-examples-01"></a>
- [x] **EXAMPLES-01** Move standalone JSON requests/payload to `examples/cli/`,
  add file purposes/use cases/commands and an example-folder index, update
  consumers and exclude CLI requests from desktop payloads. Keep measurement
  data and workbenches separate; preserve all moved bytes.
  [Design](features/example-layout/design.md).

  Revision: 2026-12-03. Extend the existing layout to shared measurement families and their standalone channel requests. Preserve the historical acceptance above.
  Architecture: [example ownership](../architecture.md#examples-01-separate-cli-example-requests). Dependencies: none.
  Implementation: [measurement index](../../examples/measurements/README.md), [CLI index](../../examples/cli/README.md), [desktop staging](../../tools/packaging/desktop_payload.py).
  Tests: [CLI import and channel](../../crates/cli/tests/pnm_import.rs), [desktop staging](../../tools/packaging/test_desktop.py), [CLI packaging](../../tools/packaging/test_packaging.py).
  Acceptance: Verify original bytes and hashes, current consumer paths, saved projects, both package inventories and documentation links.
  Evidence: [original layout validation](features/example-layout/validation.md), [measurement collection migration](features/example-layout/validation.md#measurement-collections).

  Requirements: [EXAMPLES-01](../requirements.md#ds-examples-01).


### Command timing

<a id="task-tool-time-01"></a>
- [x] **TOOL-TIME-01** Report total elapsed hours/minutes/seconds and original
  exit status for local unit tests and branch/release push commands. Include
  compilation and delegated patch releases; retain existing validation guards.
  Verify success, failure, elapsed waits and release dry-runs with isolated tests.
  [Design](features/command-timing/design.md).

  Requirements: [TOOL-TIME-01](../requirements.md#ds-tool-time-01).


### Windows control readability and spectrum PLC annotation

<a id="task-ui-win-theme-01"></a>
- [x] **UI-WIN-THEME-01** Select Fusion through Qt's startup API; retain
  readable analyzer dropdown/spin text in both themes. Packaged smoke clears
  inherited style hints and verifies selection. Native Windows review pending.
  [Design](features/windows-desktop/design.md#ui-win-theme-01-select-palette-aware-controls-through-qt).

  Requirements: [UI-WIN-THEME-01](../requirements.md#ds-ui-win-theme-01).

<a id="task-sa-plc-01"></a>
- [x] **SA-PLC-01** Shade the first–last PLC carrier region from the frozen
  waveform layout across shared TX/channel/RX PSD views, clipped to zoom.
  Dependencies: [UI-SA-06](#task-ui-sa-06).
  Architecture: [shared Spectrum Analyzer](../architecture.md#shared-spectrum-analyzer-sa-and-transmitter-readiness).
  Implementation: [PLC band projection](../../apps/qt/src/downstream/instruments/spectrum/plc.rs), [raw FFT viewport](../../apps/qt/src/shared/presentation/frequency_power.rs).
  Tests: [retained receiver observations](../../apps/qt/src/downstream/simulation/closed_loop/tests.rs), [rendered band](../../apps/qt/tests/tst_control_palette.qml).
  Acceptance: The raw RX FFT band follows the original physical bins through zoom and pan, including singleton and disjoint views. Verify the band in dark and light themes.
  Evidence: [RX FFT Bin Power PLC band](features/transmitter-spectrum/validation.md#rx-fft-bin-power-plc-band).
  [Design](features/transmitter-spectrum/design.md#sa-plc-01-shade-the-frozen-plc-carrier-region).

  Requirements: [SA-PLC-01](../requirements.md#ds-sa-plc-01).


### Windows in-app MSI updates

<a id="task-ui-win-update-01"></a>
- [x] **UI-WIN-UPDATE-01** Replace the release-page action with verified
  MSI download, normal UAC installation and unelevated WB recovery/restart.
  [Design](features/windows-desktop/design.md#ui-win-update-01-install-a-verified-msi-from-update).

  Requirements: [UI-WIN-UPDATE-01](../requirements.md#ds-ui-win-update-01).

<a id="task-ui-win-update-02"></a>
- [ ] **UI-WIN-UPDATE-02** Verify the native Windows upgrade handoff, UAC
  approval/cancel, MSI failure/rollback, 3010 handling, shortcut/location
  preservation and unelevated WB recovery. Local Linux checks do not establish
  these Windows installer lifecycle results.

  Requirements: [UI-WIN-UPDATE-02](../requirements.md#ds-ui-win-update-02).


### Documentation PNG audit

<a id="task-req-ds-doc-png-01"></a>
- [x] **UI-DOC-02** Review every tracked PNG and existing light variant;
  refresh outdated native captures and reconcile obsolete images/references.
  [Design](features/user-guide-captures/design.md#ui-doc-02-audit-all-tracked-pngs-and-refresh-stale-ui-captures).

  Requirements: [REQ-DS-DOC-PNG-01](../requirements.md#ds-req-ds-doc-png-01).


### High-level simulation API

<a id="task-api-rust-01"></a>
- [x] **API-RUST-01** Implement and validate the canonical high-level Rust API, binary/JSON
  adapters, independent selections and owned actual simulation reports.

  Requirements: [API-RUST-01](../requirements.md#ds-api-rust-01). [Original API clauses](../requirements.md#individual-api-handoff-requirements).

<a id="task-api-py-01"></a>
- [x] **API-PY-01** Bind the validated Rust API with PyO3/maturin and test native
  wheels and parity on Ubuntu 22.04 x86_64 / CPython 3.10.
  [Design](features/high-level-api/design.md),
  [validation](features/high-level-api/validation.md). Other targets unverified.

  Requirements: [API-PY-01](../requirements.md#ds-api-py-01). [Original API clauses](../requirements.md#individual-api-handoff-requirements).

<a id="task-py-types-01"></a>
- [x] **PY-TYPES-01** Type the public Python IUC performance history contract.
  Requirements: [REQ-PY-TYPES-01](../requirements.md#req-py-types-01), [REQ-PY-DOCSTRINGS-01](../requirements.md#req-py-docstrings-01). Architecture: [Python domain type ownership](../architecture.md#python-domain-types).
  Revision: 2026-12-05. Include the caller-visible documentation in the existing installed-wheel acceptance.
  Dependencies: [API-PY-01](#task-api-py-01), [IUC-PERF-COMPARE](#task-iuc-perf-compare).
  Implementation: [public domain types](../../bindings/python/python/merlin/types.py), [upstream declarations](../../bindings/python/python/merlin/upstream.pyi), [native history adapter](../../bindings/python/src/upstream/iuc_history.rs).
  Tests: [installed history tests](../../bindings/python/tests/test_upstream_iuc_history.py), [performance snapshot tests](../../bindings/python/tests/test_upstream_iuc_performance.py) and [strict consumer cases](../../bindings/python/tests/iuc_history_typing.py).
  Acceptance: Verify importable types, all history methods, count and byte limits, key order and nested records. Strict checks must reject swapped IDs and misspelled result keys. Exercise ordinary integer callers and original tuple/dictionary results through the installed wheel.
  Inspect installed help for the history class, construction, methods and property. Verify that `entry` documents the session/run order, owned result and unknown-key error, and that `retained_bytes` explains the native byte charge.
  Evidence: [IUC history validation cases](features/high-level-api/design.md#python-type-adoption), [installed wheel, strict diagnostics and native results](features/high-level-api/validation.md#python-type-adoption).

<a id="task-py-swqa-01"></a>
- [x] **PY-SWQA-01** Enforce Python coding standards and mandatory software QA.
  Requirements: [REQ-PY-SWQA-01, including PY-STYLE-01 through PY-STYLE-13 and SW-QA-01 through SW-QA-04](../requirements.md#req-py-swqa-01).
  Architecture: [Python software QA](../architecture.md#python-software-qa).
  Revision: 2026-12-10. Verify plain saves and independent or combined test/lint options through the [save helper](../../tools/git/git-save.sh) and [Git transaction tests](../../tools/git/tests/test_release.py).
  Dependencies: [PY-TYPES-01](#task-py-types-01).
  Implementation: [QA driver](../../tools/validation/sw_qa.py), [coding standard](../../skills/coding-style/SKILL.md#python-software-qa), [public namespaces](../../bindings/python/python/merlin).
  Tests: [QA orchestration](../../tools/validation/test_sw_qa.py), [installer](../../tools/development/tests/test_setup.py) and [installed namespaces](../../bindings/python/tests/test_namespaces.py).
  Acceptance: Verify check selection, fail-closed tool and lint handling, public exports, native stub compatibility, installed examples and ARC. Record historical diagnostics separately from new ones.
  Evidence: [Python software QA](features/high-level-api/validation.md#python-software-qa), [local save options](features/high-level-api/validation.md#local-save-validation-selection).

<a id="task-py-swqa-02"></a>
- [x] **PY-SWQA-02** Enforce selective Python lint, report tooling coverage and verify installed typing.
  Requirements: [REQ-PY-SWQA-01, SW-QA-05 through SW-QA-07](../requirements.md#req-py-swqa-01).
  Architecture: [Python software QA](../architecture.md#python-software-qa).
  Dependencies: [PY-SWQA-01](#task-py-swqa-01).
  Implementation: [QA driver](../../tools/validation/sw_qa.py), [wheel verifier](../../tools/python/smoke_wheel.py), [development pins](../../tools/python/typing-requirements.txt).
  Tests: [selection and enforcement](../../tools/validation/test_sw_qa.py), [wheel packaging](../../tools/python/test_wheel_tools.py), [public consumer fixtures](../../bindings/python/tests).
  Acceptance: Reject new selected lint findings and missing tools, preserve existing gates, report measured tooling line coverage and verify strict consumers and native aliases against a fresh wheel.
  Evidence: [Scope, inventory and execution](features/high-level-api/validation.md#python-lint-coverage-and-installed-typing).

<a id="task-py-types-02"></a>
- [ ] **PY-TYPES-02** Apply the Python typing standard across first-party source.
  Requirements: [REQ-PY-TYPES-01](../requirements.md#req-py-types-01), [REQ-PY-DOCSTRINGS-01](../requirements.md#req-py-docstrings-01). Architecture: [Python domain type ownership](../architecture.md#python-domain-types).
  Revision: 2026-12-05. Include public and private docstrings in the first-party inventory.
  Dependencies: [PY-TYPES-01](#task-py-types-01).
  Implementation: [coding standard](../../skills/coding-style/SKILL.md#strict-python-domain-types), [Python package](../../bindings/python/python/merlin), and first-party Python tools, scripts, examples and tests.
  Tests: [installed namespace tests](../../bindings/python/tests/test_namespaces.py), [native parity tests](../../bindings/python/tests/test_parity.py) and strict checks over the inventoried files.
  Acceptance: Inventory all first-party `.py` and `.pyi` files. Reconcile signatures and reusable types, document unavoidable dynamic boundaries, and verify affected consumers including both directions. Record inventory scope, static diagnostics and runtime compatibility results.
  Check implementation docstrings with `ast.get_docstring`, review their accuracy against callers, and verify public Python and native documentation in the installed wheel.
  Evidence: [repository adoption and acceptance](features/high-level-api/design.md#python-type-adoption), [source inventory](../../tools/validation/python_style.py) and [current adoption results](features/high-level-api/validation.md#python-type-adoption).
  - [x] Audit every first-party Python implementation and stub for missing signatures and implementation docstrings. Check changed declarations and new files in the same inventory.
  - [x] Verify the public stubs and example callers in strict mode. Exercise typed results in both directions and build the native Python help reference from the installed wheel.
  - [x] Verify sample clocks, requested bandwidths and the shared FFT window enum in both directions. Check swapped units, missing required values, public `Any`, documented defaults, Python docstrings and runtime integer/string compatibility. [Requirement](../requirements.md#req-py-types-01) · [Documentation](../requirements.md#req-py-docstrings-01) · [Architecture](../architecture.md#python-domain-types) · [Validation](features/high-level-api/validation.md#python-rf-quantities-and-fft-window-selection).
  - [x] Verify the named QAM input, segment and boundary collections on all four public import paths. Check coordinate order and arity, optional bounds, unsupported orders and the source audit for anonymous nested lists. [Requirement](../requirements.md#req-py-types-01) · [Architecture](../architecture.md#python-domain-types) · [Installed tests, strict checks and Pylint comparison](features/high-level-api/validation.md#named-python-qam-geometry-collections).
  <a id="py-types-tools-and-test-harnesses"></a>
  - [ ] Resolve remaining strict diagnostics in first-party tools and test harnesses. Preserve deliberately invalid inputs in negative compatibility tests and record their expected diagnostics.

<a id="task-api-examples-01"></a>
- [x] **API-EXAMPLES-01** Centralize runnable Rust and Python API examples
  under `examples/api`, register Rust Cargo targets, and link setup/run
  instructions from the examples index. Both workflows run successfully.
  [Examples](../../examples/api/README.md),
  [design](features/high-level-api/design.md#api-examples-01-central-rust-and-python-examples).

  Requirements: [API-EXAMPLES-01](../requirements.md#ds-api-examples-01).


<a id="task-api-integration-01"></a>
- [x] **API-INTEGRATION-01** Document downstream Python dependency setup,
  version/tag and wheel pins, optional extras and current availability;
  validate exact-version installation in a fresh local environment.
  [Integration guide](../user/python/integration.md).

  Requirements: [API-INTEGRATION-01](../requirements.md#ds-api-integration-01).


<a id="task-api-integration-02"></a>
- [x] **API-INTEGRATION-02** Require a separate Python installation-guide
  updater in save/push/release flows, include refreshes in release commits
  and exact recovery, and block stale/invalid instructions. Disposable Git
  workflow and generator tests pass. Ignore generated/downloaded archives.
  [Requirements](features/high-level-api/requirements.md#mandatory-downstream-installation-document-maintenance),
  [workflow](git.md#required-python-installation-guide-refresh).

  Requirements: [API-INTEGRATION-02](../requirements.md#ds-api-integration-02). [REQ-PY-DOC-001](../requirements.md#req-py-doc-001), [REQ-PY-DOC-002](../requirements.md#req-py-doc-002), [REQ-PY-DOC-003](../requirements.md#req-py-doc-003), [REQ-PY-DOC-004](../requirements.md#req-py-doc-004), [REQ-PY-DOC-005](../requirements.md#req-py-doc-005), [REQ-PY-DOC-006](../requirements.md#req-py-doc-006), [REQ-REPO-ARCHIVE-001](../requirements.md#req-repo-archive-001).


<a id="task-api-examples-02"></a>
- [x] **API-EXAMPLES-02** Explain both high-level examples with filename
  headers, numbered walkthrough remarks and named configuration constants
  with units. Rust checking, Python execution and equivalence checks pass.
  [Design](features/high-level-api/design.md#api-examples-02-developer-walkthrough-comments).

  Requirements: [API-EXAMPLES-02](../requirements.md#ds-api-examples-02).


<a id="task-api-examples-03"></a>
- [x] **API-EXAMPLES-03** Use the channel-193 multi-rxmer-2 binaries in
  a Python collection walkthrough. Load all 132 RxMER captures, average in Rust and
  run with explicit unity H. Document desktop-WB differences. Native run
  completed with 83 codewords, 0 corrected/uncorrectable and BER 0.
  [Design](features/high-level-api/design.md#api-examples-03-channel-193-python-collection-example).

  Requirements: [API-EXAMPLES-03](../requirements.md#ds-api-examples-03).


<a id="task-api-examples-04"></a>
- [x] **API-EXAMPLES-04** Restore the single-capture run_single_capture.py and
  keep the collection workflow in run_multi_rxmer_mce.py. Both native examples,
  exact restoration, import-only checks and documentation links pass.
  [Design](features/high-level-api/design.md#api-examples-04-keep-collection-walkthrough-separate).

  Requirements: [API-EXAMPLES-04](../requirements.md#ds-api-examples-04).


<a id="task-api-examples-05"></a>
- [x] **API-EXAMPLES-05** Run the collection independently for captured
  Profiles 0, 3 and 4. Label actual FEC/BER and host time per profile;
  document explicit fixture selection and 1 ms observation. All three
  native runs complete; syntax/import and documentation checks pass.
  [Design](features/high-level-api/design.md#api-examples-05-independent-collection-runs-per-captured-profile).

  Requirements: [API-EXAMPLES-05](../requirements.md#ds-api-examples-05).


<a id="task-api-input-02"></a>
- [x] **API-INPUT-02** Discover sorted validated profile IDs in the public
  Rust API and native binary/JSON loader, mirror file/byte conveniences in
  Python and use discovery in the all-profile collection example. Require
  Rust-first shared API evolution; 16 Rust API tests, 7 Python API tests
  and all four selection-policy parity modes pass.
  [Design](features/high-level-api/design.md#api-input-02-discover-captured-profile-identities-in-rust).

  Requirements: [API-INPUT-02](../requirements.md#ds-api-input-02). [REQ-API-PARITY-001](../requirements.md#req-api-parity-001), [REQ-API-PARITY-002](../requirements.md#req-api-parity-002), [REQ-API-PARITY-003](../requirements.md#req-api-parity-003).


<a id="task-api-input-03"></a>
- [x] **API-INPUT-03** Retain the source profile catalog in loaded DPDs;
  expose Rust profile_ids() and Python profile_ids without file access or
  decoding. Keep static discovery; 17 Rust API tests, 8 Python API tests,
  source-removal/ownership checks and four policy parity modes pass.
  [Design](features/high-level-api/design.md#api-input-03-retained-profile-id-member-on-loaded-dpd).

  Requirements: [API-INPUT-03](../requirements.md#ds-api-input-03). [REQ-API-PARITY-004](../requirements.md#req-api-parity-004).


<a id="task-api-example-ber-01"></a>
- [x] **API-EXAMPLE-BER-01** Display Python example BER in scientific notation
  using a named precision constant; keep numeric Rust/Python API values intact.
  Both fixture-backed examples pass, retaining unavailable values explicitly.
  [Design](features/high-level-api/design.md#api-example-ber-01-readable-python-ber-output).

  Requirements: [API-EXAMPLE-BER-01](../requirements.md#ds-api-example-ber-01).


<a id="task-api-receiver-01"></a>
- [x] **API-RECEIVER-01** Expose existing receiver correction in Rust options
  and mirror it in typed Python options/reports. Match the curated collection
  example to Qt; all three profiles' FEC agree. Validate direct-engine parity,
  all four RxMER policies across three receiver modes and independent ownership.
  [Design](features/high-level-api/design.md#api-receiver-01-match-receiver-correction-across-rust-python-and-qt),
  [validation and measured delta](features/high-level-api/validation.md#api-receiver-01-receiver-settings-and-ui-parity).

  Requirements: [API-RECEIVER-01](../requirements.md#ds-api-receiver-01).


<a id="task-api-receiver-02"></a>
- [x] **API-RECEIVER-02** Expand the typed MCE name to
  MerlinChannelEstimated / MERLIN_CHANNEL_ESTIMATED. Preserve saved JSON
  compatibility and accept the expanded input spelling; verify native Python
  options, all receiver/selection parity modes, MCE tests and Rust forwarding.
  [Design](features/high-level-api/design.md#api-receiver-02-expand-mce-in-typed-receiver-names).

  Requirements: [API-RECEIVER-02](../requirements.md#ds-api-receiver-02).


<a id="task-api-examples-06"></a>
- [x] **API-EXAMPLES-06** Select MERLIN_CHANNEL_ESTIMATED in run_multi_rxmer_mce.py;
  document the saved WB's different receiver mode. Run all three profiles with
  the native MCE API and preserve the pilot-mode UI comparison test.
  [Design](features/high-level-api/design.md#api-examples-06-use-mce-in-the-collection-walkthrough).

  Requirements: [API-EXAMPLES-06](../requirements.md#ds-api-examples-06).


<a id="task-api-examples-07"></a>
- [x] **API-EXAMPLES-07** Add run_multi_rxmer_cm_chan_est.py for the bundled saved WB's
  pilot receiver. Share the MCE walkthrough through an explicit mode argument;
  validate actual profile FEC against native UI anchors and shared WB settings.
  [Design](features/high-level-api/design.md#api-examples-07-separate-saved-ui-comparison-entry-point).

  Requirements: [API-EXAMPLES-07](../requirements.md#ds-api-examples-07).


<a id="task-api-wb-01"></a>
- [x] **API-WB-01** Add bounded saved-WB file/byte loading in Rust and Python
  for accepted PRBS15/static single/average configurations. Preserve embedded
  originals, saved receiver/channel settings and profile/capture selections;
  preflight without running and return owned per-profile batches on explicit run.
  Verify native Rust/Python/UI FEC parity, integrity, limits and cancellation.
  [Design](features/high-level-api/design.md#api-wb-01-native-saved-workbench-import),
  [user contract](../user/python/workbench.md).

  Requirements: [API-WB-01](../requirements.md#ds-api-wb-01).


<a id="task-api-wb-02"></a>
- [x] **API-WB-02** Set CmChannelEstimated in all runnable bundled WBs and the
  saved-UI companion; retain the separate MCE walkthrough. Verify unchanged
  capture/settings payloads, package defaults and Rust/Python/native UI FEC.
  [Design](features/high-level-api/design.md#api-wb-02-align-bundled-workbenches-with-the-default-receiver).

  Requirements: [API-WB-02](../requirements.md#ds-api-wb-02).


<a id="task-api-wb-03"></a>
- [x] **API-WB-03** Load saved RxMER Designer flat/imported recipes directly
  through both Rust and Python APIs; preserve provenance and verify bounded
  engine parity. [Design](features/high-level-api/design.md#api-wb-03-saved-rxmer-designer-inputs).

  Requirements: [API-WB-03](../requirements.md#ds-api-wb-03).


<a id="task-ch-est-rx-13"></a>
- [x] **CH-EST-RX-13** Unify receiver configuration in the agreed three-mode
  dropdown, hide MCE averaging outside MCE and document channel/noise sources,
  defaults, unity behavior, pilot history, API names and saved WB semantics.
  [Design](features/independent-channel-estimation/design.md#ch-est-rx-13-explicit-three-mode-receiver-wording-and-documentation),
  [user guide](../user/receiver-estimation/modes.md).

  Requirements: [CH-EST-RX-13](../requirements.md#ds-ch-est-rx-13).


<a id="task-api-examples-08"></a>
- [x] **API-EXAMPLES-08** Rename Python examples by capture workflow and
  receiver mode; update imports, tests and current documentation. All four
  native examples passed in 14.72s; three receiver tests passed in 9.58s.
  [Design](features/high-level-api/design.md#api-examples-08-descriptive-python-entry-point-names).

  Requirements: [API-EXAMPLES-08](../requirements.md#ds-api-examples-08).


<a id="task-api-examples-09"></a>
- [x] **API-EXAMPLES-09** Rename Rust examples and Cargo targets by workflow;
  update current guide links and commands. Formatting, example Clippy and
  all three release example executions pass (13.96s total).
  [Design](features/high-level-api/design.md#api-examples-09-matching-descriptive-rust-entry-points).

  Requirements: [API-EXAMPLES-09](../requirements.md#ds-api-examples-09).


<a id="task-api-examples-10"></a>
- [x] **API-EXAMPLES-10** Provide matching Rust MCE and supplied-CM-channel
  collection examples with a shared documented workflow, named settings and
  captured-profile discovery. Format/Clippy and exact native Rust/Python
  FEC/status/BER parity pass for all three profiles in both modes (20.60s).
  [Design](features/high-level-api/design.md#api-examples-10-equivalent-rust-and-python-collection-workflows).

  Requirements: [API-EXAMPLES-10](../requirements.md#ds-api-examples-10).


<a id="task-api-examples-11"></a>
- [x] **API-EXAMPLES-11** Add matching designed-RxMER Rust/Python examples,
  preserving custom binary/sidecar provenance and discovering all compatible
  profiles. Formatting/Clippy and exact FEC/status/displayed-BER parity pass
  in 46.59s; inputs are unchanged and Python import starts no simulation.
  [Design](features/high-level-api/design.md#api-examples-11-custom-designed-rxmer-capture).

  Requirements: [API-EXAMPLES-11](../requirements.md#ds-api-examples-11).


<a id="task-api-examples-12"></a>
- [x] **API-EXAMPLES-12** Move designed binary/sidecar into the shared
  measurements collection with a README and updated examples/indexes.
  Both native examples pass from the new paths (42.99s); result fields and
  input hashes remain unchanged. Formatting, Clippy and links pass.
  [Design](features/high-level-api/design.md#api-examples-12-place-designed-input-with-shared-capture-examples).

  Requirements: [API-EXAMPLES-12](../requirements.md#ds-api-examples-12).


<a id="task-ui-doc-03"></a>
- [x] **UI-DOC-03** Refresh the general Receiver Configuration PNG and add
  a native three-choice dropdown capture. Review current MCE/Designer PNGs,
  correct visible-state captions and link designed-input API examples.
  [Design](features/user-guide-captures/design.md#ui-doc-03-receiver-mode-and-designer-documentation-refresh),
  [audit](features/user-guide-captures/png-audit.md#ui-doc-03-receiver-mode-follow-up).

  Requirements: [UI-DOC-03](../requirements.md#ds-ui-doc-03).


<a id="task-api-doc-01"></a>
- [x] **API-DOC-01** Build searchable Rust/Python high-level API HTML from
  public source documentation and the actual native extension. Discover and
  verify every exported Python class/member; provide a shared local landing
  page, strict warning gates, pinned tooling and build instructions. Clean
  hidden interpreter parameters, document units/defaults and fix literal Rust
  bracket links. Offline build, browser review and targeted native checks pass.
  [Design](features/high-level-api/design.md#api-doc-01-generated-high-level-rust-and-python-references),
  [build guide](../reference/api-reference.md).

  Requirements: [API-DOC-01](../requirements.md#ds-api-doc-01).
  Architecture: [native API reference](../architecture.md#api-rust-01-basic-rust-api-and-optional-native-adapters).
  Dependencies: [API-RUST-01](#task-api-rust-01) and [API-PY-01](#task-api-py-01).
  Acceptance: Enumerate every declared native namespace export, report missing names, retain aliases and list enum values.
  Implementation: [export discovery](../../tools/python/api_reference_support.py).
  Tests: [reference inventory](../../tools/python/test_api_reference.py).
  Evidence: [installed namespace exports](features/high-level-api/validation.md#installed-namespace-export-discovery).


<a id="task-api-wheel-01"></a>
- [x] **API-WHEEL-01** Configure release-only native Ubuntu/Windows CPython
  3.10 wheel builds, clean installed-example/FEC gates and required checksummed
  release assets. Preserve security gates and link a separate Python release
  guide from installation/integration docs. Local Linux wheel smoke passes;
  hosted Windows execution remains unverified until the native job runs.
  [Design](features/high-level-api/design.md#api-wheel-01-release-only-native-wheel-build-and-installed-example-gate),
  [release guide](../user/python/releases.md).

  Requirements: [API-WHEEL-01](../requirements.md#ds-api-wheel-01).


<a id="task-fec-sparse-01"></a>
- [x] **FEC-SPARSE-01** Replace NCP/PLC dense encoder setup with private sparse
  substitution; preserve the payload staircase path and all decoder behavior.
  Baseline before integration, synthetic bit-exact/syndrome tests, independent
  NCP/PLC basis oracles, 38 codec tests and focused API recovery pass. Report
  isolated setup/encode timings separately from compilation and simulation.
  [Design and validation](features/sparse-encoder/design.md).

  Requirements: [FEC-SPARSE-01](../requirements.md#ds-fec-sparse-01).


<a id="task-api-wheel-02"></a>
- [x] **API-WHEEL-02** Select native PowerShell for Windows wheel compilation
  and Bash for Ubuntu; fold shared smoke arguments portably. Local YAML and
  tooling checks pass; hosted patch verification remains pending.
  [Failure and fix](features/high-level-api/design.md#api-wheel-02-native-windows-shell-and-linker).

  Requirements: [API-WHEEL-02](../requirements.md#ds-api-wheel-02).


<a id="task-rxmer-design-12"></a>
- [x] **RXMER-DESIGN-12** Keep notch arrows clickable with native larger fonts
  using measured-width layout reflow. All 82 adapter/77 QML checks and native
  mouse stepping pass; refresh Designer images. Hosted Windows patch is pending.
  [Design](features/rxmer-designer/design.md#rxmer-design-12-font-aware-notch-field-layout).

  Requirements: [RXMER-DESIGN-12](../requirements.md#ds-rxmer-design-12).


<a id="task-rxmer-design-13"></a>
- [x] RXMER-DESIGN-13: Flat-baseline seeded random variation before frequency
  effects, imported-source guards, reproducible previews and saved recipes.
  [Design](features/rxmer-designer/design.md#rxmer-design-13--flat-baseline-random-variation).

  Requirements: [RXMER-DESIGN-13](../requirements.md#ds-rxmer-design-13).


<a id="task-ci-msvc-01"></a>
- [x] **CI-MSVC-01** Replace the Node 20 MSVC action in both Windows jobs
  with a shared native PowerShell initializer, retaining VS 2022/x64 and
  verifying linker selection. Workflow wiring checked locally; hosted execution
  of the replacement remains pending. See [Windows setup](windows-desktop.md).

  Requirements: [CI-MSVC-01](../requirements.md#ds-ci-msvc-01).


<a id="task-api-doc-02"></a>
- [x] **API-DOC-02** Name guides Basic Rust API / Basic Python API and separate
  Rust/Python example syntax in coding-style and public-api guidance. Preserve
  API signatures and package names. Documentation tooling and syntax checks pass.

  Requirements: [API-DOC-02](../requirements.md#ds-api-doc-02).


<a id="task-ubuntu-compat-01"></a>
- [x] **UBUNTU-COMPAT-01** Validate original 22.04 desktop/wheel assets on
  Ubuntu 24.04 and 26.04 before release. Matrix and Ubuntu 22.04+ documentation
  implemented. The original 22.04 assets passed on both later releases.

  Accepted for release commit `31a67e63` from the [v0.5.1 hosted results](features/security-checks/design.md#patch-051-hosted-acceptance).
  Requirements: [UBUNTU-COMPAT-01](../requirements.md#ds-ubuntu-compat-01).


<a id="task-api-ocd-01"></a>
- [x] **API-OCD-01** Derive captured bandwidth only when one supported width
  fits. Preserve explicit settings and ambiguity errors; simplify both languages'
  examples. Boundary, binary/JSON and explicit/derived checks pass.

  Requirements: [API-OCD-01](../requirements.md#ds-api-ocd-01).

<a id="task-api-profiles-01"></a>
- [x] **API-PROFILES-01** Retain compatible profiles in the controller, expose
  IDs/lookup/selection and run_all_profiles with bounded preflight/cancellation.
  Keep legacy construction/setters. Rust/Python FEC parity and native examples
  pass locally; other native platforms remain unverified for this change.

  Requirements: [API-PROFILES-01](../requirements.md#ds-api-profiles-01).


<a id="task-api-protocol-01"></a>
- [x] API-PROTOCOL-01: Share the DOCSIS 3.1 loading default between Rust
  and Python; preserve explicit protocol selection and update both examples.
  Fixture default/explicit parity, Rust example compilation and Python API
  tests pass locally; other platforms remain unverified for this change.

  Requirements: [API-PROTOCOL-01](../requirements.md#ds-api-protocol-01).


<a id="task-api-simulation-01"></a>
- [x] API-SIMULATION-01: Add idle Simulation sessions in Rust and Python with
  atomic profile loading, retained IDs and legacy compatibility. Update both
  language examples and generated references. Shared example checks report
  elapsed time; CI retains Rust logs and native wheel timing evidence.
  Local fixture, cancellation, parity and documentation checks pass; hosted
  Windows/newer Ubuntu execution remains unverified for this change.

  Requirements: [API-SIMULATION-01](../requirements.md#ds-api-simulation-01).


<a id="task-api-cmce-name-01"></a>
- [x] API-CMCE-NAME-01: Use CmChannelEstimated / CM_CHANNEL_ESTIMATED
  in Rust/Python, preserving compatibility names and saved response settings.
  Local compatibility, workbench, engine parity and wheel checks pass.

  Requirements: [API-CMCE-NAME-01](../requirements.md#ds-api-cmce-name-01).


<a id="task-api-cmce-example-01"></a>
- [x] API-CMCE-EXAMPLE-01: Add paired Rust/Python single-capture examples
  explicitly applying a captured CM response to the channel and receiver.
  Fixture FEC parity, native isolated-wheel checks, example Clippy and timing
  tests pass locally. Include both in timed build/release example checks;
  hosted Windows/Ubuntu release execution remains unverified for this change.

  Requirements: [API-CMCE-EXAMPLE-01](../requirements.md#ds-api-cmce-example-01).


<a id="task-api-cpa-01"></a>
- [x] API-CPA-01: Name Common Path Attenuator (CPA) in the core model,
  UI and terminology. Add Rust/Python launch gain and CPA setters/getters;
  preserve saved JSON, validate finite bounds and reject changes atomically.
  Targeted Rust/Python and full Qt checks pass; platform scope remains Linux.

  Requirements: [API-CPA-01](../requirements.md#ds-api-cpa-01).


<a id="task-api-install-01"></a>
- [x] API-INSTALL-01: Separate Python-only source/release installer with local
  prerequisite checks and release checksum verification; see
  [installer guide](../../scripts/python-api/README.md).

  Requirements: [API-INSTALL-01](../requirements.md#ds-api-install-01).

<a id="task-req-ds-py-install-host-01"></a>
- [x] Validate Python installer end to end on native Windows and clean Ubuntu hosts.

  Accepted for release commit `31a67e63` from the [v0.5.1 hosted results](features/security-checks/design.md#patch-051-hosted-acceptance).
  Requirements: [REQ-DS-PY-INSTALL-HOST-01](../requirements.md#ds-req-ds-py-install-host-01).


<a id="task-api-install-02"></a>
- [x] API-INSTALL-02: Accept newer host Python, match downloaded wheel ABI and
  configure shared CI/CD source-installer checks with version-only smoke.

  Requirements: [API-INSTALL-02](../requirements.md#ds-api-install-02).

<a id="task-req-ds-py-install-ci-01"></a>
- [x] Observe hosted installer results across the configured platform matrix.

  Accepted for release commit `31a67e63` from the [v0.5.1 hosted results](features/security-checks/design.md#patch-051-hosted-acceptance).
  Requirements: [REQ-DS-PY-INSTALL-CI-01](../requirements.md#ds-req-ds-py-install-ci-01).


<a id="task-pnm-ref-01"></a>
- [x] PNM-REF-01: Review V05/V02 RxMER/FEC guidance; add pinned text, PDF
  download links and discoverable [reference skill](../../skills/docsis-pnm-rxmer-fec/SKILL.md).

  Requirements: [PNM-REF-01](../requirements.md#ds-pnm-ref-01).

<a id="task-req-ds-field-fec-01"></a>
- [ ] Implement profile-relative carrier counts and verify field-capture FEC
  behavior; reference-skill completion does not establish simulation validity.

  Requirements: [REQ-DS-FIELD-FEC-01](../requirements.md#ds-req-ds-field-fec-01).


## Reference experiments

<a id="task-wb-cl-01"></a>
- [x] WB-CL-01: Add synthetic 192 MHz / 8 MHz notch and flat-baseline
  workbenches, PLC at 333 MHz, with explicit assumptions and actual decoder
  validation. [Design](features/cl-notch-workbench/design.md).

  Requirements: [WB-CL-01](../requirements.md#ds-wb-cl-01).


<a id="task-ui-tooltip-01"></a>
- [x] UI-TOOLTIP-01: Centralize one-second tooltip timing across application
  views and shared controls. [Design](features/tooltip-delay/design.md).

  Requirements: [UI-TOOLTIP-01](../requirements.md#ds-ui-tooltip-01).


<a id="task-wb-cl-02"></a>
- [x] WB-CL-02: Add a separately saved notch experiment with a frequency-aligned,
  interpolated CM channel response, retained source provenance and decoder run.
  [Design](features/cl-notch-workbench/design.md#wb-cl-02-adapted-measured-channel-companion).

  Requirements: [WB-CL-02](../requirements.md#ds-wb-cl-02).


<a id="task-qam-mode-01"></a>
- [x] QAM-MODE-01: Verify the MCE-to-QAM sample path and identify the recorded
  equalizer for current and archived runs.
  [Design](features/qam-receiver-mode/design.md).

  Requirements: [QAM-MODE-01](../requirements.md#ds-qam-mode-01).


<a id="task-wb-cl-03"></a>
- [x] **WB-CL-03** Run the preserved user Designer WB, an aligned 8 MHz notch
  and a unity notch-depth sweep using actual FEC; record timing and honest
  CableLabs comparison limits. [Results](features/cl-notch-workbench/comparison-sim-1.md).

  Requirements: [WB-CL-03](../requirements.md#ds-wb-cl-03).


<a id="task-wb-cl-04"></a>
- [x] **WB-CL-04** Include the approved CL bundle in CLI packaging inventory
  assertions while retaining integrity/license checks. All 23 packaging tests
  passed. [Design](features/cl-notch-workbench/design.md#wb-cl-04-release-packaging-inventory-regression).

  Requirements: [WB-CL-04](../requirements.md#ds-wb-cl-04).


<a id="task-api-install-03"></a>
- [x] **API-INSTALL-03** Fetch locked native dependencies before offline wheel
  license collection; test Linux/Windows command ordering and fetch failures.
  A local cold-cache wheel build and installed version smoke passed.
  Hosted installer validation remains tracked above.

  Requirements: [API-INSTALL-03](../requirements.md#ds-api-install-03).


<a id="task-wb-cl-05"></a>
- [x] **WB-CL-05** Preserve capture/workbench bytes across Git line-ending
  settings and test a Windows-style checkout without weakening provenance.
  All 24 packaging tests pass locally; hosted Windows validation is pending.

  Requirements: [WB-CL-05](../requirements.md#ds-wb-cl-05).


<a id="task-ubuntu-compat-02"></a>
- [x] **UBUNTU-COMPAT-02** Derive external package requirements from direct
  ELF dependencies; leave transitive system dependencies to the target OS.
  Packaging regressions and a real local Qt runtime deployment pass.
  Hosted Ubuntu 26.04 lifecycle validation remains pending.

  Requirements: [UBUNTU-COMPAT-02](../requirements.md#ds-ubuntu-compat-02).


<a id="task-api-install-04"></a>
- [x] **API-INSTALL-04** Pin the child Windows wheel build to the active MSVC
  compiler/linker instead of Git Bash link; retain native installer CI.
  All 16 wheel-tool tests pass; native Windows confirmation is pending.

  Requirements: [API-INSTALL-04](../requirements.md#ds-api-install-04).


<a id="task-win-update-03"></a>
- [x] **WIN-UPDATE-03** Implement native MSI handoff paths and explicit,
  user-reviewed clipboard/issue reporting for update failures. Local Rust/QML
  checks pass; see the Windows desktop design.

  Requirements: [WIN-UPDATE-03](../requirements.md#ds-win-update-03).

<a id="task-req-ds-win-update-verify-01"></a>
- [ ] **WIN-UPDATE-03 native verification** Run the Windows PowerShell path
  contract and verify installed update/report behavior with interactive UAC.

  Requirements: [REQ-DS-WIN-UPDATE-VERIFY-01](../requirements.md#ds-req-ds-win-update-verify-01).


<a id="task-fec-mon-ber"></a>
- [x] **FEC-MON-BER** Display FEC Monitor BER in scientific notation while
  preserving numeric results; see [design](features/fec-monitor/design.md#fec-mon-ber-scientific-notation).

  Requirements: [FEC-MON-BER](../requirements.md#ds-fec-mon-ber).


<a id="task-rx-demux"></a>
- [x] **RX-DEMUX** Label the receiver separation stage DEMUX, retaining
  PLC / NCP / Data and the QAM action; see
  [design](features/receiver-workbench/design.md#rx-demux-receiver-stage-label).

  Requirements: [RX-DEMUX](../requirements.md#ds-rx-demux).


<a id="task-rx-llr-02"></a>
- [x] **RX-LLR-02** Provide symbol decision regions, confidence histograms and
  decoder-index views with explicit retained-data scope. See
  [design](features/receiver-instruments/design.md#rx-llr-02-readable-symbol-and-confidence-diagnostics).

  Requirements: [RX-LLR-02](../requirements.md#ds-rx-llr-02).


<a id="task-rx-resp-plc"></a>
- [x] RX-RESP-PLC: Shade first–last PLC in receiver frequency responses;
  show VF/distance only for echo ([design](features/receiver-instruments/design.md#rx-resp-plc--plc-region-and-contextual-velocity-factor)).

  Requirements: [RX-RESP-PLC](../requirements.md#ds-rx-resp-plc).

### Synthetic CMTS RxMER generation

<a id="task-us-rxmer-syn-01"></a>
- [x] **US-RXMER-SYN-01** Add OSSI-based synthetic CMTS RxMER generation,
  provenance and paired Rust/native Python examples without changing decoder
  admission or downstream behavior.
  Requirements: [REQ-US-RXMER-SYN-01](../requirements.md#req-us-rxmer-syn-01).
  Architecture: [PNM owner](../architecture.md#unified-pnm-and-capture-admission).
  Depends on: INT-PNM-01, INT-PNM-02.
  Acceptance: independent bytes/scaling, both grids, limits/missing values,
  downstream export regression, installed Rust/Python parity, no-clobber output
  and traceability. [Design](features/upstream-synthetic-rxmer/design.md).
  Local acceptance: 73 complete crate cases; final focused 16 Rust / nine native
  cases, both example pairs, Clippy, formatting and traceability passed.
  [Executed evidence](features/upstream-synthetic-rxmer/test-results.json).

<a id="task-us-rxmer-design-api-01"></a>
- [x] **US-RXMER-DESIGN-API-01** Add upstream synthetic effect-design API.
  Requirements: [REQ-US-RXMER-DESIGN-01](../requirements.md#req-us-rxmer-design-01).
  Dependencies: [US-RXMER-SYN-01](#task-us-rxmer-syn-01).
  Architecture: [PNM owner](../architecture.md#unified-pnm-and-capture-admission).
  Acceptance: unchanged generator outputs, independent numerical/missing/grid
  vectors, bounded immutable design artifacts, installed native Rust/Python parity
  and affected downstream regressions. Evidence: 131 complete input cases, five
  focused Designer cases, 29 facade cases, six downstream Designer cases and
  eight installed native cases pass; Clippy, formatting, exact API inventories
  and traceability pass. [Design/evidence](features/upstream-synthetic-rxmer/designer.md).

<a id="task-us-rxmer-design-01"></a>
- [x] **US-RXMER-DESIGN-01** Add the native upstream RxMER Designer and README view.
  Requirements: [REQ-US-RXMER-DESIGN-01](../requirements.md#req-us-rxmer-design-01).
  Dependencies: [US-RXMER-DESIGN-API-01](#task-us-rxmer-design-api-01), [UIU-US-01](#task-uiu-us-01).
  Architecture: [PNM owner](../architecture.md#unified-pnm-and-capture-admission).
  Acceptance: asynchronous bounded preview/export, exact source/provenance pair,
  cancellation and rejection preservation, no-clobber native output, compiled
  navigation and actual dark/light/narrow review; no PLC controls or shading.
  Evidence: 653 complete Qt cases (one existing ignored), then four final
  runtime-preservation/worker cases; 453 complete QML cases, then 11 final
  Designer cases. Native preview/zoom/metadata, both themes, scrollbar, exclusive
  directory export and Apply/Start pass. Actual Qt-saved Rust/installed-Python
  replay agrees (1,976 bits, zero errors). Formatting, Clippy, boundary and
  traceability pass. [Owners and validation](features/upstream-synthetic-rxmer/designer.md).

## RAVEN upstream RxMER integration

Revision: 2026-12-19. Include supported binary exports, independent in-memory round trips and six-family verification under the four original milestones. Plan: [authoritative decoder adoption](features/raven-upstream-rxmer/design.md).
The reviewed source/API plan does not establish implementation acceptance.

<a id="task-raven-rxmer-01"></a>
- [x] **RAVEN-RXMER-01** Freeze decoder identity and consumer acceptance vectors.
  Requirements: [REQ-US-RXMER-RAVEN-01](../requirements.md#req-us-rxmer-raven-01).
  Dependencies: [CI-SOURCE-01](#task-ci-source-01), [US-RXMER-DESIGN-01](#task-us-rxmer-design-01).
  Architecture: [measurement ownership](../architecture.md#planned-raven-upstream-rxmer-integration).
  Implementation: [source inventory](features/raven-upstream-rxmer/design.md#authoritative-codecs).
  Tests: [RxMER](../../crates/pnm-input/tests/upstream_rxmer.rs) and [round trips](../../crates/pnm-input/tests/pnm_round_trip.rs).
  Evidence: [Frozen PNM 1.0.0](features/raven-upstream-rxmer/validation.md#frozen-pnm-100). [Dependency and consumer verification](features/raven-upstream-rxmer/validation.md#execution).
  Acceptance: verify immutable source and current upstream checks; retain both
  literal-vector sets; record CCAP/frequency/grid/error changes, original ownership
  and exact Rust/Python/Qt consumer expectations. Add targeted runnable-span tests.

<a id="task-raven-rxmer-02"></a>
- [x] **RAVEN-RXMER-02** Refresh the coherent repository-owned RAVEN source closure.
  Requirements: [REQ-US-RXMER-RAVEN-01](../requirements.md#req-us-rxmer-raven-01), [REQ-CI-PNM-01](../requirements.md#req-ci-pnm-01).
  Dependencies: [RAVEN-RXMER-01](#task-raven-rxmer-01).
  Architecture: [measurement ownership](../architecture.md#planned-raven-upstream-rxmer-integration), [source owner map](features/raven-upstream-rxmer/design.md#exact-owner-and-reuse-map).
  Implementation: [retained library](../../third-party/raven/pnm/README.md).
  Tests: [RxMER](../../crates/pnm-input/tests/upstream_rxmer.rs) and [round trips](../../crates/pnm-input/tests/pnm_round_trip.rs).
  Evidence: [Dependency and consumer verification](features/raven-upstream-rxmer/validation.md#execution).
  Acceptance: immutable imported hashes, notices, local version pin/all five locks,
  complete original decoder tests and affected downstream/Pre-Eq consumers.
  Include the required InvalidField exhaustive mapping in the buildable update.

<a id="task-raven-rxmer-03"></a>
- [x] **RAVEN-RXMER-03** Delegate RxMER decoding and bound measured-grid association.
  Requirements: [REQ-US-RXMER-RAVEN-01](../requirements.md#req-us-rxmer-raven-01).
  Dependencies: [RAVEN-RXMER-02](#task-raven-rxmer-02).
  Architecture: [measurement ownership](../architecture.md#planned-raven-upstream-rxmer-integration), [source owner map](features/raven-upstream-rxmer/design.md#exact-owner-and-reuse-map).
  Implementation: [measurement adapters](../../crates/pnm-input/src/lib.rs).
  Tests: [RxMER](../../crates/pnm-input/tests/upstream_rxmer.rs) and [round trips](../../crates/pnm-input/tests/pnm_round_trip.rs).
  Evidence: [Dependency and consumer verification](features/raven-upstream-rxmer/validation.md#execution).
  Acceptance: typed RAVEN parsing, owned public/JSON compatibility, explicit
  rejection-policy changes, no competing decoder, unchanged synthetic bytes and
  missing positions; out-of-FFT observations reject before simulation indexing.

<a id="task-raven-rxmer-04"></a>
- [x] **RAVEN-RXMER-04** Accept all affected consumers and source independence.
  Requirements: [REQ-US-RXMER-RAVEN-01](../requirements.md#req-us-rxmer-raven-01), [REQ-CI-PNM-01](../requirements.md#req-ci-pnm-01).
  Dependencies: [RAVEN-RXMER-03](#task-raven-rxmer-03).
  Architecture: [measurement ownership](../architecture.md#planned-raven-upstream-rxmer-integration).
  Implementation: [native validation](../../tools/testing/native_api.py).
  Tests: [RxMER](../../crates/pnm-input/tests/upstream_rxmer.rs) and [round trips](../../crates/pnm-input/tests/pnm_round_trip.rs).
  Evidence: [Initial production JSON baseline](features/raven-upstream-rxmer/validation.md#initial-production-json-baseline). [Frozen PNM 1.0.0](features/raven-upstream-rxmer/validation.md#frozen-pnm-100). [Dependency and consumer verification](features/raven-upstream-rxmer/validation.md#execution). [Final consumer acceptance](features/raven-upstream-rxmer/validation.md#final-consumer-acceptance).
  Acceptance: [three-level validation plan](features/raven-upstream-rxmer/design.md#validation-plan),
  installed Rust/Python parity, actual Qt Designer/export/Apply and saved-WB replay,
  complete applicable milestone regressions, five-lock audits/notices and extracted
  clean-source builds without sibling repositories or Git source caches. Reconcile
  guides, API compatibility, checklist and evidence; never infer MERLIN acceptance
  or publication from RAVEN's source-only or hosted results.

## Domain limit ownership

<a id="task-style-domain-01"></a>
- [x] **STYLE-DOMAIN-01** Name existing domain limits and opaque source defaults.
  Requirements: [REQ-DS-INPUT-01](../requirements.md#req-ds-input-01), [REQ-DS-API-01](../requirements.md#req-ds-api-01).
  Dependencies: none; focused user-requested style correction.
  Architecture/files: [Designer owner](../architecture.md#rxmer-design-01-designed-rxmer-and-profile-plc-overlays), [exact owner and reuse map](features/domain-limits/design.md#architecture-and-reuse).
  Acceptance: Preserve numerical values, inclusive/finite checks, errors and defaults; document independent equal-valued policies, share proven domains, pass focused existing numerical/admission tests and skill/document checks.
  Evidence: [focused validation](features/domain-limits/design.md#validation): twenty existing numerical/admission cases, warnings-denied Clippy, formatting, analysis-only build and documentation checks pass. Generic foundation validation and 31 tooling tests pass; its unrelated files/index remain intact. Full line-by-line integration audit stays with UIU-QA-01.

## Development maintenance

<a id="task-maint-clean-01"></a>
- [x] **MAINT-CLEAN-01** Add portable guarded cache cleanup and user commands.
  Requirements: [REQ-MAINT-CLEAN-01](../requirements.md#req-maint-clean-01).
  Dependencies: none; development-only tooling, independent of simulation tasks.
  Architecture: [cleanup owner](../architecture.md#guarded-development-disk-cleanup).
  Owner/files: [design](features/disk-cleanup/design.md#architecture-and-reuse).
  Acceptance: isolated preview/apply and refusal cases, active-file/lock checks,
  protected data/Git preservation, standalone operation, syntax/style and links.
  Implementation: [portable cleanup script](../../tools/maintenance/disk_cleanup.py).
  Tests: [live file and isolated preview cases](../../tools/development/tests/test_disk_cleanup.py).
  Push integration: verify opt-in ordering, dry runs and cleanup failure using
  [branch](../../tools/git/tests/test_push.py) and [release](../../tools/git/tests/test_release.py)
  fixtures. See [pre-push cleanup](features/disk-cleanup/design.md#optional-pre-push-debug-cleanup).
  The standalone tool and guide must be usable from a single checkout.
  Verify whole-build and combined scopes, selective fallback, artifact retention
  and forwarding through both Git push modes in the same fixtures.
  Evidence: [pre-push cleanup validation](features/disk-cleanup/design.md#optional-pre-push-debug-cleanup), [per-unit debug test output validation](features/disk-cleanup/design.md#per-unit-debug-test-outputs), [shared-runner process visibility](features/disk-cleanup/design.md#shared-runner-process-visibility), [33 passing isolated cases and real preview](features/disk-cleanup/validation.json),
  syntax/standalone checks, whitespace, feature links and traceability pass. Real
  preview removed nothing; no scientific rebuild was required.

<a id="task-maint-clean-02"></a>
- [x] **MAINT-CLEAN-02** Add discoverable generic cleanup guidance.
  Requirements: [REQ-MAINT-CLEAN-01](../requirements.md#req-maint-clean-01).
  Dependencies: MAINT-CLEAN-01.
  Architecture: [cleanup owner](../architecture.md#guarded-development-disk-cleanup).
  Owner/files: [skill and guide](features/disk-cleanup/design.md#maint-clean-02-discoverable-cleanup-skill-and-local-guidance).
  Acceptance: validate skill metadata/discovery and local links; pass the existing
  maintenance cases, project-local preview and documentation traceability checks.
  Evidence: [focused skill acceptance](features/disk-cleanup/validation.json):
  33 tests, metadata/discovery, syntax, links and traceability pass; local preview
  removed nothing. No scientific or hosted rebuild required or claimed.

<a id="task-dev-env-01"></a>
- [x] **DEV-ENV-01** Register a persistent namespaced checkout root.
  Requirements: [REQ-DEV-ENV-01](../requirements.md#req-dev-env-01).
  Dependencies: DEV-COMMANDS-01.
  Architecture: [environment owner](../architecture.md#development-checkout-environment).
  Files/acceptance: [design](features/project-environment/design.md).
  Evidence: [14 fixture/setup cases and host acceptance](features/project-environment/validation.json);
  syntax, links and traceability pass. Fresh login/interactive Bash loads the
  registered root; unchanged startup bytes/indexes are verified.

<a id="task-uigrid-01"></a>
- [x] **UIGRID-01** Convert and verify the numerical editor inventory. [REQ-UIGRID-01](../requirements.md#req-uigrid-01) · [Architecture](../architecture.md#numerical-configuration-editors) · [Owners and development plan](features/configuration-grids/design.md) · [Executed acceptance](features/configuration-grids/design.md#integrated-results).

<a id="task-wb-pnm-drop-01"></a>
- [ ] **WB-PNM-DROP-01** Admit dropped DS/US measurement files incrementally.
  Requirements: [REQ-PNM-DROP-01](../requirements.md#req-pnm-drop-01).
  Architecture: [incremental admission](../architecture.md#incremental-pnm-file-admission).
  Dependencies: [WB-COMBINED-01](#task-wb-combined-01), [UIU-QA-01](#task-uiu-qa-01).
  Implementation: [owner and transaction design](features/pnm-drop/design.md).
  Tests: [validation matrix](features/pnm-drop/design.md#verification).
  Check both **Drop files** labels when switching tabs. [Qt presentation test](../../apps/qt/tests/shell/tst_measurement_import.qml).
  Acceptance: Native incremental construction, lossless reopen, guarded errors,
  direction isolation and actual desktop review of the rejection grid in both themes.
  Evidence: [execution record](features/pnm-drop/validation.md).

<a id="task-wb-json-doc-01"></a>
- [x] **WB-JSON-DOC-01** Require companion documentation for each Workbench file contract change.
  Requirements: [REQ-WB-JSON-DOC-01](../requirements.md#req-wb-json-doc-01).
  Architecture: [file contract](../architecture.md#workbench-json-configuration-contract-version-1).
  Dependencies: none.
  Tests: [documented JSON round trip](../../crates/pnm-input/tests/cmts_wizard.rs).
  Implementation: [saved-workbench skill](../../skills/public-api/SKILL.md#saved-workbench-compatibility) and [file reference](../user/api/projects.md#downstream-cmts-wizard-fields).
  Acceptance: review the companion user or API guide alongside the implementation. For Workbench changes, compare the documented field names, examples, defaults and legacy behavior with native serialization and round-trip tests.
  Evidence: [wizard validation](features/downstream-cmts-wizard/design.md#step-validation-and-transmitter-admission).

<a id="task-ds-cmts-skip-01"></a>
- [x] **DS-CMTS-SKIP-01** Support downstream skip modulation in profile assignments.
  Requirements: [REQ-DS-CMTS-SKIP-01](../requirements.md#req-ds-cmts-skip-01).
  Architecture: [Downstream skip modulation](../architecture.md#downstream-skip-modulation).
  Dependencies: [DS-CMTS-WIZ-02](#task-ds-cmts-wiz-02).
  Implementation: [CMTS design](../../crates/ofdm/src/api/cmts.rs), [descriptor transport](../../crates/ofdm/src/transmission/plc/descriptors.rs), [receiver](../../crates/ofdm/src/transmission/plc/receiver_configuration/profile.rs), [wizard](../../apps/qt/qml/downstream/configuration/cmts/CmtsWizard.qml).
  Tests: [profile and PNM](../../crates/pnm-input/tests/cmts_wizard.rs), [received wire descriptors](../../crates/ofdm/tests/receiver_configuration.rs), [installed Python API](../../bindings/python/tests/test_namespaces.py), [native wizard](../../apps/qt/qml/validation/CmtsWizardReviewProbe.qml).
  Acceptance: verify range-relative alternating QAM, protected roles, odd/even bounds, both spacings, transmitter and receiver agreement, original PNM round trip, saved recipe compatibility and the two-field editor.
  Evidence: [skip modulation verification](features/downstream-cmts-wizard/design.md#skip-modulation).

<a id="task-ds-cmts-wiz-02"></a>
- [x] **DS-CMTS-WIZ-02** Check each wizard page and admit every synthetic transmitter profile.
  Requirements: [REQ-DS-CMTS-WIZ-02](../requirements.md#req-ds-cmts-wiz-02).
  Architecture: [wizard](../architecture.md#downstream-cmts-configuration-wizard).
  Dependencies: [DS-CMTS-WIZ-01](#task-ds-cmts-wiz-01).
  Implementation: [wizard transaction](../../apps/qt/src/bridge/workbench_file/cmts.rs).
  Tests: [native transaction and persistence](../../apps/qt/src/bridge/workbench_file/cmts_tests.rs) and [wizard review](../../apps/qt/qml/validation/CmtsWizardReviewProbe.qml).
  Acceptance: exercise every page, unchanged draft on rejection, default TX admission,
  invalid addresses, all profile descriptors, and preserved measured or saved identity. Verify direct first-page navigation, silent success, Check after edits, on-demand exclusion rows, red spans and role counts retained through edits and failures until Check succeeds.
  Revision: 2026-12-09. Verify individual carrier rows retain exact Hz across display-unit changes and expose density help on the label and field.
  Evidence: [advanced pilot controls](features/downstream-cmts-wizard/design.md#advanced-pilot-controls) and [verification](features/downstream-cmts-wizard/design.md#step-validation-and-transmitter-admission).

<a id="task-ds-cmts-wiz-01"></a>
- [x] **DS-CMTS-WIZ-01** Build and validate the downstream CMTS configuration wizard.
  Requirements: [REQ-DS-CMTS-WIZ-01](../requirements.md#req-ds-cmts-wiz-01).
  Architecture: [wizard owners](../architecture.md#downstream-cmts-configuration-wizard).
  Dependencies: [UIGRID-01](#task-uigrid-01), [UIU-QA-01](#task-uiu-qa-01).
  Implementation: [public construction](../../crates/ofdm/src/api/cmts.rs), [transaction](../../apps/qt/src/bridge/workbench_file/cmts.rs), [design](features/downstream-cmts-wizard/design.md).
  Tests: [geometry and binary round trips](../../crates/pnm-input/tests/cmts_wizard.rs), [transaction](../../apps/qt/src/bridge/workbench_file/cmts_tests.rs), [native wizard review](../../apps/qt/tests/cmts_wizard_review.py).
  Evidence: [verification](features/downstream-cmts-wizard/design.md#verification).
  Acceptance: compare both PLC references and spacings, protected assignments,
  native binary round trips, selective measurement retention, rejection and
  cancellation, Save/Open, installed Python, native UI and downstream regressions.
  Verify the lower-left CMTS Wizard action on Run and Profiles after Configure
  Workbench → New and the outer corner insets on the first and final wizard
  pages. [Configuration entry test](../../apps/qt/tests/tst_workbench.qml).
  Exercise field help and frequency unit changes through the existing draft,
  including the exact half-carrier PLC group center, automatic workstation
  timestamp, capture association and preservation across export and reopen.
  Verify the matched delay on step 4 at both spacings, including depth
  one, a changed prefix and roll-off invariance. Inspect the native timing
  page in desktop and compact layouts and check the single-column fallback. [Timing tests](../../crates/ofdm/tests/waveform_timing.rs).
  Check the Spectrum Analyzer two-symbol and usable-guard views against the
  native timing report at both spacings and after changing the draft CP/roll-off.
  Inspect the expanded allocation chart and protected-role legend in both themes.
  Exercise live geometry at both spacings, change bandwidth and carrier zero,
  and check invalid input clears old values. Toggle both PLC references and
  verify the 450 MHz first-carrier rejection, nearest valid reference and explicit
  acceptance. Compare mean data bandwidth and modulation rate with the native
  per-symbol pilot map for uniform and mixed loading at both spacings.
  Exercise one to eight profiles, unique IDs, switching, removal, ninth-profile
  rejection, multi-profile PNM decode and saved-project round trips. Check the
  **Export PNM** action label on the final review.
  Verify responsive review groups, access to the detailed values, and visible
  removal confirmation before Apply.

<a id="task-ui-freq-units-01"></a>
- [ ] **UI-FREQ-UNITS-01** Complete cross-direction frequency unit selection.
  Requirements: [REQ-UI-FREQ-UNITS-01](../requirements.md#req-ui-freq-units-01).
  Architecture: [numerical editors](../architecture.md#numerical-configuration-editors).
  Implementation: [shared picker](../../apps/qt/qml/shared/components/FrequencyUnitPicker.qml).
  Dependencies: [UIGRID-01](#task-uigrid-01).
  Tests: [unit conversion and hover help](../../apps/qt/tests/tst_tooltips.qml), [native wizard exercise](../../apps/qt/qml/validation/CmtsWizardReviewProbe.qml).
  Acceptance: change all three units for free entry, fixed choices
  and interval endpoints. Verify physical equality, invalid precision,
  draft preservation and Save/Open in both directions. The downstream CMTS
  portion is tracked by [DS-CMTS-WIZ-01](#task-ds-cmts-wiz-01).
  Evidence: [editor inventory and rollout](features/configuration-grids/design.md#frequency-allocation-units).

## Downstream channel estimation designer

<a id="task-ds-ced-a"></a>
- [x] **DS-CED-A** Define the source, model and API contract.
  Requirements: [REQ-DS-CED-01](../requirements.md#req-ds-ced-01).
  Architecture: [downstream designer](../architecture.md#downstream-channel-estimation-designer).
  Dependencies: none.
  Implementation: [owner](../../docs/development/features/ds-channel-designer/design.md).
  Tests: [verification owner](../../docs/development/features/ds-channel-designer/design.md).
  Acceptance: Reconcile source owners, limits, pinned DS echo rows and independent acceptance gates.
  Evidence: [delivery record](features/ds-channel-designer/design.md#planning-evidence).

<a id="task-ds-ced-b"></a>
- [x] **DS-CED-B** Implement bounded Rust response design.
  Requirements: [REQ-DS-CED-01](../requirements.md#req-ds-ced-01).
  Architecture: [downstream designer](../architecture.md#downstream-channel-estimation-designer).
  Dependencies: [DS-CED-A](#task-ds-ced-a).
  Implementation: [owner](../../crates/ofdm/src/api/channel/design.rs).
  Tests: [verification owner](../../crates/ofdm/tests/channel_design.rs).
  Acceptance: Verify independent vectors, source association, continuous FIR, limits, examples and generated Rust docs.
  Evidence: [planning](features/ds-channel-designer/design.md#planning-evidence) and [numerical validation](features/ds-channel-designer/design.md#rust-response-design-evidence).

<a id="task-ds-ced-c"></a>
- [x] **DS-CED-C** Expose the native Python companion.
  Requirements: [REQ-DS-CED-01](../requirements.md#req-ds-ced-01).
  Architecture: [downstream designer](../architecture.md#downstream-channel-estimation-designer).
  Dependencies: [DS-CED-B](#task-ds-ced-b).
  Implementation: [owner](../../bindings/python/src/channel.rs).
  Tests: [verification owner](../../bindings/python/tests/test_channel_design.py).
  Acceptance: Verify wheel installation, parity, errors, examples, typing and API docs.
  Evidence: [delivery record](features/ds-channel-designer/design.md#planning-evidence) and [installed-wheel evidence](features/ds-channel-designer/design.md#native-python-evidence).

<a id="task-ds-ced-d"></a>
- [x] **DS-CED-D** Integrate Qt and Workbench persistence.
  Requirements: [REQ-DS-CED-01](../requirements.md#req-ds-ced-01).
  Architecture: [downstream designer](../architecture.md#downstream-channel-estimation-designer).
  Dependencies: [DS-CED-C](#task-ds-ced-c).
  Implementation: [owner](../../apps/qt/qml/downstream/channel/ChannelFilterDialog.qml).
  Tests: [verification owner](../../crates/pnm-input/tests/workbench.rs).
  Acceptance: Inspect native plots, atomic Apply/Cancel, Save/Open, old projects and explicit MCE consent.
  Evidence: [delivery record](features/ds-channel-designer/design.md#planning-evidence) and [native Qt acceptance](features/ds-channel-designer/design.md#qt-designer-and-project-evidence).

<a id="task-ds-ced-e"></a>
- [x] **DS-CED-E** Verify receiver compensation and actual decoding.
  Requirements: [REQ-DS-CED-01](../requirements.md#req-ds-ced-01).
  Architecture: [downstream designer](../architecture.md#downstream-channel-estimation-designer).
  Dependencies: [DS-CED-D](#task-ds-ced-d).
  Implementation: [owner](../../crates/ofdm/src/api/full_loop.rs).
  Tests: [verification owner](../../crates/ofdm/tests/mce.rs).
  Acceptance: Compare applied, estimated and residual responses and real waveform/FEC results, preserving receiver independence.
  Evidence: [delivery record](features/ds-channel-designer/design.md#planning-evidence) and [receiver and decoder evidence](features/ds-channel-designer/design.md#receiver-compensation-and-scientific-evidence).

<a id="task-ds-ced-f"></a>
- [x] **DS-CED-F** Validate the release-independent delivery.
  Requirements: [REQ-DS-CED-01](../requirements.md#req-ds-ced-01).
  Architecture: [downstream designer](../architecture.md#downstream-channel-estimation-designer).
  Dependencies: [DS-CED-E](#task-ds-ced-e).
  Implementation: [owner](../../docs/development/features/ds-channel-designer/design.md).
  Tests: [verification owner](../../tools/validation/sw_qa.py).
  Acceptance: Execute applicable SW-QA, regressions and ARC range validation and verify milestone commits.
  Evidence: [delivery record](features/ds-channel-designer/design.md#planning-evidence) and [final acceptance](features/ds-channel-designer/design.md#final-validation-and-delivery).

<a id="task-ds-ced-pnm"></a>
- [ ] **DS-CED-PNM** Deferred synthetic downstream coefficient binary export.
  Requirements: [REQ-DS-CED-01](../requirements.md#req-ds-ced-01).
  Architecture: [downstream designer](../architecture.md#downstream-channel-estimation-designer).
  Dependencies: [DS-CED-F](#task-ds-ced-f) and verified coefficient-encoding evidence.
  Implementation: [PNM adapter](../../crates/pnm-input/src/lib.rs).
  Tests: [existing coefficient decoder tests](../../third-party/raven/pnm/crates/core/tests/test_cm_ds_ofdm_chan_estimate_coef.rs).
  Acceptance: Pin the wire revision, confirm synthetic metadata, grid and quantization, then compare new output with independent binary vectors and the existing decoder.
  Evidence: [export disposition](features/ds-channel-designer/design.md#export-disposition).

## US CMTS wizard

<a id="task-us-cmts-a"></a>
- [x] **US-CMTS-A** Map the guided upstream workflow.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [upstream wizard](../architecture.md#upstream-cmts-wizard).
  Dependencies: none.
  Implementation: [owner](../../docs/development/features/upstream-cmts-wizard/design.md).
  Tests: [verification owner](../../docs/development/features/upstream-cmts-wizard/design.md).
  Acceptance: Identify all seven owners, source boundaries and acceptance gates.
  Evidence: [Planning evidence](features/upstream-cmts-wizard/design.md#planning-evidence).

<a id="task-us-cmts-b"></a>
- [x] **US-CMTS-B** Admit detached candidates.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [upstream wizard](../architecture.md#upstream-cmts-wizard).
  Dependencies: [US-CMTS-A](#task-us-cmts-a).
  Implementation: [owner](../../crates/ofdma/src/configuration/builder/mod.rs).
  Tests: [verification owner](../../crates/ofdma/tests/basic_configuration.rs).
  Acceptance: Verify both spacings, field diagnostics, checked geometry and independent inspection.
  Evidence: [Detached preparation evidence](features/upstream-cmts-wizard/design.md#detached-preparation-evidence).

<a id="task-us-cmts-c"></a>
- [x] **US-CMTS-C** Provide native Python parity.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [upstream wizard](../architecture.md#upstream-cmts-wizard).
  Dependencies: [US-CMTS-B](#task-us-cmts-b).
  Implementation: [owner](../../bindings/python/src/upstream/simulation.rs).
  Tests: [verification owner](../../bindings/python/tests/test_upstream_basic.py).
  Acceptance: Compare installed-wheel results and rejection coordinates with native Rust.
  Evidence: [Installed native parity](features/upstream-cmts-wizard/design.md#installed-native-parity).

<a id="task-us-cmts-d"></a>
- [x] **US-CMTS-D** Implement guided Qt pages.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [upstream wizard](../architecture.md#upstream-cmts-wizard).
  Dependencies: [US-CMTS-C](#task-us-cmts-c).
  Implementation: [owner](../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml).
  Tests: [verification owner](../../apps/qt/tests/tst_upstream_wizard.qml).
  Acceptance: Inspect seven pages with both themes, 150% scaling and dependency invalidation.
  Evidence: [Native wizard pages](features/upstream-cmts-wizard/design.md#native-wizard-pages), [frame length help](features/upstream-cmts-wizard/design.md#frame-length-help) and [minislot override and grant help](features/upstream-cmts-wizard/design.md#minislot-override-and-grant-help).

<a id="task-us-cmts-e"></a>
- [x] **US-CMTS-E** Apply and persist accepted configuration.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [upstream wizard](../architecture.md#upstream-cmts-wizard).
  Dependencies: [US-CMTS-D](#task-us-cmts-d).
  Implementation: [owner](../../apps/qt/src/upstream/workbench/wizard.rs).
  Tests: [verification owner](../../apps/qt/tests/upstream_wizard_review.py).
  Acceptance: Exercise atomic Apply, failed admission, Cancel and separate-process reopen.
  Evidence: [Workbench restoration](features/upstream-cmts-wizard/design.md#workbench-restoration).

<a id="task-us-cmts-f"></a>
- [x] **US-CMTS-F** Verify upstream scientific delivery.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [upstream wizard](../architecture.md#upstream-cmts-wizard).
  Dependencies: [US-CMTS-E](#task-us-cmts-e).
  Implementation: [owner](../../crates/ofdma/src/api/session/basic.rs).
  Tests: [verification owner](../../crates/ofdma/tests/basic_configuration.rs).
  Acceptance: Compare actual recovery at both spacings and exercise existing DS and US clients.
  Evidence: [Waveform and decoder observations](features/upstream-cmts-wizard/design.md#waveform-and-decoder-observations).
<a id="task-usw-enh-a"></a>
- [x] **USW-ENH-A** Map regional constraints and measurement definitions.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [regional planning](../architecture.md#regional-upstream-wizard-planning).
  Dependencies: [US-CMTS-F](#task-us-cmts-f).
  Implementation: [owner](../../docs/development/features/upstream-cmts-wizard/design.md).
  Tests: [verification](../../tools/validation/integration_traceability.py).
  Acceptance: Trace page owners, constraints and throughput denominator.
  Evidence: [enhancement record](features/upstream-cmts-wizard/design.md#regional-channel-and-review-enhancements).

<a id="task-usw-enh-b"></a>
- [x] **USW-ENH-B** Admit regional channel placement and editable width.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [regional planning](../architecture.md#regional-upstream-wizard-planning).
  Dependencies: [USW-ENH-A](#task-usw-enh-a).
  Implementation: [owner](../../crates/ofdma/src/configuration/builder/geometry.rs).
  Tests: [verification](../../crates/ofdma/tests/basic_geometry.rs).
  Acceptance: Verify region limits, both spacings and saved legacy sources.
  Evidence: [enhancement record](features/upstream-cmts-wizard/design.md#regional-channel-and-review-enhancements), [regional geometry validation](features/upstream-cmts-wizard/design.md#regional-geometry-validation).

<a id="task-usw-enh-c"></a>
- [x] **USW-ENH-C** Project pilot patterns and synthetic grant summaries.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [regional planning](../architecture.md#regional-upstream-wizard-planning).
  Dependencies: [USW-ENH-B](#task-usw-enh-b).
  Implementation: [owner](../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml).
  Tests: [verification](../../apps/qt/tests/tst_upstream_wizard.qml).
  Acceptance: Inspect configured pilot cells and whole grant counts.
  Evidence: [enhancement record](features/upstream-cmts-wizard/design.md#regional-channel-and-review-enhancements), [validation evidence](features/upstream-cmts-wizard/design.md#pilot-and-grant-validation).

<a id="task-usw-enh-d"></a>
- [x] **USW-ENH-D** Render checked configuration and performance.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [regional planning](../architecture.md#regional-upstream-wizard-planning).
  Dependencies: [USW-ENH-C](#task-usw-enh-c).
  Implementation: [owner](../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml).
  Tests: [verification](../../apps/qt/tests/upstream_wizard_review.py).
  Acceptance: Render the checked plan and distinguish unavailable measures. Revision: 2026-12-10. Verify the labelled channel, per-IUC, throughput and grant review grids, including multi-valued rows and narrow widths.
  Evidence: [enhancement record](features/upstream-cmts-wizard/design.md#regional-channel-and-review-enhancements), [validation evidence](features/upstream-cmts-wizard/design.md#graphical-review-and-rate-validation), [review grids](features/upstream-cmts-wizard/design.md#channel-and-iuc-review-grids).

<a id="task-usw-enh-e"></a>
- [x] **USW-ENH-E** Validate native APIs, persistence, execution and layout.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [regional planning](../architecture.md#regional-upstream-wizard-planning).
  Dependencies: [USW-ENH-D](#task-usw-enh-d).
  Implementation: [owner](../../apps/qt/src/upstream/workbench/wizard.rs).
  Tests: [verification](../../apps/qt/tests/upstream_wizard_review.py).
  Acceptance: Reopen saved sources and execute both spacings.
  Evidence: [enhancement record](features/upstream-cmts-wizard/design.md#regional-channel-and-review-enhancements), [validation evidence](features/upstream-cmts-wizard/design.md#installed-and-graphical-acceptance).

<a id="task-usw-enh-f"></a>
- [x] **USW-ENH-F** Document the verified workflow and FEC provenance.
  Requirements: [REQ-US-CMTS-WIZARD](../requirements.md#req-us-cmts-wizard).
  Architecture: [regional planning](../architecture.md#regional-upstream-wizard-planning).
  Dependencies: [USW-ENH-E](#task-usw-enh-e).
  Implementation: [owner](../../docs/user/upstream/configuration.md).
  Tests: [verification](../../tools/validation/feature_documentation.py).
  Acceptance: Inspect screenshots and verify user instructions.
  Evidence: [enhancement record](features/upstream-cmts-wizard/design.md#regional-channel-and-review-enhancements), [validation evidence](features/upstream-cmts-wizard/design.md#user-guide-and-fec-acknowledgments).

<a id="task-us-fm-01"></a>
- [x] **US-FM-01** Plan and verify guarded FM exclusions in the upstream wizard.
  Requirements: [REQ-US-FM-01](../requirements.md#req-us-fm-01).
  Architecture: [FM exclusion](../architecture.md#fm-exclusion-in-the-upstream-channel-plan).
  Dependencies: [USW-ENH-F](#task-usw-enh-f). Reuses the existing [frequency unit picker](../../apps/qt/qml/shared/components/FrequencyUnitPicker.qml).
  Implementation: [geometry](../../crates/ofdma/src/configuration/builder/geometry.rs), [wizard](../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml).
  Tests: [Rust geometry](../../crates/ofdma/tests/basic_geometry.rs), [Python](../../bindings/python/tests/test_upstream_basic.py), [Qt](../../apps/qt/tests/tst_upstream_wizard.qml), [native review](../../apps/qt/tests/upstream_wizard_review.py).
  Acceptance: Verify both grids, clipping, alignment, conflicts, edit isolation, native review, saved Basic rows, reopened IUC execution and user instructions.
  Evidence: [FM validation on Linux](features/upstream-cmts-wizard/design.md#fm-validation-on-linux).

<a id="task-us-obw-01"></a>
- [x] **US-OBW-01** Link the channel bounds to a locked span, offer the closest contained fit and protect interval entry.
  Requirements: [REQ-US-OBW-01](../requirements.md#req-us-obw-01).
  Architecture: [upstream bandwidth lock](../architecture.md#upstream-bandwidth-lock).
  Dependencies: [US-FM-01](#task-us-fm-01).
  Implementation: [wizard](../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml), [interval rows](../../apps/qt/qml/upstream/WizardBands.qml), [native regional catalog](../../apps/qt/src/upstream/workbench/wizard.rs).
  Tests: [Qt](../../apps/qt/tests/tst_upstream_wizard.qml), [native review](../../apps/qt/qml/validation/UpstreamWizardReview.qml).
  Acceptance: Verify both directions, units, invalid drafts, empty and incomplete rows, both grids, FM recalculation, closest-fit confirmation and cancellation, save and reopen.
  Evidence: [Bandwidth lock](features/upstream-cmts-wizard/design.md#bandwidth-lock).

<a id="task-us-tab-edit-01"></a>
- [x] **US-TAB-EDIT-01** Edit the current upstream configuration from each workspace tab.
  Requirements: [REQ-US-TAB-EDIT-01](../requirements.md#req-us-tab-edit-01).
  Architecture: [Editing upstream configuration tabs](../architecture.md#editing-upstream-configuration-tabs).
  Dependencies: [US-CMTS-D](#task-us-cmts-d), [US-CMTS-E](#task-us-cmts-e).
  Implementation: [workspace](../../apps/qt/qml/upstream/OfdmaWorkspace.qml) and [wizard](../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml).
  Tests: [workspace](../../apps/qt/tests/upstream/tst_ofdma_workspace.qml) and [native wizard review](../../apps/qt/qml/validation/UpstreamWizardReview.qml).
  Acceptance: Verify tab entry, edit isolation, read-only safeguards, review and reapplication at both spacings after reopening.
  Evidence: [Tab editing validation](features/upstream-cmts-wizard/design.md#tab-editing-validation).

<a id="task-us-symbol-timing-01"></a>
- [x] **US-SYMBOL-TIMING-01** Show two upstream symbols, usable guard and cable reflection estimates on the Symbol timing page.
  Requirements: [REQ-US-SYMBOL-TIMING-01](../requirements.md#req-us-symbol-timing-01).
  Architecture: [Upstream symbol timing and echo protection](../architecture.md#upstream-symbol-timing-and-echo-protection).
  Dependencies: [US-CMTS-D](#task-us-cmts-d), [UI-SA-TIMING-02](#task-ui-sa-timing-02). [PHY I20 basis and owner map](features/upstream-cmts-wizard/design.md#upstream-symbol-timing-and-echo-protection).
  Implementation: [CM window](../../crates/ofdma/src/signal_processing/transmit_window.rs), [upstream facade](../../crates/ofdma/src/api/mod.rs), [Qt adapter](../../apps/qt/src/upstream/workbench/wizard.rs), [step 3](../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml), [timing page](../../apps/qt/qml/upstream/WizardSymbolTiming.qml), [shared plots](../../apps/qt/qml/shared/instruments/SymbolTimingCharts.qml), [registration](../../apps/qt/build.rs).
  Tests: [window vectors](../../crates/ofdma/tests/transmit_window.rs), [wizard QML](../../apps/qt/tests/tst_upstream_wizard.qml), [native review](../../apps/qt/tests/upstream_wizard_review.py), [downstream parity](../../apps/qt/tests/tst_workbench.qml).
  Acceptance: Verify both upstream FFTs, all supported prefix and roll-off pairs, zero roll-off, velocity-factor behavior, invalid draft recovery, downstream parity and compact and full-size native review. Document the timing and distance assumptions.
  Evidence: [Upstream timing validation](features/upstream-cmts-wizard/design.md#upstream-timing-validation).

<a id="task-rxmer-overlay-a"></a>
- [x] **RXMER-OVERLAY-A** Reuse assessment and ARC.
  Requirements: [REQ-RXMER-OVERLAY](../requirements.md#req-rxmer-overlay).
  Architecture: [Designer overlays](../architecture.md#rxmer-designer-modulation-overlays).
  Dependencies: [RXMER-DESIGN-01](#task-rxmer-design-01).
  Implementation: [owner](../../docs/development/features/rxmer-designer/design.md).
  Tests: [verification](features/rxmer-designer/design.md#modulation-overlay-owners).
  Acceptance: Audit both accepted configuration owners, association, plot and persistence boundaries.
  Evidence: [overlay record](features/rxmer-designer/design.md#modulation-overlay-owners).

<a id="task-rxmer-overlay-b"></a>
- [x] **RXMER-OVERLAY-B** Native overlay projections.
  Requirements: [REQ-RXMER-OVERLAY](../requirements.md#req-rxmer-overlay).
  Architecture: [Designer overlays](../architecture.md#rxmer-designer-modulation-overlays).
  Dependencies: [RXMER-OVERLAY-A](#task-rxmer-overlay-a).
  Implementation: [Rust projection](../../apps/qt/src/shared/presentation/loading_overlay.rs), [Designer bridge](../../apps/qt/src/bridge/rxmer_designer.rs).
  Tests: [verification](features/rxmer-designer/design.md#modulation-overlay-owners).
  Acceptance: Check original bin coordinates, grids, holes, mixed loading and bounded projection.
  Evidence: [overlay record](features/rxmer-designer/design.md#modulation-overlay-owners), [validation](features/rxmer-designer/design.md#modulation-overlay-milestone-b).

<a id="task-rxmer-overlay-c"></a>
- [x] **RXMER-OVERLAY-C** Downstream Designer overlays.
  Requirements: [REQ-RXMER-OVERLAY](../requirements.md#req-rxmer-overlay).
  Architecture: [Designer overlays](../architecture.md#rxmer-designer-modulation-overlays).
  Dependencies: [RXMER-OVERLAY-B](#task-rxmer-overlay-b).
  Implementation: [owner](../../apps/qt/qml/downstream/measurements/RxmerDesignerDialog.qml).
  Tests: [verification](features/rxmer-designer/design.md#modulation-overlay-owners).
  Acceptance: Check independent profiles and original/designed visibility on imported and synthetic sources.
  Evidence: [overlay record](features/rxmer-designer/design.md#modulation-overlay-owners), [validation](features/rxmer-designer/design.md#modulation-overlay-milestone-c).

<a id="task-rxmer-overlay-d"></a>
- [x] **RXMER-OVERLAY-D** Upstream Designer overlays.
  Requirements: [REQ-RXMER-OVERLAY](../requirements.md#req-rxmer-overlay).
  Architecture: [Designer overlays](../architecture.md#rxmer-designer-modulation-overlays).
  Dependencies: [RXMER-OVERLAY-C](#task-rxmer-overlay-c).
  Implementation: [owner](../../apps/qt/qml/upstream/UpstreamRxmerDesignerDialog.qml).
  Tests: [verification](features/rxmer-designer/design.md#modulation-overlay-owners).
  Acceptance: Check scheduled and unscheduled IUCs at both spacings with disjoint physical spans.
  Evidence: [overlay record](features/rxmer-designer/design.md#modulation-overlay-owners), [validation](features/rxmer-designer/design.md#modulation-overlay-milestone-d).

<a id="task-rxmer-overlay-e"></a>
- [x] **RXMER-OVERLAY-E** Integrated Designer acceptance.
  Requirements: [REQ-RXMER-OVERLAY](../requirements.md#req-rxmer-overlay).
  Architecture: [Designer overlays](../architecture.md#rxmer-designer-modulation-overlays).
  Dependencies: [RXMER-OVERLAY-D](#task-rxmer-overlay-d).
  Implementation: [owner](../../apps/qt/qml/shared/instruments/MeasurementPlot.qml).
  Tests: [verification](features/rxmer-designer/design.md#modulation-overlay-owners).
  Acceptance: Verify isolation, original bytes, navigation, native layouts, regressions and guides.
  Evidence: [overlay record](features/rxmer-designer/design.md#modulation-overlay-owners), [validation](features/rxmer-designer/design.md#modulation-overlay-milestone-e).

<a id="task-rxmer-overlay-f"></a>
- [x] **RXMER-OVERLAY-F** Compare RxMER with the gross-loading Shannon minimum.
  Requirements: [REQ-RXMER-OVERLAY](../requirements.md#req-rxmer-overlay), [REQ-IUC-PERF-03](../requirements.md#req-iuc-perf-03).
  Architecture: [Designer overlays](../architecture.md#rxmer-designer-modulation-overlays).
  Dependencies: [RXMER-OVERLAY-E](#task-rxmer-overlay-e).
  Implementation: [Rust projection](../../apps/qt/src/shared/presentation/loading_overlay.rs), [shared chart](../../apps/qt/qml/shared/instruments/MeasurementPlot.qml).
  Tests: [physical alignment](../../apps/qt/tests/tst_rxmer_designer.qml).
  Acceptance: Verify the QPSK and 16-QAM step heights against a 35 dB measurement, gaps and independent checks in both Designers, DS and US performance and historical comparisons.
  Evidence: [Shannon minimum review](features/rxmer-designer/validation.md#shannon-minimum-overlay).

## Scientific FEC impairment benchmark

<a id="task-fec-bench-a"></a>
- [x] **FEC-BENCH-A** Scientific methodology and ARC.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: none.
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Map each observable to an existing production owner and independent control. Verify the matrix, statistical policy and navigation.
  Evidence: [Methodology review](features/fec-benchmark/design.md#methodology-review).

<a id="task-fec-bench-b"></a>
- [x] **FEC-BENCH-B** Native execution and resumable reports.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-A](#task-fec-bench-a).
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Execute both directions, verify configuration and result identities, cancellation, resume, failure classification and native Python parity.
  Evidence: [Native runner validation](features/fec-benchmark/design.md#native-runner-validation).

<a id="task-fec-bench-c"></a>
- [x] **FEC-BENCH-C** Downstream flat RxMER characterization.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-B](#task-fec-bench-b).
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Run 25 and 50 kHz for every executable uniform loading, refine the measured waterfall and publish counted BCH/LDPC and BER results.
  Evidence: [Downstream flat characterization](features/fec-benchmark/design.md#downstream-flat-characterization).

<a id="task-fec-bench-d"></a>
- [x] **FEC-BENCH-D** Upstream flat RxMER characterization.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-B](#task-fec-bench-b).
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Run both spacings and each admitted loading, covering code families and shortening. Publish counted LDPC and BER results with grant geometry.
  Evidence: [Upstream flat characterization](features/fec-benchmark/design.md#upstream-flat-characterization).

<a id="task-fec-bench-e"></a>
- [x] **FEC-BENCH-E** Versioned scientific baselines.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-C](#task-fec-bench-c), [FEC-BENCH-D](#task-fec-bench-d).
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Verify input and output digests and independently reproduce accepted results before selecting regression points.
  Evidence: [Versioned baseline](features/fec-benchmark/design.md#versioned-baseline).

<a id="task-fec-bench-f"></a>
- [x] **FEC-BENCH-F** Fast scientific regression.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-E](#task-fec-bench-e).
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Exercise failure, transition and reliable regions. Detect injected discrepancies and record warm runtime in SW-QA.
  Evidence: [Fast scientific regression](features/fec-benchmark/design.md#fast-scientific-regression).

<a id="task-fec-bench-g"></a>
- [x] **FEC-BENCH-G** Frequency-selective and physical impairments.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-B](#task-fec-bench-b).
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Publish matched loading, throughput and error measurements across noise shapes, loading overrides and admitted echo and correction modes.
  Evidence: [Frequency-selective impairments](features/fec-benchmark/design.md#frequency-selective-impairments).

<a id="task-fec-bench-h"></a>
- [x] **FEC-BENCH-H** Publication and integrated acceptance.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-F](#task-fec-bench-f), [FEC-BENCH-G](#task-fec-bench-g).
  Implementation: [Methodology and production owners](features/fec-benchmark/design.md#reuse-and-measurement-ownership).
  Tests: [Sampling and evidence](features/fec-benchmark/design.md#sampling-and-evidence).
  Acceptance: Reproduce published figures from measured data, verify native consumers and SW-QA and resolve all mandatory matrix gaps.
  Evidence: [Publication and integrated validation](features/fec-benchmark/design.md#publication-and-integrated-validation).

<a id="task-fec-bench-theme"></a>
- [x] **FEC-BENCH-THEME** Publish system-aware BER reports.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-H](#task-fec-bench-h).
  Implementation: [Plot theme](../../tools/testing/fec_benchmark/plot_theme.py), [README](../../README.md#scientific-validation--fec-performance) and [report](features/fec-benchmark/design.md#report-display-and-test-system).
  Tests: [Report checks](features/fec-benchmark/design.md#report-display-and-test-system).
  Acceptance: Verify system theme selection, readable plots, preserved light files and measured inputs, and unchanged results in both directions.
  Evidence: [Theme and data verification](features/fec-benchmark/design.md#report-display-and-test-system).

<a id="task-fec-bench-win"></a>
- [x] **FEC-BENCH-WIN** Resolve installed scientific replay failures.
  Requirements: [REQ-FEC-BENCH-01](../requirements.md#req-fec-bench-01).
  Architecture: [Scientific benchmark](../architecture.md#scientific-fec-impairment-benchmark).
  Dependencies: [FEC-BENCH-H](#task-fec-bench-h).
  Implementation: [Native parity](../../tools/testing/native_api.py), [workflow](../../.github/workflows/ci.yml) and [scientific replay](../../tools/testing/fec_benchmark/shaped_replay.py).
  Tests: [Scientific checks](../../tools/validation/sw_qa.py) and [reproduction](features/fec-benchmark/design.md#installed-replay-investigation).
  Acceptance: Preserve v1 identities, receiver tolerances and negative controls. Enforce the approved one-step limit only on the four downstream cosine cases. Require diagnostic streams, smoke, fast and installed parity evidence on supported native hosts.
  Evidence: [Installed replay investigation](features/fec-benchmark/design.md#installed-replay-investigation) and [hosted acceptance](features/fec-benchmark/design.md#hosted-replay-acceptance).

## CPU FEC performance

<a id="task-cpu-fec-01"></a>
- [x] **CPU-FEC-01** Freeze reference and verify repeated controls.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [FEC-BENCH-B](#task-fec-bench-b).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Freeze reference and verify repeated controls with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-01).

<a id="task-cpu-fec-02"></a>
- [x] **CPU-FEC-02** Measure codec stages and PHY execution.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-01](#task-cpu-fec-01).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Measure codec stages and PHY execution with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-02).

<a id="task-cpu-fec-03"></a>
- [x] **CPU-FEC-03** Characterize correction and iteration limits.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-02](#task-cpu-fec-02).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Characterize correction and iteration limits with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-03).

<a id="task-cpu-fec-04"></a>
- [x] **CPU-FEC-04** Evaluate bounded LDPC reuse.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-03](#task-cpu-fec-03).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Evaluate bounded LDPC reuse with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-04).

<a id="task-cpu-fec-05"></a>
- [x] **CPU-FEC-05** Evaluate buffer ownership.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-04](#task-cpu-fec-04).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Evaluate buffer ownership with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-05).

<a id="task-cpu-fec-06"></a>
- [x] **CPU-FEC-06** Evaluate BCH encoding.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-05](#task-cpu-fec-05).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Evaluate BCH encoding with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-06).

<a id="task-cpu-fec-07"></a>
- [x] **CPU-FEC-07** Evaluate BCH decoding.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-06](#task-cpu-fec-06).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Evaluate BCH decoding with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-07).

<a id="task-cpu-fec-08"></a>
- [x] **CPU-FEC-08** Evaluate independent CPU workers.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-07](#task-cpu-fec-07).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Evaluate independent CPU workers with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-08).

<a id="task-cpu-fec-09"></a>
- [x] **CPU-FEC-09** Compare paired release timings.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-08](#task-cpu-fec-08).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Compare paired release timings with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-09).

<a id="task-cpu-fec-10"></a>
- [ ] **CPU-FEC-10** Qualify scientific equivalence and consumers.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-09](#task-cpu-fec-09).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Qualify scientific equivalence and consumers with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-10).

<a id="task-cpu-fec-11"></a>
- [x] **CPU-FEC-11** Publish measured figures and reproduction commands.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-10](#task-cpu-fec-10).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Publish measured figures and reproduction commands with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-11).

<a id="task-cpu-fec-12"></a>
- [x] **CPU-FEC-12** Audit scope, commits and outstanding acceptance.
  Requirements: [REQ-CPU-FEC-01](../requirements.md#req-cpu-fec-01).
  Architecture: [CPU FEC performance](../architecture.md#cpu-fec-performance).
  Dependencies: [CPU-FEC-11](#task-cpu-fec-11).
  Implementation: [Owners](features/cpu-fec/design.md#production-owners-and-method).
  Tests: [Native points](../../tools/testing/fec_benchmark/native_points.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Audit scope, commits and outstanding acceptance with matched inputs and recorded limits.
  Evidence: [Study](features/cpu-fec/design.md#cpu-fec-12).

## Upstream scientific replay

<a id="task-us-audit-01"></a>
- [x] **US-AUDIT-01** Verify identities and reproduce the complete discrepancy set.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [CPU-FEC-09](#task-cpu-fec-09).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Verify identities and reproduce the complete discrepancy set with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-01).

<a id="task-us-audit-02"></a>
- [x] **US-AUDIT-02** Compare upstream populations and matched controls.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-01](#task-us-audit-01).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Compare upstream populations and matched controls with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-02).

<a id="task-us-audit-03"></a>
- [x] **US-AUDIT-03** Trace the earliest differing samples and decisions.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-02](#task-us-audit-02).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Trace the earliest differing samples and decisions with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-03).

<a id="task-us-audit-04"></a>
- [x] **US-AUDIT-04** Separate userspace dispatch from random stream changes.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-03](#task-us-audit-03).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Separate userspace dispatch from random stream changes with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-04).

<a id="task-us-audit-05"></a>
- [x] **US-AUDIT-05** Replay isolated decoder inputs and check classifications.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-04](#task-us-audit-04).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Replay isolated decoder inputs and check classifications with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-05).

<a id="task-us-audit-06"></a>
- [ ] **US-AUDIT-06** Attribute each case with controlled substitutions.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-05](#task-us-audit-05).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Attribute each case with controlled substitutions with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-06).

<a id="task-us-audit-07"></a>
- [ ] **US-AUDIT-07** Document corrective decisions and reference policy.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-06](#task-us-audit-06).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Document corrective decisions and reference policy with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-07).

<a id="task-us-audit-08"></a>
- [ ] **US-AUDIT-08** Requalify science and measure release performance.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-07](#task-us-audit-07).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Requalify science and measure release performance with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-08).

<a id="task-us-audit-09"></a>
- [ ] **US-AUDIT-09** Publish evidence, plots and a bounded replay suite.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-08](#task-us-audit-08).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Publish evidence, plots and a bounded replay suite with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-09).

<a id="task-us-audit-10"></a>
- [ ] **US-AUDIT-10** Verify scope, history and remaining gates.
  Requirements: [REQ-US-AUDIT](../requirements.md#req-us-audit).
  Architecture: [Upstream scientific replay](../architecture.md#upstream-scientific-replay).
  Dependencies: [US-AUDIT-09](#task-us-audit-09).
  Implementation: [Owners](features/upstream-audit/design.md#owners).
  Tests: [Scientific replay](../../tools/testing/fec_benchmark/cpu_replay.py) and [codec tests](../../crates/fec-codec/tests).
  Acceptance: Verify scope, history and remaining gates with explicit evidence and limits.
  Evidence: [Investigation](features/upstream-audit/design.md#us-audit-10).
