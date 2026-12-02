# US-RXMER-DESIGN-01: Upstream RxMER Designer

Authorized by the user's request for a real upstream Designer before adding its
README image. This extends the accepted generator; its original acceptance and
the downstream Designer remain intact.

## Architecture and reuse

The Upstream RxMER block opens a separate **Upstream RxMER Designer**. It creates
one synthetic CMTS file from explicit metadata, a 25/50 kHz physical grid, flat
or explicit starting readings, and optional seeded variation, tilt, ripple and
notch. Preview uses the decoded quarter-dB values that will actually be exported.
Missing physical carriers remain gaps. Upstream has no PLC overlay, PLC zoom or
downstream modulation-profile prerequisite.

The existing Rust effect kernel is generic over an exact frequency grid. Reuse it
inside `pnm-input`, which already depends on both independent PHYs; neither PHY
gains a dependency on its peer. No kernel moves or numerical changes are needed.
Retain the effect recipe and original baseline in synthetic artifact provenance.
Wire conversion, original bytes and null semantics remain with the existing
CCAP-OSSI generator. No averaging, field measurement or channel association is
implied by generation. This window exports synthetic inputs; executable measured
admission continues through the existing complete association contract.

| Owner | Decision |
| --- | --- |
| `crates/ofdm/src/signal_processing/rxmer_designer.rs` | REUSE unchanged effect validation and numerical kernel. |
| `crates/pnm-input/src/upstream/synthetic_rxmer.rs` and `synthetic_rxmer/design.rs` | EXTEND the immutable artifact with typed and bounded-JSON design operations; preserve original generator output. |
| `crates/merlin/src/lib.rs` | REUSE the public `upstream::inputs` facade; re-export shared recipe types there. |
| `bindings/python/src/upstream/synthetic_rxmer.rs` and `python/merlin/upstream.pyi` | ADD a native design constructor matching Rust; no Python science. |
| `apps/qt/src/upstream/workbench/captures/designer.rs` | ADD generation/export requests over the existing bounded capture worker; keep the Designer preview separate from loaded captures. |
| `apps/qt/src/upstream/workbench/drafts/fields.rs` | ADAPT the correlated draft transport for validated Designer Apply, preserving source/identity/Busy guards. |
| `apps/qt/src/upstream/session.rs` | REUSE public simulation admission and actual retained-owner accounting while preserving saved runtime/receiver-policy overrides for Designer edits. |
| `apps/qt/src/bridge/upstream_session.rs` | EXTEND the existing thin QObject request/poll/file-picker adapter; reuse its compiled registration. |
| `apps/qt/qml/upstream/UpstreamRxmerDesignerDialog.qml` | ADD a uniquely named direction-specific editor using shared dialog, action, plot/navigation and presentation owners. |
| `apps/qt/qml/upstream/RxmerDialog.qml`, `UpstreamWorkbench.qml`, bridge registration and `apps/qt/build.rs` | EDIT navigation and compiled registration only. |
| README and upstream/Designer guides | UPDATE accurate direction labels and an actual native screenshot after acceptance. |

## Requirements and dependency order

