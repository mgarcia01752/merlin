# Upstream PNM admission, association and measured input

Active feature detail, subordinate to [canonical architecture](../../../architecture.md#unified-pnm-and-capture-admission).
The [requirements baseline](../../../requirements.md) owns mandatory behavior; the
[official checklist](../../checklist.md) owns completion. [DOC-ORG-01](../../checklist.md#doc-org-01) accepts
documentation only. Current integration evidence is never inferred from source checkmarks.

## Boundary and support states

The existing native `pnm-input` adapter remains the I/O/raw-byte owner. Current
downstream support and the PNM setup/source pin remain unchanged. Upstream UCD,
RxMER and Pre-Eq admission is implemented under INT-PNM-01; whole-plan association and
actual measured playback are now accepted locally under INT-PNM-02. A source decoder name or historical
source pass does not prove support in MERLIN's exact pinned decoder.

## Three separate operations

1. **Decode/inspect:** bounded bytes → versioned typed observation and retained
   provenance. Validate file type/version, length, byte order, scaling, sentinels,
   ranges and resource limits. Applications retain the exact original bytes/hash.
2. **Associate/project:** decoded observations + explicit CM/channel/grid/profile/
   time/bank context → accepted PHY values with available/missing/excluded coverage.
   Reject incompatible cohorts and guessed defaults; keep raw and accepted values.
3. **Apply/play back:** an admitted complete configuration/schedule → modeled inputs
   at the declared plane. Loading an inventory is idle; it neither starts a job nor
   selects a policy. Analytical screening is distinct from simulated FEC outcomes.

Capture inventories are discovered through Rust, not hardcoded profile catalogs.
Single, Average, Hold and Interpolate retain their explicit selection/order/time/
coverage rules. Duplicate capture selection is not extra statistical weight.
Preserve exact physical bins, null/excluded status, source timestamps/hashes and
unsupported file versions. A complete future schedule is checked before source work.

## Direction-specific observations

| Input | Interpretation boundary |
| --- | --- |
| UCD/IUC and represented grant context | Inspection/domain representation is separate from executable burst support; source format identity is preserved. |
| Upstream RxMER | Measurement at its declared plane/cohort, not injected SNR, a decoded FEC result or a fabricated full grid. |
| Pre-Eq bank/update | Corrective C with scaling, identity and update context; not physical H. |
| Existing downstream channel estimate/RxMER/profile | Retain established decoder/API/grid/provenance behavior and its separate downstream owners. |

The adapter depends on core PHY types/APIs; core PHY never depends back on file I/O.
Raw owners are `crates/pnm-input/src/upstream/{ucd,ucd_projection,rxmer,pre_eq}.rs`;
`association.rs` owns complete-plan association and the typed core handoff.
Verify actual exact-version decoder support per format before reuse; missing support
requires its own reviewed bounded Rust owner and independent format evidence.
No vendored RAVEN, network capture/control or Python calculations are added.

## Acceptance and normative evidence

Preserve authored independent bytes and expected raw scaling, bad versions/lengths,
unknowns/sentinels, identity/time/grid mismatches, input immutability and no-clobber
behavior. Test decoding separately from association and actual playback, including
rejected future updates and partial coverage. Native Python mirrors admitted Rust
contracts after their own API gate; it is not a second parser/scientific engine.

PHY 3.1 I20 §9.4.8 and §7.4.17 supply upstream measurement/correction context.
MULPI I25 and the retained exact CM-OSSI format references supply their own wire/
update details. PNM V05 RxMER/FEC guidance is informative interpretation, not a
substitute binary-format or normative PHY source. Historical source reports identify
original page/fixture reviews; those reviews were not re-executed by this reorganization.

## Requirement, task and implementation traceability

Each task link contains its authoritative acceptance criteria. Existing tests are
linked; nonexistent local paths are explicitly planned, not passing evidence.

| Stable requirement | Delivery / acceptance | Implementation and test owner |
| --- | --- | --- |
| [REQ-US-PNM-01](../../../requirements.md#req-us-pnm-01) | [INT-PNM-02](../../checklist.md#int-pnm-02) | Module: `crates/pnm-input/src/upstream/association.rs`; Test: `crates/pnm-input/tests/upstream_association.rs` |
| [REQ-US-PNM-02](../../../requirements.md#req-us-pnm-02) | [INT-PNM-02](../../checklist.md#int-pnm-02) | Module: `crates/pnm-input/src/upstream/association.rs`; Test: `crates/pnm-input/tests/upstream_association.rs` |
| [REQ-US-PNM-03](../../../requirements.md#req-us-pnm-03) | [INT-PNM-02](../../checklist.md#int-pnm-02) | Module: `crates/pnm-input/src/upstream/association.rs`; Test: `crates/pnm-input/tests/upstream_association.rs` |
| [REQ-US-PNM-04](../../../requirements.md#req-us-pnm-04) | [INT-PNM-02](../../checklist.md#int-pnm-02) | Module: `crates/pnm-input/src/upstream/association.rs`; Test: `crates/pnm-input/tests/upstream_association.rs` |

Related delivery gates: [INT-PNM-01](../../checklist.md#int-pnm-01), [INT-PNM-02](../../checklist.md#int-pnm-02).

## Supporting records and validation evidence

- [pnm-measurement-inputs/README.md](README.md).
- [unified-backend/references/capture-formats-validation.md](../unified-backend/references/capture-formats-validation.md).
- [unified-backend/references/rxmer-capture-validation.md](../unified-backend/references/rxmer-capture-validation.md).
- [unified-backend/references/remaining-delivery-validation.md](../unified-backend/references/remaining-delivery-validation.md).
- [unified-backend/references/upstream-stage-contracts.md#rxmer-input](../unified-backend/references/upstream-stage-contracts.md#rxmer-input).

Normative lookup: [pinned PHY 3.1 I20 guidance](../../../../skills/docsis-phy-3-1-i20/SKILL.md).
Retained source records describe their original checkout and limitations; test
paths above do not claim a new pass. Final integrated backend acceptance stays open.

## INT-PNM-01 implementation unit

Synthetic core checkpoint: `a3533ae`. Add the planned native upstream module and
three bounded source-derived format owners/tests. Reuse existing pnm-input I/O,
serde/SHA dependencies and exact `pnm` 0.3.6 revision
`5fbd5561f3e06b73486546b5ffa520279080a5eb`; add an independent docsis-ofdma edge.
Neither PHY depends on this adapter. Source fixture bytes stay identical under
`examples/measurements/upstream/`, with source hashes and legal origin recorded.

| Inspected path / symbol | Contract / evidence | Gap | Decision / destination |
| --- | --- | --- | --- |
| Pinned `pnm/parser/cm_us_ofdma_pre_eq.rs::CmUsOfdmaPreEq::parse` | Typed PNN6/7, BE signed pairs, applied s2.13 / update s1.14; literal tests | Pin only accepts exact version 1.0; approved source contract retains opaque minor 0..255 | ADAPT in `crates/pnm-input/src/upstream/pre_eq.rs`: delegate minor0 to full decoder; retain stricter envelope/grid/profile checks and original bytes |
| Pinned `pnm/lib/fixed_point_decoder.rs::decode_iq` | Same BE decoded i16 pair and power-of-two scaling, no excluded-pair marker | Nonzero opaque minor cannot use full pinned header parser | REUSE this kernel after bounded source-derived envelope admission, without changing originals or passing a falsified header |
| Source [`src/inputs/{ucd,rxmer}.rs`](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/pnm-measurement-inputs/upstream.md#L103) | UCD management envelope/TLVs and CCAP I18 Table410 major2 RxMER; independent authored hex fixtures | No typed counterpart in exact pinned decoder | ADAPT native owners; structural inspection is separate from projection/association |
| Pinned `common/json.rs::to_json` | Bounded serialization, exact errors, owned output | Native inspection export | REUSE; pretty formatting is an adapter representation change, separate from retained originals |

Input byte/array bounds precede allocation. Reject unsupported identity/major/spacing,
truncation, bad length/grid and flag/overflow combinations with typed category,
field and offset. Opaque metadata/unknown TLVs remain inspectable. Normalization,
association and simulated noise are not decoder responsibilities. Capture inspection
exports use explicit `merlin.upstream.*` identities; raw inputs are never relabeled.
No new authoritative private-PDF review is claimed; pinned source evidence and
independent authored fixtures retain their exact origins. INT-PNM-02 remains the
measured-association/playback gate.

### Decoder acceptance

All 15 upstream decoder/projection cases pass inside MERLIN, including literal
fixed-point values for every opaque minor byte, all raw RxMER octets, nulls,
original hashes, malformed extents/resource limits and multipart identity/order.
The complete 59-case pnm-input regression suite also passes, including downstream binary,
API, Designer and saved-workbench cases. Clippy denies warnings; formatting passes.
The final upstream-only run pins the exact source candidate independently of the
broader component run. No original field input or normative PDF was newly acquired.

- [Tested decoder candidate](decoder-candidate.json).
- [Executed decoder cases](decoder-test-results.json).
- [Exact requirement slices](implementation-evidence.json).
- [User guide](../../../user/upstream/measurements.md).

INT-PNM-01 accepts bounded inspection/projection only. Whole REQ-US-PNM-01..03
acceptance is recorded below under INT-PNM-02; decoder tests alone cannot accept
policy selection, update lineage or actual capture-driven runs.

## INT-PNM-02 measured association implementation unit

Build on decoder checkpoint `41d86d7`. Adapt the source measured association owner
into the already planned `crates/pnm-input/src/upstream/association.rs`, with its
full source test matrix in `tests/upstream_association.rs`. Reuse the accepted
UCD projection, capture observations, core PreEqPlayback/RxmerPlayback and preview;
do not repeat numerical models or add a PHY-to-adapter dependency.

| Inspected source path / symbol | Contract and gap | Decision / destination |
| --- | --- | --- |
| [`src/inputs/measured.rs::MeasuredExperiment::prepare`](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/pnm-measurement-inputs/upstream.md#L144) | Explicit identity/grid/source-time/probe lineage, whole-plan preflight; decoder APIs now exist locally. | ADAPT into `crates/pnm-input/src/upstream/association.rs`; retain every bound and association check. |
| [`src/api/session.rs::configure_measured`](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/pnm-measurement-inputs/upstream.md#L145) | Source facade directly owns parsers; copying it into PHY would invert the approved dependency. | ADAPT handoff: core-owned `MeasuredConfiguration` in `crates/ofdma/src/api/measured.rs`, constructed by adapter admission and consumed atomically by the real session. |
| `crates/ofdma/src/api/session.rs::configure_document` | Idle atomic replacement already validates before mutation. | REUSE ordering for `configure_measured`; preserve original generic document separately from projected execution input. |
| [`tests/measured_experiment.rs`](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/docs/development/features/pnm-measurement-inputs/upstream.md#L147) | Independent authored capture cohorts, literal power/timestamp expectations and actual both-geometry loops. | ADAPT imports and prepared handoff; preserve all seven association cases and assertions. The eighth source multipart case remains in decoder tests. |

`MeasuredExperiment::admit` returns an owned `MeasuredConfiguration` containing
resolved experiment/options, the original generic document and bounded versioned
provenance. Its core constructor rechecks domain readiness and provenance format
before session mutation; it does not decode captures or certify caller-supplied
provenance claims. `Simulation::configure_measured` replaces all accepted settings
and generation only after validation succeeds. Native adapters parse measured JSON
through pnm-input, then call this same typed core method. No core JSON capture
loader or extension trait is needed.

Preserve original plan/file bytes, hashes and epochs in completed and partial
reports; source epochs never become synthetic activation offsets. Entire future
schedules are checked before source/RNG consumption. Accept power-domain selection,
average/hold/interpolation and applied/snapshot/initialize/adjust context only in
the supported unity-residual composition, with no measured-C-as-H inference.

### Measured association acceptance

All 23 upstream input cases pass: the 15 decoder cases plus seven preserved source
association cases and one new typed-handoff case. Both captured numerologies run
the actual source→TX→channel→received-only RX loop and recover source bits.
Literal power-domain average/interpolation, original plan/file hashes, older
corresponding bases, excluded zero records, future incompatible updates and
failed-admission state are checked. Pre-cancelled reports keep measured provenance;
later generic input clears future provenance without changing old owned reports.
The 83 upstream engine regressions, Clippy with warnings denied and formatting pass.

- [Tested association candidate](association-candidate.json).
- [Executed input cases](association-test-results.json).
- [Seven requirement slices and regression records](implementation-evidence.json).

This accepts Rust capture admission and playback, not native Python/CLI exposure,
field interoperability, arbitrary Pre-Eq inverse-H inference or Qt development.

### Measured channel 6 playback

[Architecture and implementation order](../../../architecture.md#measured-pre-eq-playback) ·
[REQ-US-PNM-03](../../../requirements.md#req-us-pnm-03) ·
[US-PREEQ-PLAY-01](../../checklist.md#task-us-preeq-play-01).

The [July fixture](../../../../examples/workbench/upstream/pre-eq-multipart-ranging/README.md)
documents the captured UCD, ranged bins, packet grouping, assigned grant and the independent
full-bank and LastUpdate residuals. The [November fixture](../../../../examples/workbench/upstream/pre-eq-packed-snapshots/README.md)
documents the comparison mask, coverage, controlled one-grant schedule, six polls and
independent common-bin result. Both use the existing measured Workbench v3 owner.
The optional measured-plan array `packed_applied_bins` lists every original non-excluded
physical index exactly once in ascending order. It applies only to whole applied PNM
banks. Omitting it preserves the contiguous projection. The offline
`ranging_set` and `ranging_adjust` event sources use the acquisition envelope specified
in the July inventory. These are additions within measured-experiment v1. Older readers
that reject unfamiliar fields or operations cannot open these two new examples.

The [PNM adapter](../../../../crates/pnm-input/src/upstream/association/ranging.rs) reads the
MAC-management DA/SA, LLC header, channel, SID, multipart ordinal, TLV type, inclusive
range and signed coefficient words. MULPIv3.1 I25 §6.4.6 Table 37 and PHYv3.1 I20
§7.4.17 (upstream pre-equalization) are the respective message and coefficient references.
CM-OSSI I27 Tables 77–78 specify the independent PNM fixed-point formats. The acquisition
transaction label, inferred vendor packing and symbol activation policy are fixture
associations. The existing [bank and playback owner](../../../../crates/ofdma/src/measurements/pre_eq.rs)
multiplies the verified raw corresponding-probe bank for a complete ADJUST, then normalizes C
for the transmitter. Existing partial PNM updates keep their original behavior.

All original files and the reversible identity map stay in the ignored local evidence
directory. July was checked against all 1,900 integer pairs in each separate SET and
ADJUST table. November used the zero positions in all 66 channel-matched full-grid
comparison banks and the stored counts in all 150 packed applied banks. Two separate
CM aliases and two separate CMTS aliases retain the identity distinctions in the source
headers. Relative collection clocks survive the transformations. Each example inventory
covers the exact distributed bytes, including sources nested in the saved project.

The [Rust integration tests](../../../../crates/pnm-input/tests/measured_pre_eq_playback.rs),
[installed Python test](../../../../bindings/python/tests/test_measured_pre_eq_playback.py) and
[native Qt review driver](../../../../apps/qt/tests/pre_eq_playback_review.py) cover these fixtures.
For a clean native run, select a new output directory under the ignored local tree:

```bash
scripts/cargo-local.sh test --locked -p pnm-input --test measured_pre_eq_playback --test upstream_association --test upstream_pre_eq
scripts/cargo-local.sh test --locked -p docsis-ofdma --test pre_eq --test api_configured_response
scripts/qt-desktop.sh build
xvfb-run -a -s '-screen 0 1600x900x24' python3 apps/qt/tests/pre_eq_playback_review.py docs/development/local/measured-pre-eq/review
```

Run `python -m unittest bindings/python/tests/test_measured_pre_eq_playback.py` with the locally
built native wheel installed. In the saved projects, November completed with zero errors
over 3,072 compared bits. July completed with 2,062 errors over 9,936 compared bits.
Neither capture supplies the physical channel H that originally prompted correction.
The coefficient checks and the independent recovered-bit comparisons measure different outcomes.

Local validation on 2026-12-03 covered 18 input-adapter cases, 12 PHY response
and playback cases, four directional Workbench inventory cases, 11 measured Qt
model cases, one curated Qt project regression, 20 QML response checks and six
installed native Python tests. Rust formatting, the affected PHY/adapter Clippy
checks, the Qt dependency boundary and canonical ARC traceability checks passed.
The directional inventory registers both projects as independent measured
50 kHz companions. The exhaustive downstream-only scenario is separately gated.
The first broad adapter run found a missing inventory entry. After updating the
manifest, the complete directional inventory suite passed with its existing
exhaustive case ignored. Validation here covers the affected Linux components.

Native Qt 6.8.3 opened both projects idle at UCID 6, 104.800 MHz carrier zero,
50 kHz spacing and 2,048 bins. Selecting **Configured transmit correction C**
and **Correction bank** queried the backend for each activation. The November
project displayed six banks in order, then saved and reopened with the source
document byte-for-byte intact and the same execution outcome. Opening a copy
with an incorrect modem alias identified source 2 and field `pre_eq.cm_mac`;
the previously loaded session ran successfully afterward. July displayed the
unity, SET and ADJUST generations in sequence. These response plots show
configured transmit correction over centered baseband frequency.

The identifier audit covered tracked and new first-party text, paths, embedded
documents, message addresses, and output digests. The six pre-existing text
matches in pinned CableLabs references retain their published attribution.
The [fixture naming skill](../../../../skills/scientific-testing/SKILL.md#oem-and-odm-naming)
applies to project-authored material. The private originals, re-identification
map, validation logs and 1600×900 screenshots are under the ignored
`docs/development/local/measured-pre-eq/` directory. **User implementation
review remains open.**

### CM Pre-Eq response viewer

[Architecture](../../../architecture.md#measured-pre-eq-playback) · [Requirement](../../../requirements.md#req-us-preeq-view-01) · [Checklist](../../checklist.md#task-us-preeq-view-01).

| Existing owner | Use in the viewer |
| --- | --- |
| OFDMA `PreEqPlayback` | Reuse admitted activation order, original input and immutable applied bank. SET and ADJUST retain their corresponding-probe identity. |
| Pinned RAVEN `channel_response` | Reuse magnitude and signed group delay on the full physical grid. An excluded, undefined or zero-magnitude bin splits a delay run. Isolated samples have no derivative. |
| Native input adapter `analyze_pre_eq` | Select applied or input coefficients and project the requested scalar per FFT bin; keep the independent OFDMA engine free of capture dependencies. |
| Qt `MeasurementPlot` | Reuse downstream chart, hover, zoom and theme; pass the Rust viewport through the upstream session worker. |

Rust exposes `merlin::upstream::inputs::analyze_pre_eq`. Native Python exposes
`Simulation.pre_eq_response(symbol=0, plane="applied", metric="magnitude")`.
Planes are `applied` and `input`. Metrics are `magnitude` (dB), `group_delay` (ns),
`phase` (degrees), `real` and `imaginary`. The observation includes selected
activation, original IDs, complete nullable readings and optional RF centers.
In an ADJUST input view, delay describes the update factor. In the applied view
it describes the complete resulting CM correction. Wrapped phase steps can make
absolute delay ambiguous. No plant propagation time is inferred.

The **Details** action resolves the selected source separately from the plot.
`MeasuredExperiment.pre_eq_origin(bank_id)` returns the original byte count,
SHA-256 and the captured multipart message count (including retransmissions).
A unity reset with no source returns `None`. Zoom and metric changes use only
the admitted coefficient bank and never reparse the measured document.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test api_configured_response --test pre_eq` — exit 0 — 9 existing OFDMA response and playback cases passed.

Executed: `qmltestrunner -input apps/qt/tests/upstream` — exit 0 — 300 existing upstream QML cases passed on Qt 6.8.3. The new wide and compact selector suite ran separately (4 passed). Native picker, run and Save/Open evidence is recorded separately from these presentation tests.

Executed: `scripts/cargo-local.sh test -p pnm-input --lib --test upstream_pre_eq --test upstream_association --test measured_pre_eq_playback --locked` — exit 0 — 33 cases passed, including known positive and negative delay, isolated and excluded carriers, zero delay at unity, both measured projects, and the distinction between the ADJUST factor and the applied bank.

Executed: `python -m unittest test_measured_pre_eq_playback test_upstream_configured_response` — exit 0 — 7 tests passed with a locally built and installed native wheel, the tests directory on PYTHONPATH and a freshly generated `upstream_configured_response` Rust example as the parity reference. Three independently decoded ADJUST input words verified the signed nanosecond value. Both measured runs and measured-source digest and multipart counts passed.

The focused Linux checks cover the changed input, PHY, binding and Qt owners.
The full workspace, packaging and hosted platforms were outside this local UI
checkpoint. The workbench format and waveform execution path have no changes.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked upstream::workbench::` — exit 0 — 175 upstream workbench tests passed. The correction viewer tested 25 and 50 kHz before Start, one-carrier zoom against the full native derivative, axis units, stale selector rejection and downstream session isolation.

Executed: `python3 tools/validation/qt_api_boundary.py` — exit 0 — zero direct scientific-engine dependencies from Qt. Formatting and affected Clippy checks passed for the input adapter, public facade, OFDMA, Python binding and Qt.

Executed: `xvfb-run -a -s '-noreset -screen 0 1600x900x24' python3 apps/qt/tests/pre_eq_playback_review.py docs/development/local/ui-review/cm-pre-eq-final` — three native scenarios passed. The packed snapshot and multipart workbenches displayed magnitude and signed group delay before Start. Selecting an ADJUST update exposed its source factors and six captured messages in Details. Zoom, bank selection, simulation and Save/Open passed. The compact selector retained the plotted bank after switching metrics.

Inspected the release executable's magnitude and group-delay PNGs at 1600×900 in dark and light themes and at 960×900 in the compact layout. The [dark group-delay capture](../../../images/workbench/upstream-pre-eq-group-delay-dark.png) shows the selected snapshot. Local originals are under `docs/development/local/ui-review/cm-pre-eq-final/{preeq-november,preeq-july,preeq-reopen}/`. User visual approval remains open.
