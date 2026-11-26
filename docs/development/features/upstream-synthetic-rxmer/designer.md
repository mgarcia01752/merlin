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
| `apps/qt/src/bridge/upstream_session.rs` | EXTEND the existing thin QObject request/poll/file-picker adapter; reuse its compiled registration. |
| `apps/qt/qml/upstream/RxmerDesignerDialog.qml` | ADD a direction-specific editor using shared dialog, action, plot/navigation and presentation owners. |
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
Measured plans retain their existing read-only association boundary. Existing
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

Qt implementation/acceptance remains pending; the API evidence does not complete
the window, navigation, persistence-consumer or README screenshot acceptance.
