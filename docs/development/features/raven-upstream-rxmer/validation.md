# MERLIN — Authoritative RAVEN PNM Integration Status

Revision: 2026-12-19. MERLIN 0.8.4 working tree on master at
`2f1294b6ce7b151ab4b7009f61909f93cd77ad72` (Documentation: Clarify API-only release downloads).
No integration commit, tag or publication. [Architecture](../../../architecture.md#planned-raven-upstream-rxmer-integration) · [Requirement](../../../requirements.md#req-us-rxmer-raven-01) · [operation inventory and pin selection](design.md#authoritative-codecs).

## Execution

The four milestones cover inventory, source, integration and consumer acceptance.
The proposed PNM-INTEGRATION items map to those existing records in order as
01 → source review, 02–05 → implementation and 06–07 → consumer verification and reporting.

[RAVEN-RXMER-01](../../checklist.md#task-raven-rxmer-01)
replaces the historical 0.6.0 candidate with tested RAVEN 0.8.8 at
`efb533c429d653f8aaca830b3f5c392eedba0224`. Verified 44 acceptance digests,
the public encoder, typed decoders and test fixtures. The [retained inventory](../../../../third-party/raven/pnm/provenance.json)
records upstream Git blobs and SHA-256 for 224 entries, including the local
serde_json 1.0.157 manifest adaptation and original README copies.
Executed: `python3 tools/development/check_sources.py` — exit 0 — checked hashes, local closure and exact pin.

[RAVEN-RXMER-02](../../checklist.md#task-raven-rxmer-02)
covers [source tests](../../../../tools/development/tests/test_repository_sources.py),
all five Cargo locks including the standalone consumer, and the retained workspace.
No new registry package. The optional native-input feature uses the path dependency.
Build-only geometry uses the same retained source. Removed two stale Clippy 1.85
overrides so both PHY build scripts inherit the existing Rust 1.100.1 floor.
Executed: `scripts/cargo-local.sh test --manifest-path third-party/raven/pnm/Cargo.toml --workspace --locked` — exit 0 — 144 passed in 10.13 s including compilation.
Executed: `python tools/packaging/license_inventory.py write` — exit 0 — 219 locked registry identities, consolidated notices and publication digests.
Executed: `python -m unittest discover -s tools/development/tests -p test_repository_sources.py` — exit 0 — 8 tests including identity, damage and cache independence.
The four standard Cargo audits and separate example lock audit reported no vulnerabilities.
Existing maintenance and yanked warnings remain visible. Apache-2.0 PNM and PyPNM
credits ship with the Apache API and the separately GPL-3.0-only desktop.
The complete upstream NOTICE includes attributions for optional application code
outside this dependency graph. No RAVEN application, Qt or Python dependency enters the core.

[RAVEN-RXMER-03](../../checklist.md#task-raven-rxmer-03) uses the
[typed loader and shared writer](../../../../crates/pnm-input/src/lib.rs),
[profile](../../../../crates/pnm-input/src/profile_export.rs),
[downstream RxMER](../../../../crates/pnm-input/src/rxmer_export/mod.rs),
[upstream RxMER](../../../../crates/pnm-input/src/upstream/rxmer.rs),
[Designer](../../../../crates/pnm-input/src/upstream/synthetic_rxmer.rs),
[Pre-Eq](../../../../crates/pnm-input/src/upstream/pre_eq.rs) and
[checked association](../../../../crates/pnm-input/src/upstream/association.rs).
Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test upstream_pre_eq --test upstream_rxmer --test drop_admission --test pnm_round_trip` — exit 0 — 27 passed in 15.13 s.
The [consumer tests](../../../../crates/pnm-input/tests/pnm_round_trip.rs) run through the workspace SW-QA.
All six families reproduce exact B0/B1/B2, typed D1/D2 and codec JSON.
The binary and JSON test took 0.028 s under nextest. Raw PNN105 can exceed an
FFT. Association rejects empty, nonempty and crossing extents at 2048 and 4096.
Preserve the 4393-byte and 4096-reading limits. RAVEN rejects control or invalid
UTF-8 before NUL at byte 14 and arithmetic overflow at 286 or 290. Opaque padding,
unknown flag and minor bytes survive. Malformed lengths map to the public
declaring offsets 293 and 30. Truncation, trailing data, bad identifiers, versions,
spacing, resource exhaustion and all 256 octets remain covered by
[the literal suite](../../../../crates/pnm-input/tests/upstream_rxmer.rs).
Empty and all-missing observations remain inspectable. Simulation requires usable
coverage. Existing Apply and replacement tests protect previously admitted owners.

The [downstream API](../../../../crates/ofdm/src/api/inputs.rs) exposes exact decoded
JSON bytes and SHA-256 alongside originals. Its analysis JSON boundary therefore
remains. INPUT-02 revision 1 accepts the original 0.3.6 and current 0.8.8 producer
declarations. Lossless RAVEN codec JSON is internal. Designer JSON, workbench
documents, inspection and source envelopes retain their existing schemas.
The [Pre-Eq compatibility handoff](raven-codex-prompt.md#pre-eq-minor-versions)
covers the only retained vendor-minor reader. Neither Pre-Eq nor channel
estimation gains a new public binary export. No additional PHY capability.

### Scientific checks

Both measured upstream plans run twice with all PNM inputs reconstructed, using
identical UCD, association, IUC, configuration, options, payload, seeds and budgets.
Compare complete reports except wall time and per-execution generation/run IDs.
Downstream profile A uses explicit measured response and RxMER, one observation,
identical settings and a 300000 ms runtime budget. Compare engine status, settings,
summary, carrier MER and receiver reliability. Equality covers acquired/completed
state, compared and erroneous bits, BER, FEC classes and LDPC statistics.
No tolerance change. The Table 410 control changes 23.75 to 24 dB in a private
copy and detects the changed octet. MERLIN's signed IQ literals, all-octet tests,
original JSON fixtures, Designer clamp/rounding and exact shipped files remain independent checks.

Executed: `scripts/test-local.sh all` — exit 0 — 1082 workspace passes, four skipped, two doctests, four example tests, 14 example invocations and 143 analysis tests in 501 s.
This run preceded the final diagnostic and classifier corrections. The focused
suite above reran those paths. The CLI suite separately passed 35 tests in 28.37 s.
Executed: `scripts/test-local.sh workspace -E 'package(pnm-input) | package(ofdm-fec-cli)'` — exit 0 — final affected suite passed 226 cases in 195 s.
Executed: `python tools/testing/fec_benchmark/baseline.py` — exit 0 — 1360 downstream and 1432 upstream flat inputs verified.
The installed wheel passed scientific-smoke and scientific-fast including shaped
replay and negative controls. Preserved archived 2792 flat trials and 60 physical
or frequency-selective experiments. No full sweep, baseline regeneration or
changes to the acceptance thresholds.

### Consumer verification

[RAVEN-RXMER-04](../../checklist.md#task-raven-rxmer-04) remains open for platform and package acceptance.
Evidence is scoped to individual consumers. Partial indicates a narrower test than
the requested comparison. NA means no operation on that public surface.

| Verification | Rust | Installed Python | Qt | CLI |
| --- | --- | --- | --- | --- |
| DS RxMER | Pass | Pass | Pass | Pass JSON |
| DS profile | Pass | Pass | Pass | Pass JSON |
| DS channel estimate | Pass | Pass | Pass | Pass JSON |
| US CMTS RxMER | Pass | Pass | Pass | Pass |
| US current Pre-Eq | Pass | Pass | Pass | Pass |
| US last update | Pass | Pass | Pass | Pass |
| Supported binary encoding | Pass | Pass | Partial, designer and export reviews | NA |
| In-memory reconstruction | Pass, six | Partial, public exports | Partial, indirect export checks | NA |
| Independent golden values | Pass | Pass | Partial, presentation | Pass, Rust parity |
| Invalid inputs | Pass | Pass | Pass | Pass |
| Configuration association | Pass | Pass | Pass | Pass |
| DS simulation | Pass paired | Pass | Pass, combined | Pass channel |
| US simulation | Pass paired | Pass | Pass, combined | Pass measured |
| Workbench persistence | Pass | Pass | Pass | NA |
| Scientific regressions | Pass | Pass smoke and fast | Pass, combined | Pass command tests |
| Independent deployment | Pass | Pass | NA | Pass archive |

The CLI imports three decoded JSON documents and inspects upstream binary or
measured plans. It has no codec reconstruction, binary export or desktop
workbench command. See [import](../../../../crates/cli/tests/pnm_import.rs)
and [upstream execution](../../../../crates/cli/tests/upstream.rs).
The [native parity runner](../../../../tools/testing/native_api.py) uses fresh Rust
reference processes and isolated Python installation. The first installed run
exposed a Pre-Eq diagnostic regression. The adapter now restores byte 30 for
malformed extents, protected by both Python and a new Rust regression.

Executed: `python tools/testing/native_api.py --wheel-dir local/pnm088/verified --output local/pnm088/parity-run` — exit 0 — 292 installed tests in 264.728 s, 56 commands including 11 separate Python examples and native export inventory in 516.34 s.
[Originals and both receivers](../../../../bindings/python/tests/test_combined_project.py),
[measurement errors](../../../../bindings/python/tests/test_upstream_measured.py)
and [metadata](../../../../bindings/python/tests/test_upstream_rxmer_capture.py)
exercise the installed package. The wheel exposes only the supported public
exports, so Python round-trip evidence covers those operations. Each interface
uses the same deterministic input scenarios. Only Rust directly invokes the
six canonical codecs and compares original and reconstructed simulation inputs.

Executed: `scripts/qt-desktop.sh test` — exit 0 — 734 passed, two opt-in tests ignored and 642 QML cases passed in 317.68 s including build.
Qt Rust and QML cases cover measurement imports, invalid replacement, axes,
channel preview, downstream Designer cancellation, Apply, export and gaps.
Native release-profile XCB probes used private Xvfb displays. The
[Pre-Eq review](../../../../apps/qt/tests/pre_eq_playback_review.py) passed
three cases in 26.31 s. The [channel review](../../../../apps/qt/tests/channel_workbench_review.py)
passed measured and ideal-light in 4.90 s. The [configured export review](../../../../apps/qt/tests/configured_rxmer_export_review.py)
passed 25 and 50 kHz with --missing in 27.58 and 21.41 s including picker,
collision, original, edited and derived captures decoded by the installed wheel.
All four probes ran again with the corrected binary and wheel.
Manual downstream native Designer file-dialog parity and a packaged desktop
launch remain open. The opt-in file-probe parity and project regeneration
tests were outside the default suite.

The [combined review](../../../../apps/qt/tests/combined_project_review.py)
initially inspected the last checked IUC 13 instead of scheduled IUC 9.
The [probe](../../../../apps/qt/qml/validation/CombinedProjectReviewProbe.qml)
now explicitly selects the fixture IUC through the existing setup helper.
It closes the isolated alternate case after capture without persisting the
temporary checkbox change. No application default or expected metric changed.
The first corrected run recorded all three expected results but waited for a
dirty-project prompt on alternate close and was stopped. The final run passed all three cases.
Executed: `xvfb-run -a -s "-noreset -screen 0 1600x900x24" python apps/qt/tests/combined_project_review.py local/pnm088/combinedfinal-data` — exit 0 — 163.68 s, peak process RSS 516000 KiB.
The table records native signals from the final run.

| Native project | DS bits / errors | US IUC and spacing | US compared | Errors | UFEC |
| --- | --- | --- | --- | --- | --- |
| Initial | 12000 / 0 | 9 at 50 kHz | 8388608 | 185777 | 648 |
| Save As, Save, reopen | 12000 / 0 | 13 at 50 kHz | 8388608 | 0 | 0 |
| Alternate | 1779000 / 0 | 9 at 25 kHz | 8388608 | 186637 | 585 |

The initial case agrees with the [Rust combined test](../../../../crates/pnm-input/tests/combined_project.rs)
and installed Python test. Alternate upstream totals match the [independent IUC record](../profile-performance/iuc-validation.md).
The native test verifies result ownership across direction switches and edits.

### Resources and platforms

Development VM observations only. Retained source changed from 865113 bytes
(0.3.6 at `5fbd5561f3e06b73486546b5ffa520279080a5eb`) to 1874765 bytes
in 236 files including fixtures and legal records. The 11 pnm-input production
files have 303 added and 242 removed lines including comments, validation and
formatting. Three manual writers and a manual PNN105 parser were removed.
The RxMER parser and layout account for 102 removed lines. The three
writer files and measured design call account for 64 removed lines. These
counts include the surrounding adaptation and exclude tests. Added five consumer tests, one overflow case, one Pre-Eq
diagnostic case and one dependency identity test. Updated Rust, CLI, Python and
Qt assertions. Native-hardware characterization remains separate.

The independent wheel build used a tracked-plus-new source extract without .git,
an empty Cargo home, registry downloads and GIT_ALLOW_PROTOCOL=file. It took
44.57 s with peak build RSS 873604 KiB. The ABI3 wheel is 4474383 bytes,
SHA-256 `62a7c7051ec20b4f0d7f01c436190a7bbfeb6a26fc2f4d4c8c8db43202dc1ac6`.
The standalone Rust manifest built in 46.81 s and ran saved 50 kHz and
programmatic 25 kHz examples in 82.88 and 2.86 s with peak RSS 22692 and
30760 KiB. Release-profile CLI 7211824 bytes, archive 39944094 bytes,
Qt executable 35409080 bytes. Desktop payload staged independently.
Packaging tests passed 39 cases. Development dry-run passed. Development
check confirmed Rust, Qt and pinned source readiness but exited 1 for missing
host packages including libssl-dev, clang and Xvfb. No system installation.

| Environment | Rust | Python | Qt | CLI |
| --- | --- | --- | --- | --- |
| Ubuntu 22.04 x64 development exception | Workspace and standalone | Native 3.12 | Qt 6.8.3 XCB/Xvfb | Tests and archive |
| Ubuntu Base 24.04 x64 | Native build open | 3.12.16, 3.13.18, 3.14.10 pass | Native DEB open | Archive import and US run |
| Ubuntu Base 26.04 x64 | Native build open | Same three pass | Native installation open | Archive import and US run |
| Windows x64 | Open | Open | Open | NA for distribution |

Checksum-verified Ubuntu Base userspaces shared the VM kernel. Each of the six
fresh installs ran nine namespace cases, strict consumer typing and three scripts.
Both userspaces ran 3.12 scientific smoke and fast. The extracted CLI
archive imported the three downstream JSON inputs, inspected golden PNN105
and completed the measured upstream plan in each userspace. Both returned
1976 compared bits and zero errors. CLI and wheel archives and the staged Qt
payload contained byte-identical Apache license, NOTICE, nested PyPNM credits,
source provenance and both consolidated inventory documents. These are compatibility
checks on Linux-built artifacts. Native release-host builds, DEB installation
and Windows execution require the corresponding environments. No hosted push
or release was authorized. No v1.0 readiness claim.

### Regression gates

Executed: `python tools/validation/sw_qa.py focused --lint-checker` — exit 0 — all 18 checks passed in 132.22 s, including formatting, warnings-denied Clippy, typing and standard Cargo audits.
Executed: `python tools/validation/feature_documentation.py --arc-base 2f1294b6ce7b151ab4b7009f61909f93cd77ad72` — exit 0 — functional range and historical routes verified.
Executed: `python -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — 55 passed.
The [SW-QA Rust routing](../../../../tools/validation/sw_qa.py) runs workspace
tests for adapter changes and retained tests for the separate source tree.
The working tree has 90 modified tracked files and 93 new files including
91 upstream files or retained copies. No staged changes. Source hashes,
manifest pin, README copies and all five before/after registry package and
checksum sets were checked separately. No registry addition or removal.
Ignored VM logs and probe captures are under `local/pnm088/`.

### Reference hashes

SHA-256 of the inputs used in the paired regression. The retained
[provenance](../../../../third-party/raven/pnm/provenance.json) includes the
PNN105 and both Pre-Eq golden binaries.

| Input | SHA-256 |
| --- | --- |
| DS channel | e06997c3fcc35456ebbec5d03933814f3aebb1e412afe68989850e8c506103e5 |
| DS profile | bfefd266de98685fe158630c5f98c4a7a57cb22feb55bcdd92012c06135c824a |
| DS RxMER | 864ba70b0361bd8b4912b55f55e8db72dd7b319b478ce1988103979e0b19c98e |
| US 25 kHz measured plan | d5086644b6dd2222857c12dfe67b7d2b5be93cbc39f7df777aabc7276cc928f0 |
| US 50 kHz measured plan | 3ac802bc33ae1137472d19f728d1be0cd30e267b2dd1926f6db34b4d84ecc374 |
