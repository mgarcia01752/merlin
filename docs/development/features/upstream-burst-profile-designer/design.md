# Upstream IUC / Burst Profile Designer — Phase 1 review

> **Superseded on December 1, 2026.** The [simplified OFDMA plan](../simplified-ofdma/design.md) replaces this proposal. The following text records the earlier review. Its pending approvals and six designer tasks are retired. The source audit and native baseline captures remain historical evidence.

Status: **design proposed; implementation and user approval pending**.
Reviewed on December 1, 2026 against master `546f6563`. The
[instruction source](request.md) requires review before implementation; the
[visual checkpoint contract](visual-review.md) requires user approval between
major milestones. The official status owner is the
[IUC checklist](../../checklist.md#upstream-iuc-designer); the
[requirements](../../../requirements.md#upstream-iuc-designer-requirements) and
[architecture](../../../architecture.md#planned-iuc-burst-profile-designer)
remain canonical. None of the proposed APIs or components below exists yet.

## IUC-UI-01 — Current implementation and source mapping

`BurstProfilesDialog.qml` specializes `UpstreamConfigurationDraftDialog.qml`.
It renders one scheduled-data IUC selector and integer fields for every existing
group in every burst of the selected preset. It has no frequency overview,
graphical group selection, constrained modulation/pilot choices or candidate
grid preview. UCD and Grants use the same generic form and stay unchanged.

Native `Model::begin_draft("profiles")` captures a unique token and canonical
session/generation. `drafts/fields.rs::Binding::Profile` freezes the preset,
burst and group indices. `fields::merge` accepts changed-only exact strings,
clones the full typed document and rolls back parsing/index failures. The worker
uses public configuration admission before atomic acceptance. Existing token,
stale, cancellation, provenance and foreign-direction tests remain in place.
Measured configurations are deliberately read-only in this editor.

### Source path / UI ownership

Let P be the original index selected by `selected_preset`, B the original burst
index identified by its IUC, and G its original group index. These indices are
captured when opening the draft; changing a viewed selection never retargets
pending edits.

| Exact source path | Existing Rust owner | Proposed Phase 1 interaction |
| --- | --- | --- |
| `/selected_preset`, `/presets/P/id` | `ConfigurationDocument`, `ConfigurationPreset` | Read-only preset context. Preset changes remain in the existing UCD window. |
| `/presets/P/channel/upstream_channel_id` | `OfdmaChannel` | Read-only channel identity, distinct from ifIndex. |
| `/presets/P/channel/{subcarrier_spacing_khz,subcarrier_zero_hz,encompassed_bandwidth_hz,excluded_bands,unused_bands,frame_symbols}` | `OfdmaChannel` and its admitted waveform | Read-only header/overview; no UCD edits. |
| `/presets/P/channel/bursts/B/iuc` | `BurstDescriptor` | Select the viewed descriptor without changing its identity. Non-data descriptors remain inspection only. |
| `/presets/P/channel/bursts/B/data_profile/G/modulation_index` | `ProfileGroup`, projected `Minislot::loading` | Edit the existing group's source index using native choices/labels. |
| `/presets/P/channel/bursts/B/data_profile/G/pilot_pattern` | `ProfileGroup` and channel-wide admission | Edit its source pattern using native choices; full validation remains authoritative. |
| `/presets/P/channel/bursts/B/data_profile/G/additional_minislots` | `ProfileGroup` | Preserve the serialized additional count. Display total length from Rust; never silently rebalance neighbouring groups. |
| `/simulation/selected_iuc` | `RunSettings`, assignment admission | Separate **Run IUC**. Only an explicit **Use this IUC for simulation** action stages this edit. |
| `/simulation/minislots`, `/presets/P/{assignment,map,probe_map}` | Existing grant/configuration owners | Read-only context; no grant replacement, sorting or invented allocation. |
| All other represented fields, optional/null values and original source/captures | Full document and native project/session owners | Preserve through clone/changed-only merge. No replacement schema or independent JSON editor. |

### Verified example facts

The workbench `configuration.json` files are byte-identical to the corresponding
`examples/cli/upstream/us-25khz.json` and `us-50khz.json`. Each contains one
selected preset, channel 1, assigned data IUCs 5 and 13, and run IUC 5.

| Source example | FFT bins / spacing | Encompassed bandwidth | Source bands | IUC 5 groups in order |
| --- | --- | --- | --- | --- |
| `ideal-25khz/configuration.json` | 4096 / 25 kHz | 20 MHz | Excluded 0–255 and 1056–4095; unused 384–1055 | `(4,8,3)`, `(0,0,1)`, `(6,8,1)` |
| `ideal-50khz/configuration.json` | 2048 / 50 kHz | 20 MHz | Excluded 0–127 and 528–2047; unused 192–527 | `(4,1,7)` |

Each tuple is **modulation index, pilot pattern, additional minislots**. The
25 kHz source has group lengths 4, 2 and 2; the 50 kHz source has one length-8
group. These are fixture facts, never renderer assumptions. Source loading 4
means four data bits/cell (16-QAM), loading 6 means six (64-QAM), loading 2 is
QPSK and loading 0 is zero loaded. Do not copy the conceptual prompt's illustrative
64/256-QAM labels onto the actual 4/6 source indices.

Both sources explicitly configure carrier-zero frequency 0 Hz. That is a model
origin, not evidence of a measured absolute RF channel. Use original physical
carrier indices as the primary axis for these examples, with spacing and
configured model origin labelled separately. Nonzero configured frequency may
support a clearly labelled configured-frequency axis; missing or unsupported
reference context must never be replaced by an invented RF origin. The full
FFT/sample-clock span, configured encompassed bandwidth and occupied minislot
resources are three different extents.

### Scientific ownership and constraints

`OfdmaChannel::validate` derives an ordered list of original physical minislot
starts after exclusions/unused bands. `project_internal` expands each group by
exactly `1 + additional_minislots` and uses those starts. The public immutable
`Profile::minislots()` retains physical first carriers, loading and pattern.
The new Rust projection must reuse that mapping; QML must not reconstruct it.

Existing source admission requires total group coverage to equal the physical
minislot inventory. Consequently, changing one length without compensating
existing groups is normally invalid. Keep the proposed edits visible and explain
the native error. Multiple deliberate edits to existing groups can validate
together; no automatic truncation, redistribution, Add/Split/Merge/Delete or
arbitrary carrier painting is allowed. Zero loading requires its zero pattern;
numerology-specific patterns and channel-wide pilot-family consistency remain
under the existing native validator, across all relevant IUCs.

Pinned source references remain with the existing
[configuration design](../ofdma/configuration.md#pinned-normative-references):
MULPI 3.1 I25 Tables 28/29 for represented source fields and PHY 3.1 I20 for
waveform/resource applicability. This review changes no normative interpretation,
scientific algorithm, supported pattern or PHY mode.

## Proposed full-channel layout and interaction

The first graphical checkpoint is read-only. The target is a large, resizable
designer window, initially about 1480×800 logical pixels on the 1600×900 review
desktop. These are presentation dimensions, not PHY limits. Use shared navy,
teal/cyan accents, rounded panels, readable text, action buttons, tooltip delay,
focus and dark/light theme conventions. UCD, MAP and the main diagram stay intact.

Propose a direction-owned transient Qt Quick `Window` for genuine independent
resizing and nonmodal inspection, composing existing themed controls,
`PresentationOwner` and `ApplyCancelFooter`. The main application owns it; its
native title close, Cancel and Escape share the same scoped cancellation path.
This is a presentation container, not another scientific session interface.
The proposed `BurstProfileDesignerDialog.qml` filename retains the dialog naming
convention while its root provides a resizable window. The current fixed-size
generic `WorkbenchDialog` remains the UCD/MAP owner.

During incremental delivery, keep the working numeric IUC entry available and
open the new workspace through a temporary **Graphical preview** action. The
read-only checkpoint must not remove the existing editing path. Switch the
normal IUC entry to the designer and remove that temporary action only after
IUC-UI-05 transaction acceptance and its review. Future edit/preview/Apply
actions stay visibly disabled until their owning milestones pass.

This text wireframe is a **proposed layout, not a rendered application image**:

```text
IUC / Burst Profile Designer                                      [Close X]
Preset (context) | Channel | Viewed IUC [source inventory] | Run IUC
Spacing | FFT | Encompassed bandwidth | Frequency-reference status
┌ FULL FFT OVERVIEW: excluded / unused / profile / selected grant ────────┐
│ Original indices 0 .................................... FFT length - 1 │
│                         [movable detail viewport]                      │
└───────────────────────────────────────────────────────────────────────┘
[Fit channel] [Fit group] [Zoom −] [Zoom +] [Reset]  viewport bounds
┌ LOGICAL GROUP STRIP + ORIGINAL PHYSICAL DETAIL ───────┬ GROUP EDITOR ──┐
│ Colored, length-proportional source groups           │ Group identity │
│ Original physical holes remain visible              │ Modulation     │
│ Selected group maps to one or more physical spans    │ Pilot pattern  │
│ Keyboard / pan / wheel navigation                   │ Additional     │
│ No fixed group or minislot population               │ Total length   │
└─────────────────────────────────────────────────────┴────────────────┘
┌ AUTHORITATIVE GRID: symbol X / physical carrier Y ────┬ CELL DETAILS ──┐
│ Bounded original-coordinate viewport                │ Source role    │
│ Data, complementary, known pilot, zero, excluded,    │ Group/minislot │
│ unallocated; group colors are a separate legend      │ Visit/bit refs │
└─────────────────────────────────────────────────────┴────────────────┘
Group summary (same selected row) | Viewport counts / grant capacity labels
Native candidate validation, stale state and preview identity
[Validate / Preview] [View JSON Changes]                [Apply] [Cancel]
```

The overview always represents the full configured FFT. It also marks the
encompassed/unused regions; it must not stretch the eight fixture minislots to
pretend they fill the FFT. A logical group strip and the original-coordinate
physical detail are linked but distinct: a group can map to multiple physical
spans around holes. Group colours communicate loading only; grid colours retain
the six existing resource roles. Keep text labels/patterns alongside colour.

Selecting a group or summary row updates the same native-identified selection.
Native values populate the selected-group editor. Navigation supports fit-channel,
fit-group, reset, pan, wheel zoom and keyboard equivalents; invalid viewport
requests preserve the last admitted view and show the error. The grid retains
symbol X / physical-carrier Y orientation and real cell inspection metadata.
Do not invent visit indices, gains, pilots or bit positions for absent visits.

At narrower sizes, stack the group editor below the detail panel and collapse
the summary by choice; scroll the content vertically while keeping validation
and Apply/Cancel visible. The plots retain bounded viewports instead of shrinking
every carrier into unreadable cells. Validate 1280×800 and 1600×900 at ordinary
scale, plus device-scale 1.5/2 and both themes at later checkpoints. The 25/50 kHz
views use the same components and independently sourced metadata.

## API assessment and minimal extension

Existing `Simulation::resource_grid(ResourceGridRequest)` already supplies
original-coordinate roles, pilot visits, gains, frame/grant bit offsets and
viewport counts. It inspects the configured base grant and selected IUC only;
it has neither source-group boundaries nor excluded-versus-unused source bands,
full profile choices, configured carrier-zero context or graphical edit domains.
Do not infer those from pixels or regenerate a ResourcePlan in Qt.

Propose one typed read-only public operation for this demonstrated consumer.
The following declarations are **design only, not available APIs**:

```rust
pub struct BurstProfileRequest {
    pub iuc: u8,
}
impl Simulation {
    pub fn burst_profile(
        &self,
        request: BurstProfileRequest,
    ) -> ApiResult<BurstProfileSnapshot>;
}
```

The owned snapshot includes accepted backend generation, preset/channel context,
viewed and scheduled IUC identities, assignment/inspection status, numerology,
explicit source bands and model-frequency reference, ordered source-index group
records, logical ranges, original physical spans/minislot starts and native
modulation/pilot/source-count edit domains. Domain choices are sourced from the
existing validation owner; full admission still decides cross-field validity.
Non-data/no-document/measured restrictions return explicit unavailable/read-only
metadata or structured errors; never invent editable groups. Counts and arrays
stay bounded by existing document/profile/minislot policies, with named projection
limits as necessary. Missing typed-only source groups cannot be reconstructed
by guessing from similar loading values.

Grant highlighting always names its IUC. A viewed profile different from Run
IUC is not scheduled in the accepted grant merely because it has the same
logical minislot indices. An optional inspection-only grid for that other IUC
is separately labelled as a preview, with its own correlated identity.

The scientific projection belongs in planned `crates/ofdma/src/api/profiles.rs`
and its configuration owner, re-exported by the existing `api/mod.rs` and thin
`merlin::upstream` wildcard facade. It contains no Qt or Python types. New native
Python wrapper/signature:

```python
# Proposed; not implemented.
simulation.burst_profile(iuc: int) -> merlin.upstream.BurstProfileSnapshot
```

Python calls the same typed operation, uses checked integer conversion and
structured exceptions, and returns an independently owned snapshot with matching
fields/export. It performs no scientific calculation. Both languages require
valid/invalid domain, source preservation, ownership, bounds and unchanged-run
checks before Qt adoption. Update the existing operation matrix; a stub or JSON
schema alone is not acceptance.

Proposed snapshot field groups (final names reviewed with the implementation):

| Record | Required typed content |
| --- | --- |
| `BurstProfileSnapshot` | Backend generation; original preset index/ID; upstream channel ID; viewed IUC and scheduled IUC; assignment/editability status; bounded configured-IUC inventory; channel metadata; ordered groups; native edit choices. |
| Channel metadata | FFT length, spacing in Hz, declared encompassed bandwidth in Hz, configured carrier-zero Hz with explicit model-reference semantics, excluded/unused inclusive bands and original physical minislot starts/width. |
| Group record | Original burst/group indices; source modulation/pattern/additional values; native modulation label/data bits; exact total count and logical range; bounded list of original physical spans; grant-selection metadata. |
| Edit choices | Modulation source index/label/loading; numerology-specific pilot source IDs and family descriptions; additional-count representable bounds. These are domains, not a promise that every choice validates with all other groups. |

Use existing integer widths and `Option` for unavailable observations instead of
invented sentinel frequencies/capacity. Native grouping/geometry/domain discovery
is the only addition: reuse existing public configured profiles/waveforms and
existing admission helpers. If shared domain constants/helpers are needed, keep
them beside the authoritative configuration validator and prove unchanged values;
do not copy a second set of scientific ranges into Qt or the Python wrapper.

### Candidate preview: reuse existing public composition

No second scientific candidate-planner API is justified initially. A native
draft worker can merge the exact staged changes into a full document clone,
then use public `Simulation::new`, `configure_document`, `set_options`,
`set_receiver_observation_policy`, the proposed `burst_profile` and existing
`resource_grid` on an isolated scratch session. Those operations admit/inspect
without running. Keep actual accepted runtime overrides and observations:
`PreparedSession::from_edited_document` already provides this preservation path;
the generic non-Designer draft currently takes defaults through `from_document`.
The new profile path must not discard the workbench's six-tap/saved run policies.

For a viewed IUC different from Run IUC, an explicit inspection-only copy may
select that IUC with the same configured grant and full native admission. Label
it **Preview IUC**, separately from the document's Run IUC. If assignment or
grant compatibility prevents that inspection, show the actual error; do not
invent a replacement grant or modify `/simulation/selected_iuc` in the candidate
diff. Only the explicit run-IUC action changes the proposed saved field.

The current `Pending::Edit` path temporarily takes the accepted controller;
it must not be reused unchanged for passive preview. Use one separately bounded
candidate-preview worker/owner, preserving the accepted controller, results,
simulation lease and identity. Opening/previewing must leave the accepted
configuration runnable. Actual run start may cancel/defer preview publication;
Apply remains gated against active work. Scratch configuration may allocate its
own backend generation, never replace the canonical application's active key.

The public grid limit is 16,384 cells/query. The current Qt grid owner deliberately
uses **4,096 cells/query** for simultaneous presentation copies. Reuse that
smaller policy: full-FFT overview uses compact source spans; detailed multi-symbol
views request bounded rectangles. Do not request a complete 4096×6 grid in one
Qt snapshot or increase the application limit to make a screenshot fit.

## Draft, preview, diff and acceptance lifecycle

```mermaid
flowchart LR
    A[Accepted immutable configuration] --> D[Frozen native draft]
    D --> E[Exact changed fields and revision]
    E --> V[Public Rust admission in isolated worker]
    V --> P[Bounded candidate metadata and resource grid]
    V --> J[Structured native leaf diff]
    P --> R[Visual and validation review]
    R --> G[Apply: recheck original token and generation]
    G --> C[Atomic canonical acceptance]
    D --> X[Cancel or stale: discard candidate only]
```

Capture `(draft token, base session, base generation, candidate revision, viewed
IUC, viewport sequence)` on every request/response. Represent wide identities as
exact strings. A late response never replaces a newer candidate or viewport.
Any accepted reconfiguration makes the draft stale, disables Apply and requires
reopening; switching a viewed IUC alone cannot retarget source bindings.

One draft and one candidate/result per direction, one in-flight preview and
finite typed/source/view/diff transport limits are admitted through existing
retention owners. Shared owners and simultaneous old/candidate copies remain
charged; native preparation scratch keeps its separately finite execution bounds.
QML strings/entries/open views remain logically bounded. Preserve the last good
preview on error but label its revision; it must not masquerade as the invalid
current proposal. Any field edit invalidates prior validation immediately.

Apply requires a valid current candidate and exact matching identity/revision,
then existing full admission/commit guards. It closes only after native Accepted;
rejection preserves edits, accepted source and results. Cancel/X/Escape discards
only this draft/preview, never calls simulation Stop or affects Downstream.
Starting an accepted run does not consume candidate data; it disables applying
until existing application lifecycle rules permit it.

The diff is generated natively from the same candidate/changes and lists source
pointer, original value and proposed value. It is inspection only. Preserve
unselected presets/bursts, assignment, MAP/probe data, nulls, source associations,
runtime overrides and original bytes/hash. Existing canonical edited export may
normalize formatting; do not claim byte-identical edited JSON. The immutable
original source remains exact. No new saved-workbench schema is planned. A
UI-produced edited saved project must still load and run through public Rust
and installed native Python with matching actual settings/outcomes.

## Component and reuse audit

In this table, `qml/` and `src/` are relative to `apps/qt/`; other paths are
repository-relative. New destinations are proposals, not existing modules.

| Inspected path / symbol | Existing contract / gap | Disposition and proposed destination |
| --- | --- | --- |
| `qml/upstream/BurstProfilesDialog.qml` | Generic form only | ADAPT into a small entry wrapper for planned `qml/upstream/profiles/BurstProfileDesignerDialog.qml`. |
| `qml/upstream/UpstreamConfigurationDraftDialog.qml` | Working UCD/MAP/native lifecycle | REUSE contract; keep UCD/MAP implementation unchanged. Share a controller helper only if demonstrated common lifecycle code warrants it. |
| `qml/upstream/ResourceGridView.qml`, `ResourceGridDialog.qml` | Bounded original-coordinate display; host accepted-view context | ADAPT host/context boundary for explicitly tagged accepted/candidate state; retain roles/navigation/inspection. Never pass a candidate as an accepted snapshot. |
| `qml/shared/{theme,components,presentation}` | Theme, styled actions, ApplyCancelFooter, retained DTO/open-view owners | REUSE; new independent DTO/text models require explicit admission. |
| `src/upstream/workbench/drafts.rs`, `drafts/fields.rs` | Token/base/frozen binding and full merge; no passive candidate worker | REUSE bindings/merge/guards; ADD planned `workbench/profiles/{mod,preview,presentation}.rs` with scoped worker/owner. |
| `src/upstream/session.rs::PreparedSession::from_edited_document` | Actual effective policies survive scientific edits | REUSE for candidate/prepared Apply instead of default-resetting the profile path. |
| `src/upstream/workbench/{grid.rs,grid_view.rs,grid/presentation.rs}` | Public planner plus exact wide-integer transport | REUSE observer/projection and named 4096-cell Qt policy; ADAPT candidate context without changing accepted view ownership. |
| `crates/ofdma/src/configuration/{ucd/channel,ucd/profiles,profile}.rs` | Authoritative full coverage, patterns, loading and physical starts | REUSE; new read-only projection/domain discovery belongs here, no second planner or new support. |
| `crates/ofdma/src/api/{session,resources}.rs` | Public immutable inspection and isolated admission | REUSE for previews; ADD proposed `api/profiles.rs` metadata operation and export. |
| `bindings/python/src/upstream/simulation/grid.rs`, `simulation.rs`, `mod.rs` | Native public-grid/session parity and registration | REUSE conventions; ADD planned `simulation/profiles.rs`, Python export/declaration and real installed-wheel tests for metadata. |
| `src/bridge/upstream_session.rs`, direction host, `apps/qt/build.rs` | Single registration/transport owner | EDIT only when the corresponding milestone needs invokables/QML registration; rerun affected CXX registration and boundary checks. |

QML subcomponents under planned `apps/qt/qml/upstream/profiles/`:
`ProfileHeader.qml`, `ProfileOverview.qml`, `ProfileGroupStrip.qml`,
`ProfileGroupEditor.qml`, `ProfileFrequencyView.qml`, `ProfileSummary.qml`,
`ProfileValidationPanel.qml` and `ProfileJsonDiffDialog.qml`, composed by the
designer dialog. Reuse the existing grid renderer rather than add a competing
pilot/cell component. Share one selected group/candidate state across strip,
editor and table. New shared-purpose constants belong in the existing common
owner; independently meaningful dimensions/limits receive separate names.
Numeric equality alone is not a reason to share a constant.

## Milestones and acceptance plan

All tasks remain unchecked until their tests, actual-render inspection and user
review pass. Dependencies are strictly sequential. A later milestone can document
its proposal now, but cannot be implemented before the previous approval.

| Task | Deliverable and measurable acceptance | Visual checkpoint |
| --- | --- | --- |
| **IUC-UI-01** | Reviewed owners/examples, exact source mapping, complete layout/API/lifecycle/test plan, canonical traceability, actual existing Qt baseline, user design approval. No production code. | Current form at 1600×900 for both spacings, explicitly a baseline; proposed design remains a text wireframe. |
| **IUC-UI-02** | Independently tested typed metadata + native Python parity; read-only full FFT/source-band/group view, selectable actual IUCs, real grid reuse, bounded navigation, no accepted mutation. | `iuc-ui-02-profile-overview-25khz.png` and `...-50khz.png`. Inspect group strip, physical holes, frequency-reference status, selected-group values, grid and disabled future actions. |
| **IUC-UI-03** | Existing-group edits and synchronized selections, constrained native choices, exact source paths, staged coupled length edits, no structural operations, unchanged accepted session. | Selected-group editing and invalid-input views at both spacings. |
| **IUC-UI-04** | Candidate worker isolation, full native validation, correct view-IUC/run-IUC separation, authoritative preview cells, ordering/cancel/busy/bounds tests. | Valid and rejected candidate resource previews; current/stale preview visibly distinguished. |
| **IUC-UI-05** | Native leaf diff, exact Apply/Cancel/stale lifecycle, preserved unselected fields/runtime policies/originals, edited saved project accepted and run by Rust/native Python. | JSON changes, validation footer and stale/rejected states. |
| **IUC-UI-06** | Complete relevant Rust/Qt/QML/native parity suites, current-executable screenshots across themes/narrow/high-DPI, unchanged UCD/MAP/downstream regressions, guides and traceability. | Final reviewed designer screenshots and explicit approval; no installed/hosted claim without evidence. |

### Focused tests and expansion rules

- Existing baselines: `crates/ofdma/tests/{configuration_json,configuration,api_resource_grid}.rs`,
  Qt `workbench/drafts/{tests.rs,fields/tests.rs}`, `workbench/grid/tests.rs`,
  QML `tests/upstream/tst_{upstream_drafts,upstream_host_drafts,resource_grid,upstream_workbench}.qml`,
  native `bindings/python/tests/test_upstream_resource_grid.py`.
- New metadata owner tests: source groups/order/counts for both real fixtures,
  multiple IUCs, unassigned/non-data/typed-only cases, excluded/unused holes,
  zero loading, labels/domains from native owners, ownership/bounds and unchanged
  deterministic subsequent run. Planned `crates/ofdma/tests/api_burst_profiles.rs`
  and installed native `test_upstream_burst_profiles.py` compare independent Rust
  exports, not Python-recomputed mapping.
- Native candidate tests: valid modulation/pattern changes, zero-pattern pairing,
  coverage failure, channel-wide family failure, selected-IUC/assignment/grant
  restrictions, original-index edits after view switches, stale completions,
  one-worker pressure, actual old/new overlap, run start while previewing,
  cancellation identity and saved options/observation retention.
- New QML tests use real emitted metadata fixtures; verify full span versus
  detail, source group/table selection, keyboard/pointer navigation, missing
  reference/roles/cell data, no fabricated candidate success, Apply wait/reject,
  Cancel/X/Escape, low retention, readability and responsive controls.
- Runtime/persistence acceptance includes both spacings, multiple IUCs, original
  supported null/optional fields, changed-only native diff and unchanged
  Downstream/UCD/MAP. Expand to all affected consumers for public metadata,
  CXX registration, save/load and shared lifecycle changes under the existing
  three-level strategy. Do not rebuild wheels for later QML-only styling changes
  once the matching native API artifact passes; do not label deferred suites passed.

### Current review evidence and limits

The source audit and fixed-resolution native baseline are recorded in
[validation](validation.md). PNGs/logs/receipts remain under ignored
`docs/development/local/ui-review/`; do not link private outputs as shipped
documentation resources. `IUC-UI-01` is review-ready only after link/identity
checks and manual PNG inspection; **user approval is still pending**. No new
runtime functionality, Rust/Python API or final visual acceptance is claimed.

## Decisions requiring this review

Approve the full-channel two-scale layout with a separate selected-group panel
and reused original-coordinate grid; the existing-preset context and distinct
Viewed IUC / Run IUC controls; one new read-only typed metadata operation with
Python parity; reuse of existing public operations in an isolated native preview
worker; and the sequential visual gates. Structural editing, UCD/MAP redesign,
new PHY modes/patterns, new schema, new scheduler and arbitrary carrier painting
are excluded. Measured inputs retain current read-only restrictions. Frequency
labels never invent RF truth; changing one group length may remain invalid until
the user deliberately stages a compensating change to another existing group.
