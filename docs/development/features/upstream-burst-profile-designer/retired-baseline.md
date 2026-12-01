# Retired manual designer baseline

Historical working-tree snapshot from immediately before the change in direction.
The three sections below preserve the original proposed architecture, eight
requirements and six unchecked tasks. Status statements describe that earlier
checkpoint. Relative links have been adjusted to their new location. The
[simplified configuration plan](../simplified-ofdma/design.md) governs delivery.


### Planned IUC Burst Profile Designer

The [Phase 1 design review](design.md)
proposes replacing only the generic IUC / Burst Profiles window. Implementation
is pending initial user approval. Existing UCD, MAP, main-canvas and scientific
behavior remain the accepted implementation. The full-FFT overview, linked
logical groups/physical spans, selected-group editor, native resource preview,
summary and validation/diff footer must use bounded authoritative Rust data.

Existing `configuration/ucd` admission owns group expansion, loading/pattern
domains and physical holes. A proposed read-only typed metadata operation in
`crates/ofdma/src/api/profiles.rs`, exposed through the existing `merlin::upstream`
facade and native Python adapter, supplies source-group mappings and choices.
Existing public configuration admission and `resource_grid` can inspect isolated
candidate sessions; no second planner is proposed. The Qt direction owner keeps
frozen field bindings, exact identities, one bounded preview worker and atomic
Apply. Preview must preserve the accepted controller, effective runtime policies,
source/RNG/results, canonical key and separate Downstream lifecycle. Original
JSON/provenance and Rust/Python saved-project compatibility remain authoritative.
Viewed IUC and scheduled Run IUC are distinct; unsupported measured editing,
grant/IUC combinations and unestablished RF reference remain explicit.

