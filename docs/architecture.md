# MERLIN architecture

<a id="docsis-ofdm-channel-sim-architecture"></a>

This is the maintained architecture for this repository. The
[implementation checklist](development/checklist.md) records completed work,
remaining requirements and the next implementation step.
The [development status](development/status.md) summarizes the current milestone,
recent evidence and remaining product scope.
The [simulation design index](user/simulation/README.md) links a separate
Mermaid-based user guide for each simulation component. Detailed equations and
examples live in the linked stage guides. The [development workspace](development/README.md)
links tracked [feature records](development/features/README.md). Private evidence
and generated artifacts live under ignored `docs/development/local/`.

Status describes the **current source checkout**, including work awaiting commit.
It does not imply a published release or external DOCSIS interoperability.
Review this document and the checklist at feature completion and each commit-message
request. Update affected design/status before supplying the command; partial work
remains unchecked until its implementation and validation are complete.
Checklist IDs use stable component/work-area prefixes, such as PLC, WAVE-TX, WAVE-RX and
RX-CONFIG, rather than temporary NEXT labels. Local numbering identifies work;
dependencies and current priority determine the next item to implement.

## Engineering guidance ownership

The integration lead reconciles the three original ARC documents for every
functional addition, modification and removal. The architecture owns boundaries
and decisions, the requirements register owns contracts, and the official
checklist owns delivery state. Detailed Qt tasks, designs and validation
receipts support these records. Preserve the original identities, executed
evidence and completion history through compatible revisions and retirement.
[REQ-COM-TRACE-01](requirements.md#req-com-trace-01) governs these changes.
[DEV-ARC-01](development/checklist.md#task-dev-arc-01) extends the existing
[documentation audit](development/checklist-review.md#repeatable-audit).

The [development-workflow skill](../skills/development-workflow/SKILL.md) owns
the Architecture → Requirements → Checklist → Implementation → Tests → Evidence → Acceptance
procedure and semantic reuse audit. For new or materially revised stages, link
overview labels to their canonical sections, name concrete implementation/test/
registration files as Add (planned), Edit or Reuse, and connect requirements to
dependent tasks and acceptance evidence. This extends navigation and traceability;
it does not replace existing module ownership or renumber historical work.

The [skill catalog](../skills/README.md) routes implementation-specific rules.
[External-change review](../skills/external-change-review/SKILL.md) owns unfamiliar
candidate review while preserving the index and unrelated work. Evidence/freshness
records remain with their feature owner under the
[evidence procedure](../skills/development-workflow/references/evidence.md).
The [adoption design](development/features/engineering-guidance/design.md) records
the selective foundation baseline and overrides. This is documentation ownership;
no simulation, API, UI, dependency or delivery boundary changes.

The [common command page](development/commands.md) owns recurring user-facing
shell recipes; the [common-commands skill](../skills/common-commands/SKILL.md)
keeps them aligned with existing helpers. Detailed Qt, cleanup and Git contracts
remain with their current owners. See
[REQ-DEV-COMMANDS-01](requirements.md#req-dev-commands-01) and
[DEV-COMMANDS-01](development/checklist.md#task-dev-commands-01).

### Upstream guidance migration

The [source-skill migration record](development/features/upstream-skills/design.md)
maps all pinned source skills to existing MERLIN owners. The
[signal-processing reference](../skills/docsis-signal-processing/references/upstream.md)
owns direction-specific upstream scientific contracts; the
[testing reference](../skills/scientific-testing/references/upstream.md) owns their
acceptance method; the [paired API reference](../skills/public-api/references/paired-api.md)
owns API design/parity review. Existing PHY editions and local discovery links
are reused. This skill migration changed guidance only; current runtime ownership
and MERLIN acceptance are tracked in the unified backend sections below.

## Requirements and historical evidence ownership

The [engineering index](README.md) connects each signal path to its inputs,
instruments, [validation](user/validation/README.md) and paired APIs. The
[public guide requirement](requirements.md#doc-brand-06) keeps release choices
and first experiments in the overview. Scientific methods, accepted results
and limitations remain with the original feature owners. Installed guides
distinguish packaged resources from repository-only evidence.
[Scope and preservation](development/features/readme-workbench-diagram/design.md#engineering-reading-paths)
extend the [existing checklist](development/checklist.md#task-doc-brand-06).

The [approved functional documentation organization](development/features/unified-backend/source-review.md#functional-ownership-after-doc-org-01) is delivered by
[DOC-ORG-01](development/checklist.md#doc-org-01). Active feature records own detailed
contracts; the three canonical documents and original historical acceptance keep
their authority. Frozen source references remain evidence, not current support.

The [requirements baseline](requirements.md#detailed-downstream-contract-register)
records existing downstream behavior at stage, API and adapter granularity.
Existing task/feature requirement IDs remain stable. The official checklist owns
overall progress; its subordinate UI checklist owns detailed presentation states.
The [backfill design](development/features/downstream-requirements/design.md)
maps those contracts to current modules, maintained tests and historical records.
It adds traceability without replacing stage definitions or acceptance history.

Historical records describe their original checkout/platform and can contain
superseded pending states. Later named refinements govern current behavior;
neither a test path nor a prior source-repository pass establishes a new run.
Missing execution records stay explicit coverage gaps with targeted acceptance
tasks. Original completed tasks retain their marks while those gaps remain open.
DS-REQ-01 closes documentation backfill only. DS-GAP-01..03 now have
[scoped current or recovered evidence](development/features/unified-backend/baseline.md).
All applicable unified-workspace gates must close before final backend acceptance. Broader
native/installed/hosted checks retain their existing separate task owners.

The [current backend master prompt](development/backend-integration-master-guide.md)
is preserved verbatim alongside the earlier integration guide. Its
[clause review](development/features/unified-backend/master-prompt-review.md)
maps every heading to this architecture, canonical requirements and delivery gates.
[INT-PLAN-01](development/checklist.md#int-plan-01) accepts this preflight only;
it does not accept new runtime capabilities or namespace decisions. New explicit
contracts are [REQ-COM-API-07](requirements.md#req-com-api-07),
[REQ-COM-API-08](requirements.md#req-com-api-08),
[REQ-COM-API-09](requirements.md#req-com-api-09),
[REQ-COM-TRACE-01](requirements.md#req-com-trace-01) and
[REQ-COM-TRACE-02](requirements.md#req-com-trace-02).
Implementation records must carry all fourteen evidence fields described in the
review. Existing historical acceptance is retained with its original evidence
precision; missing candidate/test/command details remain gaps, never invented passes.

These ownership and evidence rules extend to every functional change, including scientific algorithms, Qt, headless APIs, serialization and supporting tools. The integration lead verifies both directions of the requirement and task links and records actual test evidence before accepting a milestone. [Permanent process requirement](requirements.md#req-com-trace-01) · [Engineering guidance](development/checklist.md#task-dev-guide-01) · [Recurring audit](development/checklist-review.md#repeatable-audit).

## Unified backend integration

Delivery gates: [INT-DOC-01](development/checklist.md#int-doc-01).

This section is the authoritative **integration design** alongside the unchanged
implemented downstream architecture below. The source review is pinned to
`69b38071cd3ebebc4eb96849f82b7871ab8da5ec`; MERLIN baseline is
`fa26de619b5d28a442c42e46ad1ed19262a9d08a`. That initial documentation checkpoint
contained no upstream runtime. The first additive implementation now supplies
[standalone upstream LDPC](development/features/unified-backend/fec-validation.md)
in the existing FEC crate. Shared FFT/PRBS15 kernels now have a numerical leaf in
`crates/dsp`, with passing [consumer acceptance](development/features/signal-processing/validation.md). Upstream PHY
now includes an independent typed engine/session with local
[synthetic backend acceptance](development/features/ofdma/design.md#session-and-core-acceptance).
Capture adapters, Rust/native Python APIs and directional CLI now have local
acceptance. Tooling and full unified regressions, including unchanged downstream Qt
compatibility, now pass locally. Final documentation/backend review is accepted
within the declared scope; the official checklist owns completion. The [regression record](development/features/unified-backend/validation.md#int-reg-01-complete-unified-workspace-regression)
retains exact candidates, executed cases and platform/security boundaries.
Source acceptance
reports are historical evidence, never MERLIN integration passes. The
[requirements baseline](requirements.md), [integration checklist](development/checklist.md#unified-backend-integration)
and [document dispositions](development/features/unified-backend/source-review.md)
provide behavior, delivery status and provenance respectively.

### Unified crate ownership

Delivery gates: [INT-LICENSE-01](development/checklist.md#int-license-01).

| Component | Current owner | Integration design and compatibility |
| --- | --- | --- |
| Unified Rust root | `crates/merlin`, Cargo/library `merlin` | Implemented thin facade; only re-export direction APIs and common contracts. No scientific implementation or core dependency back to this facade. |
| Common API contracts | `crates/phy-api`, Cargo `merlin-api` / library `merlin_api` | Implemented leaf; shared cancellation query/control, existing error categories and retained-resource quantities. Directional limits/reports/errors remain directional; ownership walker support stays outside the facade. |
| Downstream PHY | `crates/ofdm`, Cargo `docsis-ofdm-fec` | Retain package, public imports, control channels, interleavers, waveform, received configuration and report schemas. |
| Common FEC | `crates/fec-codec` | `src/upstream_ldpc/` now owns upstream definitions/codec and independent source tests; existing BCH, downstream LDPC, shortening, NCP and PLC remain. |
| Generic DSP | `crates/dsp`, Cargo `merlin-dsp`; existing directional numerical owners retained | Shared centered unitary 2K/4K/8K FFT and one-step PRBS15 recurrence; downstream wrappers preserve geometry/errors/state. Independent/frozen equivalence and hot-path measurements precede consumer rewiring; INT-DSP-01 now has passing consumer acceptance. No generic channel/QAM/measurement state extraction. |
| Upstream PHY | `crates/ofdma`, package `docsis-ofdma` | Independent typed configuration, TX/channel/received-only RX, bounded session, strict versioned document admission and instruments are implemented; Rust/native Python/CLI consumers pass local acceptance. Full unified local regression passes; supported scope and wider platform boundaries remain explicit. |
| Native measurement input | `crates/pnm-input` | Implemented `src/upstream/` owns bounded binary admission and complete measured association; core accepts an immutable typed handoff and retains original provenance. |
| CLI | `crates/cli`, executable `ofdm-fec` | Implemented upstream operations via facade/native input; retain every existing command and output contract. No second executable. |
| Native Python | `bindings/python`, package `merlin` | One private `_native` extension and real downstream/upstream/common modules; existing imports/exports retain identity. No second distribution or Python science. |
| Qt | `apps/qt` | Existing downstream presentation stays unchanged; upstream UI implementation is outside this backend integration. |

**Current dependency direction:** native Python → facade with optional
`native-input` → `pnm-input`; CLI → facade and `pnm-input`. The CLI also retains
its direct downstream dependency for existing handlers. Base facade defaults and
independent direction features are unchanged. Native input enables both PHY
adapters and re-exports existing contracts without scientific implementation.
Both independent PHYs → common API/DSP/FEC leaves;
`pnm-input` → downstream/upstream APIs, common API contracts and exact pinned `pnm`.
The independent Qt adapter retains its current dependencies.
The downstream `pnm-input` Cargo feature is not a dependency back to the adapter.

**Implemented dependency direction:**

```mermaid
flowchart TD
    CLI[Existing CLI] --> ROOT[merlin facade]
    PY[Existing native Python adapter] --> ROOT
    ROOT --> DS[Downstream PHY]
    CLI --> DS
    ROOT --> US[Upstream PHY]
    ROOT --> API[merlin-api contracts]
    DS --> API
    US --> API
    ROOT -->|optional native-input| INPUT[Native PNM input adapter]
    CLI --> INPUT
    INPUT --> DS
    INPUT --> US
    INPUT --> API
    INPUT --> PNM[Exact pinned PNM decoder]
    DS --> FEC[Common FEC mechanisms and separate code definitions]
    US --> FEC
    DS --> DSP[Shared numerical DSP kernels]
    US --> DSP
```

No core PHY/FEC/DSP depends on CLI, Python, Qt, native input adapter or another
checkout. There is no cycle from PHY back to `pnm-input`. The planned API modules
live with their respective PHY ownership; the selected literal public root uses the thin facade described below.
All scientific algorithms/dependencies remain safe Rust. Optional downstream
analysis-only builds and existing feature behavior remain supported.

### Unified shared DSP and FEC

Active feature detail: [FEC mechanisms and distinct code families](development/features/fec/design.md)
and [shared numerical conventions](development/features/signal-processing/design.md).
Their initial documentation acceptance was separate from the executed DSP
consumer acceptance linked below.

Delivery gates: [INT-REUSE-01](development/checklist.md#int-reuse-01), [INT-FEC-01](development/checklist.md#int-fec-01), [INT-DSP-01](development/checklist.md#int-dsp-01).

Shared numerical evidence is recorded in [DSP integration validation](development/features/signal-processing/validation.md).
`merlin_dsp::transform::{TransformPlan,TransformSize}` owns only bounded array math;
downstream `waveform::transform` retains mode selection and exact error mapping.
`merlin_dsp::prbs15::step` owns one recurrence transition; source owners retain
seed/absolute position, resource validation, identity and independent verifier policy.
Both PHY wrappers now use these kernels through their accepted migration gates. The
[frozen former-kernel fixture](../crates/dsp/tests/support/legacy_transform.rs)
is test-only equivalence evidence, separate from independent Fourier/PRBS checks.

FEC mechanisms may share sparse adjacency, systematic encoder plans, bounded
decoder setup/iteration accounting and syndrome operations only where semantics
match. Upstream code definitions remain independently source-checked: long
N=16200/K=14400, medium N=5940/K=5040 and short N=1120/K=840. Their matrices
must not be replaced by downstream definitions of matching dimensions. Ordinary
upstream scheduled data has neither downstream BCH nor ranging-only puncturing.
Preserve shortened known-zero consistency separately from convergence/parity and
original payload truth. `fec-codec` remains usable without modulation/channel models.

The first additive backend implementation is
`crates/fec-codec/src/upstream_ldpc/{definitions,codec,error,mod}.rs`, with
independent `tests.rs` and `tests/{oracle,source_audit,source_fixtures}.rs`.
It reuses the existing private sparse plan through a byte-buffer operation;
the downstream GF2 operation and existing root codec imports remain unchanged.
This describes the first standalone codec checkpoint. Subsequent grant selection,
upstream transport and native Python delivery have their own accepted integration
records in the unified sections. Existing
[downstream codec tests](../crates/fec-codec/tests/codec.rs),
[normative checks](../crates/fec-codec/tests/normative.rs) and
[shortening tests](../crates/fec-codec/tests/shortening_codec.rs) remain.

DSP candidates are FFT/IFFT, complex representation, distance/LLR arithmetic,
noise/FIR/phase kernels, power accumulation and PRBS primitives. Compare exact
normalization, phase/bin/bit ordering, seeds, continuity, allocation and execution
cost before sharing. Equal names, orders or dimensions are insufficient. Retain
PHY-specific pilots, labeling, resource/grant state, CP/window/burst assembly and
receiver state machines. If extraction is justified, use proposed
`crates/dsp/src/{complex,transform,modulation,channel,noise,measurements}.rs` with
`crates/dsp/tests/equivalence.rs`; otherwise document direct local reuse. These
are concrete candidate paths, not installed modules or permission for empty stubs.
INT-REUSE-01 must settle the mapping before changing numerical owners; INT-DSP-01
accepts a justified no-new-crate decision too. Benchmark changed hot kernels and
preserve downstream re-exports/results without regenerating golden vectors.

### Unified downstream processing

The existing [module boundaries](#modules-and-stage-boundaries) and
[transmission/receiver flow](#transmission-and-receiver-flow) remain authoritative
for implemented downstream behavior. Source → BCH/LDPC → downstream bit processing,
packing/NCP, randomization/QAM and time/frequency interleaving → pilots/PLC physical
assembly → IFFT/prefix/window → channel → RX framing/FFT/estimation → inverse
resource/interleaving/demapping → received NCP boundaries → LDPC/BCH → independent
source comparison retains its existing order and startup/drain semantics.

Current owners are `crates/ofdm/src/transmission/`, `signal_processing/`,
`simulation/`, `scenario/`, `profile/` and `api/`. Preserve control/data distinctions,
null/excluded carriers, captured profiles and established receiver modes. Regression
anchors include [payload transport](../crates/ofdm/tests/payload_transport.rs),
[waveform integration](../crates/ofdm/tests/waveform_integration.rs),
[receiver configuration](../crates/ofdm/tests/receiver_configuration.rs) and
[public paths](../crates/ofdm/tests/public_paths.rs); INT-REG-01 requires the full
relevant suites, not only these representative files.

### Unified upstream configuration and source

Active feature detail: [OFDMA configuration, grants and source](development/features/ofdma/configuration.md).

Delivery gates: [INT-US-CONFIG-01](development/checklist.md#int-us-config-01).

Registered `docsis-ofdma` (`docsis_ofdma`) in `crates/ofdma` now owns the typed
foundation. `crates/ofdma/src/configuration/` owns UCD/IUC, represented MAP/grant,
profile/resource/loading and separately validated TX/RX projections. Generic
versioned JSON, captured UCD inspection and actual execution support are distinct.
Retain inspectable optional/reserved controls without claiming ranging/probing
execution. Configuration load/preview is idle and atomic. Source format tags must
be explicitly translated/versioned; renaming product identity must not relabel
raw original bytes or silently accept an incompatible schema.

The independent member is registered in `Cargo.toml` with `crates/ofdma/Cargo.toml` and
`crates/ofdma/src/lib.rs`. Concrete configuration owners are
`crates/ofdma/src/configuration/ucd/{mod,channel,controls,profiles}.rs` and
`crates/ofdma/src/configuration/{grant,profile,waveform}.rs`; shared resource
planning uses `crates/ofdma/src/resources/{grid,permutation,pilot_patterns}.rs`
and `crates/ofdma/src/grant/{mod,plan,fec_selection}.rs`. These owners are now
implemented. Versioned document admission and the complete idle session are now
accepted within INT-US-CONFIG-01 after the typed reference milestone.

`crates/ofdma/src/source/{prbs15,verifier}.rs` owns continuous source and
independent verification. Grant boundaries reset the 23-bit PHY randomizer, not
PRBS15. Source accounting separates meaningful data, information-fill ones,
shortening zeros, parity and zero grant pad; invalid/backpressured work consumes
no extra source. The verifier alone receives original truth, checks positions/
coverage and preserves failed recovered decisions. Reuse the existing PRBS only
after exact recurrence, seed, phase, bit order and chunk equivalence checks.
Existing tests: `crates/ofdma/tests/{configuration,grant_plan,prbs,upstream_pilots,upstream_interleaving}.rs`.
Document admission tests `crates/ofdma/tests/configuration_json.rs` now pass locally.
See [the implementation record](development/features/ofdma/design.md#int-us-config-01-typed-foundation).

### Unified upstream processing order

Active feature detail: [OFDMA transmitter](development/features/ofdma/transmitter.md)
and [OFDMA receiver](development/features/ofdma/receiver.md), with their exact
requirement/task/module/test boundaries.

Delivery gates: [INT-US-TX-01](development/checklist.md#int-us-tx-01), [INT-US-RX-01](development/checklist.md#int-us-rx-01).

Typed upstream TX composition is implemented, with stage tests recorded in
[the implementation record](development/features/ofdma/design.md#int-us-tx-01-transmitter-implementation-unit).
Combined CONFIG/TX acceptance now passes the document/session gates.
Typed channel transport and restricted residual playback are implemented with
[local channel evidence](development/features/ofdma/design.md#int-us-ch-01-channel-implementation-unit).
Normal received-only RX composition now has
[local stage and internal loop evidence](development/features/ofdma/design.md#int-us-rx-01-received-only-receiver-implementation-unit).
Document/session, synthetic stage, adapter and full unified regression acceptance
now pass locally; standalone LDPC
encoding/decoding now has the codec owners and acceptance identified below. The retained
[stage contracts](development/features/unified-backend/references/upstream-stage-contracts.md)
preserve detailed scientific definitions, source equations/tables, reference
planes and limitations at the pinned source revision. That reference is historical;
local ownership and any deliberate adaptations are controlled here.

```mermaid
flowchart LR
    S[Continuous PRBS source] --> T1[Grant plan and upstream LDPC]
    T1 --> T2[Grant randomizer then QAM and joint resource framing]
    T2 --> T3[Pre-Eq C then IFFT and sample assembly]
    T3 --> CH[Response H then residual then timing/phase]
    CH --> R1[Configured framing then useful window and FFT]
    R1 --> R2[Received-pilot effective-channel estimate and equalization]
    R2 --> R3[Inverse resources then soft demap and derandomization]
    R3 --> R4[Restore shortening then LDPC and deframe]
    R4 --> V[Independent original-bit comparison]
    S -. expected truth only .-> V
```

The linked stage index below is the complete eight-TX/six-channel/nine-RX
inventory. Fused numerical implementations must preserve these observable
boundaries, representations and state/identity semantics. A source stage checked
as implemented does not check its MERLIN integration task.

| Stage | Representation boundary |
| --- | --- |
| [US-TX-01: Grant framing and FEC selection](#us-tx-01-grant-framing-and-fec-selection) | Information/source → grant plan |
| [US-TX-02: LDPC encoding and shortening](#us-tx-02-ldpc-encoding-and-shortening) | Grant plan → encoded retained bits |
| [US-TX-03: Grant-seeded PHY randomization](#us-tx-03-grant-seeded-phy-randomization) | Encoded bits → randomized grant bits |
| [US-TX-04: Cell words and upstream QAM](#us-tx-04-cell-words-and-upstream-qam) | Randomized bits → labeled loaded cells |
| [US-TX-05: Pilots, resources and joint interleaving](#us-tx-05-pilots-resources-and-joint-interleaving) | Loaded cells/pilots → role-scaled physical bins |
| [US-TX-06: CM Pre-Eq](#us-tx-06-cm-pre-eq) | Physical bins → Pre-Eq-corrected bins |
| [US-TX-07: Centered unitary IFFT](#us-tx-07-centered-unitary-ifft) | Corrected bins → useful time samples |
| [US-TX-08: Prefix, window and sample assembly](#us-tx-08-prefix-window-and-sample-assembly) | Useful samples → indexed burst/guards |
| [US-CH-01: Indexed sample admission](#us-ch-01-indexed-sample-admission) | Indexed samples → validated admitted blocks |
| [US-CH-02: Exact unity transport](#us-ch-02-exact-unity-transport) | Admitted samples → exact transport |
| [US-CH-03: Physical channel response](#us-ch-03-physical-channel-response) | Transport samples → causal response samples |
| [US-CH-04: AWGN and restricted RxMER residuals](#us-ch-04-awgn-and-restricted-rxmer-residuals) | Response samples → residual-impaired samples |
| [US-CH-05: Integer timing, phase and CFO](#us-ch-05-integer-timing-phase-and-cfo) | Impaired samples → timing/phase/CFO samples |
| [US-CH-06: Output and passive observations](#us-ch-06-output-and-passive-observations) | Indexed output → RX delivery/passive observations |
| [US-RX-01: Configured burst framing and timing](#us-rx-01-configured-burst-framing-and-timing) | Received indexed blocks → framed intervals |
| [US-RX-02: Useful-symbol extraction](#us-rx-02-useful-symbol-extraction) | Frames → complete useful windows |
| [US-RX-03: Centered unitary FFT](#us-rx-03-centered-unitary-fft) | Useful windows → raw physical bins |
| [US-RX-04: Received-pilot estimation and equalization](#us-rx-04-received-pilot-estimation-and-equalization) | Received pilots/bins → effective estimate/corrected cells |
| [US-RX-05: Resource extraction and inverse interleaving](#us-rx-05-resource-extraction-and-inverse-interleaving) | Physical cells → ordered grant cells |
| [US-RX-06: Soft QAM demapping](#us-rx-06-soft-qam-demapping) | Cells → finite MSB-first soft bits |
| [US-RX-07: Soft PHY derandomization](#us-rx-07-soft-phy-derandomization) | Soft bits → derandomized coded metrics |
| [US-RX-08: Shortening restoration and LDPC decoding](#us-rx-08-shortening-restoration-and-ldpc-decoding) | Retained metrics → actual LDPC decisions/status |
| [US-RX-09: Information deframing](#us-rx-09-information-deframing) | Decoded information → meaningful decisions/coverage |

### US-TX-01: Grant framing and FEC selection

Grant framing must derive coded capacity and the upstream codeword sequence from accepted resources/loading while separating meaningful bytes, information-fill ones, shortening zeros, parity and zero grant pad.

Implemented owner: `crates/ofdma/src/grant/plan.rs`; acceptance tests: `crates/ofdma/tests/grant_plan.rs`.
Requirement: [REQ-US-TX-01](requirements.md#req-us-tx-01); delivery: **INT-US-TX-01**.

### US-TX-02: LDPC encoding and shortening

Encoding must use the selected source-verified upstream long/medium/short LDPC family with systematic order and exact shortening semantics. All three code families must pass source audit and codec acceptance before dependent waveform implementation.

Implemented standalone owner: `crates/fec-codec/src/upstream_ldpc/codec.rs`;
acceptance tests: `crates/fec-codec/src/upstream_ldpc/tests.rs` and
`crates/fec-codec/src/upstream_ldpc/tests/source_audit.rs`.
[Codec acceptance](development/features/unified-backend/fec-validation.md)
precedes integration with the planned upstream transport.
Requirement: [REQ-US-TX-02](requirements.md#req-us-tx-02); delivery: **INT-FEC-01**.

### US-TX-03: Grant-seeded PHY randomization

PHY randomization must use the defined 23-bit grant seed, first-bit/tap convention and per-grant reset over exactly the transmitted bit positions.

Implemented owner: `crates/ofdma/src/bit_processing/randomizer.rs`; acceptance tests: `crates/ofdma/tests/randomization.rs`.
Requirement: [REQ-US-TX-03](requirements.md#req-us-tx-03); delivery: **INT-US-TX-01**.

### US-TX-04: Cell words and upstream QAM

QAM mapping must form MSB-first cell words in accepted visit order using exact upstream labels, normalization and role-dependent loading.

Implemented owner: `crates/ofdma/src/signal_processing/qam.rs`; acceptance tests: `crates/ofdma/tests/qam_mapping.rs`.
Requirement: [REQ-US-TX-04](requirements.md#req-us-tx-04); delivery: **INT-US-TX-01**.

### US-TX-05: Pilots, resources and joint interleaving

OFDMA framing must apply the accepted pilot pattern, known signs, role/loading plan, block partitioning and joint interleaving/address order.

Implemented owner: `crates/ofdma/src/transmitter/framing.rs`; acceptance tests: `crates/ofdma/tests/upstream_interleaving.rs`.
Requirement: [REQ-US-TX-05](requirements.md#req-us-tx-05); delivery: **INT-US-TX-01**.

### US-TX-06: CM Pre-Eq

Pre-EQ must apply one accepted complex corrective bank after role scaling and before IFFT, preserving the distinction between C and injected H.

Implemented owner: `crates/ofdma/src/signal_processing/pre_eq.rs`; acceptance tests: `crates/ofdma/tests/pre_eq.rs`.
Requirement: [REQ-US-TX-06](requirements.md#req-us-tx-06); delivery: **INT-US-TX-01**.

### US-TX-07: Centered unitary IFFT

IFFT must transform complete accepted 2K/50 kHz or 4K/25 kHz physical grids at 102.4 Msamples/s using the defined centered unitary convention.

Implemented owner: `crates/ofdma/src/signal_processing/transform.rs`; acceptance tests: `crates/ofdma/tests/transforms.rs`.
Requirement: [REQ-US-TX-07](requirements.md#req-us-tx-07); delivery: **INT-US-TX-01**.

### US-TX-08: Prefix, window and sample assembly

Sample assembly must apply the specified CP/RP, cyclic extension, taper and overlap while retaining exact useful/prefix origins, burst edges, tails and explicit guards.

Implemented owner: `crates/ofdma/src/transmitter/assembly.rs`; acceptance tests: `crates/ofdma/tests/tx_framing.rs`.
Requirement: [REQ-US-TX-08](requirements.md#req-us-tx-08); delivery: **INT-US-TX-01**.

### US-CH-01: Indexed sample admission

Channel admission must validate finite indexed sample blocks, clock, identities, continuity and budgets before changing state.

Implemented owner: `crates/ofdma/src/channel/stream.rs`; acceptance tests: `crates/ofdma/tests/channel_models.rs`.
Requirement: [REQ-US-CH-01](requirements.md#req-us-ch-01); delivery: **INT-US-CH-01**.

### US-CH-02: Exact unity transport

Initial unity transport must preserve sample bit patterns and metadata exactly without impairments or random draws.

Implemented owner: `crates/ofdma/src/channel/stream.rs`; acceptance tests: `crates/ofdma/tests/channel_models.rs`.
Requirement: [REQ-US-CH-02](requirements.md#req-us-ch-02); delivery: **INT-US-CH-01**.

### US-CH-03: Physical channel response

The response extension must apply the declared causal synthetic complex FIR without implicit normalization, circular wrap or per-symbol resets.

Implemented owner: `crates/ofdma/src/channel/stream.rs`; acceptance tests: `crates/ofdma/tests/channel_models.rs`.
Requirement: [REQ-US-CH-03](requirements.md#req-us-ch-03); delivery: **INT-US-CH-01**.

### US-CH-04: AWGN and restricted RxMER residuals

Residual synthesis must offer explicit Off, sample-AWGN and restricted RxMER-derived modes using separate deterministic noise state and declared reference power.

Implemented owner: `crates/ofdma/src/channel/residual.rs`; acceptance tests: `crates/ofdma/tests/rxmer_channel.rs`.
Requirement: [REQ-US-CH-04](requirements.md#req-us-ch-04); delivery: **INT-US-CH-01**.

### US-CH-05: Integer timing, phase and CFO

The timing extension must implement only the designed integer delay, constant phase and CFO with emitted-sample-clock continuity.

Implemented owner: `crates/ofdma/src/channel/stream.rs`; acceptance tests: `crates/ofdma/tests/channel_models.rs`.
Requirement: [REQ-US-CH-05](requirements.md#req-us-ch-05); delivery: **INT-US-CH-01**.

### US-CH-06: Output and passive observations

Channel output must retain indexed samples and bounded passive observations while separating diagnostics from legitimate RX inputs.

Add (planned) owner: `crates/ofdma/src/instruments/observer.rs`; acceptance tests: `crates/ofdma/tests/matched_metrics.rs`.
Requirement: [REQ-US-CH-06](requirements.md#req-us-ch-06); delivery: **INT-US-CH-01**.

### US-RX-01: Configured burst framing and timing

Burst framing must derive timing from accepted RX configuration and preserve actual indexed blocks and explicit missing intervals.

Implemented owner: `crates/ofdma/src/receiver/framing.rs`; acceptance tests: `crates/ofdma/tests/rx_framing.rs`.
Requirement: [REQ-US-RX-01](requirements.md#req-us-rx-01); delivery: **INT-US-RX-01**.

### US-RX-02: Useful-symbol extraction

Useful-symbol extraction must select exactly the scheduled N-sample windows without silently filling incomplete windows.

Implemented owner: `crates/ofdma/src/receiver/framing.rs`; acceptance tests: `crates/ofdma/tests/rx_framing.rs`.
Requirement: [REQ-US-RX-02](requirements.md#req-us-rx-02); delivery: **INT-US-RX-01**.

### US-RX-03: Centered unitary FFT

FFT must produce raw physical bins using the inverse of the accepted centered unitary TX convention.

Implemented owner: `crates/ofdma/src/signal_processing/transform.rs`; acceptance tests: `crates/ofdma/tests/transforms.rs`.
Requirement: [REQ-US-RX-03](requirements.md#req-us-rx-03); delivery: **INT-US-RX-01**.

### US-RX-04: Received-pilot estimation and equalization

Channel estimation/equalization must estimate effective C×H from received known pilots using the declared FrameFlatLs or FramePilotLinear policy and explicit zero-forcing validity.

Implemented owner: `crates/ofdma/src/signal_processing/estimation.rs`; acceptance tests: `crates/ofdma/tests/rx_estimation.rs`.
Requirement: [REQ-US-RX-04](requirements.md#req-us-rx-04); delivery: **INT-US-RX-01**.

### US-RX-05: Resource extraction and inverse interleaving

Resource extraction must independently invert the accepted resource/interleaving order and preserve unavailable scheduled cells and their bit positions.

Implemented owner: `crates/ofdma/src/receiver/mod.rs`; acceptance tests: `crates/ofdma/tests/waveform_loop.rs`.
Requirement: [REQ-US-RX-05](requirements.md#req-us-rx-05); delivery: **INT-US-RX-01**.

### US-RX-06: Soft QAM demapping

Soft demapping must produce MSB-first finite MaxLog natural-log P(0)/P(1) metrics from shared upstream labels/scales and a valid ReferenceVariance.

Implemented owner: `crates/ofdma/src/signal_processing/demapping.rs`; acceptance tests: `crates/ofdma/tests/qam_mapping.rs`.
Requirement: [REQ-US-RX-06](requirements.md#req-us-rx-06); delivery: **INT-US-RX-01**.

### US-RX-07: Soft PHY derandomization

Soft derandomization must independently regenerate the grant mask and reverse LLR signs before LDPC without changing magnitude or position.

Implemented owner: `crates/ofdma/src/bit_processing/randomizer.rs`; acceptance tests: `crates/ofdma/tests/randomization.rs`.
Requirement: [REQ-US-RX-07](requirements.md#req-us-rx-07); delivery: **INT-US-RX-01**.

### US-RX-08: Shortening restoration and LDPC decoding

LDPC integration must restore shortening exactly once through the existing codec contract and retain real decoder outcomes.

Implemented standalone owner: `crates/fec-codec/src/upstream_ldpc/codec.rs`;
acceptance tests: `crates/fec-codec/src/upstream_ldpc/tests.rs` and
`crates/fec-codec/src/upstream_ldpc/tests/source_audit.rs`.
[Codec acceptance](development/features/unified-backend/fec-validation.md)
precedes integration with the planned upstream transport.
Requirement: [REQ-US-RX-08](requirements.md#req-us-rx-08); delivery: **INT-FEC-01**.

### US-RX-09: Information deframing

Information deframing must remove only receiver-known residual fill and retain actual complete/partial/failed meaningful decisions and coverage.

Implemented owner: `crates/ofdma/src/receiver/framing.rs`; acceptance tests: `crates/ofdma/tests/rx_framing.rs`.
Requirement: [REQ-US-RX-09](requirements.md#req-us-rx-09); delivery: **INT-US-RX-01**.

### Unified channel and measurement reference planes

Active feature detail: [OFDMA channel](development/features/ofdma/channel.md)
and [Pre-Eq correction banks](development/features/ofdma/pre-equalization.md).

Delivery gates: [INT-US-CH-01](development/checklist.md#int-us-ch-01).

Preserve `Y[k] = X[k] C[k] H[k] + N[k]`: C is transmitter correction, H physical
response, N impairment and Y the received observation. Received known pilots
estimate effective C×H. Normal RX receives samples and legitimate accepted
configuration, never H/C, original payload/PRBS seed, residual targets or noise RNG.
Truth correction is an explicitly labeled reference experiment, not normal recovery.

Unity transport must preserve signed zeros, indices, rate, guards/tails and sample
bit patterns without RNG. Nonunity order is causal FIR → output-referred noise/
residual → integer delay/phase/CFO, with continuous state across chunks and exact
drain. Initial RxMER residual synthesis requires unity physical H and every
scheduled C bank, with timing disabled; reject incompatible later updates before
source consumption. Do not relax this merely because downstream supports another
combination. Broader joint models remain deferred with their source design.

Implemented upstream owners are `crates/ofdma/src/channel/{stream,residual}.rs`,
`measurements/{rxmer,pre_eq}.rs` and `simulation/{request,run,control,report}.rs`.
Share kernels only through the reuse gate; configuration, reference planes and
missing-value policies stay direction-specific. All retained taps identify run,
configuration, stage, units, original indices, sample/bin geometry and coverage.
Observation/plotting cannot change RNG draws or decode outcomes. MER/BER/status,
convergence/parity/shortened-zero checks, source mismatch and unavailable/partial
coverage remain independent report fields. Job/retention/iteration budgets must
be explicit and validated cumulatively, not guessed from source task completion.

Planned passive metric/tap owners are
`crates/ofdma/src/instruments/{metrics,observer,spectrum}.rs`; the actual loop,
control and independent comparison acceptance belongs in
`crates/ofdma/tests/closed_loop.rs` and `crates/ofdma/tests/matched_metrics.rs`.

### Unified PNM and capture admission

The [synthetic CMTS RxMER generator](development/features/upstream-synthetic-rxmer/design.md)
adds bounded, explicitly synthetic CCAP-OSSI files under the existing `pnm-input`
owner. Its Rust request/artifact and native Python adapter retain provenance;
generation does not associate observations or start simulation. Shared quarter-dB
conversion is independent of direction-specific file headers. RAVEN 0.8.8 supplies the upstream parser and binary encoder. The [upstream Designer extension](development/features/upstream-synthetic-rxmer/designer.md)
reuses the generic Rust effect kernel through the PNM owner, preserves explicit
synthetic provenance, and adds a separate native file-design window without PLC
controls or a new PHY dependency. The thin existing `UpstreamSession` adapter
queues generation and exact-pair exports on the bounded capture worker; independent
previews do not replace loaded captures. Correlated Apply validates the synthetic
configuration and preserves accepted runtime/receiver-observation overrides.
Saved workbenches retain materialized values for Rust/Python; exported sidecars
retain recipes and CMTS metadata. Its API and Qt tasks retain independent
acceptance gates under [REQ-US-RXMER-DESIGN-01](requirements.md#req-us-rxmer-design-01).
Generator acceptance is [REQ-US-RXMER-SYN-01](requirements.md#req-us-rxmer-syn-01)
through [US-RXMER-SYN-01](development/checklist.md#task-us-rxmer-syn-01).

<a id="planned-raven-upstream-rxmer-integration"></a>
**RAVEN measurement integration.** Revision: 2026-12-19.
[Consumer acceptance](development/features/raven-upstream-rxmer/validation.md#final-consumer-acceptance)
links the [final milestone](development/checklist.md#task-raven-rxmer-04)
to the installed interfaces and extracted-source builds.
[REQ-US-RXMER-RAVEN-01](requirements.md#req-us-rxmer-raven-01) extends the
[existing milestones](development/checklist.md#task-raven-rxmer-01) to the
[six measurement families](development/features/raven-upstream-rxmer/design.md#authoritative-codecs).
Revision: 2026-12-20 (production baseline). The Rust decoder contract now admits
only RAVEN 1.0.0 for declared downstream PNM analysis JSON, superseding the
development allowlists below. Capture loaders, saved workbenches and the Qt,
Python and CLI adapters use this shared policy. Request schema and DOCSIS scope
retain independent validation. See the [baseline verification](development/features/raven-upstream-rxmer/validation.md#initial-production-json-baseline).

Revision: 2026-12-20. For [REQ-US-RXMER-RAVEN-01](requirements.md#req-us-rxmer-raven-01),
[the frozen source](../third-party/raven/pnm/provenance.json) at
`467eb07405204f45a10c250162337ad592cdaca0` supersedes the 0.8.8 pin
throughout this architecture. The adapter declares 1.0.0 for binary conversions.
INPUT-02 revision 1 also retains the 0.3.6 and 0.8.8 declarations. Only the core
is a runtime dependency. Logging and fixtures support upstream tests.
See [consumer checks](development/features/raven-upstream-rxmer/validation.md#frozen-pnm-100).

The pinned Rust library owns supported binary formats, wire fields, errors,
typed captures, codec JSON and lossless reconstruction. MERLIN retains the bounded
simulation adapter, quantization policy, PHY, CLI contracts and workbench JSON.
No viewer dependency is permitted. The
[reviewed adoption plan](development/features/raven-upstream-rxmer/design.md)
selects RAVEN's public typed Rust parser as the binary authority through the
existing repository-owned `third-party/raven/pnm` closure. MERLIN retains its owned
Rust/Python capture contracts, bounded Qt facade consumers, synthetic generator
and separate measured-plan association. RAVEN validation differences are explicit
migration changes; do not introduce a permissive decoder fallback or normalize
original bytes. The association checks FFT extent before copying samples.
Pre-Eq 1.x with nonzero minor retains a compatibility reader until RAVEN supports it.
The [verification report](development/features/raven-upstream-rxmer/validation.md)
records per-consumer execution and open platform gates under
[REQ-US-RXMER-RAVEN-01](requirements.md#req-us-rxmer-raven-01).

Active feature detail: [upstream capture admission and measured input](development/features/pnm-measurement-inputs/upstream.md).
The [Pre-Eq feature](development/features/ofdma/pre-equalization.md) owns the
correction-bank/application handoff after raw adapter admission.

Delivery gates: [INT-PNM-01](development/checklist.md#int-pnm-01), [INT-PNM-02](development/checklist.md#int-pnm-02).

Implemented raw admission is owned by `crates/pnm-input/src/upstream/{ucd,ucd_projection,rxmer,pre_eq}.rs`;
`association.rs` owns complete measured admission. Raw acceptance tests are
`crates/pnm-input/tests/{upstream_ucd,upstream_ucd_projection,upstream_rxmer,upstream_pre_eq}.rs`;
whole-plan cases are in `upstream_association.rs`.
The Pre-Eq adapter reuses the exact pinned typed decoder for minor zero and its
fixed-point kernel for the approved opaque-minor profile without rewriting bytes.
UCD and CCAP major2 RxMER use bounded source-derived owners because the pin lacks
those contracts. Reuse the exact pinned decoder only for verified formats; any missing upstream
format needs a bounded source-derived Rust adapter, not a second parser for an
already supported format. The core typed models stay Qt/path/runtime independent.

Preserve original bytes/hashes, CM/CMTS/interface/channel identities, exact grids,
subcarrier-zero origins, units/scales, missing values, capture times and update order.
UCD message-envelope inspection is not configuration projection. Structural
multipart admission must preserve all fragments and reject missing/duplicate/
inconsistent sets before semantic projection. CM assignment, occupied bandwidth,
CCAP-interface→UCID mapping and synthetic replay epochs stay explicit.

RxMER single/average/hold/interpolation operates on residual power with stated
weights/coverage, not dB averages or silent frequency resampling. Pre-Eq applied
banks versus last updates have distinct scales and meanings; Set/Adjust requires
external operation/status/corresponding-probe/base context absent from the file.
Missing/ambiguous/stale bases reject atomically. Preserve source timestamps
separately from synthetic symbol offsets and original updates separately from
normalized effective banks. Measured C is neither physical H nor receive noise.
Preflight the entire selected schedule before any source/RNG consumption.

`MeasuredExperiment::admit` in the native adapter returns core-owned
`docsis_ofdma::api::MeasuredConfiguration`. The independent core constructor
validates domain readiness and the bounded versioned provenance envelope; it
does not parse files or certify caller-supplied capture claims. The session
accepts that immutable handoff atomically through `configure_measured`, retaining
original generic context separately from captured projection. Completed/partial
reports retain the entire original measured plan and source hashes.
[Local input acceptance](development/features/pnm-measurement-inputs/upstream.md#measured-association-acceptance)
covers both geometries and rejects incompatible future updates before work.

Existing downstream [input ownership](#pnm-measurement-input-direction),
[binary/API tests](../crates/pnm-input/tests/high_level_api.rs) and
[workbench tests](../crates/pnm-input/tests/workbench.rs) remain compatible.

#### Measured Pre-Eq playback

Implementation order under [REQ-US-PNM-03](requirements.md#req-us-pnm-03), [REQ-US-PNM-04](requirements.md#req-us-pnm-04), [REQ-UIU-13](requirements.md#req-uiu-13) and [US-PREEQ-PLAY-01](development/checklist.md#task-us-preeq-play-01):

1. Prepare sanitized source aliases, hashes and independent I/Q evidence. Verify the July UCD and message sequence, and the November sparse mask against the full-grid peers. Record fixture scheduling assumptions separately from decoded fields.
2. Extend the existing measured association owner in `crates/pnm-input/src/upstream` to project explicitly indexed applied banks. Validate identities, time, order and exact configured coverage before admitting any bank. Verify the six-snapshot plan and reject truncated LastUpdate coverage.
3. Decode bounded offline multipart RNG-RSP management messages in the same input adapter. Validate identity, SID, transaction provenance, part numbers, bin ranges and application context. Reuse `crates/ofdma/src/measurements/pre_eq.rs` and its original raw-bank complex arithmetic. Verify against independent source tables and malformed groups.
4. Restore and run each example through the upstream public measured project and the existing Qt Open, Start and Save paths. The Upstream Response dialog selects the configured correction by its actual activation symbol and immutable bank ID. Record executed tests and native review separately. The November UCD, actual MAP, precise activation symbols and the missing LastUpdate tail are evidence gaps.

The [CM Pre-Eq viewer](requirements.md#req-us-preeq-view-01) opens from the canvas before execution. The OFDMA playback owner selects the bank and corresponding source or command by activation symbol. The native input adapter calls the pinned RAVEN response routines on the original physical grid, prior to viewport selection. Python and Qt consume the same Rust observation. Qt reuses the downstream measurement plot and keeps capture inspection and editing available separately. [Delivery](development/checklist.md#task-us-preeq-view-01).

### Unified Rust Python and CLI APIs

The [0.9.0 qualification evidence](development/features/high-level-api/qualification.md)
links [REQ-COM-API-09](requirements.md#req-com-api-09) and
[INT-API-MAP-01](development/checklist.md#int-api-map-01) to the compiler,
installed extension and independent Qt test inventories. The validation tools
resolve source modules without changing facade ownership.

Active feature detail: [paired Rust/Python convergence](development/features/high-level-api/upstream.md).

Delivery gates: [INT-US-LOOP-01](development/checklist.md#int-us-loop-01), [INT-RUST-01](development/checklist.md#int-rust-01), [INT-PY-01](development/checklist.md#int-py-01), [INT-CLI-01](development/checklist.md#int-cli-01).

Retain `crates/ofdm/src/api/` and current downstream imports. The implemented
`merlin::{downstream,upstream}` facade re-exports those independent APIs.
`merlin::common` re-exports the `merlin-api` leaf: Cancellation, RunControl and
the unchanged fifteen ErrorCode variants. Downstream RunControl/ErrorCode are
exact re-exports, while rich upstream pause/progress state remains directional.
An explicit common-token bridge also cancels a paused upstream worker through
a bounded condvar wait; no worker or callback is added to the common leaf.
The upstream ApiError retains original causes and legacy code strings and adds
a shared typed category query. [Namespace implementation validation](development/features/high-level-api/namespace-design.md#namespace-implementation-validation)
records compatibility/build evidence. The [complete operation rows](development/features/high-level-api/operation-matrix.json)
now pass compiler-export and executed Rust case checks. Native namespace execution
also passes the [installed-wheel unit](development/features/high-level-api/python-evidence.json);
complete native operation coverage now passes [INT-PY-01 acceptance](development/features/high-level-api/python-operation-evidence.json).
The implemented
`crates/ofdma/src/api/{session,error,measured,reports}.rs` owns the upstream typed API, sharing
lifecycle/error/provenance conventions where semantics match. The existing
`merlin.Simulation` remains valid; an upstream controller is additive and does
not force one giant configuration or rename downstream exports. Final public
names/signatures retain the accepted INT-RUST-01 compatibility mapping.
The literal unified `merlin` root is now provided by a selected minimal re-export facade; it owns no controller, science, input parsing or lifecycle implementation.

The [selected exact namespace design](development/features/high-level-api/namespace-design.md)
is recorded by [INT-API-MAP-01](development/checklist.md#int-api-map-01), refining
[REQ-COM-API-07](requirements.md#req-com-api-07),
[REQ-COM-API-08](requirements.md#req-com-api-08) and
[REQ-COM-API-09](requirements.md#req-com-api-09). Cargo `merlin` / library
`merlin` in `crates/merlin` re-exports `docsis_ofdm_fec::api::*` under `downstream`,
`docsis_ofdma::api::*` under `upstream`, and genuinely shared contracts from
Cargo `merlin-api` / library `merlin_api` in `crates/phy-api` under `common`.
The existing downstream Cargo package/library and every `api::*` import remain.
Both PHYs depend only on common leaf owners, never on each other or the facade.
Direction-isolation facade features retain independent core/analysis-only builds.
A Cargo alias alone cannot assemble two PHY owners under one literal root.

Initial shared contracts are cancellation/query and unchanged error categories;
directional limits/configuration/engine errors/reports remain directional. Existing
`RunControl` and `ErrorCode` paths survive through re-exports after common extraction
is validated. The design keeps current public AtomicBool engine entrypoints while
adapting their internal cancellation query; it exposes no mutable shared flag.
No namespace placeholder is introduced by documentation. Initial upstream typed
sessions accompany stages; real closed-loop acceptance precedes INT-RUST-01 facade
convergence and INT-PY-01 native exposure. The [operation matrix](development/features/high-level-api/compatibility-matrix.md)
retains exact method/evidence ownership.

Direct Rust contract/parity acceptance lives in `crates/merlin/tests/namespaces.rs`
and `crates/ofdma/tests/experiment.rs`, alongside received-only engine tests.

The existing `bindings/python` builds one optional native distribution. Its
`src/upstream/{configuration,simulation,reports,capture,document,measurements}.rs`
adapts accepted public Rust operations; `tests/test_upstream_*.py` retains the
source-derived parity, capture, ownership and lifecycle cases.
Keep typed/runtime declarations, buffer/result ownership, structured error
categories, interpreter-lock release, Busy handling, bounded progress, cancellation
and pause semantics aligned. No scientific calculations or separate schemas in
Python. Preserve current saved-workbench schema/recipe behavior; introducing an
upstream document needs explicit version/migration and both language consumers.

[REQ-COM-API-08](requirements.md#req-com-api-08) adds standard Python imports
`from merlin.downstream import Simulation` and
`from merlin.upstream import Simulation`; both now execute in the local installed wheel.
Retain root `merlin.Simulation`/`merlin.Merlin` downstream compatibility and the
existing distribution. The real packages pass discovery, typing, wheel and installed
CPython 3.10 checks; other declared Python 3.10+ environments need native checks. Adding module
attributes alone cannot satisfy the import contract. The selected layout is a real
`merlin` package with one private `merlin._native` extension and import-only
`downstream.py`, `upstream.py`, `common.py`, matching stubs and `py.typed`. Preserve
root native class identities, distribution metadata `merlin-ofdm` and old imports.
Installed-wheel imports must run in fresh processes outside the source checkout.
[REQ-COM-API-09](requirements.md#req-com-api-09) owns the single compatibility matrix.

<a id="python-domain-types"></a>
**Python domain type ownership.** The native Rust API owns units, ranges, scientific
results and error states. The Python package owns the annotations describing the
objects callers actually receive. The public owner for reusable Python
domain types is [merlin.types](../bindings/python/python/merlin/types.py).
Existing native classes keep their authoritative definitions and import paths.
Directional stubs and Python consumers import shared definitions from their owner.
Standalone development tools keep tool-specific types with their own code so they
can run without installing the native wheel.

The implementation owns the Python docstring. First-party Python modules,
classes and callables carry it in source. For a native export, the PyO3 owner
supplies the text that callers see through `help()` and that the
[API reference generator](../tools/python/api_reference_support.py) consumes.
Re-exports share that object's documentation. The installed wheel is the
verification point for public help. [Python docstring requirement](requirements.md#req-py-docstrings-01).

The first adoption case is [upstream IUC history](../bindings/python/src/upstream/iuc_history.rs).
A history key pairs the application's session ID with an execution token within
that session. The two identities have distinct static types. Python
receives ordinary tuples and owned dictionaries. Typed records describe
the Rust entry and comparison down to the carrier observations, execution counters
and nullable source digests. [Requirement](requirements.md#req-py-types-01) ·
[IUC acceptance](development/checklist.md#task-py-types-01) ·
[Repository-wide adoption](development/checklist.md#task-py-types-02).

Downstream, upstream and shared stubs describe the native return records using
`merlin.types`, including pilot and QAM observations, physical layouts,
execution plans, verification totals and retained footprints. Types for decoded
JSON inputs can be recursive at the serialization boundary. A known result
shape names its fields, alternatives and nullable values. The source audit
covers authored Python across the checkout. A separate strict checker resolves
types across the public declarations and their example consumers.
[Source audit](../tools/validation/python_style.py) · [Public checker configuration](../tools/python/mypy-public.ini).

The shared Python types `SampleRateHz` (complex time samples per second) and
`ResolutionBandwidthHz` (requested analyzer bandwidth in hertz) mirror the
[Rust RF types](../crates/dsp/src/types/rf.rs). Report records and analyzer
signatures import these identities from `merlin.types`. Each acquired waveform
has a sample rate. An API that selects a default bandwidth when the caller
omits it accepts `None` for that argument. Each other nullable value needs its
own meaning in the native or wire contract. Untrusted dynamic values enter as
`object` and are narrowed at their boundary. The strict public checker rejects
explicit `Any`. [Delivery](development/checklist.md#task-py-types-02).

Use the existing native `merlin.FrequencyHz` for APIs that consume the wrapper
and the named integer `merlin.types.CarrierFrequencyHz` for raw carrier centers.
The typed FFT window input is [`merlin.common.SpectrumWindow`](../bindings/python/python/merlin/common.py).
Rust owns its members and wire strings. Saved JSON contains wire strings and
acquisition reports carry the native display labels.

The Python QAM lookups take `ConstellationOrder`, the number of symbol points.
`merlin.types` describes a clipped display grid as a list of segments, each
with two endpoints, each endpoint ordered I then Q. The mathematical lookup
returns edge records with an origin, direction and optional bounds along that
direction. Both lookups return `None` for orders absent from the selected
mapper. Root and legacy downstream names share the downstream lookup.
[Rust quantities](../crates/dsp/src/types/qam.rs) · [Python delivery](development/checklist.md#task-py-types-02).

<a id="python-software-qa"></a>
**Python software quality assurance.** The public package owns its export
lists and compatibility aliases. Rust owns PyO3 behavior, help, scientific
validation and serialized enum values. Keep reusable annotations in
`merlin.types`. Splitting the type inventory would introduce import edges
without changing ownership. Pydantic v2 could validate a future independent
external schema. Today's configurations already have Rust validation and typed
Python views, so adding a runtime validator would duplicate that contract.

The [development setup helper](../tools/development/python_qa_env.py) owns the private QA environment and reads the same pins as CI.
The [QA driver](../tools/validation/sw_qa.py) selects local checks from the
whole candidate commit. Local saves opt into tests and static checks independently. The default save refreshes the generated guide, stages the candidate and commits it. CI checks every first-party Python directory.
Each selected check contributes its exit status. The existing native-wheel,
scientific, desktop and security jobs retain their platform-specific gates;
the release workflow consumes the same CI workflow. The driver also validates
ARC links and delegates to the established Rust commands for Rust changes.
[Requirements](requirements.md#req-py-swqa-01) ·
[Delivery](development/checklist.md#task-py-swqa-01) ·
[Execution and evidence](development/features/high-level-api/validation.md#python-software-qa).

The driver applies selected Ruff rules to the Git-owned Python inventory and
collects executable-line coverage during the existing tooling unittest suites.
Public compatibility adapters are verified through strict consumer discovery
and runtime identity checks in a clean maturin wheel installation. QA tools
are development dependencies. [Delivery](development/checklist.md#task-py-swqa-02) ·
[Scope and evidence](development/features/high-level-api/validation.md#python-lint-coverage-and-installed-typing).

Upstream CLI dispatch now lives in `crates/cli/src/commands/upstream.rs` with
`crates/cli/tests/upstream.rs` acceptance. The existing executable accepts upstream
run/preview, measured plans and raw UCD/RxMER/Pre-Eq inspection through the facade
and native input adapter. The original signal handler requests both the unchanged
downstream AtomicBool and common upstream stop token. Existing commands/output
stay intact; the bounded JSON owner retains create-new output and failed recovery
reports. [CLI acceptance](development/features/high-level-api/cli-evidence.json)
records direct Rust/process parity and the complete downstream CLI regression scope.
Existing [native parity tests](../bindings/python/tests/test_parity.py) and
[workbench parity](../bindings/python/tests/test_workbench.py) remain mandatory.
Loading/preparing stays idle; only explicit run executes a frozen accepted plan.
Completed science survives cancellation. Pause retains PRBS/randomizer/RNG/
interleaver/overlap/update/receiver state at defined safe boundaries.

### Unified normative evidence and exclusions

The [implementation traceability gate](development/features/unified-backend/design.md#int-tools-01-executed-implementation-traceability)
now validates fourteen-field records, exact declarations/executed cases and
historical candidate identities through the existing audit. Explicit acceptance
also requires real compiler/native exports and compiled Cargo test discovery.
The official checklist remains the sole completion authority; retained historical
formats do not transfer standalone source acceptance to new MERLIN functionality.

Delivery gates: [INT-TOOLS-01](development/checklist.md#int-tools-01), [INT-DEFER-01](development/checklist.md#int-defer-01).

[REQ-COM-TRACE-02](requirements.md#req-com-trace-02) extends the existing
`tools/validation/integration_traceability.py` and functional-document validator.
Current prompt coverage/link checks are structural evidence only. The
[automation coverage register](development/features/unified-backend/master-prompt-review.md#automated-validation-gaps)
names the symbol, exact-test, export and executed-evidence checks now implemented
and accepted under INT-TOOLS-01, and repeated at final acceptance. Indexes support
the official checklist and must not assign a second completion state.

Preserve PHY 3.1 I20 §7.4.1 (processing), §7.4.3/Table8 (FEC), §7.4.4–7
(randomization/mapping/interleaving), §7.4.9–10 (transform/prefix/window),
§7.4.15–17 (distinct ranging/probes/pilots/Pre-Eq), and §9.4.8 (upstream RxMER).
PHY 4.0 I07 §7.2.4/§7.3.4 delegates upstream behavior; preserve FDX/FDD and
optional-capability distinctions rather than asserting full 4.0 waveform support.
MULPI 3.1 I25 controls UCD/MAP, CCAP-OSSI 3.1 I18 controls upstream RxMER file
admission, and CM-OSSI 3.1 I27 D.2.13 controls applied/update coefficient files.
The [source review](development/features/unified-backend/source-review.md) retains
exact hashes, page/table provenance, source claims and independently derived
fixtures. This documentation pass does not claim fresh PDF verification.

Source-only validation is not independent external hardware interoperability.
Preserve the independent all-family matrix corrections, row/edge fingerprints,
frozen impulse parity supports and public source-vector files; never regenerate
expected values from migrated production constants to make tests pass.

Deferred designs retain broader C/H/RxMER composition, inferred plant response,
fractional clock/stochastic phase noise, blind/wider acquisition and confidence,
finite-file transport, ranging/preamble/probe execution and upstream GUI. Their
source design gates do not accept executable MERLIN support. No device control,
SNMP/TFTP, multi-CM scheduler/MAC service or Python sidecar is introduced. Existing
Ubuntu/Windows delivery, two CI entrypoints and all release/security gates remain.

### Unified acceptance and final documentation gate

Delivery gates: [INT-BASE-01](development/checklist.md#int-base-01), [INT-REG-01](development/checklist.md#int-reg-01), [INT-DOC-02](development/checklist.md#int-doc-02), [INT-ACCEPT-01](development/checklist.md#int-accept-01).

INT-DOC-01 accepts only the consolidated design/requirement/task records.
INT-DOC-02 accepts agreement between implemented paths, skills, API/user docs and
observed MERLIN integration outcomes. INT-ACCEPT-01 requires all relevant downstream
and upstream Rust/native Python/CLI/PNM regressions inside the unified workspace,
limits/cancellation/determinism and notice/dependency review. Do not import source
checkmarks, source package/wheel/VM claims or stale historical status into current
MERLIN acceptance. Keep original technical documentation and vectors until their
requirements, decisions and evidence have been preserved and replacements pass.

Current backend acceptance: [INT-ACCEPT-01 final review](development/features/unified-backend/validation.md#int-accept-01-final-backend-acceptance)
records all 22 mandatory tasks, complete local regression and final documentation
correspondence. INT-DEFER-01 remains outside this backend delivery. Existing
native/hosted/installer and external interoperability boundaries remain explicit.

## Minimum acceptance: MERLIN closed loop

The user clarified on2026-11-09 that this project validates its own single-channel
transmitter, channel simulator and receiver. Compare decoded PRBS15/file data
against the original source, retain actual LDPC/BCH outcomes and iterations, and
verify control/configuration recovery, bounded work and partial results.
Another DOCSIS implementation or external reference dataset is not required.

WAVE-RX-05, QAM-04 and QA-05 are complete within their documented supported
closed-loop configurations. Existing normative/source-table checks remain in
place. These results do not claim external modem/CMTS interoperability. The
[closed-loop design](development/features/closed-loop-validation/design.md) and
[evidence](development/features/closed-loop-validation/validation.md) define the
minimum for that historical downstream checkpoint. Subsequent Qt, native Python
and OFDMA backend delivery is tracked in the unified sections above; multiple
channels and wider native/hosted acceptance remain separate.

## Terminology: cell and symbol

**Cell = QAM symbol** in the data path: one complex I/Q point carried by one
subcarrier during one OFDM symbol period. For example, a256-QAM cell represents
eight coded bits. The term **OFDM symbol** means the complete set of subcarrier
points transmitted together during that period, rather than one QAM symbol.

Use **QAM symbol (cell)** when introducing the term. Existing cell-interleaving,
cell-word and cell-index names retain the DOCSIS PHY terminology. Pilot/control
cells may use BPSK or QPSK instead of a data-QAM constellation. Bit interleaving
reorders coded bits; cell interleaving reorders modulation symbols across
frequency and time.

## Purpose and scope

MERLIN (Modulation, Encoding, Reception, Link Impairments & Noise) is the
DOCSIS OFDM Simulation Toolkit. Its transmitter simulates the downstream PHY
transmit functions of a CMTS for one OFDM channel, paired with a simulated channel
and receiver. Actual waveform generation and payload recovery exercise the
supported PHY path. Full CMTS MAC
services and multi-channel operation are outside the current scope.

Build a standalone, DOCSIS-focused Rust simulation core with two modes:

- **Ideal/reference:** known payload, fixed single downstream OFDM channel up to
  192 MHz, initially uniform 256-QAM, noiseless recovery first, then controlled
  impairments. The initial observation default is one second, with configurable longer
  durations and separate acquisition, completion and drain in the channel stepper.
- **Measurement-driven:** condition a simulation on supplied RxMER, downstream
  channel estimates and an applied modulation profile. Preserve exact grids,
  missing readings, timestamps and provenance. Establish reference planes before
  combining impairments so measured residual noise is not counted twice.

The configurable-duration waveform stepper supports noiseless, seeded sample
AWGN and per-carrier RxMER residuals with optional supplied diagonal response H.
The measurement path admits captured data profiles ID0..15 as independent
bootstrap ProfileA (wire ID0) experiments, with uniform data orders through16384-QAM or verified
non-shortened mixed loading, and explicit same-grid temporal measurement epochs.
Pilot-derived receiver correction is selectable alongside supplied-H reception. The channel job and CLI expose
cancellation, runtime limits, partial results and versioned probe export.
The existing CLI also retains the earlier16-QAM coding experiment;
Uniform/mixed packing/interleaving is exercised by the shared library, channel
CLI, examples and tests. Separate seeded, continuous PRBS15 and finite exact-byte file sources are implemented.
File traffic supports explicit PRBS15 fill and separate meaningful-data verification;
see the [PRBS design](user/simulation/prbs.md) and [file-source guide](user/simulation/file-source/README.md).

Downstream mapping and reference soft demapping cover constellations through
16384-QAM. Complete coding support must be tracked separately for each order;
current short8/9 bit processing supports all ten downstream data orders. See
[modulation coverage](reference/ofdm-support.md). DOCSIS4.0 FDD delegation does
not establish FDX behavior. OFDMA is a later scope.

All FEC, DSP, channel models and numerical calculations are Rust, including
algorithm dependencies. Simulation crates forbid unsafe code. The Qt
presentation shell and optional native Python bindings use the public Rust APIs; neither
owns numerical calculations. The Qt shell integrates bounded closed-loop jobs
and receiver instruments; optional native Python bindings are implemented. There is no
device capture/control or network-service dependency.

## Sparse control-channel encoding (FEC-SPARSE-01)

`fec-codec/src/sparse_encoder.rs` owns a private immutable substitution plan for
NCP/PLC systematic parity. It uses the existing sparse row/column adjacency and
solves checks with one unknown parity bit. Setup, storage and encoding are
O(rows + columns + nonzeros); the supported fixed matrices admit this order.
Non-peelable systems return an error rather than falling back to dense Gaussian
elimination. Payload LDPC retains its existing upstream staircase fast path.
Decoders, normative matrices, public APIs and puncture/shorten ordering retain
existing behavior. See the [design and measured validation](development/features/sparse-encoder/design.md).

## Downstream FEC shortening (FEC-03)

`fec-codec/src/shortening/` implements variable original-length coding around the
existing BCH/LDPC mother stages. `parameters` owns validated K, `encoding` the
six-stage TX coordinates, `decoding` known-zero RX restoration and consistency,
and `codec` their reusable composition. Each stage returns direct bounded test
points, with independently measured K-bit payload comparison and actual decoder
flags/iterations. Existing full-block constructors remain unchanged.

Local PHY3.1 I20 §7.5.4, PDF112–115 specifies only the16200-bit rate8/9 mother
code and shortening with all168 BCH/1800 LDPC parity retained. Normal64800-bit
frames are not used. Original PDF Figures46–47 were visually verified; PHY4.0
I07 FDX/FDD §7.2.5.4/§7.3.5.4 delegates FEC to these3.1 requirements. No additional
mother family or broader FDX simulation follows from that delegation.

For original K bits, prepend S=14232-K zeros before BCH, remove that prefix,
append S zeros before LDPC and omit those systematic zeros from the transmitted
word. Its length is K+1968. RX reconstructs finite positive known-zero evidence,
uses the existing mother decoder, restores the BCH prefix and checks omitted
coordinate consistency. Numerical LLR saturation is an explicit receiver policy;
failed decisions and actual statuses remain available for independent truth BER.

The [task design](development/features/fec-shortening/design.md) and
[component guides](user/fec-shortening/README.md) document diagrams, equations,
module contracts and validation. QAM-03 now connects explicit shortened words through
bit interleaving, cell packing, received NCP length discovery and waveform samples.
The file source still uses its full-word padding policy; no automatic EOF shortening
or measurement-JSON contract change is introduced.

## QAM coding and diagnostic decisions (QAM-02/03)

`signal_processing/modulation/slicing/` owns the standalone nearest-symbol decision.
It returns label/reference/error/squared distance, chooses the lowest label on exact
computed ties and never replaces soft LDPC input. Results are direct API values;
registered slicer JSONL producers remain separate instrumentation work.

Full uniform bit processing uses PHY I20 Tables24–37 and ETSI EN302769 V1.2.1
Table10(a), including explicit5/3/11/12-bit extensions for128/2048/8192/16384-QAM.
Permutation indices >=16200 expose these known padding positions. RX removes them
after inverse routing, retaining all actual mother-code likelihoods. Full uniform
profile packing/collection now uses the selected padded count rather than16200
for every constellation.

`modulation/interleaving/shortened.rs` owns24-column shortened ordering and skipped
unused holes; parity ordering is shared with the full mother path. The profile-aware
TX explicitly accepts valid odd-byte shortened words. `packing/shortening.rs` owns
transport admission and the received-span length rule from PHY I20 §8.3.2 PDF178–179.
The opt-in `receiver/payload/variable.rs` waits for CRC-accepted received start/filler
boundaries and classifies full/shortened words without TX sizes or identities.
It retains at most16213 soft values; incomplete history/EOF is not completion.
Original-length decisions, mother stages, actual statuses and consistency are exposed.

`simulation/payload/shortened/` composes these owners through actual PLC acquisition,
NCP, interleavers and waveform samples in a bounded reference experiment. It accepts
explicit original words, supplies a real following filler boundary, then drains.
It adds no noise, MAC framing, automatic file shortening or new general channel schema.
See [component guides](user/qam-processing/README.md) and the
[task design](development/features/qam-completion/design.md). QAM-04 validates this closed loop alongside the pinned source-table checks.
[External interoperability](development/features/qam-completion/external-vectors.md)
is optional future scope.

## Unified Qt Workbench

This is the accepted architecture for a separate UI delivery after accepted
backend checkpoint `23f63c9`. The user's [continuous execution authorization](development/features/unified-qt-workbench/execution-authorization.md)
accepts planning and authorizes task commits. [REQ-UIU-01 through REQ-UIU-27](requirements.md#unified-qt-workbench-requirements)
and the [UIU delivery tasks](development/checklist.md#unified-qt-workbench-delivery)
define its obligations and acceptance; no new UI functionality is accepted here.
See the [design and master-clause map](development/features/unified-qt-workbench/design.md),
[complete source inventory](development/features/unified-qt-workbench/source-inventory.json)
and [API gaps](development/features/unified-qt-workbench/api-gap-matrix.md).
This new UI scope supersedes the backend phase's upstream-UI deferral only;
completed backend/FEC gates and wider PHY deferrals are unchanged.

Requirements: [REQ-UIU-01](requirements.md#req-uiu-01).
Delivery: [UIU-PLAN-01](development/checklist.md#task-uiu-plan-01), [UIU-BASE-01](development/checklist.md#task-uiu-base-01).

### Unified Qt public API boundary

```mermaid
flowchart TB
    SHELL["One Qt application: shared menu and persistent direction tabs"]
    SHELL --> DS["Downstream QML and session adapter"]
    SHELL --> US["Upstream QML and session adapter"]
    DS --> BRIDGE["Thin QObject entry files together in src/bridge"]
    US --> BRIDGE
    BRIDGE --> FACADE["merlin::downstream / upstream / common"]
    FACADE --> DAPI["docsis-ofdm-fec::api"]
    FACADE --> UAPI["docsis-ofdma::api"]
    FACADE --> INPUT["Optional native-input re-exports: pnm-input"]
    INPUT --> DAPI
    INPUT --> UAPI
    DAPI --> LEAF["Common API / DSP / FEC leaves"]
    UAPI --> LEAF
    SHELL --> PLATFORM["Platform I/O, updates, ownership and UI state"]
```

All new Qt scientific calls use the accepted high-level facade API. Neither QML
nor QObject/direction adapters invoke internal PHY engines, DSP, FEC, native PNM
decoders or private science directly. QObject code translates requests, owns UI
session references, dispatches bounded asynchronous jobs and maps public errors,
progress and results. Configuration admission, previews, waveform/resource
construction, scientific measurements and results remain in backend owners.
The facade adds re-exports/optional feature wiring, never scientific code.
The implemented optional `native-input` feature exposes existing directional
admission under `downstream::inputs` and `upstream::inputs`. Passive downstream
`TransmissionConfiguration` and `SourceInput` validate timing/profile and exact-byte
source choices without executing or mutating sessions; see the
[typed contracts and parity](user/api/input-admission.md). Editor, Designer and
idle-preview operations below pass UIU-API-01 acceptance; Qt adoption is separate.
Original-capture `RxMer::preview` and `ChannelEstimate::preview` reuse the existing
bounded measurement-view/projection owner, retaining exact full grids, provenance,
nulls and explicit original H/RxMER units without source or session advancement.
`MeasurementSequence` adds immutable bounded admission of ordered unique original
RxMER inputs through the existing residual-power planner. All actual contributor
weights/epochs remain explicit for static averages and synthetic hold/interpolation.
Equivalent views use the numerical residual-power owner; `check_response` admits
explicit unity or captured H with the existing spatial/epoch/coverage contracts.
Optional native `inputs::RxMerDesign` wraps the existing version-1 saved Designer
evaluator with immutable typed flat/imported baselines and noncompounding recipe
replacement. Exact envelopes, original roles/grid/epochs and backend source-kind
labels remain explicit; Python is bounded transport/ownership only.
Read-only `ProfileCapture` retains the complete encoded source profile catalog,
compact schemes and original header/order without widening legacy simulation
`ProfileId`. Its bounded raw metrics and `Dpd::summary`/`view` reuse the existing
assignment, ideal Shannon and useful-symbol-rate owners. The shared parser omits
inspection arrays for legacy scientific callers; see
[profile contracts and parity](user/api/profile-inspection.md).
`ChannelConfiguration` freezes the existing loss/power/filter parameters and uses
the same spatial/epoch/coverage and channel-composition owners as execution.
Its [configured transfer preview](user/api/channel-preview.md) retains full original
grids and inputs, actual filter diagnostics and bounded before-receiver views;
it creates no waveform/filter stream or simulation state.
`TransmitterPreviewRequest` freezes accepted source/profile/timing admission and
explicitly generates a bounded private TX snapshot through the existing owner.
Its one-shot public control reports cancellation/progress without global result
storage. [Idle TX contracts](user/api/transmitter-preview.md) preserve actual
post-overlap/pre-channel samples/PSD and expose authoritative symbol timing/window
coefficients for presentation. Full-loop controls and retained stages belong to
the separate API-02 contracts below.
UIU-API-02 adds immutable [typed full-loop requests](user/api/full-loop.md) under
`crates/ofdm/src/api/full_loop` over the existing controlled job, with independent
safe-boundary pause/cancel/progress and owned actual partial reports. Native
conversions under `bindings/python/src/full_loop` release the interpreter lock and
map interrupts to cooperative cancellation. Existing evaluation Simulation/Merlin
operations remain compatible. Physical-spectrum/role, channel-calibration and
complete source-catalog/sweep extensions have focused backend acceptance below.
The [final API-02 acceptance](development/features/unified-qt-workbench/validation.md#uiu-api-02-public-full-loop-and-observations-accepted)
precedes the separate UIU-DS-01 Qt consumer migration.
`api/full_loop/observations` owns validated opt-in selection and finite typed copies
of core test-point events, with bounded queries and frozen policy/provenance.
The [stage contract](user/api/full-loop-observations.md) keeps actual phases,
grids, references, unavailable history and explicit zeros distinct. A private
frame-assembly notification exposes its original computed pilot vectors through
the existing dispatcher; the original public assembly/no-op path and scientific
outputs remain compatible. `api/full_loop/instruments` adds passive PSD, response
and actual LDPC-input statistics through the existing waveform spectrum, channel
composition/layout and receiver diagnostic owners. Exact contiguous sample origins
bound PSD accumulation; missing history stops the span. Configured H and retained
receiver H-hat use explicit separate sources/reference planes and original excluded
gaps. Python converts owned results and releases the interpreter lock during work;
neither adapter introduces scientific calculations. Calibrated spectrum, scalar
amplifier-boundary and complete catalog/sweep operations below retain the same
scientific owners and now have integrated Rust/native acceptance.
`api/full_loop/messages` inspects actual retained TX PLC frames through the existing
frame parser, CRC-validated MAC reassembler and descriptor owner. Typed TLV meanings
reuse decoded receiver settings and accepted modulation metadata; adapters only
format labels/hex. The bounded report retains exact bytes, offsets, final carrying
context and checked sample coverage, distinguishing construction from completed
transmission. Missing/invalid segments stop with an explicit issue and preserve
earlier complete packets; no messages are regenerated from current configuration.
`api/full_loop/cells` selects original payload/NCP and protected report pairs with
typed role/profile/order/coordinate filters and finite owned output windows.
Existing modulation owners compute raw/corrected nearest-point and actual matched-TX
MER across all selected retained cells before pagination. Receiver diagnostic
normalization delegates to the original slicer; actual cell LLR statistics stay
separate from coding-order decoder input. The [cell contract](user/api/full-loop-cells.md)
preserves original wire/source identities, known pilot amplitude, unavailable
references and honest empty selections. Native queries own their results and
release the interpreter lock; no Qt/Python scientific calculation is introduced.
`api/references` exposes finite labelled reference pages and center-relative
nearest-reference regions through the existing table/slicing owner. The backend
intersects every reference constraint with an explicit finite viewport, preserving
original labels, known amplitude and lowest-label tie semantics. Receiver diagnostic
`soft_view` supplies bounded histograms and original-index extrema over actual cell
or coding-order LDPC values, kept as separate planes. [Reference/soft contracts](user/api/slicer-views.md)
return scientific geometry/statistics only; adapters own pixel coordinates, labels
and colors. Direct bin-edge comparisons preserve tiny signed likelihood values;
no probabilities, empirical BER or decoder changes are inferred.

`api/physical` inspects configured full-FFT roles through existing captured-layout
admission and the physical layout owner, preserving original source identity/grid.
`api/full_loop/physical` queries actual retained TX bins or raw RX FFT bins and
uses the waveform owner for instantaneous squared magnitude, without another FFT
or per-Hz PSD scaling. Known zero and unavailable history remain distinct.
`api/full_loop/transmit_cells` preserves typed mapped/interleaved values and
actual optional packing roles. A separate metadata-only interleaver projects
roles only for the first proven aligned source symbol; later history stays
unknown. All queries are bounded to 8192 bins/cells, retain original context and
reuse backend role geometry. Qt retains screen coordinates, labels and colors.
See the [physical view contract](user/api/physical-views.md). The calibrated channel
and catalog/sweep operations below complete the accepted API-02 backend scope;
Qt adoption remains a separate delivery task.

`api/full_loop/instruments/sequence` adds an explicitly ordered frame-stage
spectrum diagnostic over actual retained IFFT, prefix, window or RX useful frames.
A focused waveform owner preserves each original channel symbol/sample interval,
checks consecutive symbols and physical stride, and stops at incompatible or
incomplete history. It reports diagnostic sequence positions separately from
physical origins and true contiguity; no prefix gap is filled or overlap added.
The existing Welch owner and one unchanged PSD viewport projection supply bounded
normalized values. The original contiguous `spectrum` operation and retention
defaults remain compatible. See the [sampling-basis contract](user/api/full-loop-observations.md#ordered-frame-stage-spectrum).

`signal_processing/channel/spectrum` projects the existing full-resolution PSD
and full-band ChannelPower into explicit normalized or millivolt-squared units,
using the existing power owner and original physical roles. Calibration does not
apply gain or run a channel. `api/full_loop/instruments/channel` exposes actual
calibrated time-stage spectra, fixed channel taps and amplifier-only physical-bin
views. After-amplifier observations explicitly derive from the same retained TX
samples/bins through the accepted gain, excluding CPA/H/noise; receiver input
always uses actual modeled output. Original source contexts and derived reference
planes remain separate. `api/transmitter/calibrated` supplies the same electrical
projection for actual idle TX PSD without applying configured channel effects.
The full occupied-band integral includes internal holes and is independent of
viewport reduction. Original normalized methods and retention defaults remain
compatible. Native Python delegates these operations and releases the GIL.
See the [channel spectrum contract](user/api/channel-spectrum.md) and the
[accepted API-02 evidence](development/features/unified-qt-workbench/validation.md#uiu-api-02-public-full-loop-and-observations-accepted).

`api/full_loop/sweep` owns complete-catalog sweep admission, reusing single-request
preparation and independently controlled execution. It retains raw source IDs
separately from checked run IDs, preflights every selected original profile,
preserves current edited requests, and constructs one per-profile request at a
time over shared original inputs. `ProfileCapture::simulation_profile` preserves
original loading/provenance while exposing the existing checked run-ID subset;
the complete source catalog remains unchanged. Native Python mirrors these
operations and owns its plan/request handles. See the
[exact contract and owner map](development/features/unified-qt-workbench/design.md#uiu-api-02-complete-catalog-and-bounded-sweep-unit)
and [serial plan guide](user/api/full-loop-sweep.md). Backend API-02 acceptance is
complete; Qt's serial dispatcher and aggregate retained-result budgets remain
UIU-DS-01/UIU-SESSION-01 responsibilities.


The [source-verified recovery prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-source-verified-fec-recovery-prerequisite)
keeps whole-run payload accounting in simulation/channel/results. The public
FullLoopResult.fec_recovery operation and FullLoopFecRecovery type project the
actual generated, recovered, rejected, source-mismatched and unrecovered totals.
Native Python delegates that same constant-size query. It changes no decoder,
receiver input, original report serialization, observation window or retained
word policy. Qt adoption remains a separate UIU-DS-01 unit after paired acceptance.

The [source-file admission prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-source-file-admission-metadata-prerequisite)
adds passive file_limits/file_info and immutable with_fill operations in
api/admission/source_info. Existing FilePayload owns byte/work validation and
shared original storage; the high-level report preserves original/fill counts,
independent fill policy and empty-versus-continuous identity. Fill replacement
retains original bytes/name/hash without another large copy. Native Python is
conversion only. Qt source/editor/worker consumption remains separate UIU-DS-01
work after the paired prerequisite; schema and source-stream behavior do not change.

The [raw source-catalog prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-raw-source-catalog-admission-prerequisite)
adds source-catalog variants for measured sequence/response admission and Designer
creation/association. ProfileCapture.frame borrows the existing source-data DTO;
SourceProfileFrame is a nominal alias, not a scientific engine export. Original
byte IDs, source order and decoded-source provenance remain separate from checked
run IDs and original capture provenance. Existing planner/evaluator owners supply
all validation and calculations. Native Python returns an owned frame dictionary
and delegates the same admission/design operations. Qt adoption remains a separate
UIU-DS-01 consumer unit; no simulation-ID domain or scientific behavior changes.

The [profile input owner](development/features/unified-qt-workbench/design.md#uiu-ds-01-profile-input-owner-facade)
retains one immutable public source catalog and its shared exact original bytes.
Tree rows use authoritative scheme/metadata results; original display text remains
in a read-only view of already validated decoder JSON. Profile plots borrow the
same catalog. Existing session publication explicitly copies sorted source DTOs;
source order and original/decoded provenance stay separate. Public admission owns
geometry and supported input/name bounds, with existing saved-project contracts
preserved. This replaces the earlier per-view catalog admission in this owner.

The [original measurement-frame prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-original-measurement-frame-prerequisite)
adds a borrowed ChannelEstimate.frame operation and nominal channel/RxMER source
DTO re-exports. Native Python returns an owned channel-frame dictionary. Original
capture bytes/hash and decoder lineage stay in CaptureProvenance; decoded-frame
source metadata, exact device/channel/grid, epoch, I/Q and nulls remain unchanged.
No scientific algorithm, existing observation or admission behavior changes.
Qt measured-input adoption remains a separate UIU-DS-01 consumer unit.

The [ordinary measured-input owner](development/features/unified-qt-workbench/design.md#uiu-ds-01-ordinary-measurement-admission-facade)
uses public native loaders and read-only frame observations for ordinary RxMER/H
admission. A compatibility DTO copy preserves legacy editor original-file source
metadata without mutating public decoded-source frames/provenance. Existing editor
storage and its independent 64-MiB collection policy remain; Designer detection,
recipe evaluation and measured-model planning retain explicit frozen migration
debt. This partial owner migration does not establish parent/final acceptance.

The [profile-performance observation](development/features/unified-qt-workbench/design.md#uiu-ds-01-profile-performance-observation-prerequisite)
projects each original source carrier through existing typed CarrierMer/FecReport
owners. FullLoopResult.profile_performance returns original key/identity, exact
frequency/role and diagnostic post-equalization power/count/MER, independent ideal
Shannon capacity, observation-window FEC/BER and whole-run unfinished totals.
Private report projection helpers are shared with the classic report path; no
scientific algorithm, reference plane or public classic schema changes. Native
Python returns the same owned dictionary. The downstream performance viewer now
consumes that accepted observation and public FecReport getters, preserving its
existing curve/counter JSON, source-frequency selection and partial states.
Only presentation grouping/axis policies remain in Qt; its independent QAM-history
migration and parent acceptance remain open.

Channel/amplifier and RX time-stage spectra consume the existing public calibrated
spectrum operations; raw RX FFT plots consume physical_bins power observations.
Qt performs no gain, PSD, logarithmic power or electrical integration. Configured
H and received H-hat/impulse views use FullLoopResult.response, with missing
estimates remaining unavailable. Physical PLC bounds come from public layout
observations. Existing shared renderers retain presentation only; receiver
QAM/soft-history and measurement/session migration remain explicit downstream debt.

The [measured-input prerequisites](development/features/unified-qt-workbench/design.md#uiu-ds-01-measured-input-prerequisite-gaps)
add only a typed source-catalog synthetic-unity response preview and an immutable
Designer limits report. The OFDM API reuses existing response projection/view
owners without claiming a measured capture; native-input reports existing Designer
domains from their constants, including its distinct aggregate-value guard. Native
Python mirrors both operations. Paired acceptance precedes the Qt consumers
described below; no scientific algorithm, domain value or saved schema changes.

The [measured-input/channel adapter adoption](development/features/unified-qt-workbench/design.md#uiu-ds-01-measured-input-and-configured-channel-adoption)
retains the original public source catalog with the selected source-frame snapshot.
Accepted Qt input storage holds passive public RxMER frame DTOs/options and an
immutable public channel capture; incomplete saved projects still load without
claiming cross-input scientific readiness. Public sequence, response/unity and
configured-channel operations own admission, projections, residual conversion,
physical planning and gain. Response association retains its independently accepted
tolerance. Qt formats bounded authoritative views and preserves selector/axis labels,
original bytes/hashes, PLC overlays and safe project adoption. The [Designer/export adoption](development/features/unified-qt-workbench/design.md#uiu-ds-01-designer-and-export-owner-adoption)
uses immutable public RxMerDesign admission, source-catalog flat/imported creation,
recipe replacement, materialization and previews, plus native-input export. Qt
retains only envelope transport/control restoration, immutable original identities,
PLC overlays and common-axis screen projection. QML button/count/edit guards read
the public limits report; unavailable limits disable scientific actions. Existing
recipe domains, saved envelopes and noncompounding behavior remain compatible.
The final receiver consumer below adopts bounded archives and authoritative
soft/QAM projections; complete downstream milestone acceptance passes below.

The [bounded receiver archive prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-bounded-receiver-archive-prerequisite)
provides FullLoopReceiverArchive with finite actual cells and one original decoder
observation, releasing full jobs, inputs and stage stores. Validated independent
history count/byte policies preserve original physical/coding coordinates and
reuse the live public selection/MER/decision/soft implementations. Native Python
mirrors the same owner, including existing compatibility import paths. The
[paired acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-bounded-receiver-archive-api-accepted)
precedes the [receiver consumer and dependency exit](development/features/unified-qt-workbench/design.md#uiu-ds-01-receiver-consumer-and-dependency-exit).
Qt history stores only detached public archives with application run identity.
Live/archive QAM queries supply all-selected metrics and bounded original cells;
decision/soft queries supply slicing, endpoint counts, histograms and contiguous
coding-order extrema. Qt only translates selectors and formats labels/geometry.
Missing decoder observations stay unavailable, independent of physical-cell soft
data. Archive failures do not discard completed FEC/performance outcomes.
The Qt manifest now reaches all scientific/native-input owners through `merlin`;
the three direct scientific dependencies and final frozen sites are removed.
[Consumer/milestone evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-receiver-public-api-and-dependency-exit)
owns acceptance; session isolation remains a separate task.

Independent PHYs do not depend on Qt, Python, the facade or each other.

The [operation/parity matrix](development/features/unified-qt-workbench/api-gap-matrix.md#operation-and-parity-matrix)
records exact existing lower-level call owners and missing public observations.
Each gap gets a typed public operation, Rust/Python parity, independent scientific
and API tests and a focused validated commit before Qt adopts it. Do not solve a
gap by exposing whole internal modules. Existing downstream API imports and
Python `merlin.Simulation` retain behavior. An automated Cargo/source boundary
check initially permits only reviewed pre-existing migration sites with sunset
tasks; final acceptance requires zero scientific migration entries. The implemented
[Cargo/source guard](../tools/validation/qt_api_boundary.py) uses exact dependency
records and whole-file hashes from the [legacy record](development/features/unified-qt-workbench/legacy-qt-boundary.json).
It rejects new/unreviewed direct package identities, including aliases, and is
called by Qt checks and Master preflight. Infrastructure packages carry explicit
non-simulation roles; this lexical gate does not replace scientific-owner review.

Requirements: [REQ-UIU-02](requirements.md#req-uiu-02), [REQ-UIU-03](requirements.md#req-uiu-03), [REQ-UIU-09](requirements.md#req-uiu-09), [REQ-UIU-24](requirements.md#req-uiu-24).
Delivery: [UIU-BOUND-01](development/checklist.md#task-uiu-bound-01), [UIU-API-01](development/checklist.md#task-uiu-api-01), [UIU-API-02](development/checklist.md#task-uiu-api-02), [UIU-API-03](development/checklist.md#task-uiu-api-03), [UIU-API-04](development/checklist.md#task-uiu-api-04), [UIU-API-05](development/checklist.md#task-uiu-api-05).

UIU-API-03 implements a bounded idle upstream resource grid. The focused
`crates/ofdma/src/resources/view.rs` projection reuses ResourcePlan visits and
original configuration metadata, retaining pilots/data/complementary, exclusions,
zero-loaded minislots and unallocated physical positions. The public session
operation returns owned original frame/sample coordinates and unchanged
configuration generation, with Rust/native Python parity and finite cell/JSON
budgets. It introduces no pilot placement or Qt scientific algorithm. See the
[resource-grid owner/signature design](development/features/unified-qt-workbench/design.md#uiu-api-03-idle-upstream-resource-grid-observation).
The [backend acceptance](development/features/unified-qt-workbench/validation.md#uiu-api-03-idle-upstream-resource-grid-accepted)
passes upstream/facade and installed-wheel checks; its [native Qt viewer](development/features/unified-qt-workbench/validation.md#uiu-us-04-integrated-native-resource-grid-acceptance) has separate integrated acceptance.

UIU-API-04's [instrument audit and report-view design](development/features/unified-qt-workbench/design.md#uiu-api-04-upstream-instrument-gaps-and-report-views)
reuses upstream actual QAM/PSD and existing decoded/verification reports. The
implemented `crates/ofdma/src/instruments/recovery.rs` owner supplies typed scalar
verification/FEC summaries and bounded original completed-word paging. Its
[focused acceptance](development/features/unified-qt-workbench/validation.md#uiu-api-04-bounded-recovery-view-unit)
preserves independent source versus decoder outcomes and avoids whole-report UI
copies or adapter calculations. The response, actual receiver-estimate, soft and
display units below complete the identified instrument contracts.

The implemented [configured response unit](development/features/unified-qt-workbench/design.md#uiu-api-04-configured-response-and-periodic-impulse-unit)
exposes admitted corrective C, deterministic physical H and their composite
through the existing idle session and frozen report. The focused
`crates/ofdma/src/instruments/response.rs` owner reuses upstream C replay,
channel settings and the shared transform; explicit time-varying H rejects static
queries. Optional impulse data is a complete periodic diagnostic with explicit
aliasing and units, independent of frequency zoom. Actual received-pilot estimates
remain separate through the implemented receiver retention described below.
The [unit evidence](development/features/unified-qt-workbench/validation.md#uiu-api-04-configured-response-and-periodic-impulse-unit)
records local core/native acceptance and the retained initial pause-test timeout
followed by successful unchanged-case checks and complete installed-suite retry.

The implemented [received-pilot retention unit](development/features/unified-qt-workbench/design.md#uiu-api-04-received-pilot-estimate-retention-unit)
retains completed normal receiver estimates with opt-in aggregate frame/scalar
budgets, preserving default behavior and transactional/cancellation boundaries.
Its typed report views keep missing bins and actual C×H estimates separate from
configured-response diagnostics. Its [scoped Rust/native acceptance](development/features/unified-qt-workbench/validation.md#uiu-api-04-actual-received-pilot-estimate-unit)
preserves existing science/defaults. The complete instrument contracts also pass
the final backend integration gate linked below.

The implemented [soft-metric retention unit](development/features/unified-qt-workbench/design.md#uiu-api-04-actual-receiver-soft-metric-retention-unit)
exposes actual normal-receiver demapper/derandomized cells and completed LDPC-input
words through independent opt-in aggregate budgets. Its
[scoped Rust/native acceptance](development/features/unified-qt-workbench/validation.md#uiu-api-04-actual-receiver-soft-observation-unit)
preserves default behavior, estimate limits and completed decoder outcomes.
Decoded decisions do not substitute for missing soft observations.

The implemented [upstream display contracts](development/features/unified-qt-workbench/design.md#uiu-api-04-constellation-pairing-and-received-response-display-unit)
expose backend-normalized compatible QAM references, exact actual-stage
pairings and amplitude/phase of retained received-pilot estimates. Raw stage
planes stay distinct; unsupported overlays never substitute configured truth.
[Scoped acceptance](development/features/unified-qt-workbench/validation.md#uiu-api-04-qam-pairing-and-received-response-display-unit)
passes. The [final API-04 backend acceptance](development/features/unified-qt-workbench/validation.md#uiu-api-04-upstream-instrument-backend-accepted)
passes the full Rust and installed native suites, completing the backend task.
Qt adoption and rendering remain separate delivery tasks.

### Unified Qt source ownership

The downstream startup path is labelled **CMTS Transmitter → Channel Simulator →
CM Receiver**; the upstream path retains its CM transmitter/CMTS receiver
endpoints. These labels preserve the same block objects, controls, scientific
owners and drill-in routes. [REQ-UI-DS-LABELS-01](requirements.md#req-ui-ds-labels-01)
and [UI-DS-LABELS-01](development/checklist.md#task-ui-ds-labels-01) own the
endpoint names and native evidence. The
[note-free startup cards](development/checklist.md#task-ui-ds-labels-02) keep
Downstream and Upstream block text consistent.

Current downstream migration status is recorded by the
[receiver/dependency exit](development/features/unified-qt-workbench/validation.md#uiu-ds-01-receiver-public-api-and-dependency-exit).
The incremental checkpoints below preserve their original scope and evidence;
their earlier pending-consumer/frontier counts are historical. The official
checklist owns completion of the complete downstream gate and later sessions.

One native executable, `Merlin.Workbench` URI and current Main resource entry URL
are retained. QML has shared shell/theme/components and separate downstream and
upstream subtrees. Registered QObject entry files all remain in `src/bridge/`
for pinned CXX-Qt 0.7.3; direction adapter implementation lives in separate Rust
subtrees. Platform/update/I/O code remains application infrastructure. Exact
first destinations and consumers/tests are in the inventory and
[migration plan](development/features/unified-qt-workbench/migration-plan.md#destination-layout).
Preserve UI-ORG-01/02 acceptance, copyrights, notices and working presentation;
no unused symmetric placeholder trees or blanket scientific shared modules.
The initial ORG-01 move places the fifteen existing generic components, theme and
About/help QML files under `apps/qt/qml/shared/{components,theme,about}` with exact
original contents. Coupled menu/settings/update shell views remain in their
current `qml/shell` location until UIU-SHELL-01; scientific views remain directional
migration work. The [organization design](development/features/unified-qt-workbench/design.md#uiu-org-01-shared-presentation-organization)
owns the focused relocation; [ORG-01 acceptance](development/features/unified-qt-workbench/validation.md#uiu-org-01-generic-presentation-accepted) records passing Qt/native evidence.
The [DS-01 placement prerequisite](development/features/unified-qt-workbench/validation.md#uiu-ds-01-downstream-placement-prerequisite-accepted)
now places existing downstream Rust owners in `apps/qt/src/downstream/` and views
in `apps/qt/qml/downstream/`, including `DownstreamWorkbench.qml`. Current scientific
calls remain unchanged behind the explicit relocated legacy guard until DS-01's
public-API adoption units remove them. The first settings adapter now uses
`merlin::downstream::TransmissionConfiguration` for admission and symbol timing;
its sample-rate display uses the named SI conversion under
`src/shared/presentation/constants.rs`. Receiver nearest-symbol display geometry
also comes from `Simulation::decision_region`; Qt maps its owned display fields.
Lifecycle adapter OCD admission uses `TransmissionConfiguration`, while receiver
tap identities use the public `FullLoopStage` re-export. The receiver-options
transport ceiling has its own owner under `src/downstream/common/constants.rs`,
independent of the equally valued OCD limit.
Recovered-data charts consume the public `FullLoopReport` and supplied comparison
counts. Their shared word-bar cap belongs to the same downstream constants owner
and remains independent of backend codeword retention.
At this earlier checkpoint confidence histograms and further scientific consumers
still awaited adoption. The receiver/dependency exit above supersedes that
frontier; session-isolation acceptance remains separate.

Before source-profile editor adoption, the
[DS-01 compatibility prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-source-catalog-ocd-compatibility-api-prerequisite)
now provides a passive public OCD/source-catalog check with
[paired acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-source-profile-compatibility-api-accepted).
Original byte-sized source IDs remain separate from checked run IDs. The operation
reuses existing backend geometry validation; its Qt consumer remains pending.
The next [idle replay-capacity prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-idle-replay-capacity-api-prerequisite)
now exposes the existing clock query on immutable sequence options before profile/
capture admission, with [paired acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-idle-replay-capacity-api-accepted).
Admitted sequences share that backend query without narrowing their duration
domain. Qt's selection-status consumer remains pending.
The [minimum-window prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-minimum-observation-timing-api-prerequisite)
adds an inverse complete-symbol clock query for existing timing help. Its minimum
whole-millisecond threshold is backend-owned, independent of UI run budgets;
[paired acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-minimum-observation-timing-api-accepted)
now covers both sample clocks, exact rounding and maximum source indices.
Generic integer SI scales share the DSP common constants owner. Qt help adoption
remains pending after this focused API prerequisite.

The [relative channel-power prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-relative-channel-power-api-prerequisite)
adds a backend-owned logarithmic normalized-power observation to the existing
non-exhaustive `ChannelSpectrum` result. This preserves the idle SA's relative
power readout without a logarithmic calculation in Qt. Linear integration,
electrical calibration and waveform processing retain their existing owners;
[paired API acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-relative-channel-power-api-accepted)
now passes before preview adoption. A common power-ratio factor serves integrated
power and existing power-density conversion, independently of amplitude scaling.

The [unnamed file-source prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-unnamed-file-source-compatibility-api-prerequisite)
preserves legacy finite file payloads whose saved display label is empty. Add an
explicit `SourceInput::unnamed_file` operation and native equivalent, using the
same source/fill owner and returning the original empty label. Keep named-capture
validation and profile/measurement provenance requirements unchanged. The saved
full-loop adapter admits that file-only case through the same public source API.
[Scoped paired acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-unnamed-file-source-api-accepted)
now passes before resuming the preserved Qt preview consumer.

The [idle TX facade unit](development/features/unified-qt-workbench/design.md#uiu-ds-01-idle-transmitter-preview-facade)
now uses public preview admission/execution, progress/cancellation, PSD and symbol
timing/window observations. Qt translates accepted self-contained original source/
profile sections into public inputs; it performs no source, FFT, window-generation,
calibration or logarithmic power calculations. A shared presentation owner formats
public spectrum buckets and physical PLC bounds. Existing legacy run/instrument
providers remain separate migration debt until their own facade adoption.
[Scoped consumer acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-idle-transmitter-preview-facade-accepted)
passes with the optimized Qt executable; subsequent scoped migration leaves 30
frozen legacy files.

The [resource build-cache correction](development/features/unified-qt-workbench/validation.md#uiu-ds-01-resource-build-cache-accepted)
keeps branding resource generation in the Qt build adapter. Existing pinned
`qt-build-utils`/`cc` build dependencies generate/link the same RCC initializer
with explicit nonempty resource-file watches. Do not vendor/modify the SDK or
dependencies, watch build outputs, suppress real source changes or clean targets
to recover freshness. Runtime/API/scientific ownership remains unchanged.

The downstream public control contract names the existing ChannelPhase enum
alongside ChannelProgress and ChannelJobStatus. Native Python control snapshots
retain their existing snake-case phase strings. This is the same engine-owned
type/serialization, not a separate Qt phase model; see the
[progress phase prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-public-progress-phase-prerequisite).
RunTiming now consumes that public enum for the unchanged status labels and
uses standard Duration conversion plus shared, unit-named clock constants for
elapsed-time formatting. Its wall clock remains independent of simulation time;
see [scoped timing acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-wall-time-adapter-facade-accepted).

The [worker budget/progress-age prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-worker-budget-and-progress-age-prerequisite)
adds immutable narrowing of a prepared request's active runtime budget and a
control query for actual backend notification age. The existing runtime validator
owns admission; a private timestamp shares the scalar progress mutex. Preserve
the public snapshot shape and distinguish notification wall age, paused time,
active host budget and simulated duration. Rust owns both operations; native
Python only converts them. [Scoped paired acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-worker-budget-and-progress-age-accepted)
passes; worker consumption is traced in the controlled consumer below.

The [typed engine diagnostic prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-structured-engine-diagnostic-prerequisite)
exposes the retained original code through downstream ApiError.engine_code()
and optional native exception metadata. The native upstream converter uses its
existing public source-code getter. Generic categories and original messages
retain their meaning; Qt help selects only registered codes. This is passive
diagnostic observation: [scoped paired acceptance](development/features/unified-qt-workbench/validation.md#uiu-ds-01-structured-engine-diagnostic-accepted)
passes; the worker/help consumer below now adopts it.

The [controlled worker consumer](development/features/unified-qt-workbench/design.md#uiu-ds-01-controlled-worker-facade-migration)
uses public FullLoopRequest/SweepPlan/Control for serial downstream execution.
Accepted source/profile originals, actual RxMER frames and original H are paired
explicitly during GUI edits and independent background Open. Scientific admission,
per-profile controls, active runtime and actual stage retention remain backend
owned. The Qt adapter projects bounded public stage pages into existing instrument
containers and retains the immutable public result as their authoritative owner.
Public notification age drives the separate UI wall clock without treating polls
as progress. H/profile tolerance remains independent of RxMER/profile tolerance.
The [scoped acceptance record](development/features/unified-qt-workbench/validation.md#uiu-ds-01-controlled-worker-facade-accepted)
tracks this consumer; remaining legacy input/instrument providers and the final
numeric audit keep UIU-DS-01 open. The later Designer/export consumer above now
uses public operations; earlier freeze records remain historical evidence.

The [transmitted PLC viewer](development/features/unified-qt-workbench/design.md#uiu-ds-01-transmitted-plc-message-viewer-facade)
now obtains packets, typed descriptor meanings, original offsets, pending/issue
state and actual transmission coverage from FullLoopResult.plc_messages(). Qt
formats the existing labels/tree and exact byte rows through a shared presentation
formatter; it no longer reassembles/decodes frames or duplicates completion timing.
Known labels, raw unsupported states and NCP-versus-data-profile identity remain
separate from backend capability admission. The existing backend tests retain the
old last-sample/overflow anchors; [consumer evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-transmitted-plc-message-viewer-facade-accepted)
tracks both those checks and actual Qt instrument compatibility. That viewer unit retires two whole legacy source exceptions.

The [pre-channel scatter consumer](development/features/unified-qt-workbench/design.md#uiu-ds-01-pre-channel-physical-bin-scatter-facade)
uses public actual physical-bin I/Q and carrier metadata rather than rebuilding
CarrierLayout in Qt. SubcarrierIndex owns explicit selector admission; the -1
open-bound convention and original invalid-range ordering remain UI policy.
Qt only filters visible points and draws unchanged values with named display
caps/margins. Physical Data remains distinct from proven payload/NCP provenance.
[Scoped evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-pre-channel-physical-bin-scatter-facade-accepted)
tracks its acceptance. Power graphs and waveform-spectrum views remain separate
frozen work; the current boundary retains 30 files/102 sites/three scientific
dependencies, and the parent task/final numeric audit remain open.

The [spectrum sample-budget prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-spectrum-sample-budget-prerequisite)
adds a passive TransmissionConfiguration.spectrum_average_capacity operation.
The existing waveform-spectrum owner computes complete overlapping windows for
the accepted FFT and caps them at its existing work policy. Rust/native Python
share the same validation and integer result; neither Qt nor Python reconstructs
Welch cadence. This preserves a caller's retained-sample budget through existing
spectrum query fields without changing their schema/defaults or scientific
processing. Actual retained availability remains separate. The supported
1024-sample-CP compatibility case and [paired evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-spectrum-sample-budget-api-accepted)
precede Qt spectrum adoption; no remaining frozen entry is retired here.

The [retained TX stage/physical-power unit](development/features/unified-qt-workbench/design.md#uiu-ds-01-retained-transmitter-views-facade-unit)
uses public actual bin power/frequency/role spans and transported-cell metadata.
These TX views retain graph reduction, axis coordinates and bounded role-color
groups; they no longer construct an interleaver or compute bin power. Three
whole-file exceptions retire after scoped acceptance, leaving 27 frozen files/
96 sites/three scientific dependencies. The two unchanged TX spectrum functions
remain frozen: ordered-frame electrical calibration requires a separate public
API prerequisite before their migration. Parent/final numeric acceptance stays open.

The [calibrated ordered-frame prerequisite](development/features/unified-qt-workbench/design.md#uiu-ds-01-calibrated-ordered-frame-api-prerequisite)
adds FullLoopResult.calibrated_spectrum_sequence through the existing sequence
and electrical owners. Its typed report pairs unchanged normalized sequence
metadata with calibrated/relative power from one estimate; original physical
gaps/overlaps remain explicit. Rust and native Python share the operation and
bounded result. [Focused paired evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-calibrated-ordered-frame-api-accepted)
precedes Qt adoption. No query/default/schema or frozen Qt record changes here.

The [TX spectrum facade adoption](development/features/unified-qt-workbench/design.md#uiu-ds-01-tx-spectrum-facade-adoption)
now consumes those public operations for retained IFFT/prefix/window diagnostics
and continuous output. Distinct named 16384/32768-sample presentation policies
reuse the public capacity planner. Readiness uses public inventory, PLC shading
uses configured public layout and graphs reuse the shared drawing viewport.
[Scoped consumer evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-tx-spectrum-facade-accepted)
preserves actual prefix/average/power/zoom semantics and retires one whole source
exception: 26 frozen files/94 sites/three dependencies remain. Parent task and
final numeric acceptance stay open.

The [RxMER animation preview unit](development/features/unified-qt-workbench/design.md#uiu-ds-01-rxmer-animation-preview-facade)
uses public NamedCapture/RxMer.from_frame admission and RxMer.preview for each
selected immutable original. Qt retains selection and display metadata, without
constructing a scientific replay plan or measurement viewport. Sparse ordering,
source/decoded hashes, original bytes and timestamps are preserved. Its
[Level 1 evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-rxmer-animation-preview-facade-accepted)
retires only preview.rs; 25 frozen files/93 sites/three dependencies remain.
Measurement admission/editors and parent/final acceptance remain separate work.

The [FEC monitor consumer](development/features/unified-qt-workbench/design.md#uiu-ds-01-fec-monitor-recovery-facade)
formats the accepted public whole-run recovery projection instead of subtracting
private counters in Qt. Histogram/segment geometry remains presentation only;
observation-window categories, compared bits/BER and partial/retained-word states
remain separate. The original independent classification oracle lives in the
backend. [Consumer evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-fec-monitor-recovery-facade-accepted)
retires receiver/fec.rs, leaving 24 frozen files/91 sites/three dependencies.
Parent and final acceptance remain open.

The [profile plot consumer](development/features/unified-qt-workbench/design.md#uiu-ds-01-profile-plot-inspection-facade)
uses original-preserving public capture admission and ProfileCapture.inspect.
Authoritative loading/role/coordinate/extrema, ideal Shannon and useful-rate
values replace Qt scientific reconstruction; the adapter only draws existing
single/overlay axes, lanes and labels. Single-view columns, overlay work bounds,
independent axis extents and rate/frequency units retain their distinct owners.
[Scoped evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-profile-plot-inspection-facade-accepted)
retires plot.rs. A narrowly reviewed test-only fixture preparation preserves
all profile model production/assertion bytes and its remaining private sites.
The boundary now retains 23 files/88 sites/three dependencies; the parent stays open.

The [source editor consumer](development/features/unified-qt-workbench/design.md#uiu-ds-01-source-editor-admission-facade)
uses public SourceInput/PrbsSeed/FileFillPolicy, file_limits/file_info and shared
fill replacement for admission and counts. Source snapshots in the existing
session store now hold the public source; the worker compares its bounded public
metadata with the admitted original input. All other session state/operations
remain unchanged, pending UIU-SESSION-01. Original source export, independent
widget seeds, dormant choices and readiness remain compatible.
[Scoped consumer evidence](development/features/unified-qt-workbench/validation.md#uiu-ds-01-source-editor-admission-facade-accepted)
includes affected Rust/native saved-project checks using the unchanged accepted
wheel. Source model/bridge entries retire; only the source field/import changes
in the still-frozen session owner. The boundary retains 21 files/85 sites/three
dependencies. Parent and final acceptance stay open.

Requirements: [REQ-UIU-04](requirements.md#req-uiu-04), [REQ-UIU-08](requirements.md#req-uiu-08), [REQ-UIU-25](requirements.md#req-uiu-25).
Delivery: [UIU-ORG-01](development/checklist.md#task-uiu-org-01), [UIU-DS-01](development/checklist.md#task-uiu-ds-01).

### Unified Qt session and file lifecycle

Upstream Save and recovery capture the idle session before dispatch. The file
worker can wait for a finite read-only inspector to release the session mutex.
GUI inspection remains nonblocking and active runs retain exclusive ownership.
[UIU-FILE-01 regression](development/features/unified-qt-workbench/validation.md#upstream-save-during-status-polling).

Desktop file and recovery checks use native local-file URLs and host-absolute paths. Original capture protection is checked through the same canonical-path lookup used by Save.

**Current status:** [SESSION integrated acceptance](development/features/unified-qt-workbench/validation.md#uiu-session-01-integrated-acceptance)
closes the frozen C1–C6 conditions with actual native direction/lifecycle,
retention and compatibility evidence. Earlier focused-unit frontier descriptions
below are checkpoint history. The native owners are implemented; persistent
visible tabs and direction-scoped shell actions now pass
[SHELL acceptance](development/features/unified-qt-workbench/validation.md#uiu-shell-01-persistent-tabs-and-scoped-actions).
Both view instances persist through idle, running and paused selection changes;
the existing native cursor and exact opaque direction keys guard each action.
Shared Settings/About remain available from either direction. Native directional
File adapters and dirty transactions now pass [UIU-FILE-01 acceptance](development/features/unified-qt-workbench/validation.md#uiu-file-01-native-routing-and-dirty-transactions), including actual Main/picker interactions and independent public API consumers.
Source preparation remains distinct from that executed acceptance. Recovery and final platform/numeric gates retain their
separate official tasks.

#### Opening a workbench from either tab

The shared shell owns saved-project navigation. On an empty Downstream or
Upstream tab, **Configure WorkBench** presents the same `WorkbenchEntryDialog`
with **Create New**, **Open Existing…** and **Cancel**. Open Existing and
**File → Open** use the same native project chooser, content detection and
target-direction dirty guard. A successful Configure entry opens the restored
direction’s settings. With a workbench already active, Configure opens that
direction’s settings directly. The upstream settings editor owns configuration
import. A saved project selected there gets one popup directing the user to
File → Open. [Requirement](requirements.md#req-wb-open-01) ·
[Acceptance task](development/checklist.md#task-wb-open-01).

Accepted user choices: **one active run across both tabs initially** and
**Save the active direction's project**. Each direction owns configuration,
inputs, accepted generation, session, run identity, worker control, results,
instrument selections, path and dirty state. Replace current implicit latest
result/input singletons with explicit session-owned state. Callbacks carry
direction/session/generation/run identity; stale results cannot overwrite another
session. Tab switching preserves work and does not stop execution. A paused run
retains the shared execution slot. Controls target the selected tab's own session;
another active direction is indicated and a second Start is rejected visibly.
Future concurrent dispatch requires aggregate resource admission and isolation
tests, not shared scientific configuration or a different API architecture.

The [explicit ownership foundation](development/features/unified-qt-workbench/design.md#uiu-session-01-explicit-ownership-foundation)
under `apps/qt/src/shell/` provides separate typed configuration/result owners,
checked callback identities, a shared terminal-acknowledged run lease and retained
resource reservations. Its [focused acceptance](development/features/unified-qt-workbench/validation.md#uiu-session-01-explicit-ownership-foundation)
tests the pure application contracts. The [actual downstream host adoption](development/features/unified-qt-workbench/validation.md#uiu-session-01-actual-downstream-host-and-terminal-adoption)
now registers these Rust application components in the existing native binary,
binds Context/Model to canonical direction generations and uses the common worker
terminal. The [upstream QObject consumer](development/features/unified-qt-workbench/validation.md#uiu-session-01-upstream-qobject-and-background-preparation) now delegates configuration and report-target preparation
off-GUI to the public upstream controller on the same host. Actual direction
adapters must reserve
all reachable payload ownership and container/shared-root populations, retain the lease outside panic unwinding and consume a
real terminal envelope before reopening admission. Source-only primitive tests
do not establish direction-session or aggregate-memory runtime acceptance.

The [explicit downstream context migration](development/features/unified-qt-workbench/design.md#uiu-session-01-explicit-downstream-context-migration)
replaces the six input/section/result/history/prepared-model data singletons with
owner-scoped handles. Every scientific data operation receives its context;
QObject construction alone shares a fixed downstream bootstrap handle. Prepared
models use an isolated candidate and rebind after removal from the target's
transfer store, avoiding retained-owner cycles. Existing public queries, worker
semantics and project bytes remain unchanged. Its
[consumer evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-explicit-downstream-context-migration)
is the historical context-only checkpoint. The later host adoption establishes
downstream dispatch and identity wiring; the subsequent upstream adapter adds
canonical GUI adoption. Complete aggregate admission remains pending.

Downstream Context now couples accepted Inputs and saved sections in one
immutable admitted owner. Read handles retain that owner across replacement;
source/profile/measurement/power/loss Apply prepares a complete candidate and
matching saved document before publication. Rejection preserves accepted editor
and input state. Save/recovery borrows the charged section map through the
existing project validator/serializer and atomic write, preserving legacy JSON.
Queued Open inputs use the target budget, captured downstream key and original
accepted snapshot; a compare/swap checks owner identity under one store lock,
covering intervening Apply before generation refresh. Adoption
rejects stale/foreign targets before replacing inputs, transfer storage or the
native Save path. Receiver requests/plans and idle transmitter inputs now admit
against that target budget during background preparation. Adoption holds the
accepted-owner lock through the guarded canonical readiness transition, then
stamps the genuine key and publishes the project. GUI attachment reuses those
owners without a new reservation or generation change. Successful Apply/New
discards unconsumed older transfers; rejected edits preserve them. Other
application metadata, control/transport infrastructure and persistent presentation
closure remain open under UIU-SESSION-01. See the
[target preflight design](development/features/unified-qt-workbench/design.md#uiu-session-01-prepared-project-target-preflight).
See the [focused design](development/features/unified-qt-workbench/design.md#uiu-session-01-atomic-accepted-inputs-and-prepared-projects).

Source/profile/measurement editor models now carry independent actual-capacity
reservations. Begin/stage/edit/cancel/Apply prepare and admit a finite candidate
before replacing the GUI model; coupled Apply admits both model and accepted
Inputs/documents before committing. Queued Open/New transfers hold these guards
and use the existing target check. New preflights every reset before changing
inputs or the Save destination, preserving appearance and old snapshot aliases.
Untouched measurement defaults borrow static decimal text; parsed text retains
its own capacity charge. The thin profile QObject owns its Context and admitted
model independently, preserving existing invokables. See the
[editor ownership design](development/features/unified-qt-workbench/design.md#uiu-session-01-retained-editor-candidates-and-prepared-transfer).
Designer Origin children retained by captures are counted here. Retained QML
presentation and outer infrastructure still require closure before
UIU-SESSION-01 acceptance.

Receiver QAM registries admit their actual Vec slot and status-string capacities
before replacement; selected immutable Snapshot aliases retain their original
scientific guards. Performance registries normalize retained buffers to occupied
slots already covered by each Entry, and clear drops the full buffer. Initial
catalog preparation admits both registries before replacing either old history.
Fixed Store/Context admission is recorded in the
[canonical Store unit](development/features/unified-qt-workbench/design.md#uiu-session-01-canonical-fixed-downstream-stores). See the
[registry storage design](development/features/unified-qt-workbench/design.md#uiu-session-01-receiver-registry-storage).

The GUI RxMER Designer Session and independently cloned generation/export Session
inputs use the same actual-capacity admission. Begin preserves its previous owner
on rejection; workers keep their input guard through actual completion even after
GUI replacement or destruction. Existing preview/build/export operations borrow
these owners. Control/closure/channel/fixed infrastructure and retained presentation
remain distinct pending owners. See the
[Designer input design](development/features/unified-qt-workbench/design.md#uiu-session-01-retained-designer-session-copies).

Immutable export Prepared products admit complete frame/JSON/error capacities
before terminal queue publication. A charged shared root keeps the product alive
across Ready/save-worker aliases. Working retains previous Ready until known
completion, restoring it on rejection/cancellation/disconnection; failed spawn
does not consume it. Thin QObject calls delegate the existing public-API lifecycle
to `bridge/rxmer_export/lifecycle.rs`. Outer worker infrastructure and retained presentation remain pending. See the
[export-product design](development/features/unified-qt-workbench/design.md#uiu-session-01-retained-export-products-and-ready-state-rollback).

Generated Designer capture batches admit their actual original/frame/Origin
storage before entering a single-slot completion queue. A concrete staging handoff
keeps the source reservation until independent editor admission succeeds; rejected,
cancelled or stale completions preserve the old model and dispose the guarded
batch. Existing mapping, selection and scientific staging behavior is preserved.
Control/closure/channel/fixed infrastructure and retained presentation remain pending. See the
[capture-batch design](development/features/unified-qt-workbench/design.md#uiu-session-01-retained-designer-capture-batches).

Generation workers independently admit parsed recipe requests and GUI work
selection snapshots, including actual hash, profile-text and playback capacities.
Export preparation admits its parsed Request and fixed Selection together. These
input guards survive detached execution and overlap final output admission;
input rejection and spawn failure preserve prior accepted/Ready data. Child
traversals are reused from the existing Session/Model owners, without a new
accounting framework. Outer control/closure/channel infrastructure and retained
presentation remain pending. See the
[worker-input design](development/features/unified-qt-workbench/design.md#uiu-session-01-retained-designer-worker-inputs).

Designer generation/export terminal errors now carry admitted actual message and
optional private diagnostic storage. Detailed guards survive queueing and borrowed
response construction. If metadata or admission rejects that error, its owned
payload drops before a fixed rejection variant is published; no uncharged dynamic
error is retained as a fallback. Existing cancellation/disconnection text remains
static, and admitted original error text/help remains unchanged. Fixed transport/
control infrastructure and persistent QML remain pending.
See the [error-completion design](development/features/unified-qt-workbench/design.md#uiu-session-01-retained-worker-error-completions).

Export save completions independently admit their actual Value/JSON storage before
queueing. The guard survives response construction; normal path/summary/cancel/
error fields remain unchanged. If status details cannot fit after publication, a
payload-free Copy status preserves whether export succeeded, was cancelled or
failed. Its static message reports that actual outcome without an unavailable
saved/path pair. The original Ready product remains guarded. A narrow picker seam
exercises real public-API JSON publication and no-overwrite behavior without
changing production native selection. Fixed control/transport/closure infrastructure
and retained presentation remain pending. See the
[save-completion design](development/features/unified-qt-workbench/design.md#uiu-session-01-retained-save-completion-data).

The shared [terminal transport](development/features/unified-qt-workbench/design.md#uiu-session-01-terminal-worker-transport)
under `shell/worker.rs` keeps genuine run leases outside worker unwinding and
tags queued callbacks explicitly. Known completion can release admission after
GUI disposal; cancellation alone cannot. OS spawn failure returns its unstarted
lease. [Transport evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-terminal-worker-transport)
initially validated this source-only component. Its [real downstream consumer](development/features/unified-qt-workbench/validation.md#uiu-session-01-actual-downstream-host-and-terminal-adoption)
now preserves the genuine lease through Profile/Rejected/Finished data until the
common terminal. A concrete `shell/application.rs` host owns canonical readiness
and callback generations; actual scientific configurations/results remain in
their direction owners. Reconfiguration cancels only its old generation, and
prepared projects rebind to their actual target host. Aggregate scientific and
application owner admission remains required; readiness metadata charges do not
establish that closure.

The [canonical fixed downstream Stores](development/features/unified-qt-workbench/design.md#uiu-session-01-canonical-fixed-downstream-stores)
admit each actual `Arc<Retained<Mutex<T>>>` pointee and one shared root before
allocation. The five Stores share their reservations through Context aliases;
dynamic children retain their separate existing guards. Detached project loading
creates independent Stores against the target application's same counter and
passes only that host across the worker boundary. Explicit-context editor,
receiver and preview construction avoids unused worker bootstrap hosts. Three
queued editor wrappers are boxed, keeping their already charged storage separate
from the fixed PreparedModels Store. Take-before-attach preserves acyclic target
ownership. The fixed application/gate/accounting graph is now covered by the
[canonical host unit](development/features/unified-qt-workbench/design.md#uiu-session-01-canonical-fixed-application-host).
Worker infrastructure and persistent presentation admission remain separate gates.

The canonical host admits its three fixed shared pointees: Accounting, GateStorage
and Sessions. Application-only counter construction checks its exact baseline
before allocation and retains it until final counter disposal, without a strong
reservation back to itself. Generic counters retain their zero baseline. Gate
state drops before its covering guard; lease aliases keep that guard alive after
host destruction, through genuine terminal acknowledgement or disposal. The
Sessions complement subtracts the two already charged inline readiness layouts,
so the idle total counts each fixed pointee once. Readiness candidate admission
and all dispatch transitions remain unchanged. Scientific controls, concrete
worker/transport owners, other retained metadata and persistent presentation
remain separate pending closure; this fixed graph does not establish SESSION
acceptance or total heap/RSS bounds.

The [downstream request/plan admission](development/features/unified-qt-workbench/validation.md#uiu-session-01-downstream-request-and-plan-owner-admission)
uses actual public root metadata with concrete wrapper storage and two added Arc
roots. Model and Worker share immutable charged owners. Cross-host prepared-project
rebind admits complete target coverage before aliasing the same scientific roots;
original aliases retain their source charge. The
[backend result target](development/features/unified-qt-workbench/validation.md#uiu-session-01-downstream-backend-result-target-admission)
is reserved before execution and retains its charge through queued/current/old
aliases. Its fixed root is replaced once with the actual ResultData wrapper and
final shared root. Rejected targets preserve accepted science.
[Per-profile execution requests](development/features/unified-qt-workbench/validation.md#uiu-session-01-per-profile-execution-request-admission)
finish finite selection/runtime preparation, release the intermediate candidate,
and admit the final actual public footprint before execution. Their charged
immutable owners survive until that call returns; accepted sources remain charged.
The [stored observation/capture graph](development/features/unified-qt-workbench/validation.md#uiu-session-01-stored-observation-and-capture-admission)
now reserves individual query overlap and its exact normalized display target.
Projection rejection retains backend science with empty display buffers and a
static Receiver diagnostic. Display fields/guards drop before the enclosing
backend/fixed-layout reservation. Independently requested instrument/transport
outputs and other application owners still require separate admission.

The [idle transmitter preview](development/features/unified-qt-workbench/validation.md#uiu-session-01-idle-transmitter-preview-owner-admission)
shares an admitted immutable prepared request/layout with its worker and reserves
the public preview target before generation. The reservation follows the actual
queued/current product until disposal. Prepared-project transfer admits target
coverage before cancelling or replacing the live analyzer; old source aliases
keep their own charge. Control, diagnostic and independently requested display
owners remain separate from these prepared/product charges.

[Detached receiver histories](development/features/unified-qt-workbench/validation.md#uiu-session-01-detached-receiver-history-admission)
reserve the public archive target plus the actual Snapshot wrapper and outer Arc
before copying. The archive moves into that wrapper; its last reservation follows
registry and selected old aliases through replacement, clearing and final drop.
Host rejection preserves the prior entry and scientific result. Entry diagnostics,
registry capacity and independently returned instrument views remain separate owners.

[Stored profile performance](development/features/unified-qt-workbench/validation.md#uiu-session-01-copied-receiver-performance-admission)
uses finite public query/FEC preparation, then admits actual normalized Entry
storage before registry adoption. All initial entries must fit before Start
clears history; rejection returns the unstarted global lease and preserves the
accepted report. A later display admission failure still publishes completed
science. Outer registry capacity and independently returned views remain separate.

Explicit [accepted-edit cancellation transitions](development/features/unified-qt-workbench/design.md#uiu-session-01-accepted-edits-during-cancellation)
preflight immutable candidates and checked revisions before cancelling the old
generation. They preserve the legacy downstream edit/invalidation contract while
retaining Busy until old-worker termination; ordinary reject-while-Busy configure
operations remain available. Real downstream adapter adoption now uses the canonical host and terminal transport;
the upstream QObject uses the same host with independent preparation/control
state. The separate
[approved retention accounting contract](development/features/unified-qt-workbench/retention-contract-decision.md)
bounds retained payload bytes, ordered-container entries and shared allocation
roots independently. Payload bytes include fixed owned values, requested storage
capacity and nested/cached/shared payloads; shared roots may be conservatively
counted repeatedly. Allocator, private tree-node and reference-count bookkeeping
are excluded from bytes; this is not a total-heap or RSS guarantee. Each dimension
uses checked aggregate admission before allocation/copy, and reservations survive
queued, replaced and aliased ownership until final drop. Scientific roots must
provide typed footprint metadata and pre-production bounds through public APIs;
Qt must not inspect private storage or infer bounds from serialized JSON.
The approved output-construction boundary includes simultaneously retained copy
source/target and candidate owners. Temporary backend builders and numerical
scratch use separate finite execution limits; no aggregate scratch-byte or RSS
guarantee is claimed. Final retained capacities still require pre-production
enforcement and admission.

The [frozen SESSION closure list](development/features/unified-qt-workbench/session-closure.md)
limits remaining work to six existing acceptance conditions. Functional dispatch
is implemented; complete its concrete ownership gaps and current acceptance,
then proceed to the persistent-tab shell without adding unrelated infrastructure.

The user-approved [presentation/channel clarification](development/features/unified-qt-workbench/retention-contract-decision.md#approved-presentation-and-channel-boundaries)
adds explicit logical UTF-16 bytes, array/object entries and open/retained-view
limits for persistent QML, while Rust keeps actual-capacity accounting. Standard
channels charge message data plus channel/slot populations and exclude private
synchronization bookkeeping. Existing bounded transport remains appropriate;
hidden data and queued/worker aliases remain covered until disposal. The existing
application counter now also admits persistent presentation through the thin
`bridge/presentation_retention.rs` QObject, `shared/presentation/retention.rs`
state and QML `shared/presentation/PresentationOwner.qml`. The named desktop
policies independently allow 64 MiB logical UTF-16, 1,000,000 array/object entries,
256 retained owners and 32 open views. The retained-view ceiling accommodates
both persistent direction trees; the earlier single-canvas ceiling of 128
exhausted during actual shell startup. They are application policies, separate
from Rust storage and scientific execution limits; no JavaScript capacity or
heap/RSS guarantee is claimed. `LogicalFootprint.js` counts ordinary JSON-shaped
values and derived copies before publication. Old/candidate reservations overlap;
parent-bound child plots share their witness, while independent derived models
and actual editable-text capacities retain a complement. Explicit QML properties
avoid eagerly creating an orphan Qt Dialog contentItem. Hidden/closed DTOs retain
coverage; clear/disposal releases it only after their aliases end. A rejected
candidate preserves its observation and context. Native lifecycle controls remain
live, successful Apply/Save remains successful, and indexed native actions wait
for a fresh synchronized catalog after rejected staging. See the [C5 owner map](development/features/unified-qt-workbench/design.md#uiu-session-01-c5-existing-persistent-presentation-owners)
and [consumer validation](development/features/unified-qt-workbench/validation.md#uiu-session-01-persistent-presentation-admission).
The [C6 integrated receipt](development/features/unified-qt-workbench/validation.md#uiu-session-01-integrated-acceptance) closes SESSION acceptance; visible shell adoption remains separate.

The [retained-root metadata prerequisite](development/features/unified-qt-workbench/design.md#uiu-session-01-public-retained-root-metadata-prerequisite)
uses a typed `RetainedFootprint` in the independent `merlin-api` leaf, re-exported
through `merlin::common`. Each scientific owner audits its own private/cached
children. Downstream FullLoopRequest, FullLoopSweepPlan, FullLoopResult and
FullLoopReceiverArchive, and upstream Simulation and BatchReport expose passive
metadata through their existing public API and native Python wrappers; walker implementation
support is excluded from the facade. This does not change scientific algorithms,
project schemas, historical archive statistics or existing downstream exports.
The [scientific control metadata prerequisite](development/features/unified-qt-workbench/design.md#uiu-session-01-scientific-control-allocation-metadata-prerequisite)
exposes passive retained_footprint operations for the three existing
FullLoopControl, TransmitterPreviewControl and upstream RunControl consumers.
Their scientific owners audit private shared allocations and optional common
cancellation children; the facade remains re-export-only. Paired native methods
reuse existing common quantities and error categories. The
[integrated evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-scientific-control-allocation-metadata)
validates Rust/native parity and affected consumers. Concrete Qt admission is
described below; complete SESSION acceptance remains pending.

The [concrete control admission unit](development/features/unified-qt-workbench/design.md#uiu-session-01-concrete-scientific-control-admission)
shares admitted scientific controls across Qt GUI, dispatch and execution aliases,
with separate concrete directional adapter charges before Start. The upstream
controller rejects a foreign-budget control before claiming the backend or lease.
Reservations survive final execution aliases, including cancelled or stale jobs;
product receipt alone does not prove worker termination. The
[focused integrated evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-concrete-scientific-control-admission)
preserves existing host ownership and scientific outcomes. Outer workers,
transport and remaining presentation owners still require separate admission;
this does not establish complete aggregate SESSION acceptance.

The [run-timing owner](development/features/unified-qt-workbench/design.md#uiu-session-01-concrete-run-timing-admission)
reserves its final guarded pointee and exact bounded profile-timing capacity before
Start. A single-use prepared token starts no clock; construction keeps the original
clock epoch after successful host admission. GUI/execution aliases share one
reservation until final drop. The
[focused evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-concrete-run-timing-admission)
preserves timing/progress and scientific behavior. Remaining application owners
and complete SESSION acceptance stay pending.

The [worker failure payload owner](development/features/unified-qt-workbench/design.md#uiu-session-01-admitted-worker-failure-payloads)
reuses admitted message/Diagnostic pointees across affected worker queues.
Upstream terminal errors retain the original public category and bounded Qt text,
dropping opaque backend errors before publication. Scientific error APIs remain
unchanged. [Focused primary evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-admitted-worker-failure-payloads)
covers queued/stale/disconnected disposal; enclosing transport and later GUI
copies remain separate pending owners.

The [offline help catalog](development/features/unified-qt-workbench/design.md#uiu-session-01-offline-help-catalog-lifetime)
uses bounded temporary owned parsing/lookup instead of a permanent parsed heap
cache. Embedded source data and existing message/Diagnostic contracts remain
unchanged, with [focused evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-offline-help-catalog-lifetime).
Returned diagnostics and persistent GUI copies remain separate owners.

The [original-path registry](development/features/unified-qt-workbench/design.md#uiu-session-01-original-source-path-ownership)
scopes source protection to the canonical host and charges actual path records.
Its guarded shared registry is a fourth host root, separate from the unchanged
counter/gate/Sessions core. Save checks both direction flags; successful guarded
downstream Open/New clears only downstream ownership. Existing inputs, project
encoding and atomic writes remain compatible, with [primary evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-original-source-path-ownership).
Other loader/project path copies now have the separate C4 evidence below;
complete SESSION acceptance remains pending.

The [persistent model metadata unit](development/features/unified-qt-workbench/design.md#uiu-session-01-persistent-direction-model-metadata)
reuses admitted application failures for persistent GUI error/Diagnostic pointees
and charges receiver options' actual dynamic children. Every configured Options
has an exact target-host witness, including zero-child options. Strict foreign
transfer reserves actual copies before mutating the source; same-host queued
failures move without readmission. Static notices borrow text. The separate
bridge Apply-help owner remains independently charged. [Primary C1 evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-persistent-direction-model-metadata)
preserves scientific/status/target-adoption behavior. Subsequent C2/C3 evidence
below closes those conditions; C4 is separately closed below. Complete SESSION
acceptance and persistent QML stay open.

The [concrete fixed runtime owners](development/features/unified-qt-workbench/session-closure.md#c2-concrete-fixed-layout-implementation)
admit DS Model, preview Analyzer and upstream workbench Model layouts before their
Box allocations. Each last nonoptional witness covers its inline worker/controller
storage once; separately guarded children keep their original charges. Prepared
Stores and GUI adapters hold Box handles, taking prepared owners before fresh
construction and preserving same-host attachment without readmission. Failed
construction leaves minimal unavailable controls and retries on the same host.
The preview product keeps its already admitted Box. Upstream preparation admits
its actual retained Mutex/controller slot and one root before publication; final
worker aliases retain that guard. [C2 primary evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-fixed-runtime-owners)
closes this fixed-layout condition. The subsequent C3 evidence is separate;
C4 closes separately below; C5/C6 remain required. No new scientific API or
framework is introduced.

The [concrete worker transport](development/features/unified-qt-workbench/session-closure.md#c3-concrete-transport-integration)
uses the same application counter for actual retained task/frame bytes, channel
owners and configured slots. Named desktop limits are 64 live channels and 256
configured slots; scientific footprint contracts retain their three quantities.
Each channel's actual shared witness and each independently held delivery remain
charged through final disposal. Finite inventories reserve DATA and terminal
frames before science; requested permit buffers are admitted before allocation.
Actual closure measurement includes its task wrapper. Separately guarded inputs
move through Box handles, while concrete atomic/control/recovery pointees and
Work/State/Job complements retain their own guards. Existing std transport,
original timing, scientific calls, partial results and lease acknowledgement
semantics remain. Rejection precedes dispatch/accepted-owner mutation. [C3 primary
evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-concrete-worker-transport)
closes this condition. The separate C4 evidence below closes paths/metadata.
C5 persistent QML and C6 complete SESSION acceptance remain required.

The [project-path/metadata unit](development/features/unified-qt-workbench/design.md#uiu-session-01-c4-project-paths-and-metadata)
admits actual PathBuf capacity and its boxed retained pointee before startup
storage, loader capture or Save candidate adoption. Startup uses the same
main-thread canonical host as GUI adapters. PreparedProject independently guards
its JSON metadata and fixed inline complement, preserving existing scientific,
editor, snapshot and C3 guards. Witness validation precedes the original atomic
accepted-state transition. Open/New move guarded products to the bridge; New's
flags finalize before admission. Existing Save borrows its destination; normalized
Save candidates overlap the previous path until the unchanged atomic writer
succeeds. Schema, original-source protection and scientific semantics remain.
[C4 primary evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-project-paths-and-metadata)
includes current UI-saved bytes through Rust and cached installed Python. C5/C6
remain required; SESSION stays unchecked.

The [pre-production archive pair](development/features/unified-qt-workbench/validation.md#uiu-session-01-pre-production-detached-archive-bounds)
computes exact detached target quantities and checks every limit before copying.
It preserves the legacy archive operation/statistic and scientific queries.
Native Python can construct immutable common quantities, matching Rust's existing
public struct literal. The [session-output pairs](development/features/unified-qt-workbench/validation.md#uiu-session-01-pre-production-session-output-bounds)
now preflight and enforce final downstream full-loop, upstream report and idle TX
preview targets before scientific execution. Existing run/generate operations
remain compatible. Actual Qt consumer charges and aggregate host admission remain
required before session acceptance. The [downstream Qt adoption](development/features/unified-qt-workbench/validation.md#uiu-session-01-downstream-qt-retained-target-adoption)
uses these bounded calls in the existing full-loop/preview workers and detached
history copy; supplying the backend target bound does not reserve host resources.

The existing downstream observation queries also provide a
[per-copy storage envelope](development/features/unified-qt-workbench/validation.md#uiu-session-01-existing-observation-query-copy-envelope).
Exact final text/vector capacities make either individual `stage` or
`stage_inventory` Rust return fit within the immutable source result's retained
payload quantity, with no ordered entries/shared roots. The scientific owner
enforces this without changing signatures, values or errors. Applications must
reserve each simultaneously live copy and independently admit concatenated
observations, plotting containers and JSON/native-Python transport storage.

The [independent input/idle-preview owner closure](development/features/unified-qt-workbench/design.md#independent-input-and-idle-preview-owner-closure)
tracks partial input, draft, Designer and preview ownership outside those four
downstream roots. Its standalone metadata operations and paired native consumers have
[focused acceptance](development/features/unified-qt-workbench/validation.md#uiu-session-01-independent-input-and-preview-metadata);
public DTO/JSON/presentation copies still require separate application charges. The native-input adapter directly reuses the common
leaf for Designer ownership metadata, without a dependency on the facade.

The [upstream application controller](development/features/unified-qt-workbench/design.md#uiu-session-01-actual-upstream-controller-preparation)
under `apps/qt/src/upstream/` owns a real public `Simulation` and actual retained
reports. It uses the shared terminal transport, exact-token controls and charged
shared owners; an unwind guard restores its exclusively executing scientific
session. [Initial primary-checkout evidence](development/features/unified-qt-workbench/validation.md#uiu-session-01-actual-upstream-controller-preparation)
includes real public runs. The [controller admission update](development/features/unified-qt-workbench/validation.md#uiu-session-01-upstream-controller-target-admission)
uses actual public session metadata and prepared report bounds, checked concrete
wrapper charges and exact session-bound targets before bounded dispatch. Prepare
potentially expensive targets off-GUI before acquiring a global lease. Outer
application/control/transport/DTO owners and complete aggregate admission remain
pending. A registered UpstreamSession QObject now owns a direction model with
background preparation, exact-token controls, canonical callback validation and
genuine terminal acknowledgement. Main creates the independent adapter on the
fixed desktop host. The initial outer-owner/aggregate frontier above is historical;
[C6](development/features/unified-qt-workbench/validation.md#uiu-session-01-integrated-acceptance)
now accepts complete SESSION. Upstream controls/layout retain their separate gates.

The [US01 configuration integration](development/features/unified-qt-workbench/design.md#uiu-us-01-native-configuration-integration)
reuses the current UpstreamSession model. Its native acquisition action selects
a real local public configuration document, protects the original source path,
and queues existing bounded background parsing/admission. Picker cancellation
does not create a default document or alter either direction. Configuration
drafts now use immutable opaque field destinations and exact token/base identities.
Typed changed-only candidates are prepared through the existing public API and
adopted under the canonical configuration lock. Cancel targets only its original
draft, preserving source provenance, accepted configuration and the other
direction. Seven native configuration editors and the approved startup layout
have [UIU-US-01 acceptance](development/features/unified-qt-workbench/validation.md#uiu-us-01-integrated-configuration-acceptance).
Upstream execution reuses that same accepted public controller. Its private
`workbench/execution_view.rs` reads original progress and public report
verification/FEC summaries into bounded scalar labels. PRBS-RX remains independent
source comparison; lifecycle completion and full recovery are distinct. Original
run tokens identify retained previous results, including the interval between
current report delivery and terminal acknowledgement. The upstream elapsed label
uses the backend active clock, which excludes acknowledged pauses.
[UIU-US-02 native acceptance](development/features/unified-qt-workbench/validation.md#uiu-us-02-integrated-execution-acceptance)
now covers actual pause/resume, cancellation with completed work, full recovered
source comparison and downstream isolation. Measured-input import and scientific
instruments keep separate gates.

The shared shell uses `qml/shell/directions/PersistentDirectionTabs.qml` with
two persistent Loaders. Direction navigation uses content-sized folder tabs
labelled Downstream and Upstream on a shared content edge; the selected tab
joins the canvas without a bottom seam.
[UI-TABS-01](development/checklist.md#task-ui-tabs-01) owns this presentation
refinement and its [design](development/features/unified-qt-workbench/design.md#ui-tabs-01-folder-style-direction-tabs).
The folder-tab delegate binds a trailing asterisk to its direction’s existing
Rust shell dirty flag. Both labels update even when their page is hidden.
The tab keeps its width and selection styling and exposes the unsaved state
to assistive technology. [Unsaved tab requirement](requirements.md#req-ui-tabs-dirty-01)
and [delivery task](development/checklist.md#task-ui-tabs-02).

Main polls both real adapters regardless of selected tab.
The thin `bridge/direction_shell.rs` projects canonical scalar keys, dirty flags,
selection and dispatch phase through `shell/presentation.rs`; opaque identity
text preserves native integers without JavaScript numeric conversion. Selection
never redirects a run or releases its slot. DirectionShellHost rechecks captured
origin immediately before dispatch to the existing direction adapter. Shared
DirectionRunControls retain the established diagnostic/F1 Help, elapsed/activity
semantics and lower-right controls; rejected optional text cannot redirect Stop
or Pause. Existing presentation owners admit coherent display replacements.
The [shell design](development/features/unified-qt-workbench/design.md#uiu-shell-01-persistent-tabs-and-scoped-actions)
maps these owners and acceptance. Upstream editing/instrument bindings now pass
their direction-specific US tasks. Native New/Save target the captured active
direction; Open detects its direction before a guarded native handoff and dirty
decision. A foreign project never falls through to downstream scientific state.
Private restart recovery now prepares both direction projects off the GUI thread
and atomically adopts the pair. An accepted upstream configuration no longer
blocks update preparation; installation waits for the completed private write.

Normal project files remain direction-specific. Open validates/detects direction
and guards that target tab's dirty state before mutation. Schema 1/2 retain DS
interpretation; the [selected schema 3 contract](development/features/unified-qt-workbench/design.md#uiu-api-05-direction-aware-public-project-admission) explicitly tags direction. Its public backend is [accepted under API-05](development/features/unified-qt-workbench/validation.md#uiu-api-05-project-backend-accepted). Backend/native
input owners admit and serialize scientific project contents through the public
API with Rust/Python parity. The additive [saved downstream full-loop operation](user/api/saved-full-loop.md) already prepares legacy file/fill, playback and independent response-tolerance settings through those owners; the direction-tagged envelope now admits both directions. Qt retains chooser, safe filesystem replacement,
dirty prompts and presentation state. The implemented native
[`Project`](user/api/projects.md) owner lives in `crates/pnm-input/src/project/`
and is re-exported as `merlin::common::Project` only with `native-input`. It
retains original documents and returns the existing separate downstream sweep or
upstream session types. `ProjectError` preserves directional causes and the shared
error category. The neutral `merlin-api` leaf remains independent of either PHY.
The [direction-project evidence](development/features/unified-qt-workbench/validation.md#uiu-api-05-direction-project-unit)
records scoped Rust/native acceptance and the passing full backend gate;
UIU-FILE-01/UIU-RECOVERY-01 own Qt adoption. The [native file task design](development/features/unified-qt-workbench/design.md#uiu-file-01-direction-projects-and-guarded-native-file-operations)
retains complete measured inputs, independent destinations and captured native
revisions; it preserves the stricter distinction between executable public
project admission and incomplete legacy editor loading. The [edited-configuration
prerequisite](development/features/unified-qt-workbench/design.md#uiu-file-01-edited-configuration-provenance-prerequisite)
keeps current accepted configuration JSON separate from optional exact original
source text through configuration input `original_document`; public admission
validates both and preserves source hashes without restoring pre-edit values.
The native source/export unit now lives in `upstream/session/source.rs` and
`session/project.rs`: exact measured-plan bytes share the existing session
budget, while current configuration fields and original provenance remain
separate. Canonical string comparison preserves signed-zero edits. The shared
`shared/project_file.rs` owns bounded sibling writing only; directional callers
retain public validation and host-wide original-input protection. Its
[focused evidence](development/features/unified-qt-workbench/validation.md#uiu-file-01-native-source-and-safe-write-unit)
does not establish native file routing or dirty-prompt acceptance.
The [native routing unit](development/features/unified-qt-workbench/design.md#uiu-file-01-native-direction-routing-and-dirty-transactions)
uses the existing downstream file worker, upstream preparation slot and canonical
project guards. Typed GUI-thread QObject handoff transfers the actual admitted
upstream product; project documents/revisions remain native. Each accepted edit
admits its dirty revision before publication, while project attachment remains
clean. Close resolves both exact targets before atomic shutdown. Downstream
native instruments explicitly reject schema-3 observation policies they cannot
apply; public Rust/Python consumers continue to support those policies.
Update recovery uses `shared/update_recovery.rs` for a strict, bounded private
transport, `bridge/workbench_file/recovery.rs` for the existing worker/public
preparation owners, and `shell/recovery.rs` for guarded pair publication. It
preserves independently admitted project bytes, normal destinations, dirty flags,
active tab, theme and actual original-input protection records. Runnable nested
documents retain public API admission; partial downstream editors and blank
upstream remain explicit native states. Relative normal destinations become
absolute only in the recovery copy, so a changed restart directory cannot
redirect Save. The private file cannot become either normal Save destination.
The previous downstream-only private format migrates explicitly with an unset
normal destination and unsaved state. No result data or unapplied draft is
persisted. The [recovery design](development/features/unified-qt-workbench/design.md#uiu-recovery-01-dual-project-restart-transaction)
defines transport limits, owner preflight and failure retention. All file/capture, viewport,
worker, retained-result and aggregate-memory budgets remain bounded; errors or
cancellation preserve accepted inputs/completed trials. See the
[compatibility matrix](development/features/unified-qt-workbench/compatibility-matrix.md).

Requirements: [REQ-UIU-05](requirements.md#req-uiu-05), [REQ-UIU-06](requirements.md#req-uiu-06), [REQ-UIU-07](requirements.md#req-uiu-07), [REQ-UIU-22](requirements.md#req-uiu-22), [REQ-UIU-23](requirements.md#req-uiu-23).
Delivery: [UIU-SESSION-01](development/checklist.md#task-uiu-session-01), [UIU-SHELL-01](development/checklist.md#task-uiu-shell-01), [UIU-FILE-01](development/checklist.md#task-uiu-file-01), [UIU-RECOVERY-01](development/checklist.md#task-uiu-recovery-01).

### Combined Workbench projects

Revision: 2026-12-03. [WB-COMBINED-01](development/checklist.md#task-wb-combined-01) extends the single-direction File contract with explicit pair persistence. The version space already assigns 1/2 to downstream, 3 to tagged projects and 4 to Basic upstream. Version 5 identifies a combined `MERLIN` project with `project_type: combined` and exactly two named UTF-8 project strings, downstream and upstream. Strings preserve every original component byte including outer whitespace. Each component has its own SHA-256 identity. The combined content identity hashes the two binary digests in downstream/upstream order. No path or runtime report forms part of the public document.

The public Rust `merlin::common::CombinedProject` composes the existing direction-specific `Project` owners in pnm-input. Python wraps those same immutable handles. The outer file and sum of nested files each have a 288 MiB ceiling, each member has a 144 MiB ceiling and all original inputs together have a 96 MiB ceiling. Existing per-input limits still apply. Escaped JSON occupies space in the outer limit. During native preparation the original sessions remain live while both replacement sessions obtain reservations from the same desktop budget. The existing paired adoption transaction checks both captured project revisions and the application run lease before replacing either session.

File → Open recognizes the tagged pair and checks both dirty owners. Save on an attached pair writes both directions. An explicit combined save can create that attachment from two runnable tabs. Individual exports and private restart recovery retain their separate ownership. Combined dirtiness follows either component's accepted revisions, independently of the last single-direction export. The single active simulation slot and upstream history invalidation on replacement continue to apply.

Contract [REQ-WB-COMBINED-01](requirements.md#req-wb-combined-01). [Schema and delivery evidence](development/features/unified-qt-workbench/design.md#wb-combined-01-paired-project-persistence).

### Unified Qt upstream scientific presentation

The upstream data path is **CM transmitter → physical channel → CMTS receiver**.
CMTS UCD/numerology/IUC/MAP/grant/resource settings are a distinct control path.
CM pre-equalization C acts at TX; H, C and C×H remain separately labelled at
their actual reference planes. CMTS RxMER is a measured observation admitted to
the supported residual model, not a physical response or arbitrary correction.
Synthetic and measured modes expose the backend's real combination restrictions.
The configuration/TX/channel/RX/PNM/verification drill-ins use direction-specific
models and authoritative stage observations. The user approved the
[startup layout](development/features/unified-qt-workbench/upstream-startup-layout.md)
on 2026-11-22 for REQ-UIU-10 and UIU-US-01. Its three main rounded blocks run
horizontally: **CMTS Receiver ← Channel Simulator ← CM Transmitter**. Upstream
samples still originate at the CM transmitter and reach the CMTS receiver. A visually
separate CMTS Configuration group on the left contains clickable UCD / OFDMA
Configuration, IUC / Burst Profiles and MAP / Grants blocks. The visible control
route ends at CMTS Receiver, adjacent to its CMTS Configuration group; matching
transmitter/session configuration remains backend-owned. Both directions reuse
named canvas margins from the shared Theme, introduced by
[UI-US-LAYOUT-01](development/checklist.md#task-ui-us-layout-01).
[UI-US-LAYOUT-02](development/checklist.md#task-ui-us-layout-02) records the
[orientation and receiver-control refinement](development/features/unified-qt-workbench/design.md#ui-us-layout-02-reversed-canvas-and-receiver-side-control).
[UI-US-LAYOUT-03](development/checklist.md#task-ui-us-layout-03) then aligns both
directions' block geometry, canvas grid and configuration-group styling through
the shared Theme. Upstream uses the same plain solid, muted arrows as Downstream,
with an internal CMTS configuration junction connecting directly to the adjacent
receiver at its center line. There is no route around the receiver, separate
connector legend or decorative line markers. Compact upstream windows retain
scrolling; normal windows fit the diagram using Downstream's scale policy.
Control configuration never enters the sample-data path. Separate PRBS-TX,
RxMER, CM Pre-Eq and PRBS-RX blocks attach to
their actual source, impairment, transmit-correction and recovered-output planes.
All startup connectors use the shared solid-arrow renderer. Configuration-group
placement and block labels distinguish control, measurement and verification
meanings, with balanced, noncrossing routing. Scientific C/H/C×H details remain
in the stage windows and technical documentation; the startup canvas omits the
three inline reference-plane notes under
[UI-US-LAYOUT-04](development/checklist.md#task-ui-us-layout-04).

<a id="upstream-cm-transmitter-workbench"></a>
**CM Transmitter Workbench.** The upstream window follows the
[eight OFDMA transmitter stages](development/features/ofdma/transmitter.md#ordered-stage-boundaries)
using the shared stage chips and existing source, allocation, QAM and spectrum instruments.
A passive Qt worker reads the current public `merlin::upstream::BatchReport`
to show whole-run counts and bounded thumbnails. The physical grid before C and
after C, useful IFFT samples and assembled burst output have separate selectors.
Early stages without a public capture show their representation or documented
count. Selecting a stage cannot regenerate a burst.
[Requirement](requirements.md#req-us-cm-tx-ui-01) ·
[Checklist](development/checklist.md#task-us-cm-tx-ui-01).

<a id="shared-spectrum-windows"></a>
The shared Rust DSP spectrum plan owns a typed window selection, periodic coefficients, sample admission and calibration. Both directional public APIs expose the same measurement definitions. Python and the two Qt analyzers reuse the native results. Each directional workbench owns its accepted analyzer configuration, including inside a combined project. See the [requirement](requirements.md#req-wb-spectrum-window-01), [delivery task](development/checklist.md#task-wb-spectrum-window-01) and [saved JSON contract](user/spectrum-analyzer.md#saved-analyzer-settings).

<a id="shared-spectrum-acquisition"></a>
**Shared spectrum acquisition and Details.** Both time-domain Spectrum analyzers default to a periodic Hann analysis window, present the [complete periodic window catalog](#shared-spectrum-windows) in Details, and use an independently selectable resolution bandwidth (RBW). Rust accepts the requested RBW in Hz, initially 30,000 Hz, and reports the achieved equivalent noise bandwidth, analysis grid, window length, sample rate, averaging and observation identity. Direction-specific adapters obtain this information through the public MERLIN API. The main plot panel offers the requested RBW above the graph, including for a short retained recording, and identifies the achieved RBW beside a valid trace. In both analyzers a footer **Details** button immediately before **Close** opens a separate modal popup containing the Linear/dBmV selector, voltage reference and acquisition metadata. Details groups controls, calibration and observation metadata into labelled grids. Changing RBW reanalyzes contiguous samples from the selected tap and run. The PHY numerology, RF mapping, MAC schedule and transmitted waveform remain owned by the existing simulation. [Requirement](requirements.md#req-wb-spectrum-rbw-01) · [Checklist](development/checklist.md#task-wb-spectrum-rbw-01) · [Analysis and acceptance design](development/features/transmitter-spectrum/design.md#shared-hann-rbw).

<a id="shared-spectrum-display-scale"></a>
**Shared spectrum display scale.** Both Spectrum dialogs use a shared Y-axis selector over the retained Rust observations. Downstream preserves its configured CMTS transmitter voltage calibration. When no electrical calibration is supplied, each direction uses 1 mV RMS per normalized unit as the labeled simulator reference. Linear shows mV²/Hz and dBmV shows dBmV/Hz. The selected scale applies to both the trace and cursor. A scale switch preserves the bin, FFT, frequency mapping, sample plane and viewport. [Requirement](requirements.md#req-wb-spectrum-scale-01) · [Checklist](development/checklist.md#task-wb-spectrum-scale-01).

<a id="shared-workbench-run-controls"></a>
**Shared startup simulation controls.** Both tabs use the upstream footer layout from the first launch. One responsive QML layout owns live status, Plan / Progress, Configure Workbench, Simulation Setup and the Start, Stop and Pause/Resume actions. Switching direction retains the order, labels and compact layout. Simulation Setup owns the direction's allocation/payload draft and shared grid. Downstream plans retain their per-profile scope. Upstream alone supplies the transmitting IUC. The respective native adapters retain ownership of planning, acceptance and execution. [Requirement](requirements.md#req-wb-run-controls-01) · [Checklist](development/checklist.md#task-wb-run-controls-01).

<a id="upstream-simulation-setup"></a>
**Upstream Simulation Setup.** The upstream footer orders Configure Workbench, Simulation Setup, Start, Stop and Pause. The accepted IUC, modulation and policy are available from the Setup button. The button starts disabled. Selecting a configuration or opening a configured project enables editing. Explicit File → New enables inspection of the new blank workbench immediately. Its settings stay read-only until a configuration is admitted. Setup uses a private presentation draft of the advertised IUC and exact policy. Native Preview plans this pair separately from the accepted session. Apply admits the complete pair and its plan in one generation. Cancel and failed admission preserve the accepted plan, identity, dirty state and observations. Running and paused sessions allow inspection, with direct live Plan / Progress and the existing lifecycle controls. Save/Open uses the current directional project contract. [Requirement](requirements.md#req-wb-us-controls-01) · [Task](development/checklist.md#task-wb-us-controls-01).

Simulation Setup selects a saved set of available transmit IUCs. On Start the upstream host sequences independent native runs, each using its own admitted grant and immutable result. Preview validates the per-IUC plans off the GUI thread. A shared total is divided in whole meaningful bits with remainders assigned in ascending IUC order. A project without a saved selection defaults to all available IUCs. Save/Open retains the checked set, payload scope and original exact amount. [Selection requirement](requirements.md#req-wb-us-iuc-batch-01).

<a id="upstream-workbench-transmit-iuc"></a>
**Upstream transmitting IUC.** The [Simulation Setup refinement](#upstream-simulation-setup) moves the original inline control into an atomic editor. In the original layout the main run controls display the profiles advertised by the accepted upstream configuration and its effective transmitting IUC. A deliberate selection changes the single simulated CM/grant assignment through a validated native transaction. MERLIN stages the replacement and its finite-payload plan before publishing it. A rejected candidate preserves the previous selection, plan and results. An accepted change invalidates prior observations and dirties the project. The session excludes selection during active or paused execution. The native `ConfigurationDocument` owner edits the synthetic assignment and validates its grant. The `MeasuredExperiment` owner preserves original RxMER capture bytes, any accepted Designer readings, and channel, receiver, source and execution options. Captured UCD assignments and captured MAP schedules remain immutable through this control. Basic recipes retain their explicit assignment restrictions. Save/Open uses the existing directional project schema. [Requirement](requirements.md#req-wb-us-iuc-select-01) · [Task](development/checklist.md#task-wb-us-iuc-select-01).

<a id="upstream-channel-workbench"></a>
**Upstream Channel Simulator Workbench.** The graphical input, physical channel H and output stages connect the CM transmitter to the CMTS receiver. CM transmit correction C precedes physical propagation. The admitted CMTS RxMER residual and the configured effective response C×H have separate inspection routes. The upstream adapter selects retained time samples for Spectrum and corrected TX bins or raw receiver FFT bins for QAM. The configured-response viewer can inspect H, C and C×H before a run. Availability, reference planes and static-response restrictions come from the public upstream session. Opening a stage never executes a simulation.

The waveform and keyboard path runs right to left from the CM through its corrected transmit test point, H, the raw receive test point and the CMTS. Both directions use the same stage chips, circular test points, connections and instrument chooser. The shared [QAM renderer](../apps/qt/qml/shared/instruments/QamPlot.qml) maps the native symmetric extent onto a centered square. Wheel navigation anchors the indicated coordinate, drag pans and Fit restores the original extent. Navigation belongs to each plot and resets on observation replacement. [Shared requirement](requirements.md#req-uiu-16) · [Shared task](development/checklist.md#task-uiu-shared-01).

The channel model editor stages the accepted document's FIR, delay, deterministic noise and offsets. Preview prepares and releases a candidate through the same native admission path as Apply. Only Apply replaces the accepted generation and invalidates stale observations. A measured experiment remains immutable through this editor. Its original source bundle can be replaced as a whole. Directional and combined saves retain their existing project owners and schema. [Requirement](requirements.md#req-us-channel-wb-01) · [Checklist](development/checklist.md#task-us-channel-wb-01).

<a id="upstream-cmts-receiver-workbench"></a>
**CMTS Receiver Workbench.** The graphical entry point follows the
[received-sample pipeline](development/features/ofdma/receiver.md#ordered-stage-boundaries).
Each stage opens details or an instrument for its own reference plane. The receiver stays open beneath its analyzers and restores its observations on return. Scientific reports present named fields. Raw JSON belongs only in explicitly requested JSON views. The
receiver configuration editor keeps its separate draft lifecycle. The passive
Qt worker reads the current session and run through the upstream facade.
It projects bounded thumbnails and report counts. Waveform spectrum uses RX
input, FFT uses raw physical bins, channel estimation uses the received estimate,
and QAM uses equalized data. The demapper and decoder expose separate soft-bit
planes. Source comparison belongs to the independent verifier. Absent history
has a visible reason. Project replacement and an admitted change of transmitting IUC invalidate the displayed receiver run.
The receiver path occupies one horizontal row from RX input on the right to
independent verification on the left, including at the minimum desktop width.
Observation cards appear beneath their stages after a run. Before Start the
window shows one availability message. Arrow keys follow the visible direction.
[Requirement](requirements.md#req-us-cmts-rx-ui-01) ·
[Checklist](development/checklist.md#task-us-cmts-rx-ui-01).

Reuse the downstream dark theme, dotted canvas, WorkbenchBlock, Connection,
status/focus/hover behavior, WorkbenchDialog and shared run controls. Preserve
File, Settings and About, persistent direction tabs and bottom Configure, Start,
Stop, Pause and status controls. Remove the large internal MERLIN header.
Keep plots, resource grids and FEC tables in separate drill-in windows, with new
upstream windows under `apps/qt/qml/upstream/`. Direction-specific thin Rust
adapters call `merlin::upstream`; Qt never uses Python or reconstructs science.
The approved layout and seven configuration editors now have primary Qt/native
[rendering and lifecycle acceptance](development/features/unified-qt-workbench/validation.md#uiu-us-01-integrated-configuration-acceptance).
`upstream/workbench/drafts/{fields,constants}.rs` owns typed projection, immutable
field bindings and independent transport policies; `preparation/edit.rs` reuses
the current controller slot and bounded completion path. QML only renders exact
strings/choices and requests native Apply/Cancel. The existing public validator
owns supported numerology, IUC, grant, receiver, channel and Pre-Eq semantics.
Absent explicit correction remains native unity; resource-grid instruments retain
their existing delivery task.

The [US03 input design](development/features/unified-qt-workbench/design.md#uiu-us-03-native-input-integration)
reuses native capture and measured-plan admission. Its independently validated
[capture-source JSON adapter](development/features/unified-qt-workbench/upstream-capture-source-json.md)
transports exact original binary octets through the existing typed capture owners,
with paired Rust/Python validation before Qt adoption. Existing inspection-only
JSON remains distinct. Applications retain outer source-file bytes separately,
and measured context must survive later configuration operations.

The existing configuration loader also admits complete measured-experiment JSON
through `MeasuredExperiment` and `Simulation::configure_measured` on the finite
preparation worker. Atomic adoption retains the original plan and its explicit
association, residual restrictions and replay context. Generic scalar drafts are
read-only for these captured inputs; replacing the complete plan is explicit.
`upstream/workbench/captures` independently inspects UCD, RxMER and Pre-Eq binary
or source JSON through the public capture owners. The original delivery and decoded
binary bytes remain separately retained. `UpstreamCaptureDialog` renders metadata
and at most 64 original records per page; Rust supplies physical coordinates,
unavailable values and page origins. Inspection neither associates captures nor
changes simulation readiness. Existing native picker/path protection, bounded
preparation, stale-generation rejection and presentation admission are reused.
[Integrated native input acceptance](development/features/unified-qt-workbench/validation.md#uiu-us-03-integrated-native-input-acceptance)
covers actual source pickers, independent inspection and both measured runs.

The OFDMA resource-grid viewer has symbol index on X and physical subcarrier
index on Y. The accepted bounded idle upstream API observation exposes authoritative
allocation/pilot coordinates and actual roles, grant/IUC/pattern metadata and
counts. `upstream/workbench/grid` queries this public owner on the existing finite
controller-slot worker; `grid_view` validates canonical context and manages the
bounded presentation sequence. Backend generation and wide timing/identity fields
remain lossless strings, distinct from the application key. The Qt viewer renders
and inspects these results with bounded batched drawing, zoom/pan, relative-frame
and configured-base-grant selection. Ordinary polling retains the same admitted
envelope so local inspection survives. Its independent 4096-cell Qt viewport
policy fits simultaneous old/new presentation copies without changing the public
16384-cell or aggregate admission limits. [Integrated native acceptance](development/features/unified-qt-workbench/validation.md#uiu-us-04-integrated-native-resource-grid-acceptance)
covers both numerologies, exact API comparisons, controls, object population and
downstream compatibility. No pilot placement/allocation or one-object-per-cell
grid belongs in QML. Preserve accepted operating modes and normative evidence in the
backend; no wider PHY capability is implied by a visible control.

Requirements: [REQ-UIU-10](requirements.md#req-uiu-10), [REQ-UIU-11](requirements.md#req-uiu-11), [REQ-UIU-12](requirements.md#req-uiu-12), [REQ-UIU-13](requirements.md#req-uiu-13), [REQ-UIU-14](requirements.md#req-uiu-14).
Delivery: [UIU-US-01](development/checklist.md#task-uiu-us-01), [UIU-US-02](development/checklist.md#task-uiu-us-02), [UIU-US-03](development/checklist.md#task-uiu-us-03), [UIU-US-04](development/checklist.md#task-uiu-us-04).

### Simplified upstream OFDMA configuration

The Basic input `merlin.ofdma` schema 1 translates to the existing
`merlin.upstream.configuration` schema 1. One Rust builder in `crates/ofdma`
owns bounded parsing, integer-Hz placement, input/template provenance, mixed-IUC
groups and deterministic single-CM grants. Reuse native UCD slot admission,
resource/FEC planning and the received-only PHY. Keep raw captures, measured
experiments and saved projects on their existing dedicated input paths. Execution
begins only on an explicit run. The standalone engine and facade remain usable
independently of Qt, Python and CLI. [Upstream processing](#unified-upstream-configuration-and-source)
· [Interfaces](#unified-rust-python-and-cli-apis).

Half-open input frequencies select carrier centers. Report physical encompassed
edges, FFT extent, source exclusions/unused bands, configured loading and granted
resources distinctly. Retain exact Basic bytes and template lineage alongside the
generated canonical document and effective saved settings. Rust exposes bounded
source spans and the existing grant grid. One upstream Qt workspace presents
Overview, UCD, IUC, MAP and Advanced. The native project owner performs validated
Apply and Save/Open. The existing diagram and Advanced controls remain available.

The [Basic v1 contract](development/features/simplified-ofdma/m2-contract.md)
selects the versioned `ordinary-coax-3.1-v1` template. Its field ledger governs
generated canonical v1 settings. The M3 persistence contract reserves upstream
project schema 4 for the exact Basic recipe, generated base, current canonical
settings and effective session policies. Canonical and measured inputs retain
their existing readers. The [builder](../crates/ofdma/src/configuration/builder/mod.rs)
prepares an immutable recipe. The [session](../crates/ofdma/src/api/session/basic.rs)
distinguishes a fresh Basic Apply from an Advanced edit retaining the original
recipe. The [project owner](../crates/pnm-input/src/project/upstream/basic.rs)
checks each source digest, regenerates the base, then admits the current canonical
document and effective policies together. [M3 component evidence](development/features/simplified-ofdma/implementation.md#basic-builder-and-projects).

The Qt overview, UCD and burst-profile views read the effective geometry from
[`Simulation::inspect_profile`](../crates/ofdma/src/configuration/builder/effective.rs).
The grant map joins that profile with the public
[resource grid](../crates/ofdma/src/api/session.rs) for the scheduled IUC and
current session. The native observations carry the physical indices, frequency
alignment when available, per-cell bits and frame and grant capacities. The
[workspace](../apps/qt/qml/upstream/OfdmaWorkspace.qml) renders those observations
and sends validated draft operations through the upstream adapter. The MAP overview groups the accepted public execution plan by advertised IUC. The current single-CM scheduler repeats one selected profile. Inspecting another profile is passive. The detailed resource grid opens on demand and keeps its original base-grant coordinates.
[Implemented workflows and validation](development/features/simplified-ofdma/implementation.md).

[Design and owners](development/features/simplified-ofdma/design.md) · [DOCSIS clauses, oracles and applicability](development/features/simplified-ofdma/compliance.md#compliance-matrix).

Requirements: [REQ-OFCFG-01](requirements.md#req-ofcfg-01), [REQ-OFCFG-02](requirements.md#req-ofcfg-02), [REQ-OFCFG-03](requirements.md#req-ofcfg-03), [REQ-OFCFG-04](requirements.md#req-ofcfg-04), [REQ-OFCFG-05](requirements.md#req-ofcfg-05), [REQ-OFCFG-06](requirements.md#req-ofcfg-06), [REQ-OFCFG-07](requirements.md#req-ofcfg-07), [REQ-OFCFG-08](requirements.md#req-ofcfg-08), [REQ-OFCFG-09](requirements.md#req-ofcfg-09), [REQ-OFCFG-10](requirements.md#req-ofcfg-10).

Delivery: [OFCFG-M0](development/checklist.md#task-ofcfg-m0), [OFCFG-M1](development/checklist.md#task-ofcfg-m1), [OFCFG-M2](development/checklist.md#task-ofcfg-m2), [OFCFG-M3](development/checklist.md#task-ofcfg-m3), [OFCFG-M4](development/checklist.md#task-ofcfg-m4), [OFCFG-M5](development/checklist.md#task-ofcfg-m5), [OFCFG-M6](development/checklist.md#task-ofcfg-m6), [OFCFG-M7](development/checklist.md#task-ofcfg-m7), [OFCFG-M8](development/checklist.md#task-ofcfg-m8), [OFCFG-M9](development/checklist.md#task-ofcfg-m9).

<a id="planned-iuc-burst-profile-designer"></a>
The [retired manual IUC Designer proposal](development/features/upstream-burst-profile-designer/design.md)
preserves its source mapping and visual baselines. The simplified workspace
above is the active design.

### Upstream OFDMA pilot pattern viewer

The read-only Pilot pattern tab uses the accepted upstream configuration and the workspace’s viewed IUC. The public Rust session projects configured profile geometry or a frame of the admitted base grant. The existing resource planner owns minislot participation, edge/body context, loading and pilot roles. The configuration profile supplies the physical mask, group spans and available RF origin. Python exposes the same projection. The Qt background workspace request renders bounded exact cells or explicitly counted carrier bins. QML owns pixel coordinates, navigation and selection. Opening the instrument fits every physical carrier and every symbol of one frame. An adjacent exact minislot view uses a second bounded selection from the same public operation. Both views and the inspection details fit the minimum window without a scroll container.

Configured mode shows the profile with all eligible configured minislots considered together, with edge transitions at gaps and zero loading. It has no grant identity. Scheduled mode uses actual base-grant membership, timing and IUC. Neither mode is a waveform measurement. The [feature design](development/features/simplified-ofdma/design.md#pilot-pattern-viewer) records ownership and the scientific review.

The installed [pilot pattern guide](user/upstream/pilot-patterns.md) includes the figures and their orientation qualification for offline use. It links separately to the pinned development evidence on GitHub.

Contracts [REQ-US-PILOT-VIEW-01](requirements.md#req-us-pilot-view-01) and [REQ-US-PILOT-VIEW-02](requirements.md#req-us-pilot-view-02). Delivery [US-PILOT-SPEC](development/checklist.md#task-us-pilot-spec), [US-PILOT-API](development/checklist.md#task-us-pilot-api), [US-PILOT-SCI](development/checklist.md#task-us-pilot-sci), [US-PILOT-QT](development/checklist.md#task-us-pilot-qt), [US-PILOT-NAV](development/checklist.md#task-us-pilot-nav), [US-PILOT-VIS](development/checklist.md#task-us-pilot-vis), [US-PILOT-ACCEPT](development/checklist.md#task-us-pilot-accept).

### Upstream IUC Performance

The CMTS Receiver window owns the read-only **IUC Performance** action. Its immutable upstream batch report identifies the run, frozen configuration, actual transmitted IUC, profile, grant coverage, terminal status and receiver observation time. Accepted edits, a new run and project replacement follow existing result invalidation. Switching direction grants no access to the other engine. Saved configurations carry no live receiver result. Completed decoder failures and useful partial runs are eligible.

The Rust run observer compares each eligible equalized data cell or deboosted data-bearing complementary cell to its matching ideal transmitted cell at the same physical carrier and symbol. This comparison happens outside receiver decisions. Accumulate pair counts and linear reference/error energies per original carrier across observed grants with fixed channel-sized storage. MER is ten times the base-ten log of summed reference energy divided by summed error energy. Distinguish missing pairs, zero reference, exact zero error and an accumulated energy outside the numerical range. Known pilots and missing equalizer outputs contribute no data pairs. Configured playback values retain separate input provenance. When a hold or interpolated target changes in time, show its curve at playback symbol zero and identify its contributors and linear-power weights. PHY I20 §9.4.8 uses probe-based RxMER. This instrument measures scheduled payload cells. The Shannon reference uses the gross loading of each scheduled data carrier and assumes ideal additive white Gaussian noise.

Rust owns original carrier/RF mapping, the effective UCD channel ID when available, effective loading, physical holes, pilot groups, grant membership, completed decoder attempts, observed iterations and independent meaningful-bit verification. Classify a valid LDPC decision using evidence of actual hard-decision changes. Show fill consistency and source agreement separately. Exclude abandoned words and unobserved source bits from denominators. The public Rust report and native Python expose the same bounded projection. Qt draws the measured curve and a stepped line for the transmitted IUC on the same carrier coordinates, using a common dB axis. The shared Rust DSP owner computes the ideal Shannon minimum for each gross payload loading. Zero loading, unscheduled carriers and exclusions interrupt the line. Each compatible historical run supplies its own retained MER and scheduled minimum. Qt also formats missing states and admits immutable views under its existing session/result budgets.

Historical decision: the single-run milestone deferred comparisons until separate retention and compatibility rules existed.
Revision: 2026-12-03 — Activate independent report comparison. The upstream public Rust history admits immutable performance projections and frozen configuration identities from terminal reports under separate count and byte limits. It retains original physical bins, receiver and input reference series and whole-run metrics. An incompatible pair cannot overlay. Differences in observed populations qualify comparisons. The Qt upstream host keeps history across configuration edits, runs and tab switches and clears it on successful project replacement. Saved Workbench JSON carries configuration only. Native Python uses the same Rust collection.

The shared IUC Performance plot draws receiver MER and the optional configured RxMER reference as lines in Current run and Compare IUCs. Each trace breaks at unavailable carriers. An isolated observation occupies its own carrier bin. Exact zero error has a separate +∞ band. [Line rendering requirement](requirements.md#req-iuc-perf-05)

Contracts [REQ-IUC-PERF-01](requirements.md#req-iuc-perf-01), [REQ-IUC-PERF-02](requirements.md#req-iuc-perf-02), [REQ-IUC-PERF-03](requirements.md#req-iuc-perf-03), [REQ-IUC-PERF-04](requirements.md#req-iuc-perf-04). Delivery [IUC-PERF-CONTRACT](development/checklist.md#task-iuc-perf-contract), [IUC-PERF-SCI](development/checklist.md#task-iuc-perf-sci), [IUC-PERF-API](development/checklist.md#task-iuc-perf-api), [IUC-PERF-NAV](development/checklist.md#task-iuc-perf-nav), [IUC-PERF-VIEW](development/checklist.md#task-iuc-perf-view), [IUC-PERF-ACCEPT](development/checklist.md#task-iuc-perf-accept), [IUC-PERF-COMPARE](development/checklist.md#task-iuc-perf-compare).

### Full-width upstream workbench experiment

The 5–204 MHz high-split experiment assigns one nominal 85–181 MHz envelope to two independent numerologies. The Basic builder owns half-open center ranges and complete minislots. The pinned PHY limits the encompassed active spectrum. Preserve the nominal envelope separately from the physical grid, exclusions and occupied edges. The existing measurement generator, binary decoder and measured-project serializer own the seeded input, byte identity, association with the RF grid and self-contained restoration. Each spacing has one common capture and one unboosted pilot family. Each independent worker transmits one selected IUC against its exact 1 MiB target. The upstream max-log demapper evaluates each admitted constellation point once per received cell. Pairwise minima over successively larger label groups yield both exact distance minima for each bit. The planner charges distances and comparisons under its existing per-grant numerical-work ceiling. The native CMTS Receiver owns result presentation. The experiment records decoder errors as outcomes and preserves their measurement and payload scope.

The standalone experiment settings include the effective retained-point budget from the corresponding saved project, separately from its original measured document. Third-party applications construct the same admitted upstream session through the public Basic/configuration builder and measured association, or restore it from an immutable direction-specific Project. Both paths preview the exact finite execution policy and return the Rust receiver report and bounded IUC Performance projection. Native Python forwards these operations to Rust. A separate consumer crate and a fresh wheel installation exercise both paths against independently retained native Qt evidence. Compare physical identity, source, schedule, FEC, BER, reference and observed MER, excluding process-specific handles and wall time. The earlier full-width desktop milestone deferred this separate acceptance. [Standalone validation](development/features/profile-performance/third-party-api.md).

Contracts [REQ-WB-US-TEST-01](requirements.md#req-wb-us-test-01), [REQ-WB-US-TEST-02](requirements.md#req-wb-us-test-02), [REQ-WB-US-TEST-03](requirements.md#req-wb-us-test-03), [REQ-API-US-THIRDPARTY-01](requirements.md#req-api-us-thirdparty-01). Delivery [WB-US-TEST-01](development/checklist.md#task-wb-us-test-01), [WB-US-TEST-02](development/checklist.md#task-wb-us-test-02), [WB-US-TEST-03](development/checklist.md#task-wb-us-test-03), [WB-US-TEST-04](development/checklist.md#task-wb-us-test-04), [WB-US-TEST-05](development/checklist.md#task-wb-us-test-05), [WB-US-TEST-06](development/checklist.md#task-wb-us-test-06), [WB-US-TEST-07](development/checklist.md#task-wb-us-test-07), [API-US-THIRDPARTY-01](development/checklist.md#task-api-us-thirdparty-01).

### Workbench RxMER input viewers

The public upstream Rust session exposes a read-only configured RxMER query, with an equivalent native Python operation, so consumers can inspect either the effective playback at a symbol or a particular associated source. Both direction blocks open the accepted input on the first click, before execution. The upstream instrument queries the current upstream session through its existing bounded, context-tagged instrument worker. Rust owns physical coordinates, missing readings, units and playback. QML shares the downstream chart and navigation conventions, with matching placement of arrows, labeled fields and full-span control. The two Designers reuse arrow controls and unit-specific step increments beside matching edit fields. PLC controls belong to the downstream view. An independent file inspection or Designer preview keeps its own source. The CMTS Receiver owns post-run observed MER. [Viewer requirement](requirements.md#req-us-rxmer-view-01) · [Delivery](development/checklist.md#task-us-rxmer-view-01).

A blank upstream Designer draft takes its frequency domain from the session’s effective CMTS UCD. The span runs from the first through the last eligible or unused channel carrier, including interior holes. Only bounded, synthetic values are generated. The current MAP grant, selected burst profile, capture length and FFT guard padding cannot shorten or extend that domain. The Designer opens with the full channel in view and Full Span restores it after zoom. The Qt plot uses native carrier centers in MHz when the project provides tuning and physical carrier indices otherwise. A configured Designer binds carrier spacing, carrier zero, first carrier, count, channel exclusions and assigned CM MAC to the admitted draft. Preview and Apply validate those coordinates. A standalone design retains editable geometry. A future CM Pre-Eq editor must likewise preserve the configured carrier grid and assigned CM while editing correction coefficients. [Requirement](requirements.md#req-us-rxmer-design-02) · [Acceptance](development/checklist.md#task-us-rxmer-view-01).

### Editing a loaded upstream RxMER

With a configured source, the Designer starts from that source’s native readings, missing bins, physical extent and identity. The effective combined curve requires a source selection when several inputs contribute. A loaded capture takes precedence over the blank CMTS channel default. The capture input owner applies edits to a derived source. Seeded variation on a loaded source runs through the same Rust recipe on its original draft baseline on every refresh, preserving missing carriers. The measured project retains the original capture and association, plus a bounded edit description tied to that source. Applying an edit is atomic, keeps the playback policy and other sources, and preserves independent receiver results as a separate reference plane. Opening a project revalidates the original and derived input. The Qt adapter submits native draft operations and owns presentation. [Requirement](requirements.md#req-us-rxmer-edit-01) · [Delivery](development/checklist.md#task-us-rxmer-edit-01).

### Upstream configured RxMER export

The configured RxMER viewer exports a single accepted source by native session, generation and source ID. One source is unambiguous in the effective view. Multiple sources require individual selection. The PNM input owner preserves original capture bytes or the accepted derivative and its original header. Native model inputs use the existing encoder on materialized readings with explicitly identified synthetic metadata. Export covers the complete source independently of chart zoom, playback and receiver results. The native picker and file adapter publish the binary and provenance sidecar without overwriting a destination. Export leaves the project read-only. [Requirement](requirements.md#req-wb-us-rxmer-export-01) · [Task](development/checklist.md#task-wb-us-rxmer-export-01).

### Live upstream RxMER editing

Every valid edit in the upstream RxMER Designer schedules the existing native Designer operation. Coalesce typing and allow one request in flight. The current draft and request identity govern publication, Apply and export. Cancel discards the draft. Reuse the downstream live-edit interaction and preserve CMTS grid, source, missing bins and encoding ownership in Rust. [Requirement](requirements.md#req-us-rxmer-live-01) · [Delivery](development/checklist.md#task-us-rxmer-live-01).

### Unified Qt shared instruments

Shared scatter/axes/zoom/navigation, spectrum/response plots, FEC tables/charts,
verification and provenance widgets consume typed public API data. Numerical
FFT/PSD, MER/EVM, reference points, response/echo, LLR, bit ordering, resource
mapping, FEC outcomes and physical metadata remain backend-owned. Pure screen
transforms, clipping and layout remain presentation. Extract a scientific
instrument only after two real direction consumers and their tests demonstrate
compatible semantics. Keep DS PLC/NCP/profile labels, DS H and US H/C/C×H,
upstream LDPC versus downstream BCH/control chains, missing data and partial
outcomes explicit. Detailed candidate decisions are in the migration plan.

The [channel workbench](#upstream-channel-workbench) and receiver/transmitter analyzers use one square constellation viewport. Rust supplies a symmetric extent for raw and equalized points. All overlays use the same screen transform. Click inspects the original upstream observation, drag pans continuously and the wheel anchors the indicated I/Q coordinate. The 1×–16× scale and pan belong to the instrument. A newly admitted observation resets the downstream view. Upstream preserves the view across polls and point inspection within the same session, generation, run and query. [REQ-UIU-16](requirements.md#req-uiu-16) · [UIU-SHARED-01](development/checklist.md#task-uiu-shared-01).

**QAM decision boundaries.** The Python root and legacy downstream import path re-export the same native downstream function. The upstream namespace retains its own mapper lookup. Both PHY owners compile nearest-symbol edges from their mapper coordinates and normalization using the repository's existing Voronoi generator. Direction adapters supply the selected reference order and amplitude with the observed I/Q. Raw and paired observations compare against a nominal mapper reference. Aggregate observations expose a grid reference choice. For downstream TX data, the Stage Inspector and TX QAM Analyzer also select a profile loading. The public transmit-cell report identifies the modulation of each proven data cell from the accepted profile and the stage’s carrier order. The adapter selects matching cells before bounded scatter reduction. The selected order controls the decision grid. NCP, filler, pilots and unknown cells remain available in the aggregate view. [TX QAM selection requirement](requirements.md#req-ds-tx-qam-select-01) · [Acceptance](development/checklist.md#task-ds-tx-qam-select-01). The shared QAM canvas draws the applicable lines below points using the same square viewport, clipping, zoom and pan. At fit the physical origin is centered with identical I/Q scales. The display clips mathematical edges to the mapper’s occupied row bands, padded by half a lattice interval. The analyzer shows I and Q orientation without numerical ticks. Public whole-plane geometry remains available for slicer inspection. Returning to fit restores the centered view. [REQ-QAM-DECISION-GRID-01](requirements.md#req-qam-decision-grid-01) · [Delivery](development/checklist.md#task-qam-decision-grid-01).

<a id="repository-domain-types"></a>
**Repository-wide Rust type ownership.** MERLIN-owned crates, Qt and Python adapters, build tools, examples and tests follow the [domain-type standard](../skills/coding-style/SKILL.md#primitive-representation-and-readable-domain-types). The [common API leaf](../crates/phy-api/src/types.rs) owns capture identity, time and document version. [Shared DSP types](../crates/dsp/src/types/mod.rs) own QAM geometry, measurements and RF units. The public paths are `merlin::common::{types, qam, rf}`. The [upstream type owner](../crates/ofdma/src/types/mod.rs) defines burst profile, IUC, grant and pilot pattern identities. The [downstream owner](../crates/ofdm/src/types/mod.rs) preserves its existing imports. Each direction retains its checked constructors and field encodings. Public APIs re-export compatible representations. Distinct units, operands and reference planes receive distinct definitions where interchange could change a result. Keep original source and license records intact for pinned third-party dependencies. [REQ-012](requirements.md#req-012) · [Requirement](requirements.md#req-rust-types-01) · [Delivery](development/checklist.md#task-rust-types-01).

<a id="qam-domain-types"></a>
**QAM domain types.** The shared DSP crate owns the vocabulary for reference-plane I/Q, mapper order, finite decision segments, and the two distinct sums used for MER and RMS EVM. Each PHY owns its sample admission, reference selection and failure states. Existing Rust fields and serialized numbers retain their representation at the report boundary. Qt projects those public quantities into its own screen coordinates. [REQ-011](requirements.md#req-011) · [REQ-012](requirements.md#req-012) · [Requirements](requirements.md#req-qam-types-01) · [Delivery](development/checklist.md#task-qam-types-01).

**Calculated MER in QAM analyzers.** The direction’s public Rust observation API owns the reading for the selected tap and cells. For each matched cell it compares the observed I/Q with the independently identified transmitted symbol or known pilot at the same normalization. This diagnostic pairing happens after reception. It cannot supply the receiver with TX truth. The API pools reference and error energies before taking the dB ratio and returns the reference method, pair count, population scope and result status. The upstream passive recorder retains each matched symbol with its bounded observation, independently of the TX scatter retention policy. Paired queries accumulate both taps over their common physical coordinates before copying markers. Rust also returns RMS EVM as a percentage of the matched reference amplitude. One in-plot label shows Avg MER and RMS EVM for each plane. Sample counts, reference identity and auxiliary estimates are available separately. Plot zoom, the nominal grid selection and marker limits affect drawing only. [REQ-QAM-MER-01](requirements.md#req-qam-mer-01) · [Delivery](development/checklist.md#task-qam-mer-01).

The compatible drawing owners are `apps/qt/qml/shared/instruments/QamPlot.qml`,
`SpectrumPlot.qml` and `MeasurementPlot.qml`. Downstream adapters retain their
existing signal selectors, electrical calibration, PLC overlays and H/Ĥ labels.
Upstream QAM/spectrum/response dialogs consume independently admitted original
observations from `upstream/workbench/instruments`; the capture inspector supplies
original RxMER dB/null readings and physical-carrier coordinates. No unit conversion
or scientific reconstruction is hidden in the renderers. Screen transforms and
bounded original-coordinate queries are the only shared navigation behavior.

`instrument_view` validates the exact native session, backend generation, report
and query sequence before queueing/adoption. Grid and instruments reuse the same
finite passive controller-slot worker in `preparation/query`; neither executes a
simulation or mutates its source. Newly admitted native upstream sessions request
one complete actual received-pilot estimate through the existing public retention
policy, without changing public API defaults or scientific recovery. Missing or
partial history remains explicit. [Integrated instrument acceptance](development/features/unified-qt-workbench/validation.md#uiu-shared-01-integrated-shared-instrument-acceptance)
closes UIU-SHARED-01 with actual consumers in both directions.

FEC/verification integration reuses original public decoder/recovery and optional
soft observations through that same passive transport. The [SHARED-02 owner design](development/features/unified-qt-workbench/design.md#uiu-shared-02-actual-decoder-and-independent-verification-consumers)
owns common `ObservationTable` and `CountBarChart` drawing with separate DS
BCH/control and US LDPC semantics. DS wrappers retain their original preparation,
filters and payload/error wording; the whole-run iteration histogram stays separate.
Private upstream `instruments/fec.rs` and `soft.rs` project original public decoder
outcomes and soft metrics into finite scalar tables. Raw demapper, derandomized
and completed-word input metrics remain separate; independent source comparison
alone owns BER and recovery claims. The native policy retains at most 64 actual
cells and two completed-word inputs under a separate 65536-LLR ceiling; public
defaults remain unchanged. Old absent history is never replayed. Each dialog page
retains at most eight cells or 256 input-bit rows under existing aggregate
admission. Wide original identities/frame/source offsets remain decimal strings.
The [decoder acceptance record](development/features/unified-qt-workbench/validation.md#uiu-shared-02-integrated-decoder-and-verification-acceptance)
links actual direction consumers, independent comparisons and native captures.

Requirements: [REQ-UIU-15](requirements.md#req-uiu-15), [REQ-UIU-16](requirements.md#req-uiu-16), [REQ-UIU-17](requirements.md#req-uiu-17), [REQ-UIU-18](requirements.md#req-uiu-18), [REQ-UIU-19](requirements.md#req-uiu-19), [REQ-UIU-20](requirements.md#req-uiu-20), [REQ-UIU-21](requirements.md#req-uiu-21).
Delivery: [UIU-SHARED-01](development/checklist.md#task-uiu-shared-01), [UIU-SHARED-02](development/checklist.md#task-uiu-shared-02).

#### Shared PRBS transmit and recovered-data dialogs

The shared `Prbs15Editor.qml` presents the PRBS-TX seed in the existing Parameter / Value / Unit grid, with sequence information, focus, field feedback and the standard Apply/Cancel footer. Downstream `SourceInputDialog.qml` owns its accepted source and exact file/fill capabilities through the Rust `downstream/inputs/source_input` adapter. Upstream `SourceDialog.qml` binds the same editor to the tokenized native source draft in `upstream/workbench/drafts`; a measured input exposes only the accepted information provided by its owner. Source selection, seed defaults, validation, bit order and persistence stay with the corresponding Rust source and project owners. Both PHYs call the common Rust PRBS15 step.

The shared `RecoveredDataPanel.qml` presents comparison policy, lifecycle, compared bits, errors, native BER, decoder and independent recovery outcomes. It uses `CountBarChart` for supported aggregates and retained observations. Downstream `VerificationDialog.qml` reads one profile's run result and receiver diagnostics, retaining Enable Comparison, file identity and payload detail. Upstream `UpstreamVerificationDialog.qml` consumes one batch's public verification/FEC summaries and retains automatic comparison. Both panels open the existing direction-specific FEC instrument. Whole-report counts cover all actual comparisons. The error charts identify retained downstream payloads by receive sequence and started upstream grants by original grant ID. Zero compared bits has unavailable BER. Partial and previous results keep their original scope. Viewing or switching direction does not advance a source or run.

The [shared seed grid](../apps/qt/qml/shared/components/Prbs15Editor.qml) and [shared recovered-data panel](../apps/qt/qml/shared/instruments/RecoveredDataPanel.qml) reuse the existing controls. Rust supplies exact count strings and bounded chart coordinates through the [downstream result adapter](../apps/qt/src/downstream/instruments/receiver/verification.rs), [upstream batch adapter](../apps/qt/src/upstream/workbench/execution_view.rs) and [common comparison formatter](../apps/qt/src/shared/presentation/comparison.rs).

The shared recovered-data window presents comparison status, headline metrics, coverage and error charts. Its footer opens **Report details…** beside **Close**. The child dialog reads the admitted native report’s label/value rows while open, keeping their exact text and retained scope. Closing the summary or losing the report dismisses the child. [Requirement](requirements.md#req-prbs-ui-02) · [Delivery](development/checklist.md#task-prbs-ui-details).

[Scientific verification contract](requirements.md#req-uiu-20) · [Shared presentation requirement](requirements.md#req-prbs-ui-01) · [TX implementation](development/checklist.md#task-prbs-ui-tx) · [RX implementation](development/checklist.md#task-prbs-ui-rx) · [Integrated acceptance](development/checklist.md#task-prbs-ui-qa).

##### Requested PRBS payload length

The main workbench owns execution intent. PRBS-TX continues to own source identity, seed, exact file bytes and explicit fill. The shared Simulation Control beside Start selects the accepted allocation or a positive meaningful bit count. Bytes, KiB and MiB are exact entry units. Rust validates before accepting the policy. A missing project field selects the historical allocation. Each direction stores its own runtime options and does its own planning, execution and independent recovery verification.

Downstream uses the actual symbol packer, codeword and profile owners. Upstream uses the admitted resource visits and grant FEC decision. Repetition is allowed only for simulator-generated scheduling under its native limits. Both return planned allocation separately from observed run counters. In upstream finite payload mode, the requested quantity determines the duration of a synthetic schedule. The grant loop preserves source, independent verifier, grant identity and sample time across the complete run. A bounded prefix supplies grant drill-ins on extended schedules, while cumulative scalar results cover all observed grants. See the [execution design](development/features/simulation-control/design.md#long-finite-upstream-payloads). Both directions open payload entry from the [shared Simulation Setup button](#shared-workbench-run-controls). The [upstream editor](#upstream-simulation-setup) also selects the transmitting IUC. Both keep lifecycle actions on the canvas. The **Plan / Progress** button opens a direction-specific popup for calculated allocation, elapsed time and retained run counters. The [active status footer](#workbench-block-readiness-rules) also shows current work while the selected direction is running or paused. PRBS-RX and FEC retain their respective verification and decoder instruments. The Qt and Python consumers use the same Rust facade. See [execution contracts, owners and scientific validation](development/features/simulation-control/design.md).

The [shared Qt control](../apps/qt/qml/shell/directions/SimulationControl.qml) submits decimal text to the active [downstream](../apps/qt/src/downstream/simulation/closed_loop/execution.rs) or [upstream](../apps/qt/src/upstream/workbench/execution_control.rs) adapter. Preview leaves the accepted project intact. Apply adopts the validated policy for the original session revision. Start waits for that revision. Restored projects expose their canonical bit count. The [execution guide](user/simulation/execution-control.md) shows the same operation through native Python and Rust.

Execution validation failures are presented once per user action in a dismissible workbench popup. Polling updates the active direction’s retained progress. The popup reads that state on demand. The upstream planner validates the physical work of a grant, explicit project budgets and the extent of the requested synthetic schedule. The configured allocation-mode grant limit applies to explicit allocation requests.

[Payload requirement](requirements.md#req-prbs-length-01) · [Planning](requirements.md#req-exec-plan) · [Runtime](requirements.md#req-exec-results) · [Consumers](requirements.md#req-exec-clients) · [Source and length](development/checklist.md#task-prbs-length-01) · [Plan](development/checklist.md#task-exec-plan) · [Runtime acceptance](development/checklist.md#task-exec-results) · [Client acceptance](development/checklist.md#task-exec-clients).

### Unified Qt acceptance

The [final local acceptance](development/features/unified-qt-workbench/validation.md#uiu-qa-01-final-unified-acceptance)
closes all 21 authorized UIU tasks. The [commit/validation report](development/features/unified-qt-workbench/completion-report.md)
retains each task’s evidence and historical checkpoint context. Platform gates
below remain separately scoped.

All new delivery tasks remain unchecked until matching tests pass in MERLIN.
The accepted backend evidence is historical context, not a new UI baseline run.
Establish fresh Qt baseline evidence before code moves. Validate each API extension
before its Qt consumer; preserve downstream tests/imports/project behavior and
scientific vectors. Final acceptance requires both direction runs, installed-wheel
parity, a zero-exception scientific boundary, two-consumer instrument evidence,
bounded lifecycle/persistence/recovery, Qt Rust/QML checks, native build/launch,
resolved links/registration and an accurate owner/evidence report. Record actual
platform and installed-lifecycle limits. Preserve build caches; this phase does
not authorize pushes, releases, system installs or unsupported wider PHY work.

The [risk-based testing strategy](development/features/unified-qt-workbench/testing-strategy.md)
schedules targeted checks for focused commits, complete relevant tests before
official UIU task acceptance and full applicable regressions at major milestones/
final acceptance. Shared scientific/API, CXX-Qt registration, serialization and
cross-direction lifecycle changes expand to every affected consumer at each
level. Record executed, not-required and deferred checks with their reasons;
cache reuse preserves stable build inputs and never implies an unexecuted pass.
This changes validation scheduling, not architecture, task IDs or acceptance gates.
The Qt test target runs full-loop DSP at an optimized test setting with debug assertions, overflow checks and the ordinary lifecycle watchdogs enabled.

The existing native `--check-workbench` file owner dispatches current direction
projects through `merlin::common::Project` admission without starting a simulation.
Legacy downstream editor documents retain complete receiver preparation and their
established diagnostics. Bounded regular-file input and public schema validation
remain authoritative; Qt-specific presentation limits are separate.

The [final compatibility/numeric reconciliation](development/features/unified-qt-workbench/design.md#uiu-qa-01-final-compatibility-and-numeric-reconciliation)
records final ownership and review method. Its [source destinations](development/features/unified-qt-workbench/final-source-inventory.json)
retain the original planning inventory, and its [numeric review](development/features/unified-qt-workbench/final-numeric-review.json)
names shared policies at existing domain owners while preserving independent
policies, mathematical identities, representation anchors and test vectors.

Requirements: [REQ-UIU-26](requirements.md#req-uiu-26), [REQ-UIU-27](requirements.md#req-uiu-27).
Delivery: [UIU-QA-01](development/checklist.md#task-uiu-qa-01).

## UI: MERLIN Simulation Workbench

The README and user guides share the two native workspace overview PNGs. Capture
the selected direction after its saved example is loaded and Start is enabled.
The [paired image checklist](development/checklist.md#task-ui-doc-01) covers
both canvases whenever the shell or shared controls change.
[UI-DOC-01](requirements.md#ds-ui-doc-01)

The opening scheduling statements below describe the historical downstream UI
milestone. Python/backend delivery has since completed within its accepted scope;
the proposed unified UI phase above does not reset this downstream history.

The CLI functional MVP is complete for its documented closed-loop configurations.
The next major phase is the native Qt Quick/QML workbench, initially targeting
Ubuntu 24.04 and 26.04 x64. Python bindings follow UI-01 through UI-04.
The initial UI-01 shell now exists under apps/qt: the clickable diagram, section
preview dialogs, theme switching, embedded icons and a tree-based OFDM editor.
The DPD capture importer, PRBS-TX editor and reusable SA with TX sample generation
also exist. Channel Estimate/RxMER share native capture viewers and Rust-backed
configuration/playback previews. Bounded full-loop Rust jobs now drive run
controls and actual receiver QAM, spectrum, response/echo, slicer/LLR and FEC
instruments. Receiver selectors query one immutable result; unsupported transport
modes remain explicit. See the [workbench guide](user/workbench.md) and
[Qt build/VM instructions](development/qt.md). Other target validation is pending.

The user's high-level diagram defines a clickable workbench, with focused pop-up
dialogs for editing each section, selecting an applicable file, and inspecting
purpose, status and available stage observations. Keep the signal path visible
behind the dialogs. Develop left to right, beginning with **OFDM Channel Descriptor (OCD)**:
then PRBS-TX / Transmitter and modulation-profile input, Channel Simulator and
its measurement inputs, and finally Receiver / PRBS-RX and results.

```mermaid
flowchart LR
    subgraph TXCONFIG["CMTS Configuration"]
        SETTINGS["OFDM Channel Descriptor (OCD)"]
        PROFILE["Downstream Profile Descriptor (DPD)"]
    end
    SETTINGS --> TX["Transmitter"]
    SOURCE["PRBS-TX / file source"] --> TX
    PROFILE --> TX
    TX --> CHANNEL["Channel Simulator"] --> RX["Receiver"]
    CE["DS Channel Estimation PNM input(s)"] --> CHANNEL
    CE --> RX
    MER["RxMER PNM input(s)"] --> CHANNEL
    RX --> VERIFY["PRBS-RX / recovered-data verification"]
```

PRBS-TX and PRBS-RX represent source generation and independent recovered-data
verification. The workbench omits the original/recovered comparison connector;
verification remains independent and does not feed back or reseed the source.
RxMER sits above Channel Simulator with a downward arrow. DS Channel Estimate
sits below the gap between Channel Simulator and Receiver, splitting its input
connection to both blocks. File sources retain their own exact-byte verification. Measurement
inputs use supported decoded PNM JSON. The DPD input additionally accepts binary
modulation-profile PNM through a pinned Rust decoder dependency.
The detailed diagram below retains analyzer and receiver-reference ownership.

<a id="downstream-cmts-configuration-heading"></a>
The [directional heading requirement](requirements.md#ds-ui-shell-09) aligns the downstream and upstream CMTS configuration labels. [Acceptance](development/checklist.md#task-wb-cmts-heading-01).

OCD and DPD are stacked inside the left-hand CMTS Configuration panel,
with a merged visual connector into Transmitter. This is a presentation group;
each block retains its own dialog, readiness and validation. The top-row source/
measurement/verification blocks align above their processing stages. Rounded
cards and a branded header with the existing theme-specific logo follow the
approved reference graphic (UI-SHELL-09); light-mode support remains available.

UI-SHELL-10 centers the OCD/DPD merge on their midpoint and centers the supplied
channel-estimate split between Channel Simulator and Receiver. The external
supplied-H caption is removed. Its historical in-card PNM labels are superseded
by [UI-DS-LABELS-02](development/checklist.md#task-ui-ds-labels-02): current
startup cards omit file-type footnotes to match Upstream. CM-OSSI I27 capture
families remain in the input documentation, without changing optional flat/unity behavior.
The header pulse continues beside the toolkit title toward the logo, with a
separate fine underline below. Source evidence is recorded in the
[design](development/features/visual-workspace/design.md#ui-shell-10-centered-connections-and-in-card-pnm-types).

### Workbench block readiness rules

UI-COPY-01 keeps normal application wording focused on user tasks: no language,
framework or adapter ownership commentary in About, accessibility text or routine
help. Persistent notes are concise and limited to actionable errors, missing/
partial data, import identity/compatibility, display limits and essential
measurement assumptions. Detailed explanations stay in guides/field help;
original legal notices and capture names remain intact. See the
[design](development/features/ui-copy/design.md).

The left icon/WB gutter is removed (UI-SHELL-11). The diagram and header use
equal side margins; application branding stays in the top header and window icon.

PRBS-RX (UI-VERIFY-02) presents comparison acceptance, distinct run status and
summary cards plus payload recovery and retained per-payload error charts.
The existing Rust FEC query supplies at most 64 normalized word bars and explicit
omitted/uncompared counts. No-comparison BER remains unavailable; running/paused
states hide old final totals. These are aggregate recovery and sequence-index
charts, not BER history. Opening the panel never starts a job or changes DSP.
See the [design](development/features/verification-panel/design.md).

Downstream and Upstream diagram blocks display their headings without in-card
`CM PNM File:` notes. No generic status/subtitle text is added inside cards.
The left stripe communicates
readiness; the tooltip and accessible description provide a status and reason.
These are MERLIN workflow rules, not DOCSIS specification requirements.

| Status | Stripe | Meaning |
| --- | --- | --- |
| Complete | Green | The block's applicable requirements are satisfied by accepted, validated state. Before a run this means configured/ready, including receiver/comparison setup; results are not a prerequisite to starting. |
| Needs attention | Yellow | Required input, configuration, integration or results are missing or pending. |
| Error | Red | An actual selected-input, accepted-configuration or processing failure is present, with a concrete diagnostic. |
| Not used | Neutral gray | Accepted upstream configuration intentionally has no optional RxMER target. No measurement or recovery is fabricated. |
| Awaiting results (historical upstream stripe) | Neutral gray | Superseded for the upstream canvas by the run readiness rule below. The verification dialog continues to distinguish an absent report. |

**Upstream run readiness.** The accepted session generation owns the upstream canvas stripes throughout preparation, execution, pause, stop and completion. The native Qt adapter keeps the admitted RxMER presence as a scalar when the worker takes the simulation. Configured blocks and automatic PRBS-RX comparison are green. Optional RxMER remains neutral when absent. The earlier neutral awaiting-results stripe is superseded for PRBS-RX. The drill-in identifies current or previous reports and displays actual recovery and errors. The shared footer shows the selected direction’s acknowledged lifecycle, elapsed clock and live worker progress. Downstream uses wall time, including pauses. Upstream uses backend active time, excluding acknowledged pauses. Downstream supplies profile, processing phase, symbols and recovered payloads. Upstream supplies completed grants, emitted samples and independently compared bits. The footer reserves a font-measured status area and a separate clock row: lifecycle and completed symbols (DS) or grants (US), then the run clock. The renderer budgets 20 decimal digits for each u64 counter, uses a middle dot between fields and moves an entire field to a reserved continuation line when necessary. The action row and canvas retain their geometry as digits grow. Plan / Progress supplies the full counters, processing phase and profile timing. Pausing preserves the last real counters. A terminal run leaves the footer with its lifecycle label. Final counters remain in Plan / progress and the verification windows. [Requirement](requirements.md#req-us-run-indicators-01) · [Task](development/checklist.md#task-us-run-indicators-01).

<a id="workbench-tx-rx-activity"></a>
**TX and RX activity LEDs.** Both workbenches place independent, labelled lights on PRBS-TX and PRBS-RX. A change in meaningful transmitted or recovered payload during the active run triggers the corresponding indication. An idle, paused, stopped or replaced run cannot keep an old indication alive. Configuration readiness, PRBS verification and errors keep their own meanings. Qt projects the public execution counters for transmitted and recovered meaningful bits from the current worker. A shared block indicator pulses on increases, scoped to the direction, session, generation, run and downstream profile. RX activity is independent of comparison and TX also covers exact file input. [Requirement](requirements.md#req-wb-tx-rx-activity-01) · [Task](development/checklist.md#task-wb-tx-rx-activity-01).

**WB-RULE-01:** OFDM Channel Descriptor (OCD) remains yellow until its accepted settings are valid
and a compatible modulation-profile PNM input has been successfully accepted by
Rust. Selecting a filename, opening a dialog or applying default settings does
not satisfy the profile requirement. Committing removal/replacement recalculates
readiness from the new accepted state. An accepted profile that
becomes incompatible is red; a missing profile is yellow. Rejected draft files
show their diagnostic in the dialog and preserve accepted readiness. Error takes precedence over missing
prerequisites; otherwise complete requires every applicable prerequisite.

**WB-RULE-02:** Keep each rule with its owning block and dependencies. Rust owns
simulation input/configuration validation and processing outcomes; Qt maps their
status and reason to presentation. A rejected draft shows its diagnostic inside
the editor and preserves the previously accepted block state. Do not invent red
errors for missing inputs, cancelled dialogs or unimplemented UI. Expected noisy
FEC outcomes belong to simulation results and are not automatically UI failures.
Optional inputs do not become mandatory through this display policy; future
explicit bypass/default modes must be evaluated by their owning Rust request.

**WB-RULE-03:** Downstream Start requires all nine workbench blocks to be green. Any yellow
or red block disables Start. Green means readiness to participate in the next run,
not the presence of results from that run; PRBS-RX must be ready to compare before
Start. Optional measurement blocks can be green through an explicit validated
bypass/default mode. Rust must still validate/freeze the complete request before
dispatch. Run availability and lifecycle are additional gates. The current shell
checks all block statuses and dispatches a validated frozen request through the
Rust worker only when idle. Receiver/PRBS-RX acceptance is configuration, not a
requirement to have prior results.

Current downstream implementation: accepted OCD-compatible DPD turns DPD and OCD green;
accepted PRBS-TX configuration also makes Transmitter ready. Default unity response
becomes ready on the valid DPD/OCD grid. Accepted compatible RxMER makes RxMER
and Channel Simulator green. Removing/replacing inputs revalidates dependencies;
Cancel preserves accepted state. Applying supported receiver options validates
the complete accepted input set; enabling independent source comparison configures
PRBS-RX. Both become green before the first run. Start/Stop and Pause/Resume use
the same bounded Rust closed-loop worker; missing or incompatible inputs block it.
Optional measurements are not required for every future run.

### OFDM editor, registry and application navigation

Clicking OFDM Channel Descriptor (OCD) opens an editable pop-up with an expandable
Parameter/Value tree, dropdowns for supported values, and a description panel
below the selected field. Symbol timing contains cyclic prefix/roll-off, and
Interleaving contains time-interleaver depth. A Modulation Profile branch shows
blank Profile ID, Source file and Subcarrier assignments values until a profile
is selected; accepted DPD input supplies that summary. There is no Channel context branch.
The OCD describes common channel parameters; the DPD describes downstream
profiles (MULPI I25 §§6.4.40–6.4.41; PHY I20 §7.5.13.4). Bandwidth and spacing
remain in the Rust configuration, outside this editor; future input integration
must reconcile them separately rather than treating DPD as channel numerology.
Apply validates a staged configuration through the core Rust API and retains it in memory; Cancel
discards staged edits. Accepted settings feed the closed-loop worker and
self-contained workbench persistence.
The diagram block and popup use the full name OFDM Channel Descriptor (OCD).
This editor label does not imply complete OCD message import/export support.
Each dialog has its own QML file and focused Rust adapter where needed.
Draft editors share `components/ApplyCancelFooter.qml`: equally sized Apply then
Cancel buttons in one lower-right row with matching margins. Explicit layout
preserves this order across platforms. Secondary actions stay left; validation
and draft ownership remain with each editor. Cancel rejects without applying.
See [UI design skill](../skills/ui-design/SKILL.md).

All MERLIN popup dialogs inherit a shared title header with an upper-right
circular X, while retaining footer Close/Cancel controls. X rejects the current
popup without applying drafts or closing its parent; native file pickers retain
OS controls. See [UI-SHELL-06](development/features/popup-close-controls/design.md).
The Qt adapter reuses core simulation APIs for TX snapshots and measurement
configuration previews; QML implements no DSP.

Use an OSCAR-style metadata registry concept without importing its TLV protocol
model. Canonical location: `resources/registry/ofdm-settings.json`,
bundled with the application and loaded through Rust. Each entry records a stable
field ID, group, label, supported choices with display units, description,
application default where applicable, and pinned specification/version/section/
table references. Label paraphrases and any short exact quotations explicitly;
do not represent MERLIN defaults as normative requirements. PHY is authoritative
for these waveform fields; cite MULPI only for fields with actual pinned MULPI
evidence. Rust remains authoritative for numerical validation and derivation;
registry consistency checks must detect divergence from supported Rust values.

Workbench persistence uses a separate versioned `*.merlin.json` document
containing all accepted block settings and all associated PNM inputs, not a copy
of the registry. Input paths alone do not satisfy the restoration contract.
The registry describes fields; the workbench file stores accepted user choices.
Schema version 1 embeds original inputs as bounded base64 with byte counts and
SHA-256, including PNM and payload files. Load fully validates before replacing
accepted state; cross-input incompatibilities remain editable readiness diagnostics.
Save uses a temporary sibling and atomic replacement; imported original paths are
protected. Results, drafts and transient instrument viewports are not persisted.

The application has a standard top **File | Settings | About** menu bar above
workbench branding, rather than content-area navigation buttons. Settings →
Global opens appearance preferences; About → About MERLIN opens project details.
The instruction banner and standalone theme button are removed.
**File → Open**, **Save** and **Save As** use standard labels and shortcuts
and operate through the OS-native file chooser and Rust persistence adapter; individual capture inputs remain in
their corresponding block dialogs. **Settings → Global → Light/Dark mode**
applies the shared theme immediately to all windows; explicit workbench saves
also retain that choice.
Settings is separate from OFDM transmission configuration. About presents
MERLIN's expanded name, concise purpose, active icon and compiled version.
Matching project, issue-report and manual-update buttons route through Main.
About omits the standalone sentence and license/acknowledgement lists; all
required license and NOTICE texts remain bundled with distributions.
Each dialog owns its own QML file. See UI-SHELL-02 in the
[workbench design](development/features/visual-workspace/design.md).

### Workbench JSON configuration contract (version 1)

The owning user or API guide changes alongside each user-visible behavior or public contract change.
The [project JSON guide](user/api/projects.md) owns the user-facing wire contract
for both directions and combined projects. Every change to serialized fields,
defaults, validation or load/save semantics ships with a companion guide change
and compatibility evidence in the same implementation unit.
[Requirement](requirements.md#req-wb-json-doc-01) ·
[Acceptance](development/checklist.md#task-wb-json-doc-01).

File → Open, Save and Save As use a versioned JSON workbench document. It contains every block's accepted settings
and all PNM inputs associated with those blocks, including selected profiles,
channel-estimation and RxMER inputs. Do not reduce the saved document to OCD
settings or filenames alone. Preserve input identity/provenance and enough input
content to restore the same configuration. Version 1 embeds exact originals as
base64 with byte counts/SHA-256 and caps the document at 144 MiB; original input
limits remain in force. Unsupported schema versions are rejected.
Rust owns serialization, file I/O and validation. OS-native pickers choose paths;
opening validates the whole document before replacing accepted state, invalidates
old results, and never starts a simulation automatically. Rejected loads preserve
the current workbench. Saving does not overwrite original PNM captures. Generated
results, caches and worker state are not configuration.

Channel Simulator power controls extend this same contract:
Save/Save As/Open restore accepted launch gain, receiver-side attenuation,
tilt/cable mode and parameters, and any exposed level/calibration/reference-band
choices with explicit units. New workbenches and supported legacy files missing
the new controls default to0 dB gain,0 dB attenuation and Tilt Off, while preserving
existing accepted additional-loss settings. The frozen run request must use those
restored values, rather than QML defaults. Version and migrate the affected
section explicitly; validate before atomic adoption and preserve state on failure.
Computed Channel Power and transient TP/SA/QAM navigation are not configuration.
### Channel composition preview (UI-CH-02 / WAVE-CH-COMPOSE-01)

Channel Model contains graphic Tilt / Cable Loss and Echo / Delay controls with
an enlargable Combined Channel Response graph. Duplicate measurement actions
are removed from this window; RxMER and DS Channel Estimate keep their existing
workbench blocks. Accepted previews do not start a run or reuse old results.
`signal_processing/channel/composition` owns the shared immutable prepared plan
for validation, waveform execution and Rust-rendered response projections.
Synthetic echoes follow diagonal magnitude loss/conditioning; their complex
responses multiply, with each effect applied once. The echo filter alone owns
continuous memory and tail. Imported H remains exclusive with synthetic paths;
captured FIR includes imported H/loss in its checked reconstruction. Existing
sample-AWGN, fit, grid, active-null and static-filter bounds remain in force.
See the [design](development/features/channel-workbench/design.md#ui-ch-02--wave-ch-compose-01-graphic-model-controls-and-composition).

UI-RF-01 implements this extension in `sections.channel_power` schema1 while
preserving `sections.channel_model` schema1. Legacy missing power sections select
unity gain/attenuation and relative units. Restored settings feed the run request.

### Curated workbench examples and Open location

[REQ-UI-EXAMPLES-03](requirements.md#req-ui-examples-03) adds explicit
`examples/workbench/downstream/` and `examples/workbench/upstream/` ownership.
The common manifest records each bundle's direction. Existing downstream inputs
retain their exact bytes; four upstream schema-3 projects reuse the public
Project owner and admitted ideal/synthetic measured configurations for both
numerologies. [UI-EXAMPLES-03](development/checklist.md#task-ui-examples-03)
owns saved-file Rust/Python/Qt and packaging acceptance; science/API behavior
and the native Open root remain unchanged.

[REQ-UI-EXAMPLES-04](requirements.md#req-ui-examples-04) requires actual
Open/Start/results coverage for every runnable entry and truthful input/result
readiness. The direction models own those states; shared Qt blocks present them.
An optional unused measurement and verification awaiting a run are separate
from missing configuration, completed verification and scientific failures.
[UI-EXAMPLES-04](development/checklist.md#task-ui-examples-04) owns this
acceptance without changing captured inputs or scientific algorithms.

`examples/workbench/manifest.json` inventories four downstream and four upstream
runnable bundles, with twelve explicit downstream `companions` covering all
twenty saved workbenches. Companion files use the same public loader and package
integrity/admission gates as their primary bundle. Downstream includes `single`
(one DPD, one RxMER, one supplied DS channel estimate) and `multi-rxmer` (one DPD,
five compatible RxMER inputs, one estimate), plus `multi-rxmer-2` (channel 193,
132 pre-collected RxMER files, companion DPD, flat/unity response because no
matching DS channel estimate is available), plus the synthetic
`cl-192mhz-8mhz-notch` comparison. Upstream includes ideal-channel and synthetic
measured-RxMER projects at both 25 kHz and 50 kHz. Each contains original files and a
self-contained WB with hashes, provenance and licenses. Each bundle matches modem,
channel, frequency grid and DPD coverage internally; production Rust project/request
validation checks compatibility. Original epochs remain unchanged; multi-RxMER
uses average residual power by default. The channel 193 source has irregular
acquisition intervals and a long gap; fixed-symbol hold/interpolation playback
is an explicit simulation clock. Selection/restore/playback permit 256 files,
while retaining 64 MiB original bytes and 4,000,000 decoded carrier values.

The [UI-OPEN-01 requirement](requirements.md#ds-ui-open-01) starts all native Open dialogs in this examples root. Rust locates it relative
to installed resources or the marked source checkout; the isolated native picker
receives that directory only for Open. Save destinations keep OS behavior.
File → Open and Configure WorkBench → Open Existing use this same route on
both tabs. At the Windows Shell boundary the picker must preserve Unicode
and present the resolved absolute directory in Shell filesystem syntax. When
the directory is unavailable the operating system supplies its default.
[UI-OPEN-01](development/checklist.md#task-ui-open-01) owns the chooser contract
and [INSTALL-EXAMPLES-01](development/checklist.md#task-install-examples-01)
owns installed validation. Its [Windows acceptance requirement](requirements.md#ds-install-examples-01)
compares the initial filesystem folder reported by the displayed Windows Shell dialog
with the expected directory, alongside the visible downstream and upstream folders.
The Windows test opts in to one initial-folder observation per workbench Open
helper and one returned URI or cancellation per workbench Save helper. The
driver verifies the selected native destination before checking the saved file.
Downstream first Save and Save As run the isolated native chooser on the existing
project file worker. Qt continues dispatching window messages while the chooser
is open. The captured revision still guards publication and path adoption.
Linux shared-resource, portable and macOS resource layouts are recognized.
The Ubuntu DEB and Windows MSI ship the example inventory. The portable and
installed Windows chooser paths passed [native acceptance](development/features/workbench-examples/design.md#native-windows-picker-acceptance-on-master).

[INSTALL-EXAMPLES-01](requirements.md#ds-install-examples-01) requires desktop installers to include the runnable
manifest/bundles and verify hashes, offline restore and default Open from an
unrelated working directory. Existing CLI staging copies the examples already;
that is not desktop installer acceptance. `multi-rxmer-dschan` is a reserved,
non-runnable scenario: channel-estimate collection ordering, interpolation,
cadence, receiver interaction and WB schema remain CH-EST-PLAYBACK-01 work.
See the [design](development/features/workbench-examples/design.md) and
[user guide](user/workbench-examples.md).

### RxMER capture actions (UI-RXMER-04)

Selected-capture playback adopts RAVEN’s controls under [UI-RXMER-ANIM-01](requirements.md#ds-ui-rxmer-anim-01).

The RxMER capture toolbar uses native Open file(s) and collection controls;
demo/notch actions are removed (UI-RXMER-04). The shared Channel Estimate dialog
retains its own demo action. Existing Rust fixture/import APIs and WB restores
are unchanged. See the [design](development/features/rxmer-workbench/design.md#ui-rxmer-04-remove-demo-actions-from-rxmer).

### Chart zoom interaction (UI-ZOOM-01)

Workbench-wide zoom policy (UI-ZOOM-01): existing zoomable charts use wheel/
trackpad zoom anchored at the pointer and horizontal left-drag range selection.
Keep Full Span to reset the retained view; omit Zoom In/Out and +/- buttons.
Shared `ChartNavigation.qml` owns transient index selection only; existing Rust
viewport APIs retain sample ownership, bounds, units and decimation. Gestures
never rerun simulation or edit inputs. Keyboard +/- and Home remain available.
The shared TX/RX SA and RxMER/Channel Estimate viewer use this policy; diagnostic
plots without zoom remain unchanged. See the
[design](development/features/mouse-zoom/design.md).

### SA symbol-timing and cable panel (UI-SA-04)

The SA lower panel shows a CP-start zoom of actual TransmitWindow coefficients,
with symbol/FFT timing, prefix and roll-off boundaries from the completed
snapshot's frozen settings. It is explicitly a dimensionless window view, not
signal amplitude. Full time-domain IQ trace inspection remains future work.

Cable selection offers Belden 1694WB (nominal VF 0.82), CommScope P3 500 (0.87)
and custom VF. Rust derives the ideal flat guard budget `(Ncp-Nrp)/Fs` as extra
path length and, for the explicitly labeled two-way reflection assumption, half
that length as reflector spacing. Zero reserved timing margin is explicit.
These are timing estimates, not guaranteed echo immunity or maximum plant reach.
Unknown custom VF gives no distance; invalid VF is rejected. Cable changes only
query bounded display data and never rerun DSP or alter results. Applied input
changes clear old timing with the old spectrum. Simulation crates own calculations
and window coefficients; Qt owns layout/drawing. See the
[design and evidence](development/features/transmitter-spectrum/design.md#ui-sa-04-symbol-timing-and-cable-echo-budget).

### Shared Spectrum Analyzer (SA) and transmitter readiness

The downstream adapter projects the frozen PLC carrier bounds onto each spectrum
viewport. PSD uses the analysis-bin spacing. **RX FFT Bin Power** uses the
retained observation’s original physical bins and origin. Both use the shared
plot’s labeled band behind the trace. [SA-PLC-01](requirements.md#ds-sa-plc-01).

UI-SA-06 uses mutually exclusive Complex baseband / Capture frequency mapping
radio buttons in the shared TX/RX SA. The Frequency axis caption and raw Tap ID
line are removed; named test-point selection stays. Fixed FFT-bin grids hide the
axis choices. Changing axis preserves the current bin window and never reruns
the simulation. See the [control design](development/features/transmitter-spectrum/design.md#ui-sa-06-concise-frequency-axis-controls).

UI-SA-07 places FFT/window/sample-rate metadata in a compact plot overlay and
Run simulation at the lower left. Cancel preview appears only during local TX
preview generation; it never controls the main run. The cable panel uses a labeled
grid for flat guard time, extra cable path and distance to a reflector, explaining
VF and the out-and-back assumption. Uniform-cable/zero-margin limitations remain;
no signal calculations change. See the
[layout design](development/features/transmitter-spectrum/design.md#ui-sa-07-plot-metadata-footer-actions-and-cable-context).

UI-CH-01 implements Channel Input → Channel Model → Channel Output in its own
Qt dialog. RxMER and DS Channel Estimate open existing input frames directly.
Input/output open a Spectrum/QAM chooser; no separate SA block exists. Input uses
retained TX samples/physical bins; output uses RX-input samples/raw received FFT
cells before equalization. Missing observations remain unavailable. Input QAM
retains one physical symbol with bin filters; output retains existing received
role/profile/bin/symbol selectors. Main execution/readiness rules remain unchanged.
See the [staging design](development/features/channel-workbench/design.md).

WAVE-CH-TILT-01 adds optional Additional Loss under Channel Model, default Off.
The shared Rust impairment planner composes signed manual slope or full additional
cable attenuation with H. The initial versioned Belden 1694A preset uses pinned
manufacturer attenuation, explicit additional length and ft/m, without extrapolation.
VF-only echo presets remain separate. Measurements and provenance stay unchanged.
The existing Y = H_effective (X + E) model preserves post-EQ RxMER; reference RX
uses effective H, while pilot RX estimates received pilots. Cable distance does
not introduce a receiver noise floor or automatically worsen BER. No physical
cable delay/convolution or calibrated RF power is implied. The versioned optional
WB `channel_model` section defaults to Off when absent. See the
[model, limits and evidence](development/features/channel-tilt/design.md) and
[user guide](user/impairments/additional-loss.md).

UI-RF-01 implements the Channel Simulator amplifier/attenuator and inline TP
layout. Click the right-pointing amplifier triangle or variable-resistor/diagonal-
arrow attenuator to edit a draft. Apply accepts; X/Close cancel. Defaults are0 dB
gain,0 dB attenuation and Tilt Off. TP circles before/after amplification open the
shared SA/QAM instrument chooser; output instruments follow Common Path Attenuator (CPA) attenuation.
UI-RF-02 expands this diagram with the available application client area, using
24 px dialog edge insets and32 px balanced inner drawing margins. Matching blocks
retain readable dimensions; remaining width is distributed evenly among the six
connector gaps. Matching RxMER/DS-estimate branches stay centered over/below the
model, with equal vertical clearances. Larger/maximized windows provide more
spacing rather than centering a fixed narrow canvas.
No dedicated SA block or branch exists. All three channel taps use one QAM window;
output selectors expose actual raw RX cells, while input taps use retained TX
physical bins. Post-amplifier data uses the exact core scalar gain at that boundary.

The Rust PowerConditioning model owns scalar gain/attenuation, optional TX DATA
reference in dBmV/6 MHz, alternative amplifier output target and optional independent
receiver noise density after attenuation. Calibration is opt-in; legacy normalized
runs remain relative. The reference maps unit-power DATA FFT cells through the
unitary204.8 MS/s waveform convention to rms mV², without a hidden factor of two.
Imported H remains a relative multiplier. RxMER remains post-EQ residual; an
explicit independent receiver floor is additional, never automatically enabled.
Noise/response playback preserves both settings and correct LLR variances. Gain,
cable loss and attenuation affect actual synthesized RX samples and decoding.

Time-domain channel and completed-run TX/RX SA routes calculate Channel Power by
integrating full-resolution linear PSD over a fixed occupied channel band. Actual
pilot energy, internal gaps and noise remain included. Total dBmV, band-average
6 MHz equivalent level and bandwidth are separate; zoom never changes integration.
Relative runs report normalized power. Calibrated channel output warns outside
the user's±12 dBmV/6 MHz band-average operating target without fabricating FEC
failure. See the [implementation and model assumptions](development/features/rf-power-budget/design.md#ui-rf-01-implemented-scalar-conditioning-and-channel-instruments).

RF-POWER-01 remains partial: detailed RF-port loading/capability, per-subband
limits, ADC overload/clipping, receiver AGC and wideband composite input are not
modeled. The proposed60 dBmV is not treated as a universal normative CMTS ceiling.

UI layouts and diagrams follow visual symmetry, centerline alignment and a shared
spacing scale. Adjacent visible block/icon edges have equal clearance; matching
branch blocks have equal dimensions and connector lengths. Center labels and the
complete group, preserve balanced margins and prefer straight connections. These
rules are maintained in the coding-style skill and apply to future UI work.

UI-ORG-01 groups QML under `shell`, `theme`, `components`, `about`, `inputs`,
`workbenches` and `instruments`; Main.qml remains the embedded bootstrap.
Instrument windows/charts are grouped by spectrum, QAM, response, slicer, FEC,
messages and stages. Input directories use the corresponding Rust owner names.
Qt-facing instrument providers now live under `apps/qt/src/downstream/instruments/`, with
cohesive transmitter/receiver and shared spectrum modules. Existing root Rust
paths are retained through re-exports or the existing QObject bridges. Pinned
CXX-Qt requires those bridge files to stay together for this QML module.
UI-ORG-02 moves all ten into `src/bridge/`, with independent input models and
restoration under `src/inputs/`, accepted state/persistence under `src/workbench/`,
run admission/worker under `src/simulation/`, and filesystem/desktop interop under
`src/platform/`. Saved-project validation calls the input models directly, without
a QObject dependency. Main remains bootstrap/module wiring; native interop headers
live beside their platform adapter. This changes ownership paths, not UI behavior
or the workbench JSON contract.
File moves preserve registered QML type names, imports, embedded resources and
visible behavior. See the [organization design](development/features/qt-source-organization/design.md).

UI-INSTR-01 now supplies one channel TP QAM window and provider routing for all
three channel boundaries. The SA is shared. Dedicated TX and paired receiver QAM
workbench tools retain their existing specialized wrappers. Core
numerical algorithms stay in their existing Rust modules. RF power extensions
remain in the [power-budget plan](development/features/rf-power-budget/design.md).

UI-DOC-02 adds About → Terminology linking the maintained
`docs/user/terminology.md` on the repository's GitHub master branch. The menu emits
an explicit URL and the desktop shell opens the system browser; this optional
online documentation does not affect offline simulation or bundled licenses.
The online page requires the documentation to be pushed before it is available.
UI-TX-06 labels Source / PRBS-TX and Source Bits · PRBS-TX to identify the owning
input block without implying that file-based sources are always PRBS.

UI-TX-05 identifies mixed TX QAM roles with green Data squares, red NCP circles
and a visible legend; filler and unavailable classifications remain separate.
The mapped TX probe retains a bounded source-role vector from actual PackedCell
variants, never from I/Q values. The Qt Rust adapter transports the first aligned
interleaved snapshot's roles through the existing SymbolInterleaver; unavailable
history remains unknown. Role-stratified reduction preserves rare controls within
the shared2048-point cap. These TX-only diagnostics never enter receiver inputs.
Theme colors and marker shapes apply to future mixed-role instruments. See the
[role-color design](development/features/transmitter-workbench/design.md#ui-tx-05-qam-symbol-role-colors-and-legend).

UI-TX-04 presents OCD/DPD messages through a shared folding TLV tree grid with
Field/Value/Type/Length/Offset columns, keyboard expansion and raw-byte inspection.
Rust interprets only the existing fixed descriptor subset; the bundled
`resources/registry/plc-descriptor-tlvs.json` supplies display metadata traced to
that implementation. QML owns visible-row projection, folding and selection,
never binary interpretation. Child fields retain absolute packet-byte ranges;
unknown/reserved values stay raw and marked unsupported. This is a bounded JSON
tree grid, not a native QAbstractItemModel TreeView. Reuse the component for
compatible structured inspectors. See the
[tree-grid design](development/features/transmitter-workbench/design.md#ui-tx-04-folding-descriptor-tree-grid).

UI-TX-03 opens a Transmitter workbench matching Receiver stage/test-point
navigation, with bounded source/LDPC/bit/cell pages, QAM and waveform inspection.
The shared SA is attached directly below TX Output, before channel impairments;
IFFT, prefix and window taps are selectable inside it. Without a completed run,
TX Output retains the existing transmit-only preview; other inspectors read main
Start results. Opening the workbench does not automatically run a preview.
Separate PLC/NCP/pilot paths feed frame assembly. The message inspector
reassembles observed PLC bytes through existing decoders and shows actual OCD,
Profile A DPD and NCP DPD headers, expandable TLVs and original packet bytes.
Completed TX PLC frames are distinguished from incomplete scheduled frames using
actual transmitted-sample totals; capture limits and incomplete packets remain
visible. Imported modulation-profile PNM bytes are never presented as MAC packets.
The adapter retains64 PLC frames, at most32 displayed packets, one snapshot per
bit/cell/bin boundary and32768 contiguous output samples. Per-stage phase filters
admit acquisition PLC while keeping other TX/RX snapshots observation-only.
The coding view exposes LDPC, not a separately retained BCH word; mixed mapped
Data/NCP cells are explicitly grouped. NCP/pilot physical-bin inspection is shared.
The redundant small MERLIN eyebrow is removed from the main header.
See the [design](development/features/transmitter-workbench/design.md).

**WB-RULE-04:** accepted OCD, DPD and PRBS-TX inputs jointly configure Transmitter.
When they are green and form a supported Rust transmitter request, Transmitter
is green without a separate acceptance dialog. Missing inputs are yellow; actual
unsupported/inconsistent accepted input or generation failure is red with a reason.
Applied input changes invalidate the old spectrum and cancel any stale preview.
Rejected drafts/Cancel preserve accepted state. Captured data profile IDs0..15
can drive independent previews/runs; their assignments become the fresh run's
bootstrap Profile A (wire ID0), preserving captured identity in provenance. Full-loop Start still requires all
blocks plus dispatch readiness; SA generation is independent of that gate.

SpectrumAnalyzerDialog and SpectrumPlot are shared presentation components, not
TX-specific analysis implementations. A Rust adapter supplies the selected tap,
sample identity, progress and bounded viewport. The first connected tap is
`tx.overlap_add.samples`, before channel impairments. Future channel/RX sample
taps reuse the same estimator and dialog while preserving their reference plane.
The analyzer accepts actual contiguous complex I/Q samples, never bit arrays or
already-transformed bins mislabeled as a time waveform.

The signal remains **complex baseband**: no RF upconversion occurs. Default axes
show frequency offset from DC (−102.4 to +102.375 MHz for the 8192-point case).
Optional capture-frequency mapping adds the captured physical-bin origin to
axis labels only; samples and PSD remain identical. Power is normalized PSD in
dB re one sample unit squared/Hz, with no dBm/dBmV calibration assumed.

The Rust transmit-only preview reuses accepted source configuration, captured
carrier layout/loading and existing BCH/LDPC/NCP/PLC/pilot/IFFT/CP/window/overlap
APIs. Idle priming fills interleaver history before consuming source bits. The
bounded estimator averages 32 periodic-Hann FFT windows with 50% overlap in
linear power, retaining full PSD/samples in Rust and returning at most 2048
min/max display buckets. Zero power stays explicit; a plotting floor does not
change retained density. Hover, keyboard selection, zoom and full-span rendering
are presentation operations. The SA lower panel shows frozen symbol timing, actual transmit-window
coefficients and a nominal cable echo budget. Sample bookkeeping and selection
text remain omitted from the panel. The **Run simulation** button, when enabled
for the transmit-only preview fallback, reruns that preview and its FFT;
it does not dispatch the full channel/receiver loop. Diagnostics use its tooltip.
At most one cancellable worker runs; stale results
cannot replace results for newer accepted input.

See the [SA design](development/features/transmitter-spectrum/design.md) and
[user guide](user/spectrum-analyzer.md). Main Start owns the full loop and RX
instruments; this separate TX preview does not establish RF compliance or file recovery.

### PRBS-TX source configuration

PRBS-TX now has its own workbench editor. Its block name is retained, but the dialog
title is **Transmit source (PRBS-TX)** because the existing Rust source API also
accepts files. Use a separate Parameter/Value tree dialog with field descriptions,
mode-dependent controls and Apply/Cancel, consistent with OCD and DPD.

| User option | Configuration and validation |
| --- | --- |
| Source mode | Continuous PRBS15 (initial draft default), or File (text/binary). The user must Apply before the block becomes ready. |
| PRBS15 seed | Decimal integer 1–32767; initial value 32767 (`0x7fff`), matching the runner. Show the fixed polynomial and period as read-only descriptions. |
| File | Open through the OS-native picker; retain exact original bytes in Rust. No text conversion or extension-based rejection; text and binary use the same source path. |
| File summary | Read-only filename, original byte/bit count and original-byte SHA-256, supplied by Rust. Limit original bytes to 16 MiB. |
| Append PRBS15 | File mode only, off initially. Disabled means send the original file once, then idle/filler. |
| Total meaningful bits | Enabled only with append; includes original file plus fill. Require original bits ≤ target ≤ 134217728. Do not auto-size from duration/profile or silently add fill. |
| Fill seed | Enabled only with append; independent seed 1–32767, initially 32767. Fill starts after the original file and continues without codeword reseeding. |
| Fill summary | Rust-derived original bits, target bits and additional PRBS bits. Keep final-codeword padding separate. |

Allow empty files as the core does: no-fill sends no payload; a positive target
produces finite fill. Equal target/original length appends nothing; partial-byte
fill is supported. Duration belongs to run configuration, not a source bit-count
estimate. Finishing a run does not guarantee all file bits were generated/recovered.
Other PRBS polynomials, repeat-file, editable payload text and automatic targets
are outside this first editor; do not expose unimplemented choices.

Rust owns bounded file reads, immutable bytes, provenance, validation and the
accepted source snapshot. Reuse `Prbs15::new`, `FilePayload::new`, `PrbsFill` and
`PayloadSourceConfig`; do not duplicate generators or fill math in QML. Loading
and editing stage a draft; Apply validates and commits, Cancel preserves the
accepted source. Rejected drafts report locally without changing accepted readiness.
PRBS-TX is yellow until a valid source is explicitly accepted, then green; an
accepted source that becomes invalid is red. Clearing a file requires replacing
it with a valid source before Apply. Independent PRBS-RX truth uses the accepted
source/seed, with its own state; source acceptance alone does not complete PRBS-RX
or enable Start. Edits affect the next frozen job, never an active stream.

Accepted source settings feed the frozen request and explicit WB persistence. The
optional `source-input` feature exposes existing source validation without FEC or
runner dependencies. `FilePayload::with_fill` shares immutable bytes while
revalidating a policy, avoiding payload copies during edits. See the
[source configuration plan](development/features/visual-workspace/design.md#ui-02-prbs-tx-source-editor)
and [source UI guide](user/source-input.md).

### Downstream profile input dialog

The DPD chart and its profile overlays reuse the RAVEN presentation under [UI-DPD-VIEW-01](requirements.md#ds-ui-dpd-view-01) and [UI-DPD-VIEW-02](requirements.md#ds-ui-dpd-view-02).

File and folder selection must use the operating system's native picker, without
a Qt-rendered fallback or custom file explorer. Qt platform integration may invoke
the OS picker. PRBS-TX and DPD now use a shared GTK native chooser on Ubuntu,
in an isolated presentation-only process of the same executable, before Qt
initialization. It exchanges only a URI/cancellation/error and prevents GTK and
Qt from consuming each other's UI events. An explicit error is returned if
GTK/display initialization is unavailable. No
Qt file browser is instantiated; application-owned editors remain Qt dialogs.

The Downstream Profile Descriptor (DPD) input block opens its own Qt tree dialog
with Open File, Load demo, detected representation, File/Channel information,
Profiles with numbered Range rows, profile selection and staged removal.
These are downstream OFDM modulation-profile PNM captures or supported decoded
JSON, not raw DPD MAC messages. Supported captures are type 10, format 1.0 with
range schemes; skip/unsupported encodings reject explicitly. Tree queries retain
compact schemes in Rust and show at most 256 scheme rows for the selected profile.

`input_format` is a separate safe Rust content detector. Extensions are picker
hints; JSON text (including optional UTF-8 BOM), recognized binary PNM, unsupported
text/binary and empty content are distinguished before decoding. Files are bounded
to 16 MiB. The Qt Rust adapter retains original bytes/hashes and draft/accepted
input; QML presents bounded rows. Binary conversion uses the repository-owned
pnm 0.8.8 source under `third-party/raven/pnm`, pinned to source revision
efb533c429d653f8aaca830b3f5c392eedba0224 with its original test/license closure.
Setup, builds and runtime need no other project repository, source-access token
or Git source cache. Preserve imported hashes and packaged dependency notices.

The core's `scenario::pnm_json::import_profiles` shares validation with the CLI's
three-capture importer. The optional `pnm-input` feature enables it without FEC or
simulation in Qt. Apply checks spacing and carrier span against accepted OCD
settings before committing a selection; Cancel and rejected loads preserve input.
WB persistence and simulation-job integration are implemented; bandwidth/spacing
editing and skip-scheme import remain outside this editor. See the [profile input guide](user/measurement-inputs/modulation-profile.md)
and [development setup](development/setup.md).

<a id="reuse-of-the-pnm-viewer-qt-framework"></a>
### Reuse of the RAVEN Qt framework

Normal local Qt `build`/`run` helpers use optimized release binaries, as do
packaging and Python wheels. Explicit `build-debug`/`run-debug` preserve fast
unoptimized development iteration. Diagnostic logging remains opt-in and
independent of compiler profile; normal logging retains warnings/errors.
The `check` helper keeps its development-profile validation workflow. See the
[desktop build guide](development/qt.md).

UI-WB-OPEN-01 gives main File → Open / Ctrl+O a distinct OS-native chooser mode
with an active `*.merlin.json` filter. The examples-root resolver and directory
navigation remain; individual measurement/source input pickers are unaffected.
Filename filtering is only presentation: Rust still validates complete WB
contents before adoption and preserves the current session on Cancel/error.
See the [workbench-file design](development/features/qt-closed-loop/design.md#ui-wb-open-01-main-open-file-filter).

UI-WB-OPEN-02 runs the main native chooser, bounded read, decoding, embedded
original validation and editor/run preparation in one background worker. Qt
polls a bounded completion channel and shows the current phase, an animated
activity bar, Time since Open and Cancel without waiting. The timer includes
file selection; the activity bar does not claim measured completion or time
remaining (UI-WB-OPEN-03). Success publishes the complete accepted snapshot and
transfers already prepared editor/request models on the GUI thread; it does not repeat capture
imports or start a run. Errors and cooperative cancellation preserve the current
session and Save destination; one worker stays tracked until completion.
Update recovery uses the same loader. See the
[responsive Open design](development/features/responsive-workbench-open/design.md).

UI-RXMER-SELECT-01 retains all imported originals while optional SHA-256
identities select Single Shot, Average or ordered Replay inputs. Missing
selection retains legacy all-capture behavior; empty, unknown and duplicate
explicit selections are rejected. Rust applies selection consistently to
published inputs, effective preview and accepted run requests. The bounded
selection query uses accepted CWB duration per profile and core OCD timing to
report replay capacity `1 + floor((complete_symbols - 1) / interval_symbols)`.
The measurement option/viewport IPC limit is 24 KiB for up to 256 identities;
scalar OCD/power/run documents retain 4096-byte limits. Selected identities
persist in the measurement options in WB JSON, with original bytes unchanged.
See the [selection design](development/features/rxmer-selection/design.md).

UI-RXMER-ANIM-01 adapts RAVEN's capture-preview transport with preserved
GPL attribution. QML owns Play/Pause/step/slider and 1/2/4/8 display frames/s;
Rust resolves the selected originals and returns at most 1024 chart buckets
for one frame, with source index/time and selected position/count. Each tick
avoids capture decoding and full playback-plan preparation. This original-frame
preview preserves the frequency viewport and never applies configuration or
starts a simulation. Its wall-clock speed is separate from synthetic OFDM
playback timing. Editing, closing or reaching the last frame pauses animation.

UI-DPD-VIEW-02 replaces the initial single-trace profile plot with the PNM
Viewer modulation layout: independent multi-profile overlays, dB/bit-loading
selection, carrier filters, channel/MAC chips, gross Profile BW and role lanes.
Rust owns checked coordinates, shared ideal Shannon math, data-only gross-rate
arithmetic and bounded extrema; QML owns transient filters and rendering.
Missing/filtered carriers break trace joins. Special roles retain separate lanes.
Viewing is independent of Apply/readiness and WB persistence; originals retain
filenames and provenance while the editor hides filenames. Each popup keeps
X/Close and the plot supports mouse navigation and Full Span. See the
[design](development/features/pnm-measurement-inputs/profile-view.md) and
[user guide](user/measurement-inputs/modulation-profile.md).

Reuse suitable Qt shell, theme, dialog, navigation, Rust/Qt adapter and build
patterns from pinned RAVEN upstream revisions, retaining the GitHub source
reference, imported file identities and licensing. All modifications stay in MERLIN. Select and
adapt components to this simulator rather than copying the viewer's product
workflows. MERLIN remains standalone, with no runtime dependency on the viewer
checkout, build cache or toolchain. Historical upstream repository names in
immutable provenance and original copyright notices remain intact.
All simulation, DSP, modulation and FEC remain in MERLIN's Rust engine.

The user accepted GPL reuse: the Qt application incorporating viewer desktop/UI
code uses GPL-3.0-only, preserving source copyrights, licenses and applicable
NOTICE content. Independent signal-processing libraries remain Apache-2.0. Check the
actual license of each selected file and retain third-party terms. Record source
paths, revision and adaptations in the UI task design when copying occurs.
The shell now adapts the viewer bootstrap, palette and icon wrapper; exact source
hashes and adaptations are recorded in the UI design. The coding-style and
public-API skills carry these reuse and ownership rules into implementation.

### UI iteration and VM handoff

The VM is the rendering and interactive review target. Preserve compiled Qt and
Rust dependency artifacts between iterations and leave the current Qt executable
ready to run. The Qt package build script selects the pinned Rust toolchain’s LLD
for the default x86_64 GNU/Linux link and respects explicit linker flags. See the
[desktop build requirement](requirements.md#ds-ui-build-release-01).
Rebuild changed modules and relink as needed; do not routinely clean
build outputs. UI-only work uses Qt-focused checks, with non-Qt compilation/tests
only when affected shared code or integration makes them necessary. Required
release/push gates remain intact.

The proposed [build/test cache](development/features/build-cache/design.md)
adds SHA-256 task fingerprints and affected-test selection above Cargo. It is
planning-only; see BUILD-01 through BUILD-04 in the main checklist.

Every workbench UI or graphic change includes a corresponding user-guide update.
Use dark-theme screenshots and graphics in those guides, capturing implemented
UI changes on the VM and clearly labeling planned mockups.

### Workbench run controls

Persistent **Start (▶), Stop (■), and Pause/Resume (⏸/▶)** icons sit in the
lower-right corner, with accessible names, tooltips and state-dependent availability.
Start validates and freezes settings before beginning a bounded Rust job. Stop
requests cooperative cancellation and retains completed results with explicit
partial status. Pause must suspend advancement while retaining source, RNG,
interleaver, receiver and observation state; Resume continues the same run.
Opening or editing a dialog must not change active simulation state. Settings
changes apply to the next run.

Pause is a new Rust lifecycle requirement, not an existing `run_channel` feature.
Before implementing it, define safe pause boundaries, whether paused time counts
toward the host-runtime budget, Stop/close behavior while paused, and worker cleanup.
Do not implement Pause by restarting a run or merely freezing the display.
Jobs run away from the UI thread. Rust owns all DSP, modulation, FEC, validation,
numerical calculations and bounded results; Qt owns presentation and transient
interaction. Existing Rust APIs and test points remain the source of truth.

The [UI checklist](development/ui-checklist.md) tracks the detailed work beneath
UI-01 through UI-04 in the [main checklist](development/checklist.md).
The [task design](development/features/visual-workspace/design.md) and
[earlier workspace plan](development/features/visual-workspace/plan.md) record
interaction, ownership and validation. UI-01 remains partially implemented; this shell does not complete the milestone.

### Updated workspace diagram guide

The root README owns the compact product overview and side-by-side downstream
and upstream workspace previews. The [getting-started guide](user/getting-started.md)
owns runnable CLI commands and paired Rust/Python namespace examples. Under [DOC-BRAND-06](requirements.md#doc-brand-06), current captions
identify the workspace state and sample project. Earlier previews documented
the separate Qt integration branch. Check the installation guide for release
support. See [DOC-BRAND-06](development/features/readme-workbench-diagram/design.md#doc-brand-06-compact-workspaces-and-quick-start).

The updated user sketch adds a separate **OFDM transmission settings** panel.
Use this as the workspace navigation guide, not a final screen layout. Each
processing block and analyzer opens its own focused panel; the settings panel
configures the transmitter and the matching receiver bootstrap for the next run.

```mermaid
flowchart LR
    SOURCE["Source: PRBS15 / text or binary file"] --> TX["Transmitter"]
    SETTINGS["OFDM transmission settings<br/>Cyclic prefix · roll-off/windowing<br/>Time-interleaver depth · pilot configuration/scaling"] --> TX
    PROFILE["Modulation-profile PNM input"] --> TX
    TX --> CH["Channel simulator"] --> RX["Receiver"]
    MER["RxMER PNM input(s)"] --> CH
    CE["DS channel-estimation PNM input"] -->|"Channel response H"| CH
    CE -. "Supplied-H mode: reference correction" .-> RX
    SETTINGS -. "Matching RX bootstrap settings" .-> RX
    RX --> LDPC["LDPC statistics"]
    RX --> BER["BER / recovered-data comparison"]
    SOURCE -. "Independent expected-data reference" .-> BER
    RX --> POST["QAM analyzer: post-CH-EST-RX correction"]
    RX --> PRE["QAM analyzer: pre-CH-EST-RX correction"]
    RX --> PILOTS["QAM analyzer: continuous / scattered pilots"]
    RX --> PLC["QAM analyzer: PLC data / preamble"]
```

The settings panel explains the purpose and trade-offs of each control:

| Setting | Purpose and ownership |
| --- | --- |
| Cyclic prefix | Protection against channel delay spread, with a capacity cost; applied by WAVE-TX and removed by matching WAVE-RX. |
| Roll-off/windowing | Symbol-edge shaping and spectral behavior; matched waveform geometry owns taper and overlap processing. |
| Time-interleaver depth | Spreads coded cells across symbols, affecting burst robustness, latency and startup/drain state. |
| Pilot configuration/scaling | Applicable continuous/scattered pilot references and boost; TX generation and CH-EST-RX must use consistent PHY settings. |

Use supported PHY choices and existing Rust validation; do not expose arbitrary
pilot patterns or a second Qt implementation of the settings math. Settings are
fixed during a run. A change is validated before starting a new run, preserving
active source, interleaver and receiver state. The settings panel links to the
[transmission guide](user/transmission.md), [waveform components](user/waveform/README.md)
and [pilot design](user/pilot-signals.md).

Receiver analyzer arrows represent read-only test points, including the raw FFT
before correction and matched points after correction. Supplied H and independently
pilot-estimated H-hat remain separate receiver modes. The source comparison path
is verification, not receiver feedback or PRBS reseeding. PNM labels describe input
roles; current files enter through decoded JSON or validated typed scenarios.

The Rust API and CLI implement **PRBS15 or user-supplied text/binary file bytes**.
The planned Qt Source block will open editable settings and an OS file picker.
The source preserves exact bytes, MSB-first file bit order, original length and
independent recovered-data comparison; text needs no encoding conversion.

Before a run, Rust validates the16MiB input bound and optional explicit total-bit
target/PRBS seed. Appending PRBS15 is opt-in and finite; never silently append,
repeat or truncate input. The future source panel shows original size, target
and remaining fill count from the same Rust contract. A minimum/alignment or
automatic target based on coding/profile/duration remains **TODO for later
definition**; fixed-size FEC blocks do not require fixed-size user files.

Keep original-file bits, appended PRBS15 bits and final-codeword padding distinct.
Recovered-file output contains only the original bytes; compare file and PRBS15
segments separately, excluding coding padding from BER. Without optional fill,
send once and then use idle/filler. Duration completion does not imply full file
completion: explicit generated/compared flags and recovered-prefix metadata
retain partial results. Source/CLI integration now precedes the planned Qt
control; continuous PRBS behavior is unchanged. SRC-04..06 track this extension.
See the [file source design](user/simulation/file-source/README.md) and
[implementation record](development/features/file-payload-source/implementation.md).

The file panel associates inputs with their processing stages. Measurement files
continue through the current decoded-PNM JSON importer; listing multiple RxMER
files does not itself activate playback; explicit validated epoch schedules
control temporal transitions. Supplied CE provides H to the
channel and1/H to reference RX correction. The expected-data connection to BER is
a verification path, not receiver feedback into the source.

## PNM measurement input direction

Revision: 2026-12-20. [INPUT-02](requirements.md#ds-input-02) establishes
1.0.0 as the first supported RAVEN JSON producer. Version declarations pass
through the Rust decoder contract on import and when restoring embedded
downstream captures. Old declarations require a new export from the source binary.

Use the current `pnm-decode` JSON output from RAVEN as the starting
external measurement format for RxMER, downstream channel estimates and applied
modulation profiles. A future Rust import adapter will translate those decoded
documents into this repository's typed scenario inputs. Rust applications may
also supply the same validated scenario types directly through the public API.
Binary PNM decoding remains outside the simulation engine; the engine does not
launch `pnm-decode` or depend on the viewer application.

The `import-pnm` CLI and shared `scenario::pnm_json` API implement this direction
for the current range-scheme decoder output. The waveform command accepts the
converted scenario with explicit source/profile/epoch selection. Raw decoder
documents are inputs to import-pnm, not direct channel requests. Ideal/reference
runs require no PNM captures. Explicit temporal epochs and frozen mixed ProfileA
loading now use this same importer/engine; dynamic profile activation remains NCP-03.

Start the importer against representative current decoder output. Formal schema
versioning, a supported-toolkit-version table and compatibility enforcement are
deferred under INPUT-02 in the [checklist](development/checklist.md). Existing
scenario validation for grids, missing readings, timestamps and provenance
continues to apply.

The [PNM input guide](user/measurement-inputs/README.md) links current decoder
fixtures and Rust-generated RxMER alternatives. The sanitized originals are kept
locally under ignored development storage. The three demo captures share a spatial
grid but have different timestamps; they are not contemporaneous observations.
The importer and current fixed-profile waveform integration now consume these
fixtures; their different timestamps still require explicit tolerance.

The [LTE ingress approximation](user/measurement-inputs/lte-ingress.md) is a shared
Rust frequency-domain residual-power helper under `signal_processing::noise`.
Fixture preparation checks exact spatial alignment and emits a synthetic RxMER
document plus settings/alignment sidecar. It does not synthesize an LTE waveform.
The implemented measurement-driven mode starts noiseless and uses RxMER as its total
residual-error budget; no extra thermal/system floor is enabled. Derived LTE MER
already includes baseline plus added interference and must be applied once, not
combined with a second baseline or LTE injection in the waveform model.

See the [impairment component guides](user/impairments/README.md). Sample AWGN owns
an independent contiguous seeded stream. The measured channel synthesizes Gaussian
bin residuals plus supplied H through its own IFFT/CP/window/overlap stream. It is
a synchronized symbol-diagonal model, not arbitrary continuous-time convolution.
The receiver uses explicit known H; blind estimation remains open. Variances follow
the same inverse cell interleaver as received I/Q before per-cell LLR calculation.
Existing channel input/output and RX FFT/equalized probes expose the actual stages.
The protected LTE sweep starts narrow and rejects overlap with the PLC6MHz neighborhood.
The same Rust fixture generator offers a separate700–727MHz data-only RxMER
stress cap to observe actual post-FEC errors. It preserves pilots, PLC, nulls and
source identity; it is not modeled as a single LTE carrier. See the
[experiment commands and results](user/impairments/experiments.md).
An offline Rust fixture exporter preserves the original RxMER PNM header and
encodes exactly representable scenario readings for external viewing. It does
not change the decoded-JSON production input contract.

## Paired pre/post equalization constellation

**CONST-01..05** add bounded paired observations using the supplied-response
path before independent pilot estimation. Standard DS channel-estimation PNM
supplies H; the channel applies H and RX applies1/H. No correction-coefficient
input mode is inferred or added.

`simulation/channel/constellation/` separates selection, typed results and bounded
collection. The collector pairs `ReceivedSymbol.bins` and `equalized` at the same
physical bin/time, then carries diagnostic coordinates through an independent
instance of the existing receive interleaver. Actual received NCP payload ranks
select eligible points and the existing source window excludes acquisition,
filler and outside-observation cells. Failed payload codewords remain eligible.
No transmitter truth is passed into classification, equalization or decoding.

The default target is8192 total QAM pairs for a supported profile/carrier interval.
A bounded NI*M reorder map delays emission until receive-time order is known;
neither inverse history nor result storage grows with run duration. Collection
stops at its requested cap, with explicit partial/unavailable status when too few
points exist. Confirmed pairs survive cancellation and terminal stage/probe
failure. FEC results and RNG streams remain independent of capture settings.

`ChannelRun` exposes borrowed and owned partial capture access. `run_channel`
returns the same typed result through optional `constellation` JSON, reusing the
existing channel command and16MiB output policy. Default requests omit the new
result/settings field when collection is disabled. Existing raw/equalized generic
probe stages remain separate and available. No new noise/QAM/equalizer math or
Qt UI is introduced. See the [accepted plan](development/features/paired-constellation/plan.md),
[implementation](development/features/paired-constellation/implementation.md) and
[user guide](user/impairments/paired-constellation.md). MODEL-05 now adds the supported pilot-estimated receiver below; bounded
bootstrap acquisition is implemented by WAVE-RX-05. Arbitrary blind RF acquisition
is outside the minimum model.

## Receiver Channel Estimation (CH-EST-RX) and pilot/PLC analyzers

**MCE (CH-EST-RX-07..12)** extends this foundation with received-only reliability,
a static continuous sample-filter channel, integer-delay echoes and explicit
bounded reconstruction of CM response coefficients. The receiver derives correction and reliability from received
samples and declared bootstrap inputs, without applied H, configured tap delays or
exact simulator noise powers. Channel truth remains a separate diagnostic input.
Existing diagonal/calibrated modes remain explicit reference baselines.
MERLIN Channel Estimation (MCE) is disabled by default and configured in
Receiver Configuration through one three-choice Receiver mode dropdown:
Supplied CM channel estimate, Pilot-based channel estimation, and Pilot-based
channel and noise estimation (MCE). Both estimated modes use the existing pilot
channel estimator; MCE adds received-only noise reliability. The UI exposes MCE
averaging only for MCE, with contextual explanations and tooltips. See the
[mode comparison](user/receiver-estimation/modes.md). Its setting is independent of channel impairments;
accepted changes apply to the next run.
In the default reference workflow, supplied H impairs the channel in both
MCE states: Off uses reference 1/H correction; On uses independently estimated
1/H-hat. MCE changes receiver correction, not the applied response or seeded noise.
Existing saved receiver-mode choices remain compatible. `merlin_estimated` uses
receiver-generated pilots and temporal continuous-pilot differences, never exact
channel/noise inputs. A small MCE chip indicates enablement without moving the
centered Receiver heading. When MCE is enabled, the diagram hides the direct
supplied-H branch to Receiver, retaining the channel impairment and signal paths.
The response Display selector names MCE or legacy pilot estimates from retained
result metadata rather than relabeling old results with next-run settings.
Training/Tracking describes 128-symbol history readiness,
not certified accuracy. Apply is blocked during a run; draft Cancel/X preserves
accepted settings. Rust settings/results are shared by CLI and Qt; the optional Python adapter consumes the same Basic Rust API.

`signal_processing/channel/filter` owns static sparse delay lines or dense 8K FFT
overlap-add (4096 input samples per chunk, at most2049 coefficients/2048 delay samples).
CM reconstruction explicitly uses unity extension of excluded bins, causal shift,
truncation and active-bin fit limits; original captures remain unchanged. Channel
memory tail accounting is separate from TX overlap and interleaver drain. Response
epoch transitions reject for continuous filters; fractional delays remain deferred.
The response instrument compares realized H with received H-hat only after reception.
See the [design and validation record](development/features/independent-channel-estimation/design.md),
[MCE guide](user/receiver-estimation/mce.md) and [filter guide](user/impairments/waveform-filter.md).

Channel Estimation (CH-EST) names the processing function; the RX or TX suffix
identifies its direction. Receiver Channel Estimation (CH-EST-RX) estimates H
from received pilots; CH-EST-TX is reserved for transmitter-side work.

**CH-EST-RX-01..06 are implemented for the documented bootstrap scope.**
`signal_processing/receiver/channel_estimation/` owns receiver-generated pilot
references, per-pilot LS estimates, bounded128-symbol history, delay-aware complex
interpolation and bounded cyclic-prefix timing search. It accepts received samples
and independent references, never the simulated H. `receiver_mode=pilot_estimated`
uses1/H-hat; omission preserves the supplied-H baseline.

The CLI keeps known sample timing/PLC phase. A separate public acquisition operation
composes an observed CP boundary with pilot reception while retaining known
numerology and PLC phase. The newer WAVE-RX-05 search selects bootstrap numerology and total CFO;
absolute PLC-frame acquisition and arbitrary RF discovery remain separate.
Neither API claims a production CM receiver.

The first bounded raw PLC frame is corrected using the completed pilot pattern
before FEC/admission. Independent source/receiver owners continue beyond startup.
Raw noise calibration is converted through the actual applied inverse; it does
not add noise or claim a complete posterior model of estimator uncertainty.
History aging, edge/gap interpolation, near-zero rejection and prior pilot
predictions are explicit. A ready flag is not a guarantee of estimate accuracy.

`simulation/channel/protected_constellation/` owns opt-in separate continuous
pilot, scattered pilot, PLC16-QAM and BPSK-preamble pairs, including acquisition
and failed-frame observations. Targets/windows and combined retention are bounded;
current-fit pilots are labeled separately from pre-update predictions. Public
Rust access and the CLI expose identical simulation results. Existing payload
capture reports each selected cell's actual modulation order and correction mode.
`rx.channel_estimation.response` adds a dimensionless-gain test point; the final
job carries the latest bounded receiver estimate, not unlimited FFT history.

See the [subsystem user guides](user/receiver-estimation/README.md) and
[implementation/validation record](development/features/pilot-channel-estimation/implementation.md).

### Channel-input readiness (WB-RULE-05 / UI-CHANNEL-01)

Channel Simulator requires valid RxMER configuration and valid channel-response
configuration, plus supported channel settings. The response defaults to an
explicit **Flat / unity** configuration: linear H=1+0i per carrier on the accepted
DPD/OCD grid, equivalent to 0 dB gain and 0° phase. Linear H=0+0i is not a flat
channel; it suppresses the signal. This synthetic default is not a measured PNM
estimate or receiver H-hat. Unity counts as configured once the grid is valid;
a response capture is optional in this mode. Imported responses must pass the
existing exact compatibility and active-gain checks. RxMER needs accepted
compatible inputs and a valid combination/schedule before Channel Simulator is
green. Dependency changes revalidate and invalidate old results. This rule is
implemented for configuration and reused for frozen closed-loop requests. See
[the design](development/features/rxmer-workbench/design.md#ui-channel-01-response-configuration-and-channel-readiness).

### Shared Channel Estimate/RxMER viewer

Separate Channel Estimate and RxMER dialogs compose one shared tree/chart viewer
and one focused Rust input adapter. The exact pinned PNM decoder parses binary
captures; standalone MERLIN JSON import APIs preserve the existing format contracts.
Original bytes, hashes, epochs and complete arrays remain in Rust. Local OS-native
selection supports one response file or multiple RxMER files, with no Qt browser
fallback. Inputs are staged and Apply validates before replacing accepted state.

RxMER modes are single, equal-capture-weight average of linear error power,
explicit symbol-scheduled hold, and interpolation of residual power. The effective
preview uses immutable core MeasurementPlayback queries; original capture epochs
are never rewritten and frequency grids are never interpolated. Preview symbol,
explicit ordering and a configurable capture-time tolerance are visible controls.
Response charts show gain, wrapped phase, real or imaginary H; synthetic unity is
explicitly labeled. Bounded min/max charts preserve missing-data breaks.

UI-RXMER-01/02 and the editor/scheduling-preview part of UI-RXMER-03 are implemented.
The production runner now consumes this power playback on one continuous RNG/
waveform stream. Whole schedules must fit the observation window. Acquisition
uses the initial powers and completion/drain retain the terminal modeled state.
These channel controls do not change the TX-only SA; the RX SA includes them. See the
[design](development/features/rxmer-workbench/design.md),
[validation](development/features/rxmer-workbench/validation.md) and
[user guide](user/channel-measurements.md).

### Receiver QAM view with RxMER

The shared SA remains tap-specific: TX output precedes impairments and is
unchanged by RxMER; channel/RX input spectra may show added residual power even
when the occupied signal shape changes little. The primary QAM analyzer samples
RX after equalization and before decisions, paired with raw RX FFT samples using
the existing bounded Rust constellation collector. Display must preserve matching
carrier/time, correction mode and modulation; pilots/PLC/mixed QAM orders are not
silently pooled. Symbol-window selection will show RxMER playback changes over
time. The bounded retained UI queries now implement these connections. See
[UI-QAM-01](development/features/rxmer-workbench/design.md#ui-qam-01-receiver-constellation-and-shared-sa-reference-planes).

### Receiver Workbench

Clicking Receiver opens a dedicated workbench with processing stages,
selectable test points and shared diagnostic instruments. The QAM analyzer has
independent **Signal: Data Profile / NCP / PLC / Continuous Pilots / Scattered
Pilots** and **View: Raw / Equalized / Paired** selectors. Available received
profiles and compatible modulation groups can be selected with inclusive
physical-bin and receive-symbol bounds over the retained capture. Empty ranges
clear the plot; unretained history is not synthesized.
PLC data and preamble remain separate. Optional hard slicing is a diagnostic
branch; soft demapping consumes received I/Q before hard decisions. Control and
payload decode paths are distinct; PRBS comparison belongs to payload recovery.

The shared SA has an independent **Test Point** selector, initially RX Input
(`channel.output`), then eligible framed/useful time-sample taps. An FFT-bin power
view is explicitly frequency-domain with appropriate normalization, not another
FFT of bins or an automatically calibrated PSD. QAM signal selection does not
silently filter the SA's full-channel sample tap. Channel-response H/echo remains
a separate simulation view. Instrument selection is independent of simulation state. Charts query
immutable bounded Rust results from one complete or partial closed-loop run.

The navigation and selectors are implemented in separate receiver/QAM dialogs.
Stage/instrument chips use shared rounded styling, equal widths within each row
and aligned test-point/annotation slots; pin accents are decorative, not status.
The Rust presentation adapter maps taps to registered IDs and reports unavailable
observations. Receiver SA generation stays disabled locally: main Start runs
the full loop and the instrument queries retained results; no TX fallback is used.
Existing Rust payload/PLC collectors have explicit support limits. Matched NCP classification now uses CRC-accepted received consumed-cell counts
and the shared inverse coordinate transport. Payload/NCP/PLC/pilot QAM, RX time
spectra and FFT-bin power consume real retained observations. Receiver becomes green after full-request
validation; PRBS-RX requires explicit independent comparison acceptance. Unsupported
views show a reason; no generated clouds, mislabeled TX data or TX-truth profile
assignment. See [receiver workbench design](development/features/receiver-workbench/design.md)
and [user guide](user/receiver-workbench.md).

### Qt closed-loop execution and workbench files

The main diagram places RxMER to the left of DS Channel Estimate. Both feed the
channel; a dashed DS Channel Estimate → Receiver arrow labels supplied-H reference
correction. The channel consumes H, while reference RX uses 1/H. Pilot-estimated
H-hat remains independent and does not consume the supplied-response arrow.

UI-RUN-01 freezes accepted source, DPD loading, timing, original measurements,
playback and receiver options in Rust. The worker reuses ChannelRunSettings and
the channel job API; QML performs no DSP or FEC. Default UI observation is 3 ms,
limited to 1–1000 ms, 1–100 decoder iterations and a finite active host budget.
These are application limits, not DOCSIS defaults. Supplied-H and pilot-estimated
correction use the existing known-boundary bootstrap; no RF acquisition is claimed.

Pause waits between completed OFDM steps, retaining source, RNG, overlap,
interleaver and receiver state; paused time is excluded from the host budget. Stop
also works while paused. Complete/cancelled/runtime-exceeded/failed results preserve
actual completed comparisons. Changing accepted simulation settings invalidates old
results and requests cancellation; busy Open/Save are disabled. Worker shutdown
requests cancellation without blocking the UI thread.

Observation-only phase filtering prevents acquisition from exhausting the sample
retention budget. Retain finite contiguous RX input/framed snapshots, one useful
symbol and one raw FFT; never concatenate useful samples across prefix gaps.
Payload/PLC charts use existing matched collectors and shared raw/corrected axes.
NCP I/Q collection and available profile/modulation/bin/receive-symbol selectors
are implemented over bounded retained windows. Payload captures retain at most
65,536 pairs, NCP 8,192 pairs and each protected stream 8,192 pairs; at most 2,048
selected pairs are rendered. Per-stage probe event caps reserve the global budget
for four H-hat snapshots and one actual payload LDPC-input window.

UI-CH-EST-RX-01 separates supplied H from actual receiver H-hat and shows gain,
phase, real/imaginary response and a masked band-limited impulse diagnostic.
UI-SLICER-01 uses the existing Rust slicer on selected cells and exposes actual
post-descrambling NCP/payload LLRs plus coding-order LDPC input. Protected streams
show physical decisions without inventing a per-cell LLR boundary. UI-FEC-01 adds
a prominent FEC Statistics shortcut and actual branch counters, iteration
distribution and bounded completed-word records. See the
[receiver instrument design](development/features/receiver-instruments/design.md).
FEC/PRBS-RX show actual job totals, and FFT-bin power has separate units from PSD.

See [design](development/features/qt-closed-loop/design.md),
[validation](development/features/qt-closed-loop/validation.md) and
[user guide](user/closed-loop-workbench.md).

## Temporal measurements and applied profiles

`simulation/channel/timeline.rs` owns explicit piecewise measurement epochs.
Import resolves strictly increasing original timestamps to physical observation
symbol boundaries with ceiling division; direct Rust requests can specify an
explicit symbol schedule. All frames retain identity/grid/time/provenance and
pass coverage checks before work. The channel replaces response/residual plans
without resetting source, noise, interleaver or overlap state. Supplied-H RX updates
its reference; estimated RX continues to observe pilots without receiving H.
No layout or profile-activation change is allowed mid-run.

`transmission/layout/bit_loading.rs` implements the normative Ci=P^-1(Bi) frequency
mapping. `modulation/interleaving/mixed.rs` owns non-shortened24-column mixed bit
processing; the packer groups coded bits using per-source-rank loading and explicit
last-cell padding. Actual PLC DPDs deliver the frozen applied ProfileA to RX.
The receiver demaps variable-width soft cells and removes only final-cell padding
before actual LDPC/BCH recovery. All ten uniform data orders and mixed0,4,6..14-bit
profiles are supported. Shortened words use the separate explicit API/reference
path described above. This fixed-duration path rejects dynamic activation; the opt-in NCP-03 stream
path is separate. Uniform modes always select their own rules rather than substituting mixed processing.

The temporal model is piecewise-constant variance with conditionally independent
Gaussian residuals. RxMER alone supplies no burst correlation or event timing.
Power/lag tests and an identical-epoch RNG/FEC invariance test validate this model;
a different future burst process requires separate explicit inputs and evidence.
See [measurement playback](user/impairments/measurement-timeline.md) and
[applied-profile design](user/payload-transport/applied-profiles.md).

## Modules and stage boundaries

**Each distinct algorithm stage has a focused module and a directly testable typed
input/output boundary.** Stateful stages own explicit structs; stateless stages
can use functions. Do not create empty object wrappers or files solely to mimic
classes. Orchestrators connect components without hiding their intermediate data
or implementing a second copy of their mathematics.

The [unchecked-item review](development/checklist-review.md) distinguishes
completed component foundations from unfinished adapter, job/CLI lifecycle and
expanded PHY requirements. It predates the duration-stepper completion below.
Checked substeps do not close their parent requirement.

Parity interleaving, column twisting and cell demultiplexing now expose separate
forward/soft-inverse APIs and direct intermediate arrays. The existing facade
composes their shared mapping owners. QAM-03 extends this foundation to all ten
uniform short8/9 data orders, including explicit padding and its reverse boundary.

Current source ownership:

```text
crates/
├── fec-codec/src/
│   ├── bch.rs                 Payload BCH encoder/decoder
│   ├── ldpc.rs                Payload LDPC encoder/soft decoder
│   ├── concatenated.rs        Full-word composition and payload comparison
│   ├── shortening/            Variable-length TX/RX boundaries and mother-code reuse
│   ├── crc.rs                 CRC-24-D
│   ├── ncp/                   NCP mother matrix, shortening/puncturing and decoder
│   ├── plc/                   Separate PLC matrix, encoding, puncturing and decoding
│   └── parameters.rs          Verified coding dimensions
├── ofdm/src/
│   ├── types/                 Shared identities, units and modulation registry
│   ├── transmission/
│   │   ├── settings.rs        Fixed numerology
│   │   ├── timing.rs          Integer sample-clock schedules
│   │   ├── layout/            Physical roles and inverse pilot reference
│   │   ├── frame/             Protected physical frequency-bin assembly
│   │   ├── packing/           Bounded codeword queue and symbol plans
│   │   ├── symbols/           Actual NCP/data/filler assembly and typed cell values
│   │   ├── ncp/               Messages, control mapping and field CRC acceptance
│   │   └── plc/               Acquisition/messages, coding, interleaving, masks and signals
│   │       └── receiver_configuration/  Received channel/profiles, collection and readiness
│   ├── signal_processing/
│   │   ├── modulation/        QAM, LLRs, bit processing and cell randomization
│   │   ├── interleaving/      Separate time, frequency and composition modules
│   │   ├── pilots/            Shared sequence, power and separate CP/SP signals
│   │   ├── waveform/          TX IFFT/prefix/window/overlap and RX FFT/prefix primitives
│   │   ├── receiver/          Known timing, reference equalization and extraction
│   │   │   └── payload/       Acquired configuration, NCP hypotheses and bounded word recovery
│   │   ├── channel/           Unity time-domain reference transfer
│   │   ├── noise/             AWGN and measured residual-noise processing
│   │   └── ...                Analytical bit-loading/capacity helpers
│   ├── simulation/
│   │   ├── source/            Seeded / PRBS15 / file sources; independent verification
│   │   ├── pilots/            Typed stage composition and optional observation
│   │   ├── plc/               PLC composition, acquisition and optional observation
│   │   ├── waveform/          Separate TX/RX, bounded reference experiment and probes
│   │   ├── payload/           Continuous payload TX/RX, probes and bounded waveform proof
│   │   ├── channel/           Settings, shared link, stepper, window accounting and bounded jobs
│   │   ├── test_points/       Borrowed events, finite selection and versioned JSONL writer export
│   │   ├── coding_loop/       Independent 256-QAM codeword trials
│   │   ├── runner.rs          Existing 16-QAM trial orchestration
│   │   ├── config.rs          Work limits and receiver policy
│   │   └── results.rs         Counters, truth comparisons and confidence bounds
│   ├── scenario/              Decoded observations, grids and association
│   └── profile/               Hypotheses, role protection and screening
└── cli/src/
    ├── main.rs                Startup and exit
    ├── arguments.rs           CLI syntax
    ├── commands/              Thin operation adapters
    ├── logging/               CLI-only stderr backend and RUST_LOG setup
    └── json_io.rs             Bounded input and safe new-file exports
```

Dependencies flow from CLI/future adapters to `docsis-ofdm-fec`, then to the
optional `fec-codec`. Analysis-only builds exclude codec-backed simulation.
Preserve established imports through re-exports when reorganizing modules;
each calculation retains one canonical implementation.

## Transmission and receiver flow

The diagram describes the target channel path. Dashed-border boxes are planned
components. The fixed256-QAM noiseless channel stepper now connects the solid path;
nonideal operation remains separate work. The diagnostic hard slicer is now a standalone API.

```mermaid
flowchart TB
    SOURCE["Source payload · seeded or continuous PRBS15"] --> BCH["BCH encoding"]
    BCH --> LDPC["LDPC encoding"] --> BITS["Parity → twist → demultiplexing"]
    BITS --> PACK["Codeword packing"]
    PACK --> NCP["NCP messages → CRC → control FEC"]
    PACK --> CELLS["Typed data/NCP/filler assembly"]
    NCP --> CELLS
    CELLS --> RAND["Cell randomization"] --> QAM["QAM mapping"]
    QAM --> TIME["Time interleaving"] --> FREQ["Frequency interleaving"]
    PILOTS["Continuous/scattered pilot signals"] --> FRAME["Physical-bin assembly"]
    PLC["PLC preamble, messages and signal"] --> FRAME
    FREQ --> FRAME --> IFFT["IFFT"] --> CP["Cyclic prefix"]
    CP --> WINDOW["Windowing and overlap-add"] --> CHANNEL["Reference or impaired channel"]
    CHANNEL --> TIMING["RX timing and block framing"] --> FFT["RX prefix removal and FFT"]
    FFT --> EQ["RX known-reference equalization and extraction"]
    EQ --> INVF["Frequency de-interleaving"] --> INVT["Time de-interleaving"]
    INVT --> DEMAP["Soft demapping and inverse randomization"]
    DEMAP --> NCPRX["NCP FEC/CRC → received boundaries"]
    NCPRX --> BITRX["Data collection and inverse bit processing"]
    BITRX --> LDPCDEC["LDPC decoding · iterations/status"]
    LDPCDEC --> BCHDEC["BCH decoding"] --> TRUTH["Compare original and recovered payload"]
    SOURCE -->|"Independent truth"| TRUTH
    NCPRX -.-> SLICER["Optional hard slicer · profile-selected data I/Q"]
    classDef planned stroke-dasharray: 5 5;
    class SLICER planned;
```

The NCP and payload receiver paths use the appropriate separate demapping
hypotheses. Inverse randomization uses the recovered source-symbol phase, not the
later channel-output phase. Actual pilot signals are inserted after interleaving;
PLC, continuous pilots and exclusions never enter the reduced interleaver domain.
Initially timing/equalization can use known reference settings; blind acquisition
and estimated-channel operation are separate milestones, not implied by that mode.

Current integration tests already connect real payload/NCP coding, randomization,
QAM, cell interleaving, inverse pilot references and received pointer discovery.
The reusable payload TX/RX owners now feed a duration-planned channel stepper;
signal-processing algorithms remain in their existing component modules.

## Test points and data access

Existing APIs expose useful intermediate arrays and results. The common typed,
bounded observer covers pilot/PLC, physical bins, waveform TX/RX, payload/NCP,
source output and the existing coding experiment's noise output. A versioned
bounded JSONL writer adapter and the channel CLI export selected events. Other
stage IDs below remain proposed where direct outputs are not wired to producers. “Direct” means a caller can
obtain data through an existing stage API.

| Test point | Owner / data | Access now |
| --- | --- | --- |
| `source.payload` | `simulation::source`; source bits and seed/source identity | Direct output plus bounded source producer in coding/channel jobs |
| `tx.bch.word` | `fec_codec::bch`; BCH data plus parity | Direct |
| `tx.ldpc.word` | `fec_codec::ldpc`; systematic word plus parity | Direct |
| `tx.bits.parity`, `tx.bits.twist`, `tx.bits.demux` | Separate bit-processing stages; bit positions and cell labels | Separate forward/soft-inverse APIs and direct intermediate arrays; composed mapping preserved |
| `tx.packing.symbol` | `transmission::packing`; starts, roles, filler and offsets | Direct plan; IDs are transmitter truth only |
| `tx.ncp.messages`, `tx.ncp.crc`, `tx.ncp.encoded` | Message bytes, CRC, control-code bits/labels | Direct field/codec outputs |
| `tx.randomizer.cells` | Randomized labels and diagnostic LFSR state | Direct per-cell output/state |
| `tx.qam.iq` | Normalized I/Q with modulation and reference plane | Direct mapper output |
| `tx.time.cells`, `tx.frequency.cells` | Each cell-interleaver output with startup markers | Direct separate APIs |
| `tx.pilots.sequence`, `tx.pilots.continuous`, `tx.pilots.scattered`, `tx.pilots.power` | Separate sequence, signals, boost and physical locations | Direct values and bounded observer |
| `tx.plc.message` | `transmission::plc`; TS+MC information bytes and288-bit inputs | Fixed OCD/ProfileA/NCP packets, scheduling/reassembly and bounded message-byte observer |
| `tx.plc.coded` | `fec_codec::plc` and thin `transmission::plc::coding`; mother/transmitted bits | Mother bits direct; transmitted bits through bounded observer |
| `rx.plc.llrs`, `rx.plc.decoded` | Restored mother LLRs and soft decisions with iterations/parity | Direct APIs; common observer TODO |
| `tx.plc.coded_nibbles`, `tx.plc.interleaved` | Grouped labels and time-major PLC grid | Direct typed results and bounded observer; explicit grid metadata |
| `rx.plc.deinterleaved` | Hard-label or soft-bit inverse PLC permutation | Direct APIs; common observer TODO |
| `tx.plc.randomized`, `rx.plc.descrambled` | Independent PLC masks and sign-only soft inverse; frame-index/register snapshots | Direct block APIs; TX labels through bounded observer, RX observer TODO |
| `tx.plc.preamble`, `tx.plc.iq` | Verified BPSK preamble and shared16-QAM mapping | Direct typed arrays and bounded observer |
| `tx.frame.bins` | Full physical frequency grid, roles and zero/excluded bins | Direct assembler and bounded observer; data None preserved |
| `tx.ifft.samples`, `tx.cp.samples`, `tx.window.samples`, `tx.overlap_add.samples` | Separate TX waveform stages, frozen geometry and sample indices | Direct stage results and bounded observer |
| `channel.input`, `channel.output` | TX-output/RX-input I/Q with preserved sample indices | Unity, sample AWGN or symbol-diagonal H/RxMER synthesis with bounded observation |
| `rx.framed.samples`, `rx.cp.samples`, `rx.fft.bins`, `rx.equalized.iq` | RX known-boundary periods, useful samples, raw bins and reference-compensated bins | Direct results and bounded observer |
| `rx.plc.iq`, `rx.pilots.iq`, `rx.reduced.iq` | RX separated protected roles and data/scattered domain | Direct results and bounded observer; sparse pilots retain physical bins |
| `rx.timing`, `rx.channel.estimate` | Estimated timing/channel state, distinct from supplied reference | Direct typed acquisition/CH-EST outputs exist; named streamed acquisition event is not registered |
| `rx.frequency.cells`, `rx.time.cells` | Separate inverse cell-interleaver outputs and source phase | Direct |
| `rx.ncp.llrs`, `rx.ncp.accepted` | Actual soft records, CRC-accepted messages and direct block iterations | Production source decoder and bounded observer |
| `rx.data.llrs`, `rx.descrambler.llrs` | Data likelihoods after/before sign inversion | Post-inverse soft records have production observer; raw demapper remains direct |
| `rx.slicer.decisions` | Nearest label/reference point and distance/error vector | Direct API and bounded Qt decisions implemented; no streamed producer |
| `rx.bits.inverse` | Complete word LLRs restored to codeword order | Production collector and bounded observer; independent inverse bit-stage APIs available directly |
| `rx.ldpc.bits` | Decisions, parity success and actual iteration count | Direct |
| `rx.bch.payload` | Recovered bits, status and corrected-bit count | Direct |
| `tx.payload.ldpc`, `tx.payload.labels` | Actual enqueue-stage coding/label outputs | Bounded TX observer; queue ID is diagnostic, placement time unknown |
| `tx.cells.mapped`, `tx.cells.interleaved`, `rx.cells.restored` | Typed cells preserving pilots and unavailable history | Production stream owners and bounded directional observer |
| `rx.payload.bits` | Actual recovered BCH payload, independent of source truth | Production collector and bounded RX observer |
| `result.truth` | Actual bit/codeword comparisons and trial counters | Bounded payload-waveform proof plus duration-step results, PRBS totals and fixed iteration histogram; whole-word source-window metrics and explicit complete/partial job results implemented |

The implemented contract provides borrowed bit/label arrays, sparse pilot records
and a power record, with explicit metadata and finite selection budgets. See the
[pilot guide](user/pilot-signals.md) for the executable example and exact behavior.
The broader contract, including future producers, must provide:

- Stage ID, direction and run/configuration identity; codeword/profile identity
  where known. Receiver identities must come from decoded signaling/session state,
  never transmitter diagnostic IDs supplied as hidden receiver input.
- Source-symbol and channel-symbol indices separately; sample-clock position when
  applicable, PLC phase, physical/reduced grid mapping, units and normalization.
- Explicit value type and shape: bits, labels, I/Q, roles, LLRs or typed metadata.
  Preserve missing/startup/drain markers and success/failure states.
- Immutable borrowed data during a callback or explicitly owned snapshots with
  documented lifetime. Do not expose mutable internal buffers or RNG state.
- Opt-in stage selection, symbol/codeword/sample ranges and explicit data limits.
  Stream large sample blocks; do not retain an entire second of waveform by default.
- A disabled-observer path and tests proving observation does not alter RNG draws,
  stage order, simulation outputs or decoder decisions. Export/sampling belongs
  to adapters; numerical calculations remain in Rust stage modules.

Native typed stage calls remain usable without observers. JSON is an export
adapter, not the only way to get data. Probe failures and cancellation need an
explicit runner policy that preserves already completed simulation results.

The fixed-setting PLC path now generates OCD, ProfileA and NCP descriptors as
single-part management MAC packets, with HCS/FCS, mandatory edge/CP/PLC assignments,
MC segmentation and independent reassembly. A frozen scheduler repeats the set
within the200ms default using integer sample timing; packets too large for the
supported single-part contract or repeat budget fail explicitly. The source
settings and scheduler cadence must match. Received OCD geometry reuses the
existing physical-layout validator; DPD TLVs retain explicit profile identity.

Separate PLC stages own message coding, nibble grouping, block interleaving,
randomization, shared16-QAM mapping and the eight-symbol BPSK preamble. Full-frame
composition is in `simulation/plc/{transmitter,receiver}.rs`, bounded to one128-symbol
frame per operation. The receiver takes received equalized local PLC I/Q with
known spacing/frame alignment, retains decisions/iterations and independently
checks message and packet acceptance. This is not blind acquisition.
`transmission/plc/receiver_configuration/` now applies received OCD/ProfileA/NCP
messages through encapsulated channel, profile, collection, configuration and
readiness owners. Channel reconstruction and packet validation share one OCD
physical validator. Profiles apply specific-over-default assignments independent
of TLV order, with OCD protected roles taking precedence. Source/channel identity
is pinned per fixed session; OCD and the two profile counts remain independent.
A complete immutable receiver snapshot derives physical/reduced grids, prefix,
roll-off, interleaving and NCP modulation without transmitter objects.

`simulation/plc/acquisition.rs` composes PLC I/Q decoding, bounded MC reassembly
and configuration admission. Only supplied PLC bootstrap spacing/alignment stays
outside received signaling. The readiness gate is Waiting/Ready/Rejected and
exposes data/NCP settings only when Ready. Rejection preserves accepted descriptors
and historical configuration; a valid repeat can reopen the gate. Changed packet
content requires an explicit reset in this fixed-session implementation. Live DPD routing is now opt-in through NCP-03. Descriptor timeouts and automatic
loss recovery remain separate work; payload receive orchestration is described below. See the per-subsystem
[receiver-configuration design guides](user/receiver-configuration/README.md).

`transmission/frame/assembly.rs` combines already cell-interleaved data/NCP,
scattered placeholders, PLC and actual pilots in increasing physical-bin order.
Protected bins cannot be overwritten; excluded bins are zero and unavailable data
history stays None. Normalization is an explicit RMS reference. Completed PLC and
physical outputs expose bounded optional windows through
`simulation/plc/observation.rs`; callbacks cannot modify signal-processing stage state.
The [PLC channel guide](user/plc-channel.md) includes the complete flow, math,
reproducible example, supported fixed subset and verification scope. Individual
[coding](user/plc-coding.md), [message](user/plc-messages.md),
[interleaving](user/plc-interleaving.md) and [randomization](user/plc-randomization.md)
guides remain focused stage references. External interoperability remains pending;
production fixed-profile data/NCP transport is implemented separately below. The separate waveform path
now carries these PLC/pilot signals through actual time-domain samples with
known-reference reception; see [waveform design](user/waveform/README.md).

## Waveform direction and configuration

Waveform means the complete **TX → channel → RX** path, not just reception.
The [checklist](development/checklist.md#waveform-direction-and-completion-scope)
uses direction-specific groups:

| Group | Direction and responsibility | Processing boundary |
| --- | --- | --- |
| `WAVE-TX` | Transmitter: IFFT, prefix insertion, windowing and overlap-add | Physical frequency bins → time-domain samples |
| `WAVE-CH` | Connecting channel: noiseless reference first | TX time samples → RX time samples |
| `WAVE-RX` | Receiver: framing, prefix removal, FFT, extraction and recovery | RX time samples → recovered frequency bins and decoded signals |
| `WAVE-QA` | Validation across both directions and the channel | Bounded observations and independent end-to-end comparisons |

Each subsystem owns its configuration/state and exposes testable intermediate
outputs. Shared transform/prefix primitives keep one numerical owner; TX/RX
composition remains separate. Test truth is used only for comparison, never as
an input to the receive decoder.

The first noiseless waveform milestone is implemented: WAVE-TX-01..03,
WAVE-CH-01, WAVE-RX-01..04 and WAVE-QA-01..02. Centered unitary transforms,
separate prefix operations, a half-sample Tukey taper, stateful overlap-add,
known-boundary stream framing, reference equalization and protected-role
extraction have independent public boundaries. TX/RX each own configuration
and history; finite sample blocks retain absolute ticks. Completed outputs are
observed after computation through thirteen direction-tagged probe producers.

`simulation/waveform/reference.rs` streams at most two PLC frames through real
samples and compares recovered bins and actual decoded information bits.
Its data plane contains deterministic256-QAM reference cells, not encoded
payload/NCP. Tests cover both spacings with a192MHz configured cap, a wide
active envelope and internal exclusions; the example uses a24MHz envelope.
Neither establishes external interoperability or a one-second payload experiment.
CELL-02/WAVE-RX-06 now add the separate actual payload waveform path described
below. The duration stepper is implemented separately; nonideal acquisition
(WAVE-RX-05) now has a bounded bootstrap search; temporal expansion has its
separate MODEL-06 implementation. Window accounting
and bounded job/CLI lifecycle are implemented separately.

See the [per-subsystem guides](user/waveform/README.md) and
[pinned waveform evidence](reference/waveform-evidence.md).

Prefix length and roll-off are **user-configurable before a run and constant
within that run**. TX validates and retains the chosen configuration. OCD
advertises the applicable settings; RX derives its channel configuration from
received signaling after the explicit known-phase PLC bootstrap. A setting
change starts a new configured run/session in this fixed-session model. See
[the prefix explanation](user/transmission.md#configurable-prefix-constant-per-run).

## Production fixed-profile payload transport

`transmission/symbols/assembly.rs` encodes the existing packer plan's real NCP
messages/CRC/FEC and maps continuously randomized data, NCP and BPSK filler.
Typed cells carry samples/pilot placeholders only; outer None retains unavailable
interleaver history. TX diagnostic IDs and reservation offsets never enter RX.
`simulation/payload/transmitter.rs` owns separate coding, packing, assembly and
cell-interleaving state, with a bounded queue and explicit M-1 drain.

`signal_processing/receiver/payload/` separates acquired-configuration support
checks, NCP hypotheses, the bounded pending-word collector and source decoder.
`simulation/payload/receiver.rs` checks the live PLC gate and immutable snapshot
on every call, inverse-interleaves actual received samples and reconstructs the
source index from known matched-pair delay. The source decoder uses CRC-accepted
NCP spans, independent soft hypotheses and actual LDPC/BCH results. Bad control
closes recovery without clearing pending history or caller-owned completed words.

Support is frozen ProfileA ID0 with all ten uniform orders or verified mixed loading,
including zero-loaded carriers, and uniform positive QPSK/16-QAM/64-QAM NCP.
The fixed constructors still reject odd selection, activation updates and tagging.
NCP-03 adds a separate opt-in dynamic full-word path described below. See the applied-profile design for non-shortened coding bounds. Descriptor counts remain independent.
The synchronized payload origin is a128-symbol boundary after PLC acquisition.
TX deliberately emits recorded BPSK replacements for unavailable startup/drain
history; RX suppresses only the configured M-1 warm-up, using no TX validity list.

Ten bounded producers expose coding, mapped/interleaved/restored cells, accepted
control, soft records and recovered payload. Source/channel coordinates and
original data-position ranks stay explicit. The bounded
`simulation/payload/reference.rs` proof acquires PLC through samples, configures
independent payload RX, streams actual encoded payload/NCP through the waveform,
and compares recovered words only after decoding. All three NCP orders have cell
transport tests; both spacings additionally have actual sample-domain proof at
maximum depth with reset-crossing words and drain completion.

See the [per-subsystem design](user/payload-transport/README.md) and
[evidence](reference/payload-transport-evidence.md). This completes CELL-02 and
WAVE-RX-06 for the supported subset. SRC-02/SRC-03 now add an explicit PRBS15
source and independent recovered-stream verifier. The waveform example uses
continuous PRBS across codewords, the sequence period and PHY reset; no source
truth enters receive decoding. Literal recurrence vectors and a complete-period
check are mathematical evidence, not external DOCSIS interoperability vectors.

## Configurable-duration channel stepping

`simulation/channel/` now owns frozen settings, checked64-bit duration plans,
shared actual waveform/PLC link composition, a one-symbol-at-a-time runner and
bounded cumulative/per-step results. It reuses existing payload/waveform TX/RX
owners, rather than duplicating them in channel wrapper modules. The old bounded
payload verifier shares the same link and preserves its public import paths.

The initial observation default is one second, configurable up to an application
limit of one hour. Only complete source-symbol periods are scheduled; unused
trailing ticks stay explicit. Acquisition, source observation, queued-word
completion, cell-interleaver drain and the final window tail are separate. PRBS,
partial codewords, PLC phase, randomizers and waveform overlap persist across calls
and second boundaries. Existing bounded test points remain available.

The runner offers PRBS payloads to an eight-word queue, stops generating at the
observation boundary, completes queued words, then drains. Per-step decoded words
carry actual iteration counts/BCH flags and independent PRBS comparisons. Summary
storage does not grow with duration: PLC iteration records are consumed per frame,
payload iterations use a101-bin histogram, and samples/words are not retained as
whole-run history. Failed sessions close explicitly; zero BER is unavailable
until actual bits have been compared. A1.01-second50kHz release experiment recovered
8950 words/127376400 payload bits with zero payload or PLC errors.

The RUN group is now implemented for the fixed-profile noiseless scope. A shared
window classifier uses received inclusive source-symbol spans and a half-open
observation window; whole-contained words contribute window BER/information-bit
rate, crossing/outside words remain explicitly excluded while global PRBS truth
stays continuous. Late receive completion during drain does not change source
membership. Partial jobs distinguish received announced incomplete starts from
admitted-but-unrecovered words. Final window rate stays unavailable until completion.

The job wrapper checks a caller cancellation token and finite host-runtime budget
between bounded steps, retains finite word details and all completed scalar totals,
and reports Complete/Cancelled/RuntimeExceeded/Failed independently of decoder
success. The CLI writes the same typed result and never replaces existing files.
Versioned JSONL export preserves original selected offsets, units and grid metadata,
with independent record/stream limits and explicit terminal I/O/limit errors.

ARCH-05/06/07 and QA-04 close this infrastructure milestone: maintained export,
source/noise draw-invariance tests, separate bit-processing boundaries, and a
release channel/probe smoke check in the pre-push gate. The subsequent impairment
group adds controlled waveform noise, PNM JSON import, fixed-profile measured
operation and supplied H compensation. The supported MODEL-05/06/07 extension
now adds pilot estimation, explicit epochs and mixed applied profiles; full blind
acquisition and dynamic profile switching remain separate. The design follows the
[user diagram reference](development/impairment-reference.md).
See the [component guides](user/channel-runner/README.md),
[channel CLI](user/channel-runner/cli.md), [export](user/simulation/probe-export.md)
and [bit-processing design](user/bit-processing/README.md).

## Planned module ownership

These paths are the accepted direction for upcoming work, not existing files or
promises that the algorithms have been implemented. Refine a path in this document
before implementation if source analysis shows a better existing owner.

| Planned path under `crates/ofdm/src/` | Responsibility |
| --- | --- |
| `transmission/layout/additional_pilots.rs` | Specification-based additional continuous-pilot placement |
| `signal_processing/receiver/estimation.rs` | WAVE-RX: independently verified nonideal synchronization/channel estimation beyond the existing known-reference receiver |

If PLC needs a new coding algorithm, its reusable primitive belongs in
`fec-codec`, selected only after local PHY verification. Do not assume payload or
NCP coding is interchangeable with PLC coding. Shared sequence/math definitions
have one owner; do not copy an LFSR into every consumer.

The hard slicer is diagnostic: nearest constellation point with an explicit tie
policy, symbol-error counts and data for EVM inspection. It must not silently
replace soft LLR inputs to LDPC. Its standalone implementation is complete under QAM-02;
observer registration remains distinct from the direct decision API.

## Diagnostic logging

Simulation crates use the shared `log` facade; only the CLI installs `env_logger`.
The backend defaults to info on stderr and accepts `RUST_LOG` filters. Libraries
keep logger ownership with the caller. Error records belong at the terminal
application boundary, with separately suppressed failures recorded by their owner.
Expected decoder failures/input rejection are debug diagnostics; simulation
outcomes remain typed results. No sample/capture arrays or MACs are logged.

The current retrofit covers command/JSON failure handling, simulation lifecycle,
BCH and payload/NCP/PLC LDPC outcomes, timestamp CRC rejection and observer
failures/budgets. Logs are separate from typed test points and cannot control
simulation decisions or RNG draws. See [logging](development/logging.md).

The simulation core exposes `SimulationError` for domain failures, with stable
`code` and readable `message` fields. CLI and future adapters translate this
shared type; renaming it does not change serialized error categories.

## Lifecycle, validation and future interfaces

The [Ubuntu development installer](../scripts/install-development.sh) provisions Wine x64 and the virtual-display tools used to exercise the Windows desktop package locally. Native Windows UI Automation and MSI lifecycle checks remain release gates. [DEV-01](requirements.md#ds-dev-01) · [Checklist](development/checklist.md#task-dev-01).

Local guarded validation selects the checkout’s development Python for tooling and subprocesses. On a clean runner it validates the ambient interpreter against the same platform policy. [QA-02](requirements.md#ds-qa-02).

Freeze numerology, layout and profile before each run. Carry partial codewords,
interleaver buffers and sequence phase across calls. Keep PLC and data/NCP
randomizer states separate. The cell-interleaver pair adds M-1 symbols of delay;
None history is not transmitted payload; the physical reference uses explicit
recorded startup/drain replacements. Warm-up, configurable observation duration
(initially one second) and drain need separate accounting, including complete
versus unfinished observation-window words in the shared source-window classifier. The existing
`one_second_timing` helper now delegates to general duration/sample planning,
while preserving its original32-bit result shape. New plans use64-bit counts.

Bound files, buffers, observations, work and decoder iterations. Preserve
completed results on cancellation. Keep decoder success, truth errors, measured
observations and analytical screening distinct. No completed comparisons means
no fabricated zero BER. The seeded baseline is reproducible on the tested build;
external interoperability and untested platforms remain separate validation work.

Python/Qt adapters call the same simulation APIs and test-point contracts.
They do not implement DSP, codec math or simulation JSON post-processing.
Native Python bindings and Qt presentation reuse the existing Rust engine.
Native CLI packaging and
multi-OS validation/publication workflows are now prepared locally; only Linux can
be verified on this host. Their remote execution is deferred, and the optional Qt
application is not part of these CLI installers.

The [DEV-05 build policy](requirements.md#ds-dev-05) assigns MERLIN build
launchers half the available logical CPUs, rounded down with a minimum of one.
On the Linux development VM, compiler and linker children inherit the same CPU
set across independent builds. Cargo can use a smaller existing job limit.
Test selection and the installed Workbench remain independent of the build budget.
[Delivery and verification](development/checklist.md#task-dev-05).

## Stage references

- [FEC codec](user/fec-codec.md), [coding evidence](reference/coding-mode.md)
- [QAM mapping](user/qam-mapping.md), [256-QAM bit/coding loop](user/qam256-coding-loop.md)
- [Randomizer](user/cell-randomizer.md), [symbol packing](user/symbol-packing.md), [NCP](user/ncp.md)
- [PLC LDPC coding](user/plc-coding.md)
- [PLC message blocks](user/plc-messages.md), [PLC evidence](reference/plc-evidence.md)
- [Pilot signals and test points](user/pilot-signals.md)
- [Physical layout](user/carrier-layout.md), [cell interleaving](user/cell-interleaving.md)
- [Transmission setup and timing](user/transmission.md), [public APIs](reference/public-api.md)
- [JSON contracts](reference/documents.md), [build/test](development/build.md), [Git/releases](development/git.md)

Pinned simulation sources and section/page evidence are recorded in those guides.
Use local versioned PHY sources before adding pilot/PLC details. Update this
architecture and the [checklist](development/checklist.md) together as stages change.

The [pilot/PLC reference demonstration](user/impairments/pilot-plc-constellation.md)
uses an example-owned observer over existing RX FFT/equalized probes. It keeps
the four signal classes separate during acquisition. The newer CH-EST-RX shared
collector and pilot-derived correction are documented in the receiver guides above.

## Completion group: dynamic control, layout, acquisition and delivery

NCP-03 adds a bounded received-DPD generation bank under
`transmission/plc/receiver_configuration/generations.rs`, the temporal N/U
recognizer/schedule under `transmission/ncp/activation.rs`, and opt-in streaming
payload transport. Each data start selects profile0..15 plus C parity from the
actual received NCP. The collector changes bit processing at word boundaries;
continuations retain their selected generation. Positive uniform NCP changes use
the exact preceding128-symbol U pattern to choose N before demapping. The
fixed-session constructors remain strict. Further same-parity replacement requires
reacquisition; dynamic shortened words/OPT tagging are not implemented.
See [dynamic control design](user/ncp-profiles/README.md).

LAYOUT-03 adds a deterministic additional-continuous-pilot generator in
`transmission/layout/continuous.rs`, independent of simulation features. It shares
the physical validator, computes density from actual active frequency span, merges
eligible spectrum, protects PLC/poor bins/edges, covers isolated regions and
perturbs placement without touching simulation RNG state. Generated settings feed
the same descriptor/OCD builder as explicit settings.
See [placement and equations](user/carrier-placement.md).

WAVE-RX-05 now adds a finite hypothesis search in
`signal_processing/receiver/channel_estimation/search.rs`, alongside the original
known-numerology fractional-only operation. Candidate25/50kHz bootstrap geometries
are selected using received samples; integer-carrier shifts and two-symbol
held-out pilot scoring resolve CFO aliases and narrow-channel pilot counts.
The selected total derotator retains one absolute sample origin across blocks.
Search/selected hypothesis/timing/CFO/phase/error and normal receiver outputs are
public test points. Tests cover24/90/192MHz and reflected-path/sample-noise cases,
including actual zero-error coded-block recovery. CP/RP and layouts remain
candidate inputs, not discovered RF metadata; absolute PLC frame acquisition is
separate. The duration CLI retains its synchronized reference mode.
See [RX guide](user/waveform/rx-acquisition.md) and
[design and validation](development/features/receiver-acquisition/design.md).

INPUT-02 adds an explicit producer allowlist and contract revision under
`scenario/pnm_json/contract.rs`. CLI request schema2 requires a pnm-decode 0.3.6 or 0.8.8
export declaration; legacy schema1 is explicit and unchanged. Shared Rust imports
retain actual JSON hashes and simulation checks. Ancillary additive display fields
are allowed, while required field/unit/assignment drift rejects. Preserve the
request with the scenario because ordinary upstream JSON has no producer stamp.
See [decoder contract](user/impairments/pnm-import.md#explicit-decoder-contract-input-02).

QA-05 now records completed closed-loop source/control/payload validation,
following the user's scope clarification. External-vector tooling only checks
provenance/files/hashes and stays optional; it is not a minimum acceptance gate. QA-06/07 add locally prepared native tests and CLI package
builders under `tools/packaging/`, with tag-triggered workflows under
`.github/workflows/`. Package builders install nothing, preserve licenses/examples,
refuse clobber and consume matching tested binaries. Initial delivery targets Ubuntu 24.04 and 26.04 x64, with tests on each
and one shared archive/DEB built on 24.04. Windows/macOS execution is deferred.
Native execution/publication awaits the first authorized workflow push. QAM-04 also closes within the documented closed-loop scope.
See [delivery design](development/native-delivery.md) and
[group record](development/features/completion-group/design.md).

### Synthetic width validation

The [channel-width fixture design](development/features/channel-widths/design.md)
uses shared Rust pilot placement and per-bin loading for24/90MHz occupied widths.
Decoder-shaped synthetic inputs retain four profile IDs; fixed-runner tests
exercise each loading as internal ProfileA without expanding measured-selector
support. No new production stage or input schema is introduced.

### Local documentation-only push validation

The Git push helper classifies each outgoing commit before ordinary branch
pushes. Only maintained documentation paths skip the local build/test gate.
Initial pushes and release/tag modes retain full validation; clean-tree, ancestry
and unchanged-commit guards remain mandatory. Remote CI is unchanged.
See [DOC-PUSH-01 design](development/features/docs-only-push/design.md).

### Security validation

Separate CodeQL and RustSec jobs in the shared workflow own source-security
analysis and dependency advisory checks. They run independently of the simulation
matrix on Ubuntu 24.04, and tag publication depends on both succeeding alongside
native tests. The local
audit launcher verifies a pinned static tool in ignored local storage; it does
not install system packages or change the simulation core or dependency graph.
See [security checks](development/security.md).

[SECURITY-DEPS-03](development/checklist.md#task-security-deps-03) owns the
`url` 2.5.9 Qt dependency correction for
[REQ-SEC-URL-01](requirements.md#req-sec-url-01). The
[release repair design](development/features/security-checks/design.md#security-deps-03-patched-url-dependency)
preserves every lockfile audit, notices and existing Qt URL behavior, including
the imported decoder's standalone test lockfile.

### Optional native Python API

`bindings/python` is a separate PyO3/maturin workspace using the canonical
`docsis_ofdm_fec::api` and `pnm-input` crates. It converts typed requests,
loads supported files, dispatches synchronous Rust jobs without the interpreter
lock and retains independently owned reports. Another thread or Ctrl-C requests
cooperative cancellation; concurrent controller operations receive Busy.
No scientific calculation is implemented in Python and no CLI subprocess is
invoked. Mutable requests are copied at acceptance; scientific results are
read-only, and JSON dictionaries are independent transport snapshots.

Release wheels target Ubuntu 24.04 x86_64 and Windows x64 / CPython 3.12.
The Ubuntu wheel is also exercised on Ubuntu 24.04 and 26.04. Source installers
are validated with the configured Python 3.12/3.13/3.14 Ubuntu/Windows matrix;
this does not establish support for every OS/Python combination.
Package distribution is `merlin-ofdm`, imported as `merlin`. Both native wheels
were tested and published for `v0.5.1`; see the
[hosted release evidence](development/features/security-checks/design.md#patch-051-hosted-acceptance).
See the [Python guide](user/python/README.md) and
[current design](development/features/high-level-api/design.md).

<a id="ubuntu-2204-desktop-delivery-and-release-notification"></a>

## Ubuntu 24.04 desktop delivery and release notification

UI-DEB-01 adds a native amd64 `merlin` DEB separately from `merlin-ofdm` CLI
ownership. `tools/packaging/desktop.py` stages a private Qt 6.8.3 runtime under
`/usr/lib/merlin`, a `/usr/bin/merlin` launcher, desktop entry/icon, public guides,
all runnable example bundles and complete Cargo/Qt notices. Qt's scanner and
recursive ELF dependency inspection select runtime resources; observed system
libraries are mapped to explicit DEB prerequisites. Build on Ubuntu 24.04 with
Rust 1.100.1 and locked sources. No external Python/Qt SDK is needed after setup.

The desktop job in shared `.github/workflows/ci.yml` supports validation and a
reusable tag-release job. It validates, packages and exercises offline startup,
all WB imports, hashes and runtime dependencies; disposable CI runners then
install/reinstall/remove before uploading the DEB and SHA256SUMS. Existing tag
publication waits for desktop, CLI, CodeQL and audits. Ubuntu desktop delivery targets 24.04 and 26.04 x64; configured jobs are not hosted-run evidence.
Provision the pinned SDK before requiring its explicit path, and initialize
ignored test scratch storage on fresh checkouts. The first v0.1.0 hosted run
failed at those two bootstrap boundaries; local fixes pass focused checks,
while successful hosted packaging and installation remain pending.
For local-only iteration, explicit `--skip-test` retains static/tooling/build
checks and all Git guards while omitting Rust tests and simulation smokes.
Hosted release validation is unchanged; see
[DEV-04](development/features/ubuntu-desktop/local-validation.md).
Default local Rust validation now uses a bounded process-per-test runner,
four workers on this PC, with independent QAM/width cases separately scheduled.
Doc/example/analysis phases and timing-sensitive serialization preserve coverage;
Qt checks remain separate. This changes local scheduling, not hosted commands
or simulation state. See [DEV-05](development/features/parallel-local-tests/design.md).

UI-UPDATE-01 keeps public stable-release discovery in the GPL application adapter
under `platform/updates`, outside DSP/domain crates. One bounded worker queries
GitHub; QML polls plain status without blocking simulation. A single green Update chip sits at the right of the File/Settings/About row.
Its click starts the update directly; About offers manual checks in a separate
progress/preferences dialog. Numeric versions, stable flags,
exact project/tag URLs, baseline asset name/size and SHA-256 metadata are checked.
Only a newer compatible stable desktop release produces a notification.
Manual workflow artifacts do not. Startup failures are quiet; manual retries
show concise status. The application-global startup preference is persisted
outside WB JSON. UI-UPDATE-02 adds verified streaming download (300 MB bound, 15-minute copy
deadline, allowlisted HTTPS redirects) and installed supported-Ubuntu polkit
installation. Before Qt starts, the elevated installed executable copies the
caller-owned regular DEB into private root staging, rechecks size/hash and
package/version/architecture, rejects non-upgrades and calls APT with no removals.
The GUI stays unprivileged and open on failure. On success it launches the new
installed app as the desktop user and exits. Accepted WB settings are first
saved privately under the application state directory and restored on restart;
results and unapplied drafts are not recovered. Updates cannot begin during a
simulation. Checkouts cannot install. Global update state remains outside WB
JSON. Installed lifecycle validation remains pending; see the
[automatic update design](development/features/automatic-updates/design.md).

Audits cover both Cargo lockfiles without suppression. SECURITY-DEPS-02 patches
rand to 0.9.5 and cxx/cxx-gen to 1.0.195/0.7.195 while retaining Rust 1.85.1 and
CXX-Qt 0.7.3. See the [design and validation](development/features/ubuntu-desktop/design.md)
and [desktop user guide](user/install/ubuntu-desktop.md).

### Receiver profile performance

The profile-comparison mode runs each accepted DPD profile as a separate
closed-loop experiment, resetting source/receiver/noise/playback state under
identical configured conditions and seeds. It does not switch profiles mid-run.
Receiver Profile Performance combines measured post-equalization MER,
ideal profile minimum MER and per-profile TotalCW/CCW/UFEC counters, with bounded
instrument retention and independent source verification. Retained assignment
roles define a first-to-last PLC band; the Qt Rust adapter clips it to the
requested viewport and QML paints it behind both curves. The reusable FecCounters type owns private counters and exposes getters and
copyable snapshots. CCW includes actual LDPC hard-decision changes and BCH
corrections, while source mismatches remain independently reported. See the
[profile performance design](development/features/profile-performance/design.md).

The sweep accepts at most32 profiles/262144 assignments and shares the configured
active runtime budget across jobs. All imported data profiles must validate
before admission. Each captured loading becomes the independent experiment's
bootstrap ProfileA (wire ID0); this does not imply live on-wire switching.
Completed/partial performance curves and counters remain selectable per captured
ID. QAM and slicer retain bounded per-run snapshots; spectrum and channel-response
instruments identify the latest completed profile’s detailed snapshot. Stop/budget expiry preserves completed entries and marks unstarted
profiles explicitly. WB receiver options persist all-profiles/applied-only mode;
legacy missing fields preserve all-profile behavior. New WBs initially use the
applied profile, with explicit captured-ID checkbox subsets in the main WB
configuration. Results remain transient.
`CarrierMer` stores per-physical-bin observation signal/error powers in the core;
`ChannelJobResult` exposes them through the same Rust API as other results.
The optional Python bindings expose these Rust reports; neither FEC accounting
nor MER depends on Qt.

### Main WB configuration and explicit profile selection (UI-WB-CONFIG-01)

Configure WB sits before Start on the main lower control row. File New creates
an explicit blank WB; successful Open/recovery or first Save activates one. Cancellation or
failed Open does not change activation or accepted state. New resets accepted
inputs, run/comparison state and Save destination after confirmation for an
active WB. Configure WorkBench stays enabled while idle. Without an active WB it
opens a Create New/Open Existing chooser, continuing to configuration only after
successful activation. Native Open cancellation/failure never opens configuration.
Rounded shared action buttons use equal run-control widths and heights, balanced
spacing and theme-aware focus/hover/disabled states (UI-WB-CONTROLS-01).
UI-BUTTONS-01 extends `WorkbenchActionButton` to ordinary actions across inputs,
instruments and shell frames. `WorkbenchDialog` supplies standard button-box
delegates, preserving automatic role forwarding; `ApplyCancelFooter` receives
the caller's theme. `ReceiverChip` composes the shared action style, while
`StageChip` owns diagram-only stage decoration. Compact controls and the green
Update chip retain constrained sizes; native pickers and specialized tabs,
tree disclosures, diagram blocks and TP shapes keep their interaction semantics.

Run/Profiles tabs edit duration per profile, shared host budget, noise seed and
captured profile-ID checkboxes. Receiver owns correction mode and iteration
limit. Both dialogs merge through the same Rust Options snapshot, preserving
other fields. Configuration validation accepts partial setup; frozen-request
admission still requires compatible inputs and a nonempty selection. The main
Start additionally requires an active WB and every block green.

Schema2 writes selected IDs under receiver.selected_profile_ids; global run and
receiver settings share this persisted model despite their separate UI dialogs.
None means the documented applied/all legacy policy; an empty list is accepted
configuration but cannot run. New defaults use applied-only; schema1 files keep
previous all/applied semantics. Unknown/duplicate IDs, unsupported versions and
invalid limits reject before atomic adoption. Only selected profile layouts are
admitted for the bounded independent sweep; the applied DPD capture stays intact.
See [design](development/features/workbench-configuration/design.md) and
[user guide](user/workbench-configuration.md).

### Shared Master and Release validation (CI-CONSOLIDATE-01)

Only ci.yml (Master) and release.yml (Release) remain. Master owns preflight,
CodeQL, core/Qt/Python/decoder-lock RustSec, Qt checks and native Ubuntu22/24/26
tests with the four-process pinned nextest runner and retained
doctests/example/analysis phases.
Release verifies its tag and calls that same workflow with release=true, adding
optimized builds, packages and installed lifecycle checks. Publication waits for
all shared jobs and exact artifacts/checksums. The initial desktop failure in
run43061645839 was Azure mirror DNS/connectivity during APT setup, before Qt
compilation. Strict refresh plus bounded setup retries and CI-only HTTPS mirror
preference address that path. The `v0.5.1` run verifies successful setup,
native validation, installed lifecycle and publication across the configured
targets; see the
[hosted evidence](development/features/security-checks/design.md#patch-051-hosted-acceptance).

The [v0.9.0 package evidence](development/features/raven-upstream-rxmer/validation.md#final-consumer-acceptance)
covers the [PNM consumer milestone](development/checklist.md#task-raven-rxmer-04)
and the independent Rust client lock in addition to the hosted graphs.

[CI-SOURCE-01](development/checklist.md#task-ci-source-01) supplies the pinned RAVEN
PNM decoder and its licensed test closure under `third-party/raven/pnm` for
[REQ-CI-PNM-01](requirements.md#req-ci-pnm-01), which requires repository-owned
application source dependencies. Consumers use local Cargo paths; source hashes and full
licenses/notices preserve provenance. `tools/development/check_sources.py`
verifies that closure without source caches or network access. For files using
RAVEN's current contributor name, the inventory distinguishes the distributed
SHA-256 from the pinned upstream SHA-256 and Git blob. Third-party path
dependencies remain in packaged notice inventories. Setup/build/runtime cannot
require other project repositories, checkout paths or repository credentials.
Both PHY directions use MERLIN contributor credits. Package notices distinguish externally owned components from MERLIN’s scientific code.
Normal locked registry packages and pinned local toolchains remain supported.
See the [owner and acceptance design](development/features/security-checks/design.md#ci-source-01-repository-owned-pnm-source-closure).

### Vendored source by upstream project

The top-level [source index](../third-party/README.md) groups code shipped in
the checkout by upstream project and component. Each component owns its license
files, notices, pinned source inventory and upstream version. RAVEN supplies
the PNM decoder used by the native input adapter and the QAM geometry compiler
used by both PHYs. CLI, Python and Qt share this copy. The package collector
keeps the upstream Cargo package name when staging redistribution notices.
It resolves the project and component from the imported manifest path and carries
the component provenance, top-level licenses and nested resource notices into each package.

[REQ-CI-VENDOR-01](requirements.md#req-ci-vendor-01) · [CI-VENDOR-01](development/checklist.md#task-ci-vendor-01).

### Consolidated third-party notices

The [inventory design](development/features/security-checks/design.md#distribution-notice-inventory) extends the Cargo and Qt notice collectors. Locked dependency graphs identify source and build scope. Reviewed legal files preserve component-specific terms, copyright and exceptions. The root inventory and its text appendix travel beside the CLI, wheel and desktop notices. Product-specific manifests and deployed files remain authoritative for each target. No optional SDK, development tool or target-only dependency becomes a shipped runtime by appearing in the index.

[REQ-CI-NOTICE-01](requirements.md#req-ci-notice-01) · [CI-NOTICE-01](development/checklist.md#task-ci-notice-01).

### FEC Monitor presentation (UI-FEC-02)

The receiver FEC provider constructs bounded per-profile snapshots during the
existing result-retention step. Observation-window FecCounters remain separate
from whole-run iteration, recovery and verification totals. Rust supplies outcome
fractions, exact histogram bins with trimmed unused range and recovery partitions
that distinguish rejection, source mismatch and unfinished payloads. QML presents
Overview/Control Channels/Codewords tabs and a profile selector independently of
other instruments. Retain at most64 word records and32 profiles; never clone
whole signal snapshots for this instrument. Zero/unavailable and partial results
remain explicit; no source, decoder, run admission or WB persistence changes.
See [design](development/features/fec-monitor/design.md) and
[user guide](user/fec-monitor.md).

### Run wall timing (UI-RUN-TIME-01)

A shared monotonic Rust RunTiming object records sweep/profile wall durations,
last completed-step age, phase and decoded-word count. The worker marks actual
profile boundaries/completion; late UI polling cannot extend a completed time.
The main WB displays formatted wall times via its existing poll, independently
of simulated duration and the core active-time budget. Pause keeps wall time
advancing. Completion/Stop/failure freeze it; new Start or accepted input changes
reset it. Retention is bounded to the admitted32 profiles and remains transient.
Progress callbacks occur after steps; observation count excludes interleaver
drain. Never interpret an advancing UI timer as proof of decoder progress or
CPU contention. No core processing, cancellation boundaries or WB schema change.
See [design](development/features/run-elapsed-time/design.md) and
[user guide](user/closed-loop-workbench.md#elapsed-time-and-slow-profiles).

Technical UI/status terms are defined in the canonical
[terminology guide](user/terminology.md), reached by About → Terminology.
Interleaver depth/drain definitions distinguish implemented symbol delay from
CPU/decoder-dependent elapsed time; new terms follow skills/ui-design.

### Indexed QAM soft demapping (QAM-PERF-01)

`signal_processing/modulation/soft_bits` derives bounded lazy search indexes from
the unchanged embedded label-ordered reference. Complete Cartesian geometry and
coordinate-separable bit labels are verified before using two axis binary searches
and constant-time predecessor/successor lookups per output bit: O(log M) per cell.
Irregular/coupled geometry uses exact balanced per-hypothesis spatial searches,
with worst-case O(M log M) work. Small control/16-QAM/cross-128 scans remain direct.
Preserve computed Euclidean minima, I-squared plus Q-squared order, variance, MSB
ordering, clipping and error policy. Inconclusive extreme-coordinate finite bounds
use the old exhaustive scan. Cache admission depends only on12 supported immutable
references, never external capture sizes. No public API, mapping tables, FEC rules,
RNG, run budgets, persistence or Qt numerical ownership changes.
See [design](development/features/qam-demapper-performance/design.md) and
[user guide](user/qam-mapping.md).

### Received QAM markers (UI-QAM-DOTS-01)

Channel-output and receiver raw/equalized I/Q use circular scatter markers.
The shared TX scatter keeps ideal role shapes and accepts a presentation-only
received-sample flag at the output tap. Rust owns coordinates and bounded sample
selection; dots do not represent density or hard decisions. The output tap shows
the retained/displayed count limit.

### Contextual help and spectrum details

Contextual run help uses stable core error codes and the bundled
`resources/help/diagnostics.json` catalog. Hover or focus a known workbench
message for its suggested fix; click or press Enter/Space/F1 for the offline
FAQ. About → FAQ opens the index. Rust derives timing advice from the actual
playback plan; unknown errors retain their original message without advice.
Spectrum acquisition details appear below the axes and can be hidden with
**Details**, independently of warnings and power readings.

### Tagged release commit identity

The version bump helper owns the subject `Release MERLIN <tag>` and records
its completed local validation mode in the body. The validated tree, annotated
tag and atomic push are owned by the same release transaction. Recovery
recognizes both historical and current release subjects.
[Requirement](requirements.md#ds-release-msg-01) · [Delivery](development/checklist.md#task-release-msg-01).

### Interrupted release candidate recovery

The release helper owns explicit `--resume` admission. It reconstructs an exact
version-only candidate from HEAD in temporary storage, preserves checkout bytes
and reruns selected validation before commit/tag/atomic push. All normal Git
guards remain; committed-tag recovery still uses `--tag`.

### Explicit quick local validation

`--test-quick` flows through branch/release helpers to the shared local gate and
nextest launcher. `tools/testing/quick-tests.json` owns 21 exact sweep omissions;
the Python selector creates a scoped package/binary/test filter. Unlisted tests
run by default. Representative waveform and CLI cases, docs, example, analysis,
smokes and Git guards remain. Hosted CI/full default are unchanged. Checkout
failures reuse candidate recognition to print a safe resume command; unrelated
edits receive read-only inspection commands.

### Release asset identity

The Python asset-name helper owns component/version/target/architecture filenames.
Package IDs stay merlin and merlin-ofdm. Desktop releases provide an identical
legacy alias for installed pre-migration updaters; new Rust adapters prefer exact
canonical metadata and permit only the exact trusted legacy fallback. Signature,
URL, size, digest, duplicate and installed-package checks remain. Workflow
installation selects the canonical file rather than every DEB.

Revision: 2026-12-19. [RELEASE-ASSET-01](requirements.md#ds-release-asset-01)
extends [release notes](development/checklist.md#task-release-asset-01) after collection.
The generator checks the staged inventory against SHA256SUMS and derives download
sizes from those same files. The tag checkout supplies installation, example and
license links. The [delivery guide](development/features/release-asset-names/design.md#distribution-selection)
keeps desktop, CLI and native Python downloads distinct from Rust source integration.

### Focused About and dropdown labels (UI-ABOUT-01)

Menu labels use plain text without ellipses, retaining standard shortcuts.
About menu contains About MERLIN, FAQ and Terminology. Manual checking lives
inside About MERLIN and routes through the existing Rust-backed update adapter;
the green automatic Update chip is unchanged. About emits fixed project/issue
URLs for Main to open externally, without automatically submitting reports.

### Graphical transmitter test points

UI-TX-GRAPH-01 preserves the seven upper processing blocks and replaces the lower
text chips with equal clickable graph cards. Rust `instruments/transmitter/graphs`
projects retained source bits, coded-bit rasters, interleaved bits/labels,
constellations, ordered I/Q and physical bin power/layout roles. QML shares one
graph renderer between previews and the full inspector; exact values remain
under Details. Source/interleaved bits show 128-bit pages, LDPC rasters 2048-bit
pages, labels/ordered cells 64-element pages. Physical graphs show the full
retained single-symbol span with at most 2048 power extrema and 1024 role bands;
Details still page through exact bins. Missing history remains absent.

Ordered-cell comparisons use separate captured source/channel symbol identities
and common amplitude limits, not an inferred complete permutation. The physical
map uses `CarrierLayout::symbol_roles` with the actual snapshot symbol and frozen
run settings; Data locations may carry transported NCP. Relative bin power is
not calibrated channel power or PSD. Mapped Data/NCP retain green/red roles.
Spectrum Analyzer, captioned TX Output, opens the existing shared analyzer; the redundant lower
Spectrum Analyzer chip is removed. Preview queries run only on dialog open or
result-token changes. Existing retained limits, simulation inputs and WB JSON
are unchanged. See the [design](development/features/transmitter-graphs/design.md)
and [user guide](user/transmitter-workbench.md).

Channel readiness preparation uses the pure
`inputs::channel_model::preview_inputs` helper with the supplied input snapshot.
Background workbench loading must not consult GUI thread-local sessions; the
GUI-only preview wrapper delegates to the same implementation. A restored valid
workbench can therefore enable Start immediately after model adoption.

Instrument selection at all channel boundaries shares the graphical
`instruments/selection/InstrumentChoice.qml` tiles: a spectrum navigation glyph
and a constellation glyph in matching rounded graph cards, with the analyzer
name above each icon and no signal-boundary caption. Focus and routes are
unchanged. These
icons are navigation symbols rather than live measurements. FEC control-channel
statistics use a compact, width-bounded Channel / Metric / Value table; the
underlying whole-run counters are unchanged.

### Command-line workbench startup and diagnostics

UI-WB-OPEN-04 parses `--workbench FILE|-` before Qt starts and consumes the
request once after the window is ready. File and standard-input reads share the
bounded background loader and atomic adoption; file inputs retain their Save
destination, stdin inputs clear it. Update recovery cannot be combined with an
explicit startup workbench. Opening never starts a simulation.

Normal loading shows only phase/activity/Cancel. `--debug-ui` enables the elapsed
label and desktop debug records; RUST_LOG independently overrides stderr logging.
The desktop owns its logger, with a quiet warn default. Lifecycle records contain
events and scalar timing, not capture contents or paths. The maintained inventory
is [desktop debug controls](development/debugging.md). WB JSON is unchanged.

The dark workbench header uses a separate transparent logo asset to blend into
the themed surface while retaining the original source. Workbench-level QAM
legends are removed; symbol-role legends remain inside their instrument views.
The capture editor retains its functions while generic instruction text is
removed; Preview symbol supplies hover and keyboard-focus help instead.

### Expanded symbol timing (UI-SA-TIMING-02)

The shared SA timing panel opens a resizable Symbol Timing popup. A bounded
Rust projection in `instruments/spectrum/symbol_timing.rs` reads the actual core
TransmitWindow coefficients for two adjacent symbols and their overlap; QML
only renders coordinates, labels and shading. The overview domain is fixed per
FFT size. Detail separates overlap from usable flat guard and labels CP end /
FFT start; its fixed sample span includes the maximum CP relative to the second
symbol start. Tapers retain exact half-sample weights and zero outside support.

The transmitter analyzer retains accepted OCD geometry independently of sample
generation and exposes a configuration revision. Timing uses completed-run
settings, then transmitter-preview settings, or accepted current configuration
when no result remains; every view labels its source. Configuration revision
changes refresh timing without serializing plots on every polling tick. VF
affects only distance estimates. Core windowing, simulation results and WB JSON
are unchanged. See the [design](development/features/symbol-timing-popup/design.md).

### Nearest-point MER estimator (UI-QAM-MER-01)

MERLIN’s integration of the RAVEN estimator is specified in [UI-QAM-MER-01](requirements.md#ds-ui-qam-mer-01).

The Apache core `signal_processing::modulation::mer` adapts RAVEN's power
accumulator and nearest-reference row search. Its typed `MerCalculator` and
paired `calculate_mer` operation are independent of Qt and future bindings.
QAM retains this as a secondary estimate; UI-QAM-RUNS-02 supplies the primary
matched TX-reference reading.
Receiver and channel-output QAM adapters calculate over all filtered retained
cells before the scatter cap. Raw and equalized estimates remain separate;
known pilot amplitude is explicit, and received gain/phase are never fitted.
This decision-directed estimate can overstate MER under severe noise; it is
neither imported RxMER nor the existing TX-truth per-carrier diagnostic.
QML displays labels/status and smaller markers without changing simulation or
WB persistence. Mixed unclassified TX-bin snapshots do not imply a valid MER.
See the [design](development/features/qam-mer/design.md).

### Restore workbench inputs (UI-INPUT-RESTORE-01)

DPD, RxMER and Channel Estimate use the existing Rust draft `begin` operations
for Restore Workbench. They recover accepted captures/options from the current
workbench, including WB-file restoration, without rereading source paths or
applying a pending draft. QML resets only transient views. DPD/RxMER disable the
action without accepted captures; channel response can restore flat/unity.
Production hard-coded demo loaders are removed. File Open and bundled example
workbenches remain available. See the
[design](development/features/restore-workbench-inputs/design.md).

### Run-specific QAM and reference MER (UI-QAM-RUNS-02)

Payload/NCP paired diagnostic transport now retains optional matched physical
TX references; protected pairs attach references after reception. Neither path
supplies TX truth to a receiver stage. The core streaming paired MER operation
measures original received-reference error; the nearest-point estimate remains
separate and may be optimistic under dense/noisy QAM.

`receiver/qam_history` retains bounded compact per-run constellations and decoder
LLRs and the frozen receiver mode, keyed by original captured profile ID,
separately from wire ID0. QAM labels its actual CMCE/PE/MCE correction from that
selected run, never from current editable settings. No full
job/waveform archive is retained. Exact run selection serves QAM/channel-output/
slicer; unavailable choices never fall back. Latest keeps its full original
capture, archives advertise their actual retained population, and accepted input
changes/Start clear both histories. Spectrum and channel-response instruments retain latest-run scope; FEC and
Profile Performance keep their existing per-profile selection.
See the [design](development/features/qam-run-results/design.md) for resource caps.

### RXMER-DESIGN-01: designed RxMER and profile PLC overlays

`signal_processing::rxmer_designer` owns the bounded, deterministic dB editing
recipe. Its synthetic-value domain bounds are shared with native flat-baseline
admission; independent edit-effect limits remain separately named. Existing
[domain/default ownership](development/features/domain-limits/design.md) preserves
all numerical values, errors and source behavior. It preserves exact frequency
grids and absent values and does not model
RF phase, infer VSWR-to-MER depth, consume RNG draws or replace playback rules.
The Qt Rust measurement adapter retains immutable imported baselines, or an
explicit flat template derived from the accepted profile. A version1 MERLIN
JSON envelope carries baseline provenance, recipe and collection position. It is
not a PNM binary schema. Existing bounded measurement sections embed these records
in WB files and the existing playback path consumes the derived frames normally.

The GUI holds only recipe controls, scalar metadata and bounded before/after
curves on a common axis. Rust generates batches with capture progress and
cancellation; only complete batches with unchanged draft/profile identities are
staged. Parent Apply remains the scientific admission boundary. Designer and
parent Cancel retain their separate accepted-state guarantees. Reopening a
coherent collection restores its original baseline and recipe without compounding.

`pnm-input::rxmer_export` owns guarded PNM 1.0 encoding and full-precision
decoded-PNM JSON serialization, summaries and create-new filesystem publication.
Designer Save materializes an immutable complete-grid recipe snapshot on a Rust
worker and displays separate binary/JSON admission. Both the Designer preflight
and crate write boundary validate. PNM alone has explicit quarter-dB rounding and
reject/clamp conversion; JSON preserves finite values/nulls. Native pickers and
QML never encode data. Single files get provenance sidecars; collections get one
manifest. Export does not Apply or run simulation. Optional Python wraps the same
crate operations. See the [save design](development/features/rxmer-designer/pnm-export-plan.md)
for publication/cancellation/platform boundaries.

Rust derives one continuous PLC overlay from the first and last PLC assignments
in the accepted modulation profile. It is clipped to the source viewport and
omitted for incompatible identity/grid. QML shades beneath the curves; no carrier
positions are inferred from measurement magnitudes. Main RxMER, animation and
Designer use the same overlay helper. Designer requests carry bounded source
start/count coordinates through the Qt adapter, with both curves decimated and
scaled together over that window. Zoom to PLC derives a clipped context window
from the accepted profile; Full Span and shared pointer/keyboard navigation
change only the view, and capture/recipe edits retain zoom. See the
[design](development/features/rxmer-designer/design.md) and
[user guide](user/measurement-inputs/rxmer-designer.md).

### UI-MSI-01: Windows desktop delivery

The [UI-MSI-04](requirements.md#ds-ui-msi-04) offscreen QML runner reads installed Windows fonts for layout and plotting checks. Font discovery is verified inside the rendering process. The Qt workspace links the generated bridge archive through Cargo on MSVC. The [pinned build helper](../third-party/cxx-qt/cxx-qt-build/README.md) preserves GNU archive ordering on Linux. The packaging report is a required output of successful Windows packaging.

Windows x64 adds a Qt desktop MSI alongside the Ubuntu desktop and Linux CLI.
For release tags and explicit pre-release MSI reviews, the Windows build job
uploads the MSI and its SHA256SUMS once. A dependent Windows runner downloads
the same run's package, verifies the manifest, and exercises the installed UI
and MSI lifecycle. A failed installer job can be retried using the successful
build's artifact. Publication still requires the entire reusable validation
workflow to succeed. [Requirement](requirements.md#ds-ui-msi-10) · [Delivery](development/checklist.md#task-ui-msi-10).

The Windows producer starts independently of Linux preflight. The Qt SDK, Cargo
dependencies and MSI license-source archives have separate caches. Cargo
rebuilds the application from the checked-out revision on every run. A branch
build can seed dependencies for the debug build and optimized tests on a tag.
Cache hits never satisfy a validation or publication gate.
[Requirement](requirements.md#ds-ui-msi-11) · [Delivery](development/checklist.md#task-ui-msi-11).

No Windows CLI package is part of the release inventory; macOS remains deferred.
`tools/packaging/desktop_payload.py` shares the existing public examples/docs
and full Cargo/Qt notices between native desktop builders. Windows staging
smoke checks open the manifest’s directional and combined projects with the staged executable. [UI-MSI-02](requirements.md#ds-ui-msi-02) · [Delivery](development/checklist.md#task-ui-msi-02). Windows staging
uses windeployqt, app-local MSVC CRT and WiX3 with stable desktop-only upgrade
identity, executable/installer icons and optional unchecked desktop shortcut.
The native Qt boundary conditionally links GTK on Linux and Windows Common Item
Dialogs on Windows. Scientific libraries and capture ownership are unchanged.

Linux APT update/recovery code is compiled only for Linux. Windows preferences
and WB update recovery use LOCALAPPDATA. Update now downloads the exact verified
stable MSI through the shared bounded HTTPS transport. A fixed normal-user
PowerShell helper checks registered MSI/component ownership and package identity,
waits for the original app to exit after a ready/commit handshake, elevates only
msiexec through UAC and relaunches MERLIN normally with accepted WB recovery.
The Internet-zone marker is retained; execution policies and OS security are
unchanged. Installer codes/logs survive outside staging; cancellation/failure
reopens the previous app when available. A 3010 result explicitly requests a
later Windows restart, never an automatic reboot. Native Windows updater
upgrade/UAC/cancel/recovery validation remains pending under UI-WIN-UPDATE-01.
The shared workflow adds native Windows adapter/QML checks; tag publication
requires Windows MSI installed lifecycle checks alongside every existing
Ubuntu/security gate. The GPL platform adapter selects palette-aware Fusion
controls through QQuickStyle before loading QML, independently of launch-shell
style hints; native OS file pickers keep their native controls.

v0.2.7 passes hosted Windows adapter/QML/build/MSI and
installed icon/runtime/repair/shortcut/uninstall checks. Interactive Windows 11
and cross-version upgrade/downgrade review remain pending under UI-MSI-09. [Design](development/features/windows-desktop/design.md).

### EXAMPLES-01: separate CLI example requests

Standalone CLI requests and their sample file payload live under `examples/cli/`
with a file/use-case/command README. UI-ready saved state stays under
`examples/workbench/`; measurement collections remain shared data under
`examples/measurements/`. The top-level example index explains these distinctions.
Desktop staging uses the explicit workbench/measurement allowlist and excludes
CLI requests. CLI archives retain all public examples. No input schema or
scientific bytes change. [Design](development/features/example-layout/design.md).

Shared measurement inputs are indexed by direction and measurement family. Keep a capture cohort with its import manifest, attribution and binary or decoded evidence. Keep standalone channel execution requests under the CLI owner. Desktop packages ship the measurement and workbench trees. Saved workbenches carry their original inputs independently of example-directory names. [Requirement](requirements.md#ds-examples-01) · [Checklist](development/checklist.md#task-examples-01).

### API-RUST-01: Basic Rust API and optional native adapters

`crates/ofdm/src/api` provides a high-level API around existing scenario/profile validation,
`MeasurementPlayback` residual-power preparation and `run_channel` jobs. It
owns immutable inputs, OCD resolution, controller-scoped collections, static
selection/preflight and owned scoped reports. Scientific processing remains in
existing engine modules. Only `run` dispatches experiments. Existing CLI and Qt
paths remain unchanged; neither is a dependency of this high-level API.

`pnm-input` independently calls pinned Apache `pnm` 0.8.8 for supported
binary/JSON profile, RxMER and channel-response conversion, with bounded I/O
and separate original/intermediate provenance. Core `Dpd::profile_ids_from_bytes`
validates decoded catalogs and returns sorted `ProfileId` values;
`CaptureLoader::profile_ids` adds native binary decoding. Python discovery
delegates to this Rust path and never probes or parses profile inventories.
Loaded DPDs retain the validated sorted catalog; Rust `profile_ids()` and Python
`profile_ids` read that member without I/O or decoding, separately from the
selected profile. Created profiles have a singleton catalog and edited profiles
preserve their source catalog.
No GPL Qt orchestration is copied.
The separate optional Python adapter calls this same Rust API after its Rust
validation gate. It releases the interpreter lock, preserves cooperative
cancellation and owns independent result snapshots.
[Design](development/features/high-level-api/design.md),
[user guide](user/api/README.md),
[runnable Rust/Python examples](../examples/api/README.md), and
[downstream Python installation](user/python/integration.md). The separate
`tools/python/update_integration_doc.py` generator refreshes installation pins
on saves/pushes; bump releases include the generated guide in their validated
commit and exact recovery contract. Existing-tag retries remain read-only.
Local native validation and artifact evidence
are recorded in the [feature validation report](development/features/high-level-api/validation.md).

The public Rust `EvaluationOptions.receiver_mode` and matching PyO3 option pass
through the existing receiver enum, independently of applied H selection. The
supplied-channel default remains unchanged. PilotEstimated and MerlinChannelEstimated
use the same existing Rust receiver operations as Qt; no Python estimation or Qt
orchestration enters the library. Reports retain the selected mode and accurate
assumptions. The collection example now selects MCE while retaining the curated
WB's other settings; the saved WB uses CmChannelEstimated. The regression comparison
uses the separate run_multi_rxmer_cm_chan_est.py entry point with supplied-channel mode to preserve
its UI reference. Matching Rust collection entry points share the documented
`examples/api/rust/support/multi_rxmer.rs` workflow, with identical profile
discovery, capture inputs, settings and actual FEC/BER reporting.
Both Python entry points share one workflow through an explicit
receiver-mode argument; no mutable global override or duplicate engine is used. See [receiver parity](development/features/high-level-api/design.md#api-receiver-01-match-receiver-correction-across-rust-python-and-qt).

The MCE typed variant is `MerlinChannelEstimated` (Python uppercase alias
`MERLIN_CHANNEL_ESTIMATED`). Serde retains `merlin_estimated` as the canonical
saved value and accepts `merlin_channel_estimated` as an input alias, preserving
Qt and existing workbench/CLI compatibility without duplicate receiver modes.

The matching `run_designed_rxmer` Rust/Python examples use the custom synthetic
RxMER binary under `examples/measurements/downstream/rxmer/designer/` directly against
every discovered compatible single-bundle profile.
They retain original bytes and keep the adjacent designer recipe as provenance;
binary loading does not apply the recipe or automatically ingest the sidecar.

The development-only generated API reference uses rustdoc for the high-level
Rust modules and Sphinx autodoc against the actual native Python extension.
For [API-DOC-01](requirements.md#ds-api-doc-01), direction namespace inventories follow their declared Python exports, including enum members. Bare native modules are inspected directly.
Class/member coverage is validated without constructing controllers or running
simulation. Artifacts remain under ignored `local/api-reference/`; the build
adds no runtime or Qt dependencies. See the
[reference build guide](reference/api-reference.md).

### Saved workbench API input

The Apache `pnm-input::Workbench` loader independently decodes the saved WB
schema 1/2 contract, validates embedded originals and preflights one existing
high-level controller per selected profile. It depends on the Rust engine and
PNM decoder only. No GPL Qt orchestration or Qt types enter the library.
Saved RxMER Designer version-1 envelopes are decoded by the Apache workbench
input adapter using the existing Rust `RxmerRecipe::apply`. Both flat and
imported baselines preserve exact grids, gaps, timestamps and original envelope
bytes. Typed `RxMer::from_frame` admission retains a separate validated frame
intermediate without fabricating a PNM capture header. The
Python `Workbench` adapter reuses those controllers and the existing GIL-releasing
execution/cancellation path; it performs no scientific interpretation.

Core `ProcessingOptions` carries existing MCE, channel-filter, additional-loss
and power policies into the same engine jobs. Owned options/reports preserve
those policies; Python exposes a copied inspection dictionary. WB bytes and
capture provenance remain immutable. Loading never runs simulation. Results are
one owned batch per profile, with identifiers scoped to each controller.

This milestone imports accepted PRBS15 configurations with static single/average
RxMER. File sources, timeline playback and incomplete editors fail explicitly;
there is no silent fallback or arbitrary WB-setting approximation. See the
[WB user/API contract](user/python/workbench.md) and
[design](development/features/high-level-api/design.md#api-wb-01-native-saved-workbench-import).

### API-WHEEL-01: native Python release validation

Ubuntu 24.04/Windows 2022 x64 jobs build CPython stable ABI wheels through
the shared notice-preserving native helper. The wheel matrix selects Bash on
Ubuntu and PowerShell on Windows to preserve the MSVC linker path. A development
test harness installs one wheel into a clean temporary venv and executes the real single-capture API
example outside the checkout, checking native identity and actual FEC/BER. This
adds no simulation logic to Python or Qt dependencies. Only tested wheel/checksum
artifacts enter release collection; both platforms and existing security/native
gates are mandatory. Windows remains unverified until its hosted job passes.
See the [separate wheel release guide](user/python/releases.md).

### Font-aware Designer notch controls (RXMER-DESIGN-12)

The Qt Designer notch grid compares its available width with the measured label,
field and arrow widths. It uses two groups per row when they fit, otherwise one
group per row, keeping mouse targets within the clipped effects editor. This is
presentation only; existing Rust validation, frequency units and recipe semantics
are unchanged. [Design](development/features/rxmer-designer/design.md#rxmer-design-12-font-aware-notch-field-layout).


<a id="ubuntu-2204-released-package-compatibility"></a>

### Ubuntu 24.04 and 26.04 released-package compatibility

Keep Ubuntu 24.04 as the release build baseline and preserve artifact names.
The release-only `ubuntu-compatibility` job depends on the desktop and Python
wheel builders and tests their checksummed artifacts on Ubuntu 24.04 and 26.04.
It runs the real Python example and desktop installed lifecycle checks without
building replacement artifacts. Reusable-workflow completion gates publication;
both Ubuntu core test jobs and Windows/security checks remain mandatory.
New hosted compatibility execution is pending; no local installation is required.


### API-OCD-01: captured-profile bandwidth resolution

Basic Rust API OCD construction derives bandwidth only when exactly one
supported width contains the complete captured grid span. The Python binding
uses the same resolution. Ambiguous smaller spans still require an override;
manual OCD configuration remains explicit. Derived, explicit and defaulted
origins remain distinct; loading and resolution never run the simulation.


### API-PROFILES-01: retained profile inventories

The core controller owns compatible DPD collections and all-profile preflight/
dispatch; pnm-input owns file/decoder conveniences. Python forwards to those
Rust operations through the existing GIL-releasing worker. Loading selects the
first profile without simulation. All-profile execution preserves current
selection and adds profile identity to every result, including not-started
entries. Existing single-profile workflows remain valid. Bounds are 16 profiles,
256 combined experiments and the existing 64 MiB retained capture budget.

### API-PROTOCOL-01 — Default profile-capture loading

Rust owns the DOCSIS 3.1 protocol default. The capture convenience loader and
optional Python protocol argument share it; explicit protocol and OCD overrides
remain supported. Loading never starts simulation.

### API-SIMULATION-01 — Idle session entry point

Simulation owns an optional existing Merlin controller; it never constructs dummy
channel geometry. Decoded profile loading initializes or atomically replaces
configuration while retaining compatible measurements and their scoped IDs.
Python adapts file loading and delegates to this Rust session with existing worker
and cancellation semantics. Legacy Rust Merlin and the Python Merlin alias remain.
Basic examples use create/load/configure/run; advanced OCD and Workbench remain.
Example timing is emitted by shared Rust checks and native wheel validation.

### API-CMCE-EXAMPLE-01 — Explicit reference correction examples

The paired Rust/Python single-capture CM channel-estimate examples explicitly
select the captured channel response and CmChannelEstimated receiver correction.
They use the existing engine without additional calculations or API changes.
Shared timed Rust checks and native wheel release checks exercise this workflow.

### API-CMCE-NAME-01 — CM receiver enum names

CmChannelEstimated / CM_CHANNEL_ESTIMATED are the preferred Rust/Python API
names. Compatibility aliases retain existing source callers; serialized
supplied_channel remains stable, with cm_channel_estimated accepted on input.
Receiver algorithms, defaults and saved workbench behavior are unchanged.

### API-CPA-01 — Common Path Attenuator controls

Core PowerConditioning owns CPA loss (`cpa_attenuation_db`). Basic Rust controller
and Simulation setters validate candidate power snapshots before acceptance;
Python dispatches directly to those methods. No DSP is duplicated, and existing
JSON/Qt transport retains `attenuation_db`. Getter values are effective gain and
accepted CPA loss; configuration never runs the engine.

### Python-only installation

`install.sh --install-pymerlin` delegates to `scripts/python-api/`; source builds
reuse `tools/python/build_wheel.py`. Release installation verifies SHA256SUMS.
Both routes install into a virtual environment and remain independent of Qt and
the CLI. See the [installer guide](../scripts/python-api/README.md).

The source installer accepts host CPython 3.12–3.14 on explicitly supported Ubuntu releases. Shared CI/CD validates source installation and a version-only import
on Ubuntu 24.04/26.04 and Windows. This packaging path retains the Python
adapter → Basic Rust API → engine boundary; no simulation is used by its smoke.

### RXMER-DESIGN-13: synthetic starting variation

The Rust RxMER recipe optionally applies independent seeded Gaussian dB offsets
before tilt, ripple, notch and value replacements. Qt admits this option only
for flat synthetic baselines and rejects imported-baseline requests/envelopes
that enable it. Capture-indexed ChaCha8 streams preserve repeatability and gaps;
the designer never consumes simulation RNG state. The existing saved envelope
retains deviation and seed, with absent options preserving legacy behavior.
See [Designer workflow](user/measurement-inputs/rxmer-designer.md).

### Update failure diagnostics

The Qt update adapter builds native Windows path components and normalizes
installer arguments before MSI handoff. Rust owns bounded installer-log reads,
UTF-16 decoding, user-profile-path redaction and issue report construction. QML
handles the explicit clipboard action and opens the fixed GitHub form; the user
reviews and submits it. Logs are never embedded in URLs or workbench JSON.

### Receiver soft-decision presentation

The Qt Rust adapter projects retained LLRs into bounded histogram bars and
min/max decoder-index groups, and computes selected-symbol Voronoi regions
from existing constellation references. QML renders these in Symbol Decisions,
Bit Confidence and Decoder Input tabs. Endpoint counts preserve the distinction
between demapper limits and the display range. No hard decisions feed the FEC
engine, no LLRs are synthesized, and no saved-workbench/API schema changes.

### Guarded development disk cleanup

The Linux test fixture isolates process enumeration on shared runners while exercising actual kernel file descriptors on its own child. The distributed cleanup tool scans the full host inventory.

The standalone Linux development tool `tools/maintenance/disk_cleanup.py` owns
explicit-scope cache discovery, including a mode for individual ELF test binaries identified by Cargo unit fingerprints. The same owner handles read-only previews, opt-in deletion and audit
reports. It needs only the standard library and Git. It runs independently of simulation, Qt, Python bindings and sibling repositories. Cargo profile-root executables, Git/source work, deliverables,
SDKs and source caches remain outside removal. Active-use, Git/ignore,
marker/lock, symlink, keep-path and artifact checks precede deletion; state and
preserved-file fingerprints are verified afterwards. Reports distinguish skipped
paths and partial failure from successful removal. See the
[design](development/features/disk-cleanup/design.md),
[requirement](requirements.md#req-maint-clean-01) and
[user commands](user/disk-cleanup.md).
The Git push helper can delegate checkout-local debug test cleanup to this same
owner after Git preflight and before validation or a release version edit.
The build-only and all-cache modes reuse this owner for Cargo unit identification,
process visibility, Cargo locks and previews. All-cache mode also selects the
existing release, editor and user cache families. Extra targets and environment
search roots remain explicit.
The discoverable [cleanup skill](../skills/disk-cleanup/SKILL.md) guides selection,
preview, preservation and reporting without expanding the user's cleanup scope.

### Development checkout environment

The [development installer](../scripts/install-development.sh) owns optional
global Git configuration for the invoking user. After checkout registration, `--git-defaults`
sets shared preferences including the vi commit editor and `--configure-git` includes personal identity.
The independent `--github-auth` option delegates GitHub.com login and HTTPS
credential handling to GitHub CLI after setup. MERLIN never collects tokens.
See [DEV-01](development/checklist.md#task-dev-01).

The [registration helper](../tools/development/project_environment.py) owns
MERLIN_PROJECT_ROOT exports and marked user Bash blocks; install.sh dispatches
environment-only requests and successful development setup invokes registration.
Build/runtime discovery stays independent. See the [user contract](development/project-environment.md)
and [design](development/features/project-environment/design.md).

### Numerical configuration editors

Qt configuration windows share scalar Parameter, Value and Unit columns. Repeated records use named property columns keyed to their original draft records. The direction adapters retain draft identity, native validation, acceptance and persisted settings. [Editor inventory](development/features/configuration-grids/design.md) · [REQ-UIGRID-01](requirements.md#req-uigrid-01) · [UIGRID-01](development/checklist.md#task-uigrid-01).

Every downstream and upstream frequency-allocation editor offers Hz, kHz and MHz
through the Unit column or the associated interval controls. Unit selection is a
presentation conversion and preserves exact integer-Hz coordinates and Rust
admission. The shared [unit picker](../apps/qt/qml/shared/components/FrequencyUnitPicker.qml)
owns the decimal conversion. [Requirement](requirements.md#req-ui-freq-units-01) ·
[Rollout and acceptance](development/checklist.md#task-ui-freq-units-01).

### Incremental PNM file admission

The shared canvas hint names the selected direction’s input families, including
upstream pre-equalization updates. The native adapter owns file classification.

The native input adapter classifies bounded file contents through the direction's
existing decoders. The desktop file coordinator captures the selected session
revision and prepares candidates away from the GUI thread. Only admitted
members may edit that revision. Existing editor sections own downstream
measurements. Upstream capture inspection retains originals independently of
executable UCD, grant and replay evidence. A file drop has no execution, save or
project-replacement side effects. The shared import dialog lays out Rust diagnostics in a
read-only grid with separate accepted and dropped values when both exist. Explicit File/Open and update recovery retain
their existing owners. [Admission and recovery design](development/features/pnm-drop/design.md) ·
[REQ-PNM-DROP-01](requirements.md#req-pnm-drop-01) ·
[WB-PNM-DROP-01](development/checklist.md#task-wb-pnm-drop-01).

## Platform/runtime lifecycle

<a id="platform-runtime-lifecycle"></a>

The [platform policy](../tools/development/platform-support.json) owns the
development, interpreter and native release baselines. Installers validate
hosts before mutation. Only development setup may apply a dated Ubuntu exception. The installed Qt updater accepts baseline packages on
explicitly supported Ubuntu hosts. Native bootstrap declarations that must
work independently are checked against the policy. Ubuntu setup uses the
installed binary package names for both apt provisioning and dpkg readiness.
[Adoption record](development/features/platform-lifecycle/design.md) ·
[REQ-PLATFORM-LIFECYCLE-01](requirements.md#req-platform-lifecycle-01) ·
[PLATFORM-LIFECYCLE-01](development/checklist.md#platform-lifecycle-01).

The [toolchain manifest](../rust-toolchain.toml) selects the exact stable
compiler, Cargo, rustfmt and Clippy for source builds. The root Cargo workspace
owns the minimum compiler declaration for its members. Independent Qt, Python
and external-consumer workspaces declare the same floor. Imported packages
retain their upstream metadata. The development policy test checks the pin
against Cargo metadata declarations and explicit native build selections.
Installed binding acceptance runs individual Rust references and the full
Python suite with separate finite time budgets under the native CI job limit.
Direct Rust reference processes and release wheels use Cargo's release
profile. Large parity reports retain field-level failure diagnostics.
Rust writes native reference JSON as UTF-8. The installed acceptance runner
reads it independently of the host code page. Original configuration text
embedded in a project retains its original UTF-8 bytes and line endings.
[Requirement](requirements.md#req-rust-toolchain-01) ·
[Acceptance](development/checklist.md#rust-toolchain-01).

The Python binding uses PyO3's CPython 3.12 limited API. Maturin packages one
native extension per x64 platform as `cp312-abi3`. A release builds on the
minimum platform and tests the identical archive on each supported CPython
minor. Package installation from a verified wheel requires only the matching
interpreter and pip. [REQ-PY-ABI3-01](requirements.md#req-py-abi3-01) ·
[PY-ABI3-01](development/checklist.md#py-abi3-01).

### Downstream CMTS configuration wizard

The inputs page validates on Next and has no Check button. Later pages require an explicit successful Check only after editing. Back preserves each page’s pending edits. Success highlights Next in place. Rejection displays the Rust diagnostic. The exclusions page presents each interval or individual carrier center and its display unit in one row. The density field explains the Rust pilot-placement parameter M and distinguishes additional pilots from the eight predefined PLC-neighborhood pilots. A red allocation strip and role-count grid use the same Rust DPD assignments. Edits and failed checks preserve the last checked strip and counts. A successful Check replaces both from one Rust report.

Each page checks the detached draft in Rust before advancing. Final admission
checks the actual TX configuration of every proposed profile and the association
of retained inputs before Apply. A fresh synthetic draft generates one locally
administered unicast address. Measured and restored identities retain their
original octets. Qt displays the affected setting and the Rust diagnostic.
[Requirement](requirements.md#req-ds-cmts-wiz-02) ·
[Acceptance](development/checklist.md#task-ds-cmts-wiz-02).

The downstream Workbench Configuration popup exposes **CMTS Wizard** in the
left secondary-action slot of its shared footer on both Run and Profiles.
The wizard, standard dialogs and Apply/Cancel footer use the same theme-owned
edge inset for corner actions, independent of the spacing between buttons.
Wizard parameter labels expose field help. Frequency editors convert display
units to exact integer Hz before calling the existing Rust admission operation.
The allocation chart draws protected carriers above the data background and
uses the available page area for a physical-frequency axis and labeled legend.
The Symbol timing page shows a compact readout for matched
interleaver latency after the last codeword cell is placed. The public Rust symbol
timing report uses the same branch delay as the running transmitter and receiver,
and the FFT-plus-prefix cadence. The wizard places the settings grid on the left and
its latency and symbol-clock values on the right, above both full-width plots.
At narrow widths these panels stack. The wizard presents the delay in
symbols and simulated microseconds. Echo protection stays on the timing plots. The final review exposes the
current draft’s complete modulation-profile catalog through **Export PNM**.
The Channel plan and PLC pages project the current draft through the native
coordinate operation. A shared responsive grid separates first/last carrier centers
from physical edges and FFT size from the active envelope count. Changing the
PLC reference keeps its physical placement. Draft refresh is read-only. Native placement tests bounded raster candidates in
order of distance from the selected PLC reference. The modulation page uses the
admitted DPD and the physical layout's complete scattered-pilot cycle to count
data cells by loading before FEC or NCP allocation.
Review uses responsive label/value groups and a secondary details view.
Removal confirmation stays in the primary review.
The Symbol timing page projects its draft through the Spectrum Analyzer timing
report and shares the same full-duration and enlarged usable-guard plots.
The native file owner timestamps a new manual draft once from the workstation
clock. Selecting measured geometry supplies the original capture timestamp.
The timestamp is provenance and has no editable UI field.
The downstream wizard edits a detached draft. The OFDM public API converts exact
carrier-center frequencies to physical bins, calls the existing continuous-pilot
planner and constructs OCD and DPD through their normal admission paths. The selected design and up to seven alternate loadings share one channel.
The native input adapter encodes all profile records in one CM-OSSI file with
a common grid and an ascending profile-ID order. Old single-profile recipes
omit the alternate list. Bandwidth figures apply to one profile at a time. The Qt
file coordinator inventories original inputs and stages explicit removals before
submitting a complete candidate to the existing project transaction. Only Apply
publishes accepted sections. The profile section embeds the original generated
binary and its editable recipe. Timing remains in the transmission section.
The same native decoder serves ordinary capture import and export verification.
[Requirements](requirements.md#req-ds-cmts-wiz-01) ·
[Delivery and evidence](development/checklist.md#task-ds-cmts-wiz-01).

### Downstream skip modulation

The CMTS wizard uses the CableLabs terms **Skip**, **MainModulation** and **SkipModulation**. The latter two are data QAM orders. The Rust profile owner anchors the pair at the first physical carrier of the selected range. Existing protected assignments keep precedence. The PLC DPD writer and receiver must encode and decode the alternating assignments within their existing packet budget. PNM carries the resulting per-carrier assignments. Qt edits the detached recipe and uses the same Rust validation and planning as Python. [CCAP-OSSI I18 §6.5.6.9.9, Table 181](https://account.cablelabs.com/server/alfresco/8a23d1b7-fbd5-4da0-b128-6da766fc9737#page=179) · [MULPI I25 §6.4.41, Table 70](https://account.cablelabs.com/server/alfresco/79935977-877b-4027-8f6f-7d739945e1d1#page=200) · [Requirement](requirements.md#req-ds-cmts-skip-01) · [Task](development/checklist.md#task-ds-cmts-skip-01).

## Downstream channel estimation designer

[REQ-DS-CED-01](requirements.md#req-ds-ced-01) assigns downstream recipe admission and the public design API to OFDM. Its channel filter owns centered FFT realization and continuous convolution. The native Python and Qt layers consume the same validated recipe, reference plane, preset registry, impulse, transfer and diagnostics. Immutable original H and its provenance remain separate from the designer's intended and applied response. Receiver decisions in MCE use received observations only. See the [model, limits and owner map](development/features/ds-channel-designer/design.md) and [dependency gates](development/checklist.md#task-ds-ced-a). Post-run compensation reads the static applied transfer and a complete retained pilot snapshot. Synthetic recipes use versioned JSON. The [deferred PNM export task](development/checklist.md#task-ds-ced-pnm) belongs to the PNM adapter and requires independently verified wire vectors.

## Upstream CMTS wizard

The [seven-page editor](../apps/qt/qml/upstream/UpstreamCmtsWizard.qml) owns the draft. Its [Qt adapter](../apps/qt/src/upstream/workbench/wizard.rs) prepares a detached candidate on a worker through the upstream public API. Rust owns admission, bounded projections and effective configuration. The existing session stays authoritative until Apply. See the [page and owner map](development/features/upstream-cmts-wizard/design.md), [requirement](requirements.md#req-us-cmts-wizard) and [delivery gates](development/checklist.md#us-cmts-wizard).

The Symbol timing page reads the inclusive frame-length limits from the checked Rust waveform. A circular help button opens a read-only grid for that channel. The same PHY rule admits the frame length and supplies its displayed bounds.

The burst-profile editor explains frequency overrides for the IUC being edited. Read-only help uses the same field descriptions as the row editors. The Basic profile builder owns interval and loading validation. On the grants page the labels and scalar editors share help describing the frame count within a grant and the number of grant repetitions. The checked plan remains the source of the total scheduled frame count.

### Editing upstream configuration tabs

[OfdmaWorkspace](../apps/qt/qml/upstream/OfdmaWorkspace.qml) routes each Basic tab to the corresponding page of the [CMTS wizard](../apps/qt/qml/upstream/UpstreamCmtsWizard.qml). The workspace keeps the plots read-only. The wizard reloads the current recipe, resolves the inspected IUC by identifier and requests the existing native check. Review uses the scheduled allocation. Only Apply replaces the session. Advanced retains the separate channel, profile and grant editors for independent settings.

[Requirement](requirements.md#req-us-tab-edit-01) · [Task](development/checklist.md#task-us-tab-edit-01) · [Owner map](development/features/upstream-cmts-wizard/design.md#editing-upstream-configuration-tabs)

### Upstream symbol timing and echo protection

The [Symbol timing page](../apps/qt/qml/upstream/WizardSymbolTiming.qml)
(step 3 of 7) keeps the prefix, roll-off and symbols-per-frame controls and
frame-length help. Two consecutive **CM transmit windows** share a time axis.
A second plot enlarges the boundary where the first tail overlaps the second prefix.
The downstream [CMTS wizard](../apps/qt/qml/downstream/configuration/cmts/CmtsWizard.qml)
and [cable echo panel](../apps/qt/qml/downstream/instruments/spectrum/SymbolTimingPanel.qml)
provide the visual model. The shared chart renderer uses the upstream clock,
FFT, prefix and taper. Downstream interleaver latency has no role here.

The [upstream waveform](../crates/ofdma/src/configuration/waveform.rs) owns timing.
The [CM transmit window](../crates/ofdma/src/signal_processing/transmit_window.rs)
supplies the actual coefficients used by [burst assembly](../crates/ofdma/src/transmitter/assembly.rs).
The [Qt adapter](../apps/qt/src/upstream/workbench/wizard/timing.rs) reads the coefficients through `merlin::upstream` and bounds each plot to 550 sample points. The wizard labels
the source as draft or checked. An invalid edit leaves the last checked data
identifiable and never replaces the active simulation. No transmission is needed.

The usable flat guard is the cyclic prefix remaining after the overlap.
It gives an ideal delay budget for a micro-reflection. The cable estimate
distinguishes the extra signal path from the one-way separation inferred
from an out-and-back reflection. Velocity factor affects only distances.
This estimate assumes uniform propagation and zero reserved timing margin.
It cannot predict echo strength, decoding success or maximum plant length.

[Requirement](requirements.md#req-us-symbol-timing-01) ·
[Task](development/checklist.md#task-us-symbol-timing-01) ·
[Design and PHY basis](development/features/upstream-cmts-wizard/design.md#upstream-symbol-timing-and-echo-protection)

### Regional upstream wizard planning

The Basic geometry owner admits optional operating-region constraints and supplies raster-aligned initial placements. A missing region preserves legacy source identity. Detached Qt preparation projects effective RF spans, per-IUC loading, pilot cells and execution-plan counters. The review dashboard lays out checked channel settings, RF ranges, throughput estimates and grant timing as labelled values and each advertised IUC as one table row with its scheduling status, modulation and pilot patterns. Native plan duration and meaningful bits own the estimated rate. See the [design](development/features/upstream-cmts-wizard/design.md#regional-channel-and-review-enhancements), [requirement](requirements.md#req-us-cmts-wizard) and [tasks](development/checklist.md#task-usw-enh-a).

#### FM exclusion in the upstream channel plan

The Basic [geometry owner](../crates/ofdma/src/configuration/builder/geometry.rs) plans the US FM preset on the original carrier grid. It expands the protected physical interval symmetrically in integer Hz and trims adjacent eligible runs to complete minislots. Existing exclusions and unused intervals bound those runs. A conflict is reported before submission. The [wizard](../apps/qt/qml/upstream/UpstreamCmtsWizard.qml) keeps the preview separate from manual rows and materializes one ordinary exclusion for Check. Apply retains only checked Basic bytes. Reopening treats saved rows as explicit input because the source has no preset identity. No measured or canonical source is rewritten. [Requirement](requirements.md#req-us-fm-01) · [Delivery](development/checklist.md#task-us-fm-01) · [Owners and evidence](development/features/upstream-cmts-wizard/design.md#fm-exclusion)

#### Upstream bandwidth lock

The [Channel plan editor](../apps/qt/qml/upstream/UpstreamCmtsWizard.qml) owns an optional draft-only width in whole Hz. The last edited carrier bound anchors width edits. On Check the wizard can offer the largest contiguous whole-minislot span inside the entered interval and physical split. It uses the native regional catalog, rounds inward, prefers the selected bound and requires confirmation before replacing either bound and checking again. The opposite bound follows by addition or subtraction on the original half-open center interval. This requested width is distinct from checked encompassed bandwidth after edge exclusions. The draft omits empty interval placeholders and identifies incomplete rows before the native preview and Check. The existing Rust geometry, FM and admission owners remain authoritative. [Requirement](requirements.md#req-us-obw-01) · [Task](development/checklist.md#task-us-obw-01) · [Design](development/features/upstream-cmts-wizard/design.md#bandwidth-lock)

### RxMER Designer modulation overlays

The downstream Designer reads resolved carrier roles from the accepted profile catalog. The upstream Designer reads advertised profiles and their original physical minislot coordinates from the accepted configuration. The native adapters project frequency and loading for display independently of run selection. Measurement association and the original bytes remain owned by each direction's capture input. The shared plot clips stepped traces to the measured RF viewport, places configured loading at the ideal AWGN Shannon minimum on the same dB axis as RxMER and keeps gaps visible. Checkbox state belongs to the open desktop session. See [requirements](requirements.md#req-rxmer-overlay), [reuse assessment](development/features/rxmer-designer/design.md#modulation-overlay-owners) and milestones [A](development/checklist.md#task-rxmer-overlay-a) · [B](development/checklist.md#task-rxmer-overlay-b) · [C](development/checklist.md#task-rxmer-overlay-c) · [D](development/checklist.md#task-rxmer-overlay-d) · [E](development/checklist.md#task-rxmer-overlay-e).

The [Shannon overlay revision](development/checklist.md#task-rxmer-overlay-f) uses the native gross bits per data cell. Rust supplies the ideal bound once per loading. The shared chart fits checked, visible steps and both measurement curves in one dB coordinate system.
The DS performance report, US performance report, and compatible historical comparison use the same DSP bound. Historical floors follow each frozen run’s scheduled loading and RF coordinates. Pure loading, resource-allocation and pilot maps retain their configuration units.

## Scientific FEC impairment benchmark

[REQ-FEC-BENCH-01](requirements.md#req-fec-bench-01) uses the production downstream channel and upstream scheduled-burst engines to characterize profile and IUC outcomes against configured RxMER. Rust owns impairment synthesis, coding, receiver MER and independent bit comparisons. The benchmark driver owns scenario selection, bounded execution, checkpoints and report collection. Versioned baseline comparison, plotting and routine QA consume those reports. The [methodology and owner map](development/features/fec-benchmark/design.md) and [milestones](development/checklist.md#scientific-fec-impairment-benchmark) distinguish extended characterization from smoke and regression.

Revision: 2026-12-18. [Installed replay](development/checklist.md#task-fec-bench-win) keeps comparison ownership in the benchmark drivers. Native parity records the candidate environment and the workflow retains both scientific streams even on failure. The [bounded grid check](development/features/fec-benchmark/design.md#reproduction-before-changes) verifies the archived grid before comparing cosine targets.

The [report presentation](development/checklist.md#task-fec-bench-theme) uses one plotting style owner across flat and impaired cases. The light and dark renderings share measurements, scales and annotations. Documentation selects the image using the reader’s color preference. Recorded system information belongs to the experiment. See [REQ-FEC-BENCH-01](requirements.md#req-fec-bench-01).

## CPU FEC performance

[REQ-CPU-FEC-01](requirements.md#req-cpu-fec-01) extends the [scientific benchmark](#scientific-fec-impairment-benchmark) with a separate local timing experiment. The [owner map](development/features/cpu-fec/design.md) identifies the reference, measurement boundaries and candidate changes. Rust owns coding and receiver decisions. Tools measure the same release builds and require matching source comparisons, failure classifications, iteration histories and bit decisions before interpreting time. Production has no FEC bypass or timing observer. Worker experiments process only independent inputs in bounded batches. Job-local scratch must stay outside the scientific state transferred at cancellation, pause and rollback. No changes to consumers, lockfiles, persisted models or the accepted 2,852 trials are permitted.

The [upstream grant owner](../crates/ofdma/src/grant/codecs.rs) retains at most three private matrix, plan and decoder sets per serial job. Validated settings update each operation. The [sparse encoder](../crates/fec-codec/src/sparse_encoder.rs) builds a single mother word and shortening moves its parity. The [downstream BCH implementation](../crates/fec-codec/src/bch.rs) derives its packed recurrence from the original generator and even syndromes from binary-field squaring. Standalone benchmark observers are confined to temporary source snapshots and test harnesses. See [measured resource and execution tradeoffs](development/features/cpu-fec/report.md) and [open archive gate](development/features/cpu-fec/design.md#cpu-fec-10).

## Upstream scientific replay

[REQ-US-AUDIT](requirements.md#req-us-audit) traces the [open CPU qualification](development/checklist.md#task-cpu-fec-10) through [matched executions](development/features/upstream-audit/design.md). The existing benchmark owns acceptance. Local snapshot probes observe ordered FP64 data at transform, channel, decision and decoder boundaries. A separate test process selects userspace and math symbols. The production engine, external dependencies and archived inputs remain unchanged.
