# Example layout

## EXAMPLES-01: distinguish CLI requests from desktop workbenches

Move the eleven top-level CLI request/settings JSON files into `examples/cli/`.
Move the associated sample payload into `examples/cli/payloads/`. Add a README
there with file purpose, use cases and runnable commands; add `examples/README.md`
as the discoverable index. Preserve all moved input bytes exactly.

Keep `examples/workbench/` for UI-ready saved workbenches. Measurement JSON and
binary captures under `examples/measurements/` are shared input/test data; they
are not all CLI requests and remain in their current location with provenance.
Update tracked code, tooling, tests and documentation references using the exact
moved paths. Do not rewrite external/private inputs, captures or provenance hashes.

The shared desktop payload copies only the workbench and measurement example
trees plus the explanatory index, excluding `examples/cli/`. CLI archives retain
the entire public examples tree. Verify both packaging inventories, moved-byte
identity, links, old-path absence and affected Rust/CLI import tests. Rebuild the
latest Qt executable if its fixture references change. Continue UI-MSI-01 with
its existing native Windows evidence boundary after this organization task.

Implementation and checks: [validation](validation.md).

## Measurement collections

The migration extends [EXAMPLES-01](../../checklist.md#task-examples-01) at baseline `ef19fc5c`. Paths below are relative to `examples/`. Individual capture filenames and import-manifest sibling relationships stay stable.

| Previous collection | Current location | Contents and consumers |
| --- | --- | --- |
| `measurements/single-channel/` | `measurements/downstream/single-channel/` | Sanitized decoded RxMER, channel estimate and profile, original DPD and synthetic variants. CLI import, Rust, native Python and Qt share these inputs. |
| `measurements/channel-widths/` | `measurements/downstream/channel-widths/` | Synthetic 24/90 MHz cohorts with independent generation and CLI import tests. |
| `measurements/designed-rxmer/` | `measurements/downstream/rxmer/designer/` | User-supplied synthetic binary and sidecar for both public API examples. |
| `measurements/rxmer-fec-stress/` | `measurements/downstream/rxmer/fec-stress/` | Baseline PNM and derived error-boundary alternatives. Downstream projects also embed or ship capture bytes for offline reopening. |
| Three `channel-*.json` requests in the single-channel cohort and four per width in the width cohorts | `cli/downstream/single-channel/` and `cli/downstream/channel-widths/{24mhz,90mhz}/` | Standalone channel runs. CLI packages include these requests. Desktop packages carry their measurement inputs. |
| `measurements/upstream/synthetic-rxmer/` | `measurements/upstream/rxmer/generated/` | Generator and Designer inputs, binary results and matching sidecars for Rust, Python and Qt. |
| `measurements/upstream/full-width-iuc-performance/` | `measurements/upstream/rxmer/full-width-iuc-performance/` | Binary, generator provenance and verification per spacing. The five IUC projects and selectable master share the same binary at each spacing. |

The two identical width import manifests belong with their respective sibling captures. The downstream license and NOTICE copies travel with independently reusable collections. Workbench bundles embed or ship some of the same inputs to support offline reopening. These intentional copies retain their original bytes.

The [historical Qt placement receipt](../unified-qt-workbench/downstream-placement-evidence.json) and [generator execution receipt](../upstream-synthetic-rxmer/test-results.json) preserve the paths at execution.

The original upstream UCD, literal RxMER, Pre-Eq and measured-association paths stay stable for the pinned decoder vectors. The association JSON embeds its source cohort. Keep the historical source inventory, capture hashes and executed receipts at their recorded revision. Use this table for current paths. No SC-QAM or ATDMA collection was present. [Validation](validation.md#measurement-collections).
