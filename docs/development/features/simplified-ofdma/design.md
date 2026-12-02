# Simplified upstream OFDMA configuration

The engineer loads a small CMTS-style document, chooses an IUC, inspects the
generated channel/profile/grant and explicitly starts a single-CM waveform run.
The same Rust owners admit, execute and report that run for Rust, Python, CLI
and Qt. This is the design baseline for M0/M1. The executable schema, builder
and new screens belong to later milestones. [Master request](request.md) ·
[Architecture](../../../architecture.md#simplified-upstream-ofdma-configuration) ·
[Requirements](../../../requirements.md#simplified-ofdma-requirements) ·
[Official delivery status](../../checklist.md#simplified-ofdma-delivery).

## Existing owners and reuse decisions

Paths are relative to the repository. The earlier [source and UI audit](../upstream-burst-profile-designer/design.md#iuc-ui-01--current-implementation-and-source-mapping)
and [native captures](../upstream-burst-profile-designer/validation.md) are retained.
The manual designer, group painting/editing, separate designer window and
proposed profile-specific public API have been retired. The existing Advanced
numeric editors are working software.

| Path and symbol | Current behavior | Decision and destination |
| --- | --- | --- |
| `schemas/upstream-configuration-v1.schema.json`, `crates/ofdma/src/configuration/document.rs`, `ConfigurationDocument::{from_json,validate,prepare,to_json}` | Strict schema, full inventory, separate source bytes, executable preparation and finite options. Represented optional MAP/probe controls can be inspected and rejected for execution. | **Reuse** canonical v1 unchanged. **Add** a distinct schema and builder under `schemas/ofdma-v1.schema.json` and `crates/ofdma/src/configuration/builder/` at M2/M3. Build a typed document through its owner. Keep the simplified original outside its canonical-source slot. |
| `configuration/ucd/channel.rs::OfdmaChannel::validate` and `project_internal` under `crates/ofdma/src/` | Current admission masks inclusive exclusions and unused bands, checks mandatory guards, enumerates contiguous slots, then requires complete burst descriptors. | **Share** the existing channel geometry step inside this owner so bands can yield ordered original slot starts before groups exist. Supply generated groups to the complete existing validator afterwards. Avoid a dummy IUC or a second slot scanner just to bootstrap. |
| `configuration/waveform.rs`, `configuration/ucd/{profiles,controls}.rs`, `configuration/mod.rs` | Know spacing, width, CP/RP and frame limits, modulation/pattern domains, channel-wide pilot family, IUC assignment and grant bounds. | **Adapt** typed spans to these owners. The builder maps values once. Preserve original physical slot locations through masks and logical-group compression. |
| `resources/{grid,pilot_patterns,permutation,view}.rs`, `grant/{plan,fec_selection}.rs`, `api/{session,resources}.rs` | ResourcePlan supplies real grant capacity and visits. The public grid resolves six roles for a selected base grant. Grid cells alone lose the source reason for unused vs unallocated and for different exclusions. | **Reuse** plan, grid, FEC, TX, H and received-only RX. **Add** a compact, Rust-owned inspection result for source span reasons, explicit origin, groups and assignment. Return per-symbol cells from the existing bounded grid. |
| `crates/pnm-input/src/upstream/` and `crates/pnm-input/src/project/{mod,upstream}.rs` | Admit measured associations and direction-specific saved envelopes. Schema-3 configuration and original-document fields expect canonical JSON. | **Separate** measured and capture inspection. A builder-origin project needs a compatible, version-discriminated persistence representation for original simplified bytes, template, generated canonical state and effective options. M2 defines the representation. M3 must implement and exercise the versioned reader and writer. Never stuff Basic bytes into the legacy canonical-original field. |
| `crates/merlin/src/lib.rs`, `bindings/python/src/upstream/{document,simulation}.rs`, `crates/cli/src/commands/upstream.rs` | Facade re-exports the independent PHY. Native binding and CLI already support canonical configuration, and separate measured workflows. | **Extend** the upstream Rust API first. Expose the same bounded builder, result inspection and errors in the installed Python wheel and CLI. Keep strict canonical-only APIs available. AI tools use those same documented operations. |
| `apps/qt/src/upstream/workbench/preparation.rs::prepare_input`, `drafts.rs`, `apps/qt/src/upstream/session.rs` | Native async loading recognizes measured input, otherwise tries canonical JSON. Checked current generation and reservation govern publication. Existing effective run and observation overrides can differ from source defaults. | **Adapt** explicit format dispatch and the accepted-state transaction. Isolate validation of a candidate, validate current draft/context on adoption, preserve policies via `from_edited_document` where applicable. Canceled/stale/invalid candidates leave accepted work runnable. |
| `apps/qt/qml/upstream/UpstreamWorkbench.qml::openSection`, `UpstreamConfigurationDraftDialog.qml`, `ResourceGrid{Dialog,View}.qml`, native `workbench/{grid,grid_view}.rs` | There are three numeric configuration drill-ins and a passive grid. The public API caps a query at 16,384 cells and Qt caps a viewport at 4,096. | **Adapt** existing diagram entry points to one direction-owned workspace with context tabs. Keep the working numeric editors accessible in Advanced. Use compact full-channel bands and a bounded cell viewport. All scientific geometry, time, loading, roles and counts come through the facade. |

## Initial contract and open M2 checks

This table preserves the M1 questions. The [M2 contract](m2-contract.md),
[field ledger](m2-field-ledger.md) and [result record](validation.md#executed-ofcfg-m2)
give their dispositions for ordinary DOCSIS 3.1 scheduled data.

| Boundary | Initial decision | M2 acceptance |
| --- | --- | --- |
| Envelope and routing | Basic input uses `format: merlin.ofdma` and integer `schema_version: 1`. The generated executable remains `merlin.upstream.configuration` v1. Identify formats from bounded content, including direction/application/version on saved envelopes. Raw UCD/PNM uses its declared family inspector. | Strict keys, duplicate/unsupported identities, invalid UTF-8/JSON, counts, overflow and distinct oversize errors. Test renamed inputs, same filenames, sidecars, reports and wrong loaders. Preserve prior accepted session on every failure. |
| Frequency input | **User decision, December 1**. All input spans select carrier centers in integer Hz: lower inclusive, upper exclusive. Require both endpoints on the selected center raster. Display separately the first/last active center and physical encompassed edges (half a spacing on either side). The full FFT, encompassed spectrum and granted resources are separate quantities. | Two numerologies, exact conversion of the exclusive stop to canonical inclusive indices. Test upper bound at the FFT end, off-grid/empty/reversed/overlapping/out-of-span bands. Test an unused outer active center independent of actual payload. |
| FFT placement | A deterministic **simulation template** can anchor the first requested center at the first PHY-permitted bin. Derive carrier-zero by checked subtraction of that bin index times spacing. An explicit Advanced origin must satisfy the same raster, guard, range and fit checks. The template origin is never presented as a captured RF measurement. | Prove user-visible labels, fit, nonnegative source representation and operating band for the declared template. Distinguish fixed FFT exclusions, other out-of-span bins, user holes and unused bands after canonical interval union. Original canonical inputs can lack sufficient provenance for an exact reason. Show unknown in that case. |
| IUC and group generation | Require explicit data descriptors including IUC 13. Channel inventory is independent of one CM's assignment. Basic registered single-CM template assigns the selected IUC. Reselecting a different advertised IUC stages a new template assignment/grant for explicit Apply. Inspecting an IUC is passive. Preserve explicit canonical or measured assignments. | Ordered eligible slot sequence, whole-slot overrides only, non-overlapping per IUC, no implicit repair, defaults on uncovered eligible slots only. Document whether a span across holes covers only whole intervening eligible slots and reject empty effective overrides. Group equality includes modulation **and** pilot. Preserve zero loads, compress counts as length minus one and keep physical holes visible. |
| Grant and source | Scheduled data only. `frames` means frames per synthetic grant, `grants` the bounded repetitions. `all_available` selects the ordered full slot inventory for the chosen IUC, including explicit zero-loaded slots. Only native visits contribute capacity. Separate continuous PRBS15, PHY randomization and channel-noise seeds. | Whole-document prepare plus resource/FEC preview before Run. Check no-capacity, overflow, absolute epoch/frame repetition and that a second identical input produces the same scientific outcomes. A synthetic allocation does not serialize a MAP. |
| Inputs and observations | Unity C and ideal H use the existing owners. Keep synthetic coefficients and measured admission on their existing paths. A switch enabling Pre-Eq supplies no coefficients. Preserve C, H, C×H and the independent receiver estimate. | M2 maps each Basic mode to an existing operation or returns a structured unsupported result. `pilot_linear` would require an explicit mapping to `frame_pilot_linear` with gap policy. `awgn_snr_db` lacks the sample power reference needed to specify variance. A scalar random seed does not define a native noise seed expansion. Reject unresolved fields. Map requested outputs to bounded taps/receiver observation policy and expose missing/incomplete data. |
| Provenance and limits | Preserve exact original bytes and SHA, schema/template ID, per-field derivation, generated canonical bytes and accepted overrides as distinct records. Validate bounds before parse, expansion, preview, transport or QML copies. Rust owns errors; adapters expose category, field and the original failing interval or profile. | M2 records template identity, every canonical field including nulls, assumptions, source of defaults, grants/epoch/IDs and measured-compatibility matrix. Include hash/tamper and unsupported-version tests. Match all native/Python/CLI/Qt entry points. |

The new user-facing operations cover pure parsing, generation, inspection and canonical export. These need shared
public contracts. Keep session identity and source/RNG immutable during passive
inspection. Load or Apply validates a complete candidate before replacing its
owner. Reuse existing execution and report methods. Compare the same input
through the facade, installed native wheel and CLI, including typed failures,
owned results and round trips. M2 defines the signatures, CLI operations, template
defaults and persisted representation in the [contract](m2-contract.md). The master prompt's
illustrative fields are not an executable v1 schema.

## Frequency and group acceptance examples

At 50 kHz, the 76–85 MHz eligible segment in the prompt contains 180 centers.
It ends with four carriers after 22 complete eight-carrier slots. The first
66 MHz override also begins halfway through a slot following the 65 MHz hole
boundary. The builder must return a location-specific error. It cannot complete
this example by shrinking a span, extending a hole or inventing unused bins.

Independent geometry target for M2, with integer MHz values below expressed as
decimal MHz for readability. Select centers in [58,82), exclude [62,62.8) and
mark [72.8,73.6) unused. Override the default loading independently on
[62.8,66.8) and [73.6,78), using distinct supported loadings and a compatible
pilot family. Both spacings yield 56 eligible slots. In increasing logical order
the five run lengths are **10, 10, 15, 11, 10**, hence additional counts
**9, 9, 14, 10, 9**. With the proposed first-permitted-bin template the FFT origin
is 54.3 MHz for both spacings. At 50 kHz the selected center indices are 74–553
inclusive and the encompassed edges are 57.975 and 81.975 MHz. At 25 kHz the
indices are 148–1107 and the edges are 57.9875 and 81.9875 MHz. These are
hand-derived geometry expectations. An executable fixture also requires valid
UCD fields, pilot/grant settings, work limits and scientific acceptance. See the
[separate source-table oracles and version applicability](compliance.md).

The direction shell currently opens upstream configuration through
`DirectionShellHost.qml::loadConfiguration`, the native chooser and
`Model::load_configuration_uri`. File → Open uses the public project owner.
Retain chooser cancellation, dirty permission, busy/late acknowledgement and
direction/section identity when the new workspace is open. Persist the new input
source through both Qt project write/restore and `common::Project` in Rust and
native Python. After Advanced canonical edits, keep the original recipe and its
generated base alongside the accepted canonical state. Show any divergence
explicitly. A later Basic replacement requires a new validated Apply.

Desktop payload staging (`tools/packaging/desktop_payload.py`) includes workbench
and measurement examples. Put a Basic starter in a desktop-shipped bundle at M4.
The runtime must work independently of a source-checkout schema file. Check
actual package contents at M9, including the original example provenance records.

## Qt checkpoints

Basic opens on Overview with channel span, spacing, prefix/rolloff, symbols,
configured/selected IUC, frames, optional inputs, validation and Run readiness.
The existing three configuration blocks navigate to matching sections of one
workspace. Advanced retains canonical load, accepted draft edits, explicit
grants where supported, capture metadata and generated JSON. The main diagram
and direction-specific sessions retain their current roles.

| Milestone | Native view and interactions | Required review evidence |
| --- | --- | --- |
| M5 | Basic/Advanced, load, inspect, select, Validate, Apply/Cancel and idle readiness. Generated fields identify input, template and derived values. | Overview dark/light, invalid input preserving the old project, coverage at narrow size and display scaling. |
| M6 | Read-only full FFT and encompassed region, exclusions by reason, unused bands, indices/Hz, legend, tooltips, fit, pan, select and zoom. | Real 25/50 kHz data including a hole and a case without absolute field alignment. |
| M7 | Per-IUC defaults/overrides where provenance exists, source groups and physical spans, known/complementary/data cells on an applicable grant. Viewed and scheduled IUC shown separately. | Mixed modulation, zero loading, second-IUC inspection, full overview and detailed cells. |
| M8 | Whole accepted schedule by advertised IUC, with the public execution plan supplying the effective grant and frame totals. Optional base-grant grid with symbol/frame time along X, original physical coordinate along Y, bounded rectangle, selected IUC/grant/role, including unallocated regions. | Compare a cell with the public snapshot, distinguish capacities for viewport vs full grant and base grant vs repetitions. |

Each M5–M8 gate and final UI acceptance requires the lead to inspect actual
Qt renders on real inputs for clipping, readability, contrast, legends, units
and scale. Save descriptively named PNGs under
`docs/development/local/ui-review/`, preferably at 1600×900 or larger with
consistent scale. Present paths, data, resolution, limitations and design
differences. Record the lead’s visual inspection before dependent UI work. The [continuous authorization](execution-authorization.md) permits progression across graphical checkpoints.
M0/M1 change no pixels. Prior numeric-form captures cannot satisfy these gates.

## Ownership and integration order

The lead owns canonical architecture/requirements/checklist, public surface
approval, shared manifests, bridges/QML registration and integrated acceptance.
For M0/M1 the active specialists own separate documents in this directory.
The example specialist also reviews independent validation and Qt boundaries.
The lead reviews Rust/Qt implementation owners and reconciles the findings.
Read-only source inspections share the checkout. For concurrent implementation,
assign disjoint paths in project-local isolated worktrees. Only the lead integrates
and runs shared gates. No agent may commit in another agent's worktree.

| Role | Bounded delivery and editing boundary | Handoff |
| --- | --- | --- |
| A, specification | Own `compliance.md`, source pins, clauses, positive/negative expectations and unresolved applicability. | Before M2 contract freeze and M3 scientific acceptance. |
| B, Rust builder | Proposed `crates/ofdma/src/configuration/builder/`, shared geometry extraction within the existing UCD owner, versioned template and builder tests. | Lead freezes interface at M2. B supplies generated canonical documents and structured errors at M3. Lead sequences facade, CLI, PyO3 and persisted-envelope edits. |
| C, examples | Own `examples.json` and agreed upstream example/manifest paths at M4. Preserve negative fixtures and provenance. | Coordinate measured and saved inputs with B. E checks enumeration and runtime independently. |
| D, Qt | Direction-owned components in `apps/qt/qml/upstream/` and `apps/qt/src/upstream/workbench/` only after accepted native inputs. | M5→M6→M7→M8. Lead serializes shared shell/model/registration changes and presents each approved PNG. |
| E, QA | Independent example, API, PHY and GUI test cases in explicitly assigned test files, plus compatibility evidence. Build targets, wheel and final regressions run once per required configuration. | Lead checks scientific oracle independence and acceptance evidence. |
| F, docs/skills | User guides under `docs/user/upstream/`, examples and the relevant existing scientific/public-API/UI skills after behavior is validated. | Lead reviews accuracy and owns the final canonical links. |

M0 and M1 establish the baseline. M2 freezes the input contract before M3.
M4 acceptance uses M3 for the new examples and preserves separate later Qt
checks. M5 requires compatible public inputs and M4 examples. Final acceptance
adds the cross-consumer, downstream and packaging checks in the
[compatibility plan](compatibility.md). Each task's status, direct requirements,
tests and evidence appear in the [official matrix](../../checklist.md#simplified-ofdma-delivery).

## Pilot pattern viewer

The [architecture](../../../architecture.md#upstream-ofdma-pilot-pattern-viewer) and [official tasks](../../checklist.md#upstream-ofdma-pilot-visualization) own the feature. Reuse the ordinary admitted single-CM PHY, profile inspection, base-grant grid, workspace worker, selected IUC and Qt native review probe. The public projection adds the configured unscheduled case and a bounded carrier-bin representation with separate role counts. Exact cells carry authoritative optional RF, loading, group, minislot and grant metadata. The default overview fits the full FFT and full frame. A second exact query shows every cell of an inspected minislot in that frame, using small squares. Preserve the full view during detail selection and size the page to the available window without scrolling. A configured frame has only relative symbol coordinates. Navigate base-grant frames in scheduled mode. Keep configuration drafts and saved projects intact.

Compare positions with the [independent figure vectors and scoped DOCSIS evidence](pilot-pattern-evidence.md) from PHY I20 §7.4.16 Figures 38–42. Inspect actual desktop windows in both themes and at minimum size. [Validation and manual review](pilot-viewer-validation.md).