Requirements: [REQ-IUC-01](../../../requirements.md#req-iuc-01),
[REQ-IUC-02](../../../requirements.md#req-iuc-02), [REQ-IUC-03](../../../requirements.md#req-iuc-03),
[REQ-IUC-04](../../../requirements.md#req-iuc-04), [REQ-IUC-05](../../../requirements.md#req-iuc-05),
[REQ-IUC-06](../../../requirements.md#req-iuc-06), [REQ-IUC-07](../../../requirements.md#req-iuc-07),
[REQ-IUC-08](../../../requirements.md#req-iuc-08).
Delivery: [IUC-UI-01](../../checklist.md#task-iuc-ui-01),
[IUC-UI-02](../../checklist.md#task-iuc-ui-02),
[IUC-UI-03](../../checklist.md#task-iuc-ui-03),
[IUC-UI-04](../../checklist.md#task-iuc-ui-04),
[IUC-UI-05](../../checklist.md#task-iuc-ui-05) and
[IUC-UI-06](../../checklist.md#task-iuc-ui-06).
Each major milestone requires an actual inspected 1600×900 Qt PNG and explicit
user review under the [visual checkpoint contract](visual-review.md)
before the next milestone starts. All six tasks remain open at design review.

## Upstream IUC Designer requirements

These Phase 1 requirements extend the accepted upstream workbench. They are
planned obligations, not claims of implemented APIs/UI. The
[design](design.md) records
source mapping, public API assessment, file owners and focused acceptance.
All rows use the [planned designer architecture](../../../architecture.md#planned-iuc-burst-profile-designer).

| Stable requirement / observable obligation | Implementation owner and required acceptance | Official tasks |
| --- | --- | --- |
| <a id="req-iuc-01"></a>**REQ-IUC-01**: The designer MUST expose actual selected-preset/channel metadata, configured IUC inventory, source groups/order and Rust-provided logical/physical mapping across the full FFT. Viewed IUC MUST remain distinct from Run IUC. Missing RF reference MUST remain explicit. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); existing `configuration/ucd` and proposed `api/profiles.rs` metadata, Qt profile components. Both real numerologies, multiple IUCs, source holes/zero loading, exact labels, unknown/non-data/typed-only cases, view-selection isolation. | [IUC-UI-01](../../checklist.md#task-iuc-ui-01), [IUC-UI-02](../../checklist.md#task-iuc-ui-02), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |
| <a id="req-iuc-02"></a>**REQ-IUC-02**: Overview/detail navigation and grid/cell inspection MUST retain original coordinates and authoritative roles, with bounded queries and distinctly labelled viewport/full-grant metrics. QML MUST NOT reconstruct pilots, resource mapping or capacity. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); existing public resource-grid owner and QML renderer, proposed metadata projection. Existing 16,384 public / 4,096 Qt cell policies, full/detail navigation, gaps, six roles, absent metadata, pointer/keyboard and pressure tests. | [IUC-UI-02](../../checklist.md#task-iuc-ui-02), [IUC-UI-04](../../checklist.md#task-iuc-ui-04), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |
| <a id="req-iuc-03"></a>**REQ-IUC-03**: Editing MUST target existing frozen source groups using native domains and full admission, preserve `additional_minislots` semantics, and synchronize graphical/table/editor selection. Invalid coverage/pattern/family edits MUST be explained without silent repair or structural changes. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); existing draft field bindings/merge and native configuration owner, planned group editor. Valid/invalid coupled edits, exact paths after IUC switches, source preservation and retained rejected proposals. | [IUC-UI-03](../../checklist.md#task-iuc-ui-03), [IUC-UI-04](../../checklist.md#task-iuc-ui-04), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |
| <a id="req-iuc-04"></a>**REQ-IUC-04**: Candidate validation/preview MUST use public Rust operations without changing the accepted configuration, active identity, source/RNG, results, simulation lease or other direction. Stale/late responses MUST NOT publish or enable Apply. Accepted state MUST remain runnable before Apply. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); planned separate bounded profile-preview owner over existing public admission/grid. Identity/revision/viewport ordering, actual run while previewing, one-worker/admission/cancel/busy and unchanged subsequent-run tests. | [IUC-UI-04](../../checklist.md#task-iuc-ui-04), [IUC-UI-05](../../checklist.md#task-iuc-ui-05), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |
| <a id="req-iuc-05"></a>**REQ-IUC-05**: A native read-only leaf diff and guarded Apply/Cancel MUST preserve unrelated full-document fields, optional/null data, original bytes/hash/capture associations and effective runtime/observation settings. Edited saved projects MUST remain usable by Rust and native Python without conversion. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); existing document/project owners and `from_edited_document`, planned diff/controller. Native pending/accepted/rejected/stale/cancel behavior, old/new overlap and UI-produced saved-project settings/run parity through both languages. | [IUC-UI-03](../../checklist.md#task-iuc-ui-03), [IUC-UI-05](../../checklist.md#task-iuc-ui-05), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |
| <a id="req-iuc-06"></a>**REQ-IUC-06**: New shared inspection capabilities MUST land in the typed high-level Rust API first, with matching native Python semantics and independently verified ownership/errors/bounds before Qt consumption. Existing public imports/behavior and tests MUST remain compatible. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); proposed public profile metadata and Python adapter, existing operation matrix and boundary guard. Direct Rust/native exports, actual installed-wheel parity, unchanged run/source, affected compatibility and Qt registration checks. | [IUC-UI-02](../../checklist.md#task-iuc-ui-02), [IUC-UI-04](../../checklist.md#task-iuc-ui-04), [IUC-UI-05](../../checklist.md#task-iuc-ui-05), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |
| <a id="req-iuc-07"></a>**REQ-IUC-07**: Each UI milestone MUST produce an actual Qt/QML PNG from real example data under `docs/development/local/ui-review/`, normally at 1600×900. Layout/readability/scaling/design consistency MUST be inspected and reported with paths/limitations. Completion and the next major milestone MUST wait for explicit user review/approval. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); [visual-review contract](visual-review.md), native capture and review records. Preserve executable/input hashes, dimensions/theme/scaling, implemented-versus-baseline status, agent inspection and user approval separately. | [IUC-UI-01](../../checklist.md#task-iuc-ui-01), [IUC-UI-02](../../checklist.md#task-iuc-ui-02), [IUC-UI-03](../../checklist.md#task-iuc-ui-03), [IUC-UI-04](../../checklist.md#task-iuc-ui-04), [IUC-UI-05](../../checklist.md#task-iuc-ui-05), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |
| <a id="req-iuc-08"></a>**REQ-IUC-08**: Phase 1 MUST use existing theme/components, readable responsive/high-DPI layout and bounded presentation. UCD, MAP, the main diagram, downstream functionality, scientific rules and serialization schema MUST retain their existing behavior. Structural group editing, arbitrary carrier painting and future phases MUST remain unavailable. | [Architecture](../../../architecture.md#planned-iuc-burst-profile-designer); Qt profile components and existing presentation owners. Dark/light/narrow/scaled screenshots, real keyboard/pointer actions, Apply/Cancel footer, named domain/presentation constants, unchanged UCD/MAP/downstream and relevant regression checks. | [IUC-UI-01](../../checklist.md#task-iuc-ui-01), [IUC-UI-02](../../checklist.md#task-iuc-ui-02), [IUC-UI-03](../../checklist.md#task-iuc-ui-03), [IUC-UI-06](../../checklist.md#task-iuc-ui-06). |

## Upstream IUC Designer

Phase 1 only; [source review and proposed design](design.md).
All major milestones require an inspected actual Qt PNG and user approval under
the [visual checkpoint contract](visual-review.md).
This section owns the status; completed backend/UIU history is unchanged.

<a id="task-iuc-ui-01"></a>
- [ ] **IUC-UI-01** Review sources, propose the full-channel design and approve it.
  Requirements: [REQ-IUC-01](../../../requirements.md#req-iuc-01), [REQ-IUC-07](../../../requirements.md#req-iuc-07), [REQ-IUC-08](../../../requirements.md#req-iuc-08).
  Dependencies: UIU-US-01, UIU-API-02, UIU-QA-01.
  Architecture: [planned designer](../../../architecture.md#planned-iuc-burst-profile-designer).
  Acceptance: inspected source/JSON mapping, wireframe/interactions, public API
  reuse/gaps, frozen draft/preview/diff lifecycle, file ownership, detailed tests,
  risks and six dependency-ordered milestones; actual 1600×900 baseline PNGs from
  both real examples, inspected and presented for initial user design approval.
  Progress: source/design review and native baseline prepared; user approval pending.
  [Review evidence](validation.md).

<a id="task-iuc-ui-02"></a>
- [ ] **IUC-UI-02** Implement the read-only graphical profile workspace.
  Requirements: [REQ-IUC-01](../../../requirements.md#req-iuc-01), [REQ-IUC-02](../../../requirements.md#req-iuc-02), [REQ-IUC-06](../../../requirements.md#req-iuc-06), [REQ-IUC-07](../../../requirements.md#req-iuc-07), [REQ-IUC-08](../../../requirements.md#req-iuc-08).
  Depends on: IUC-UI-01, including explicit design approval.
  Architecture: [planned designer](../../../architecture.md#planned-iuc-burst-profile-designer).
  Acceptance: typed native profile metadata and Rust/native Python parity before
  Qt use; full FFT/holes, real groups/IUCs, selected-group inspection, bounded grid
  reuse and navigation, no accepted mutation, current native PNGs and approval.
  [Owners and test plan](design.md#component-and-reuse-audit).

<a id="task-iuc-ui-03"></a>
- [ ] **IUC-UI-03** Enable selection and editing of existing profile groups.
  Requirements: [REQ-IUC-03](../../../requirements.md#req-iuc-03), [REQ-IUC-05](../../../requirements.md#req-iuc-05), [REQ-IUC-07](../../../requirements.md#req-iuc-07), [REQ-IUC-08](../../../requirements.md#req-iuc-08).
  Depends on: IUC-UI-02, including visual approval.
  Architecture: [planned designer](../../../architecture.md#planned-iuc-burst-profile-designer).
  Acceptance: native choices/labels, selected strip/table/editor synchronization,
  frozen exact paths, staged modulation/pilot/additional-count changes, no silent
  repair or structural editing, unaffected source/policies, native PNGs and approval.

<a id="task-iuc-ui-04"></a>
- [ ] **IUC-UI-04** Validate candidates and preview authoritative resources.
  Requirements: [REQ-IUC-02](../../../requirements.md#req-iuc-02), [REQ-IUC-03](../../../requirements.md#req-iuc-03), [REQ-IUC-04](../../../requirements.md#req-iuc-04), [REQ-IUC-06](../../../requirements.md#req-iuc-06), [REQ-IUC-07](../../../requirements.md#req-iuc-07).
  Depends on: IUC-UI-03, including visual approval.
  Architecture: [planned designer](../../../architecture.md#planned-iuc-burst-profile-designer).
  Acceptance: one independently admitted preview worker, public native admission
  and grid, current revision/context, real rejection diagnostics, still-runnable
  accepted owner, no source/RNG/result/other-direction mutation, cancel/busy/stale
  and retention bounds, actual valid/invalid preview PNGs and approval.

<a id="task-iuc-ui-05"></a>
- [ ] **IUC-UI-05** Complete native JSON diff and Apply/Cancel transactions.
  Requirements: [REQ-IUC-04](../../../requirements.md#req-iuc-04), [REQ-IUC-05](../../../requirements.md#req-iuc-05), [REQ-IUC-06](../../../requirements.md#req-iuc-06), [REQ-IUC-07](../../../requirements.md#req-iuc-07).
  Depends on: IUC-UI-04, including visual approval.
  Architecture: [planned designer](../../../architecture.md#planned-iuc-burst-profile-designer).
  Acceptance: exact same-candidate leaf diff, scoped cancel and stale rejection,
  queued/accepted/rejected Apply, old state retained on failure, complete unrelated
  source/provenance and effective-policy preservation, edited saved-workbench
  Rust/native Python run parity, transaction PNGs and approval.

<a id="task-iuc-ui-06"></a>
- [ ] **IUC-UI-06** Accept Phase 1 and reconcile guides and regression evidence.
  Requirements: [REQ-IUC-01](../../../requirements.md#req-iuc-01), [REQ-IUC-02](../../../requirements.md#req-iuc-02), [REQ-IUC-03](../../../requirements.md#req-iuc-03), [REQ-IUC-04](../../../requirements.md#req-iuc-04), [REQ-IUC-05](../../../requirements.md#req-iuc-05), [REQ-IUC-06](../../../requirements.md#req-iuc-06), [REQ-IUC-07](../../../requirements.md#req-iuc-07), [REQ-IUC-08](../../../requirements.md#req-iuc-08).
  Depends on: IUC-UI-05, including visual approval.
  Architecture: [planned designer](../../../architecture.md#planned-iuc-burst-profile-designer).
  Acceptance: full relevant feature/crate/Qt/QML/native public API/persistence
  coverage, unchanged UCD/MAP/downstream behavior, scoped scientific reference
  checks, boundary/format/Clippy, both themes/narrow/high-DPI actual renders,
  complete documentation/traceability, final visual approval and honest limits.
  Follow the existing three-level strategy; do not infer installed/hosted acceptance.
