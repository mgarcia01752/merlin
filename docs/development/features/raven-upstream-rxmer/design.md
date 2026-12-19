# RAVEN-RXMER and supported PNM codecs

See the [consumer matrix and acceptance evidence](validation.md).

Historical plan. The [2026-12-19 revision](#authoritative-codecs) supersedes the proposed pin and encoder split. The official
[checklist](../../checklist.md#raven-upstream-rxmer-integration) owns delivery status.
This plan follows the user's direction to accept RAVEN decoding, rather than
make RAVEN reproduce MERLIN's provisional parser. No RAVEN files were modified.

## Reviewed baseline

Reviewed 2026-11-26 against MERLIN master `74938a67ddd12daf6d943b81425cff67065ed412`.
Its tree/index were clean; the three existing local commits remain preserved.
RAVEN's public annotated tag [v0.6.0](https://github.com/PyPNMApps/raven/tree/v0.6.0)
has tag object `6145dd1114d4841ded2192a3ba2dd1cd0b8e3823`, peeling to
`40d88f4ecd0658fb921d70063af000d1bb918d99`. The clean read-only reference checkout
matched that commit. Remote identity and Actions were independently checked.

The [CI run](https://github.com/PyPNMApps/raven/actions/runs/45870321933) succeeded.
Its native jobs were skipped; that is not native parser-test evidence. At the
18:00 UTC observation, [release validation](https://github.com/PyPNMApps/raven/actions/runs/45870321729)
was still running: Ubuntu 24.04/26.04 native jobs succeeded; other native jobs
remained in progress. Publication and all-platform acceptance were not inferred.
Refresh these changeable statuses before source adoption.

MERLIN currently embeds package `pnm` 0.3.6 from revision
`5fbd5561f3e06b73486546b5ffa520279080a5eb` in `third-party/raven/pnm`. It also has a
functional independent upstream decoder, generator and Designer. Those are not
empty stubs; replace their decoding dependency through an explicit migration.
The [source review](review.json) records inspected identities and scope.

## Selected architecture

RAVEN owns binary interpretation. MERLIN owns its input resource policy, owned
capture/API representation, synthetic generation, complete measurement association,
simulation and presentation. Use the public typed Rust parser:

```rust
use pnm::pnm::parser::{
    cmts_us_ofdma_rxmer::CmtsUsOfdmaRxMer,
    parse_limits::ParseLimits,
    pnm_header::HasPnmHeader,
};
```

`CmtsUsOfdmaRxMer::parse(bytes, limits)`, `metadata()`, `raw_values()`,
`values_db()` and `pnm_header()` provide the required decoder contract. Parse
while borrowing the caller's bytes, then construct MERLIN's existing owned header,
readings and original-byte snapshot. Do not store a self-referential borrowed
parser in an owned capture or introduce unsafe code.

```mermaid
flowchart LR
    Source[Original binary or lossless source JSON] --> Adapter[MERLIN pnm-input]
    Adapter --> Decoder[Repository-owned RAVEN pnm Rust parser]
    Decoder --> Capture[Owned MERLIN RxmerCapture]
    Capture --> Rust[merlin upstream inputs]
    Rust --> Python[Existing merlin Python distribution]
    Rust --> Qt[Existing thin Qt adapter]
    Capture --> Association[Explicit measured-plan validation]
    Association --> Engine[Upstream simulation]
```

Refresh the coherent reusable RAVEN source/test/license closure in
`third-party/raven/pnm`, pinned to the peeled commit above, retaining its upstream
package version 0.6.0 and notices. Preserve the standalone three-member test
workspace; exclude RAVEN's viewer, CLI, Qt and Python packages from production
imports. Do not introduce a Git dependency, sibling checkout, access token,
RAVEN wheel, Python calculation or callback from RAVEN into MERLIN. This preserves
[REQ-CI-PNM-01](../../../requirements.md#req-ci-pnm-01).

MERLIN Python continues to wrap MERLIN Rust. RAVEN's `raven_pnm.NativeCapture`
is useful as an independent acceptance consumer, not a runtime dependency.
Qt continues through the existing `merlin::upstream::inputs` facade. No new
public method or QObject is needed for this adoption.

## Compatibility decisions and required adaptations

| Contract | Observed difference | Integration decision |
| --- | --- | --- |
| Binary identity/scaling | Both use PNN105 major 2, 297-byte header, quarter-dB octets and `0xff` unavailable. | REUSE RAVEN; preserve raw padding, minor version, timestamps, ordering and gaps. Retain both independent literal-vector sets. |
| CCAP identity | MERLIN currently permits non-UTF-8 prefixes and renders unavailable text; RAVEN rejects invalid UTF-8/control characters. | Accept RAVEN's validation. Record the changed rejection behavior and update affected acceptance assertions explicitly. No sanitizing originals, permissive decoder fork or silent fallback. |
| Frequency arithmetic | RAVEN checks derived `u32` frequencies; MERLIN's raw decoder currently does not. | Accept RAVEN's overflow rejection, retaining structured field/offset diagnostics. Do not fabricate frequencies or widen RAVEN types locally. |
| Raw grid versus runnable grid | RAVEN admits its checked encoded carrier domain; MERLIN currently couples raw parsing to a 4096/2048 FFT span. | Allow RAVEN-valid observations within MERLIN's explicit resource budget to be inspected. Enforce FFT coverage at measurement association, before any slice/index operation. Raw admission does not imply runnable input. |
| Resource policy | RAVEN defaults to 65,536 samples; MERLIN currently bounds this adapter to 4,096 readings/4,393 bytes. | Pass an explicit named MERLIN limit; retain current budgets initially. Larger captures fail as resource policy, not unsupported file format. Raising budgets is separate work. |
| Errors | RAVEN adds `ErrorCode::InvalidField`; MERLIN Pre-Eq has an exhaustive old enum match. Its parser fields/offsets also differ from MERLIN's old decoder. | Update the exhaustive Pre-Eq mapping in the source-upgrade unit. Map typed errors at the RxMER adapter; document intended category/field/precedence changes instead of matching display strings. |
| JSON and imports | RAVEN's canonical JSON differs from MERLIN's inspection and lossless-source schemas. | Preserve MERLIN's existing public names, signatures and schemas using an adapter; do not replace `RxmerCapture::to_json()` with RAVEN JSON. |
| Pre-Eq flag and averages | Both retain raw metadata. RAVEN does not assert Boolean wire coding. | Preserve raw values and MERLIN's explicitly optional 0/1 rendering. Existing runnable-plan checks remain separate. |
| Synthetic Designer | MERLIN owns generation/effects and its provenance sidecar. | Keep the encoder/recipe kernel; validate generated bytes through RAVEN. Preserve exact existing output bytes, synthetic labels and no-clobber exports. |

The raw-grid change must be atomic with an association guard. In
`crates/pnm-input/src/upstream/association.rs`, `MeasuredExperiment::prepare()` currently copies
readings into `grid[first..first + len]`, relying on the old decoder's FFT check.
Use checked extent calculation and checked destination access, returning a
structured association error for an out-of-channel capture. Test nonempty and
empty extents outside each numerology. Do not broaden runnable simulation modes.

The source inventory comparison found 123 unchanged and 15 changed entries among
the existing 138 imported records, plus seven new core source/test/example Rust
files. This is not the final import manifest. Changes include common-header
dispatch, diagnostics and channel-response helpers, so a parser-file-only copy
or upstream-RxMER-only regression is insufficient for source-upgrade acceptance.
Review the complete 0.6.0 reusable closure, new synthetic fixtures, notices and
adapted-readme originals before producing its final hash inventory.

## Exact owner and reuse map

| Path / symbol | Decision and planned work |
| --- | --- |
| `third-party/raven/pnm`, its `provenance.json` and standalone `Cargo.lock` | ADAPT the coherent pinned Apache source/test/resource closure; retain originals and exact imported hashes. |
| `crates/pnm-input/Cargo.toml`; root, Qt and Python `Cargo.lock` | EDIT local version pin and all affected locked graphs together; no remote source dependency. |
| `crates/pnm-input/src/upstream/pre_eq.rs::decoder_error` | EDIT exhaustive mapping for `InvalidField`; retain existing Pre-Eq behavior and tests. |
| `crates/pnm-input/src/upstream/rxmer.rs::RxmerCapture` | ADAPT existing constructors to RAVEN; retain owned public representation and JSON/source-envelope operations. Remove independent binary decoding after acceptance. |
| `crates/pnm-input/src/upstream/rxmer_format.rs` | RETAIN encoding offsets and named generation/resource policies where still used; do not retain a competing decoder. |
| `crates/pnm-input/src/upstream/association.rs::MeasuredExperiment::prepare` | EDIT checked channel-span admission before copying; retain identity/time/probe/reference-plane restrictions. |
| `crates/pnm-input/src/upstream/source_json.rs`, `synthetic_rxmer.rs`, `synthetic_rxmer/design.rs` | REUSE transport, generation, immutable application and provenance; verify they reach the authoritative parser. |
| `crates/merlin/src/lib.rs`, `bindings/python/src/upstream/capture.rs`, `bindings/python/python/merlin/upstream.pyi` | REUSE public exports/bindings without renaming or adding APIs. Verify structured-error parity and owned lifetimes. |
| `apps/qt/src/upstream/workbench/captures/{inspection,designer,plot}.rs` | REUSE facade-backed consumers; adapt only necessary diagnostics. Preserve bounded physical-index plots and no PLC. |
| `tools/development/check_sources.py`, its repository-source tests; `tools/packaging/{notices,common}.py` | REUSE and extend only required closure/notice inventories; verify extracted-source independence. |
| Existing upstream input/API/association/Designer and downstream capture tests | RETAIN independent vectors, update explicitly superseded parser-policy assertions, add association no-panic tests and cross-parser valid-vector parity. |

## Requirements and task order

New obligation: [REQ-US-RXMER-RAVEN-01](../../../requirements.md#req-us-rxmer-raven-01).
Architecture: [planned adoption](../../../architecture.md#planned-raven-upstream-rxmer-integration).
Existing [generator](../upstream-synthetic-rxmer/design.md),
[Designer](../upstream-synthetic-rxmer/designer.md), source-closure and backend
acceptance remain historical evidence. Do not reopen completed FEC/UI planning.

1. **RAVEN-RXMER-01:** freeze source identity, valid/malformed differential
   vectors, admission/error change matrix and runnable-grid rejection tests.
2. **RAVEN-RXMER-02:** refresh the coherent pinned source closure, local manifests,
   locks, notices and required exhaustive diagnostic mapping as one buildable unit.
3. **RAVEN-RXMER-03:** delegate RxMER parsing and add association bounds atomically;
   preserve wrappers, JSON, synthetic bytes, provenance and downstream consumers.
4. **RAVEN-RXMER-04:** finish Rust/Python/CLI/Qt/persistence and independent-source
   acceptance, reconcile actual support/docs and record final evidence.

All four tasks remain unchecked. Planning review is not runtime acceptance.

## Validation plan

Level 1: changed adapter/association and original RAVEN RxMER tests, formatting,
relevant warnings-denied Clippy, source checks and API boundary checks. Include
the modified Pre-Eq consumer and both directions whenever the shared import changes.
Use existing Cargo artifacts; no routine wheel rebuild for documentation/Qt-only
follow-ups.

Level 2: complete imported decoder workspace and complete `pnm-input` tests;
affected facade, upstream measured/source-JSON/Designer/generator and downstream
DPD/RxMER/Pre-Eq tests. Use independent literal vectors, all octets, both grids,
empty/all-unavailable data, invalid identities, truncations, EOF/limits, frequency
overflow and out-of-FFT inspection/association rejection. A malformed or rejected
replacement must preserve accepted configuration/results. Verify exact generated
binary/sidecar hashes and all existing curated workbenches.

Build one fresh installed MERLIN Python wheel for the changed Rust dependency.
Test existing imports, structured errors, original ownership, source JSON,
synthetic design and measured plans against separately executed Rust output.
Include actual Qt preview/export/Apply and Qt-saved WB Rust/Python replay; run
affected QML and the architectural boundary. Do not import the RAVEN Python wheel
into MERLIN's runtime or compare only two callers of the same unverified oracle.

Level 3, once at the decoder-adoption milestone: applicable complete workspace,
analysis-only, native Python, CLI, Qt/QML and project-persistence regressions;
source/package notices, all four locks/audits and extracted-source builds with
empty source caches and Git repository transport unavailable. Preserve standard
hosted gates when an authorized push occurs. RAVEN CI is upstream evidence only;
MERLIN must establish its own integrated results. Unexecuted platform/install or
publication gates remain explicitly unverified.

Current executed validation is source/contract review and documentation checks
only. No MERLIN implementation, parser test, new wheel or hosted acceptance is
claimed by this plan.

## RAVEN handoff

No confirmed RAVEN parser defect was established by this source review. The
known admission/error differences are explicit adaptation work in MERLIN.
The requested [RAVEN Codex prompt](raven-codex-prompt.md) gives exact symbols,
wire expectations, bounded consumer cases and reporting rules. It asks for
targeted confirmation and fixes only for demonstrated failures, not a speculative
API expansion or a change to imitate MERLIN's former permissive decoder.

## Authoritative codecs

Revision: 2026-12-19. [Architecture](../../../architecture.md#planned-raven-upstream-rxmer-integration) · [REQ-US-RXMER-RAVEN-01](../../../requirements.md#req-us-rxmer-raven-01) · [source independence](../../../requirements.md#req-ci-pnm-01).
[01](../../checklist.md#task-raven-rxmer-01) covers inventory, [02](../../checklist.md#task-raven-rxmer-02) provenance, [03](../../checklist.md#task-raven-rxmer-03) codec ownership and regression, [04](../../checklist.md#task-raven-rxmer-04) consumer equivalence, resources and acceptance.

The [RAVEN acceptance receipt](https://github.com/PyPNMApps/raven/blob/2e144403e3d52ef47550cef98c986b0f5dc035d8/docs/development/features/pnm-codec/rust/acceptance.json) names untagged 0.8.8 source efb533c429d653f8aaca830b3f5c392eedba0224. The receipt commit changes no core, logging or fixture source. Checked all 44 hashes against the tested baseline with the two documentation entries at the receipt commit. The independent Linux consumer passed PNN4 and PNN105. MERLIN verifies all six families independently. Previous pin 0.3.6 at 5fbd5561f3e06b73486546b5ffa520279080a5eb occupied 865,113 tracked bytes.

| Operation and wire contract | Existing owner and change | Consumer checks |
| --- | --- | --- |
| PNN4 1.0 downstream RxMER | CaptureLoader already delegates. Replaced rxmer_export framing with CodecDocument. Preserve quarter-dB octets and unavailable 255. | Profile association, Designer rounding, clamp, missing carriers, public JSON |
| PNN10 1.0 modulation | Delegated read. Replaced profile_export packet assembly with typed range schemes. | Profile IDs, physical runs, skip schemes and saved selection |
| PNN2 1.0 channel estimate | Delegated read. No new binary export. Designer responses remain simulation inputs. | Complex scaling, exclusion and receiver settings |
| PNN105 2.x CMTS RxMER | Replaced upstream/rxmer and synthetic_rxmer wire logic with typed parsing and writing. Keep CCAP padding, nonzero minor, physical offsets and 255 gaps. | Both upstream spacings, checked FFT extent, hold/interpolate and measured edits |
| PNN6 and PNN7 1.0 current and last update | Use CmUsOfdmaPreEq for headers and signed network-order IQ, s2.13 and s1.14 respectively. No new export. | Bank identity and order, measured playback and lossless source |
| Major 1 Pre-Eq with nonzero minor | RAVEN requires 1.0. Preserve existing explicit compatibility path only for those minors. | Upstream handoff: specify and test opaque minor retention before removing this exception. Never change the input version. |

RAVEN handles measurement JSON for supported codec documents. MERLIN retains source envelopes, analysis consumers, UCD and ranging messages, RF transforms, sidecars, workbench state and public schema validation. Keep standalone Cargo path resolution, five lockfiles, Apache and PyPNM notices, original tests, developer setup verification and the approved serde_json pin. See the owner map and validation plan above. No new measurement family or API surface.