- [REQ-US-RXMER-DESIGN-01](../../../requirements.md#req-us-rxmer-design-01)
- [Canonical architecture](../../../architecture.md#unified-pnm-and-capture-admission)
- [API task](../../checklist.md#task-us-rxmer-design-api-01), then
  [Qt task](../../checklist.md#task-us-rxmer-design-01).

The API unit adds `SyntheticRxmerCapture::design(request, recipe)` and
`design_from_json(input)`; native Python mirrors `design_from_json(request)`.
The envelope is version 1, format `merlin.upstream.rxmer-design`, with `request`
holding an unchanged generator request and `recipe` holding the existing typed
recipe. Generation is immutable, bounded to the existing request/grid limits and
does no I/O. The result retains its original binary/capture/to_json methods.
Old generator JSON and outputs remain byte-compatible. Single-capture scope is
explicit; invalid recipes reject before publication and never clip implicitly.

`apply_to_configuration(&ConfigurationDocument)` returns a validated new synthetic
document with actual exported readings, preserving all other settings and original
source bytes. Python mirrors this operation. The native editor reuses the existing
correlated upstream draft worker for Apply, including stale/Busy/Cancel handling.
At the initial Designer milestone, measured plans retained their read-only
association boundary. The [source-edit contract](viewer.md#editing-an-associated-source)
adds editing for an individual associated RxMER and preserves its original. Existing
workbench schemas persist materialized values unchanged; the exported sidecar
retains the editing recipe and explicit synthetic file metadata separately.

## Acceptance

API acceptance: independent tilt/ripple/notch arithmetic, both numerologies,
missing positions, deterministic seeded variation, conversion policy, metadata,
version/unknown-field/resource rejection and immutable original generator bytes.
Run affected downstream Designer/export and upstream decoder regressions. Validate
an installed native wheel against independently executed Rust outputs.

Qt acceptance: real block navigation, native compiled registration, asynchronous
preview/export/cancellation and stale-result protection; finite request, result,
transport and presentation retention; rejected requests preserve the old preview;
exports refuse existing destinations and retain the exact binary/sidecar pair.
Verify mouse/keyboard chart navigation, dark/light/narrow layout, native file
selection and actual generated screenshot. Run affected QML/adapter tests,
formatting, Clippy, final API boundary and documentation/traceability checks.

No workbench schema or session lifecycle changes are needed for this editor.
Apply changes only the existing explicit synthetic RxMER selection after native
validation. Full unrelated FEC/CLI/workspace and release/install gates
are not prerequisites; all affected generator, API and CXX-Qt consumers are.

## Validation evidence

API acceptance: 131 complete `pnm-input` cases passed, with one existing exhaustive
downstream case left ignored (its preceding UI-EXAMPLES-04 acceptance is retained).
All five new Designer cases, 29 facade cases and six unchanged downstream Designer
kernel cases passed. Eight installed native tests passed against independent Rust
examples for both grids, preserving the original generator bytes and decoder
contracts. The focused application test also rejects incompatible physical H and
uncovered scheduled carriers. [Named execution evidence](designer-api-results.json).

Qt acceptance is complete on the development VM, using the compiled native
application and public Rust API. The complete Qt crate passed 653 cases with one
existing ignored case. After the Designer-only runtime-preservation correction,
all four focused worker/Apply/export cases passed again, including the actual
curated 50 kHz workbench's accepted options and receiver policy. The complete QML
run passed 453 cases; the final focused run passed 11, including the subsequently
added cold-created dialog regression. These overlapping runs are not additive
counts or a claim that the final refinements reran every suite.

Native navigation, all four effects, before/after preview, physical-index drag
zoom, advanced CMTS metadata, light/dark appearance, exclusive directory selection,
exact exported bytes and Apply → Start were exercised. The supported native
minimum surface keeps all footer actions visible; the narrower responsive layout
also passed QML checks. A test-driver failure selected a hidden picker helper
window; filtering for the actual mapped native dialog resolved it without a
product change. Starting from Home rather than Recent allowed the native GTK
folder chooser to accept the explicit existing directory.

The actual Qt model saved an applied upstream workbench. Both public Rust and
independently installed native Python loaded and ran those same bytes, yielding
Completed, 1,976 compared bits and zero errors. Original inputs, the downstream
session, accepted runtime/receiver policy and original source provenance remain
preserved. Native exported binary/sidecar values also match the installed public
API. The [README screenshot](../../../images/workbench/upstream-rxmer-designer-dark.png)
is an actual optimized native window, not a mock plot.

Final all-target Qt Clippy, formatting, zero-direct-science dependency boundary,
feature links, requirement/checklist/architecture traceability and Python guide
freshness pass. [Executed Qt evidence](designer-qt-results.json) records commands,
source identities, named focused cases, native artifacts and omissions. The API
unit's complete input/facade/downstream-effect/native results above remain valid;
this Qt-only unit does not rebuild its unchanged wheel or rerun unrelated full
PHY/FEC/CLI, installed packaging, other platforms, hosted CI or publication.
No Qt-specific scientific algorithm, new QObject class or saved schema was added.
