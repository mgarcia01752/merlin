# MERLIN — Authoritative RAVEN PNM Integration Status

[Final v0.9.0 consumer decision](#final-consumer-acceptance) · The following v0.8.4 record preserves the original test state.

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

## Final consumer acceptance

2026-12-19 · MERLIN 0.9.0 · [RAVEN-RXMER-04](../../checklist.md#task-raven-rxmer-04)
· [REQ-US-RXMER-RAVEN-01](../../../requirements.md#req-us-rxmer-raven-01)
· [REQ-CI-PNM-01](../../../requirements.md#req-ci-pnm-01)
· [measurement architecture](../../../architecture.md#planned-raven-upstream-rxmer-integration)
· [CI architecture](../../../architecture.md#shared-master-and-release-validation-ci-consolidate-01)

This review supersedes the open consumer and platform dispositions in the
[earlier execution record](#execution). Keep that record for the original
failures, corrections, pin review and partial results. The [validation plan](design.md#validation-plan)
requires installed Rust/Python parity, actual Qt Designer, export, Apply
and persistence, milestone regressions, notices, five lock audits and
independent builds. The [first three milestones](../../checklist.md#task-raven-rxmer-01)
established the pin, source closure and adapter behavior.

Local tests used 56a15aeeb7baae9e680c19e278bee81d2d2ee8ea, Ubuntu 22.04.5
x64 development VM, Qt 6.8.3 XCB/Xvfb, Rust 1.100.1, Python 3.12.16,
PyO3 0.30.1 and Maturin 1.16.0. The 19 files changed since hosted
9c97479672f5359fa4652335a2a6c4519fc39ba4 were all Markdown.
The [release run](https://github.com/mgarcia01752/merlin/actions/runs/50543657599)
passed all 29 jobs. The review checked job and step conclusions from that run.
The separate Master run skipped release-only installation jobs.

### Six-family verification

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test pnm_round_trip --test upstream_pre_eq --test upstream_rxmer --test drop_admission` — exit 0 — 27 passed including five round-trip and scientific tests.

For each family the [round-trip tests](../../../../crates/pnm-input/tests/pnm_round_trip.rs)
require identical original, reconstructed and re-encoded bytes, equal decoded
structures and an equal typed document after lossless JSON serialization.
This preserves header versions, precision, metadata and unavailable positions.
The tests reject truncation and enforce byte budgets. Exact reconstruction
does not by itself establish correct interpretation. The independent literals,
negative control and measured replay checks below address that separately.

| Family | Admission and interpretation | Public binary output | Result |
| --- | --- | --- | --- |
| DS modulation profile PNN10 | Match profile ID, runs, skipped carriers and grid to the admitted channel | Supported profile schemes | PASS |
| DS RxMER PNN4 | Quarter-dB values, 255 gaps, epochs and grid. Replayed originals and designed data | Supported RxMER captures | PASS |
| DS estimate PNN2 | Preserve complex scaling, excluded bins and supplied response. Compare recovered carrier MER and FEC | NOT APPLICABLE | PASS |
| CMTS OFDMA RxMER PNN105 | Table 410 independent control detects a changed quarter-dB step. Preserve missing 255, padding and grid. Reject out-of-FFT association on both spacings | Synthetic and supported viewer output | PASS |
| CM current Pre-Eq PNN6 | Signed s2.13 IQ, bank identity, ordering and activation context | NOT APPLICABLE | PASS |
| CM last update PNN7 | Signed s1.14 IQ, base bank, operation and probe lineage. Reject incompatible replacement | NOT APPLICABLE | PASS |

The [adapter map](design.md#authoritative-codecs) still matches source.
RAVEN 0.8.8 owns supported binary parsing, writing, typed structures and
lossless codec JSON. MERLIN owns measurement identity, bounds, association,
quantization policy, scientific processing, public schemas and results.
Review of the delegated readers and three writers identified no second
general-purpose codec. The bounded Pre-Eq 1.x nonzero-minor compatibility
path remains necessary. Preserve the original version and diagnostic offsets.
An inspectable empty or all-missing capture does not authorize a run.

### Consumer matrix

| Consumer and coverage | Expected behavior and observed result | Status |
| --- | --- | --- |
| Rust native, all six | Reconstructed measured plans agree with originals for both upstream spacings. DS status, carrier reliability, MER and FEC agree. Original bytes retained | PASS |
| Installed Python, all six | [Prior 292 tests](#consumer-verification) and release parity cover supported imports, errors, exports and examples. Three new saved-file comparisons below agreed with Rust | PASS |
| Qt, all six | Prior Pre-Eq playback, channel review and [combined simulation](#consumer-verification) remain applicable. New live downstream and upstream export and Apply checks below | PASS |
| CLI, three DS analysis JSON documents and upstream measured inputs | Extracted CLI imported the single-channel request, inspected golden PNN105 and ran the measured plan with 1,976 compared bits and zero errors | PASS |
| Saved workbench | Prior combined Save As, Save, reopen and IUC changes retained. New native files reloaded through separate Rust and Python processes | PASS |
| Native installation | Release DEB, MSI and wheel jobs exercised actual packages on the supported hosts below | PASS |
| External Rust client | Extracted source, programmatic 25 kHz IUC 13, 8,388,608 meaningful bits compared, zero errors and complete recovery. Saved 50 kHz route [previously exercised](#resources-and-platforms) | PASS |
| CLI binary reconstruction, desktop project command and codec JSON as a public interchange API | Outside published interfaces | NOT APPLICABLE |

The [PNM guide](../../../user/measurement-inputs/README.md), [JSON importer](../../../user/impairments/pnm-import.md),
[paired interfaces](../../../user/api/README.md), [external client](../../../user/api/third-party-upstream.md)
and [install guide](../../../user/install/README.md) agree with the tested
boundary. INPUT-02 accepts analysis producers 0.3.6 and 0.8.8. Native binary
admission requires no RAVEN application. No public export was added.

### Native desktop and persistence

Executed: `scripts/qt-desktop.sh build` — exit 0 — verified the optimized Qt application build. Executable SHA-256 5f565155b5fc1f2e40b97e6059531ea36e9c6b8702027733069293ac4b6e567b.

On a private 1440 × 960 X display, load the [single project](../../../../examples/workbench/downstream/single/README.md).
Open RxMER, inspect the 7,480-carrier capture and profile overlay, enable
−4 dB high-minus-low tilt, Save → PNM binary, select a new destination,
then Apply in both dialogs and Start. PRBS-RX displayed Complete, 1,779,000
compared bits, zero errors and 125 recovered payloads. The session ended by
termination after observing that result (143). It provides no shutdown claim.

The saved 7,508-byte file had SHA-256
`ee3ea763b99a92db340b32404999f0bc607e92e5d16a3e4fdf056b2a2099489d`.
The sidecar identified designed data, the original RxMER hash above, 7,478
rounded samples, zero clipped or missing. The installed wheel recovered the
original header and grid, and re-exported identical bytes. Independently,
for zero-based index i the observed output octets matched
`floor(original[i] - 16*i/7479 + 0.5)` across the entire grid.

Executed: `xvfb-run -a -s "-noreset -screen 0 1600x900x24" local/accept09/ui/bin/python apps/qt/tests/configured_rxmer_export_review.py 25 local/accept09/checked25 --missing` — exit 0 — passed original, edited, restored and derived capture checks including native picker, collision, gaps and saved provenance.

Executed: `xvfb-run -a -s "-noreset -screen 0 1600x900x24" local/accept09/ui/bin/python apps/qt/tests/configured_rxmer_export_review.py 50 local/accept09/checked50 --missing` — exit 0 — verified the same cases on the second grid.

The first 25 kHz harness attempt failed importing Pillow for screenshots.
Both retries used the same wheel in a separate review environment with
Pillow 13.0.0. This is a test-only dependency.

The [native project probe](../../../../apps/qt/qml/validation/ProjectFileProbe.qml)
ran with the single project, `--project-file-probe` and a fresh
`--project-file-image` path. A local X11 driver answered 12 actual picker
requests, including cancellation, rejected replacement and reopen. Protected
source bytes were unchanged. Set MERLIN_QT_GUI_PROJECT_DIRECTORY to the
probe output and MERLIN_QT_PROJECT_REFERENCE_DIRECTORY to an empty directory.

Executed: `scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml actual_gui_project_files_load -- --ignored` — exit 0 — the opt-in [Rust consumer](../../../../apps/qt/src/bridge/workbench_file/project_consumer_tests.rs) passed and produced three references.

Executed: `local/accept09/env/bin/python -I apps/qt/tests/project_api_parity.py --references local/accept09/references --output local/accept09/python-results --native-sha256 ac0241c6fb20a59a00d4467048b1fe9367203effee0336ccbe39dab3f0e0441b` — exit 0 — installed [Python replay](../../../../apps/qt/tests/project_api_parity.py) matched both downstream summaries and upstream configuration, options, measurement provenance and word decisions. The saved upstream case recovered 1,976 bits with zero errors.

Paths under local/ are disposable test outputs. Use fresh destinations and the
actual installed extension digest for a new build. Fixture regeneration was
excluded. The earlier [combined project results](#consumer-verification)
retain the independent IUC 9 and 13 comparisons, including failed words.

### Independent source and licensing

PASS. Extract `git archive 56a15aeeb7baae9e680c19e278bee81d2d2ee8ea`
into a fresh directory without .git. Start with empty CARGO_HOME and
GIT_ALLOW_PROTOCOL=file. Use the pinned toolchains on PATH and set
QT_SDK_DIR to the 6.8.3 gcc_64 SDK. Normal registry downloads were enabled.
The four builds shared that initially empty registry cache. No Cargo Git
source directory appeared. The [adapter manifest](../../../../crates/pnm-input/Cargo.toml)
pins 0.8.8 by local relative path. Build logs resolve pnm inside the extract,
without a sibling repository, Git checkout or RAVEN desktop installation.

Executed: `python tools/development/check_sources.py` — exit 0 — verified retained [RAVEN source identity](../../../../third-party/raven/pnm/provenance.json) at efb533c429d653f8aaca830b3f5c392eedba0224.

Executed: `python tools/python/build_wheel.py --out "$LOG/wheels"` — exit 0 — verified the extracted ABI3 Linux wheel build. Archive SHA-256 d84f0d442df1f016a84ec5c0e82d525213c7c30de27211c70f872533f121256a. LOG denotes the absolute local/accept09 output root.

Executed: `scripts/cargo-local.sh build --locked --release --manifest-path examples/api/third-party-upstream-rust/Cargo.toml` — exit 0 — verified independent client build.

Executed: `examples/api/third-party-upstream-rust/target/release/merlin-upstream-consumer programmatic examples/api/upstream-full-width/25khz/basic.json examples/measurements/upstream/rxmer/full-width-iuc-performance/25khz 13` — exit 0 — verified complete recovery.

Executed: `scripts/cargo-local.sh build --release --locked -p ofdm-fec-cli` — exit 0 — verified extracted ofdm-fec 0.9.0. Ran import-pnm with [DS JSON](../../../../examples/measurements/downstream/single-channel/import.json), upstream measured with [capture-driven input](../../../../examples/measurements/upstream/measured/capture-driven.json) and upstream rxmer with [golden binary](../../../../third-party/raven/pnm/tests/fixtures/synthetic/cmts-upstream-rxmer/golden.bin).

Executed: `scripts/qt-desktop.sh build` — exit 0 — verified separate extracted source release build in 119.32 s.

Executed: `python tools/packaging/license_inventory.py verify` — exit 0 — verified all 219 locked registry identities and published notices.

Cargo-audit 0.22.2 with `audit --no-fetch --file <lock> --deny unsound --json`
passed for root, apps/qt, bindings/python, third-party/raven/pnm and
examples/api/third-party-upstream-rust. The local 1,663-advisory database
checkout was c5d0516f42507460e57f18636b3dccc07e4344cb. Zero reported
vulnerabilities in that snapshot. Retain warnings for yanked pin-project-lite
and unmaintained humantime (the latter absent in the decoder graph).
The [hosted audit](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155956942647)
covers four graphs. The separate client audit is local. Apache, MIT, GPL
desktop and nested PyPNM attribution remain under their original owners.

### Platform and scientific disposition

| Native release environment | Evidence and outcome | Result |
| --- | --- | --- |
| Ubuntu 24.04 x64 | [Native tests and CLI](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155958601484), [Qt build and installation](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155956942656), [package compatibility](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155968920453), [installed wheel and Rust parity](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155959777755) | PASS |
| Ubuntu 26.04 x64 | [Native tests and CLI](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155958601489), [24.04 artifact installation and compatibility](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155968920425) including desktop reinstall and removal | PASS |
| Windows Server 2022 x64 | [Qt build and QML](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155956942625), [MSI install, repair and uninstall](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155969207533), [installed wheel and Rust parity](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155959777718) | PASS |
| CPython 3.12, 3.13 and 3.14 | All nine standard stable-ABI installation jobs across the three hosts passed in the [release matrix](https://github.com/mgarcia01752/merlin/actions/runs/50543657599). Full parity jobs use 3.12 | PASS |
| Windows standalone CLI and deferred macOS delivery | Outside the distribution contract | NOT APPLICABLE |

PREVIOUSLY ACCEPTED. The [scientific record](#scientific-checks) includes
the workspace and analysis suite, affected reruns, decoder controls and
CLI tests. Release [preflight](https://github.com/mgarcia01752/merlin/actions/runs/50543657599/job/155956942659)
and both native Ubuntu jobs ran against the integrated tree. The
[installed parity runner](../../../../tools/testing/native_api.py) invokes
scientific-fast and the complete installed tests on Ubuntu and Windows.
The earlier shared-kernel userspace checks are compatibility evidence only.
No Wine or cross-build result is counted as native Windows execution.

Executed: `python tools/testing/fec_benchmark/baseline.py` — exit 0 — verified 1,360 downstream and 1,432 upstream identities with 12 regression cases.

Executed: `"$LOG/env/bin/python" -B tools/validation/sw_qa.py scientific-fast` — exit 0 — all four drivers passed on the clean installed wheel, including eight high-quality controls, flat replays, six negative probes and shaped replay.

PASS. The [2,852 trials](../fec-benchmark/design.md#versioned-baseline)
include 60 impairment cases. No golden outputs, tolerances, fixtures or
algorithms changed. The replay sampled the existing baseline. No new sweep
or hardware correlation is claimed.

**RAVEN-RXMER-04 — PASS.** The six supported families and applicable consumer
contracts meet the existing acceptance criteria. The recorded platform jobs
close the earlier package gap. Proceed to final v1.0 qualification. This
decision does not establish interactive Windows 11 or upgrade/downgrade
acceptance, commercial interoperability or release authorization.

## Frozen PNM 1.0.0

Revision: 2026-12-20. [RAVEN-RXMER-01](../../checklist.md#task-raven-rxmer-01),
[RAVEN-RXMER-04](../../checklist.md#task-raven-rxmer-04)
and [REQ-US-RXMER-RAVEN-01](../../../requirements.md#req-us-rxmer-raven-01)
apply to the MERLIN 1.0.0 candidate on top of v0.9.2. Earlier results above
remain specific to their recorded versions.

The annotated RAVEN v1.0.0 tag resolves to
[467eb07405204f45a10c250162337ad592cdaca0](https://github.com/PyPNMApps/raven/tree/467eb07405204f45a10c250162337ad592cdaca0).
Compared all 224 [upstream blobs](../../../../third-party/raven/pnm/provenance.json)
with the release tree, using retained originals for adapted README files.
Only three package versions and the upstream foundation README math delimiters
changed from 0.8.8. The upstream manifest already pins serde_json 1.0.157.
The Apache-2.0 license, notices, codec Rust, resource tables and fixture bytes
match upstream. The local workspace includes test dependencies and excludes
desktop code. All five lockfiles use local PNM and retain registry versions.

Executed: `python tools/development/check_sources.py` — exit 0 — verified local source integrity.
Executed: `python tools/packaging/license_inventory.py verify` — exit 0 — verified 219 locked registry identities and notices.
Executed: `cargo test --locked -p pnm-input --test pnm_round_trip --test upstream_pre_eq --test upstream_rxmer --test drop_admission` — exit 0 — verified six binary, typed and JSON round trips, admission and replay.
Executed: `cargo test --locked -p ofdm-fec-cli --test pnm_import` — exit 0 — verified identical scenario bytes for declared 0.3.6, 0.8.8 and 1.0.0 exports and rejection of unknown versions.

The integration checks above preceded the version bump. With MERLIN 1.0.0,
the source extract built the CLI, external Rust client and ABI3 wheel with
an initially empty Cargo home, registry access and Git transport restricted
to local files. Five offline cargo-audit checks against the December 19
database found zero vulnerabilities. The existing unmaintained humantime
and yanked pin-project-lite advisories remain recorded for dependency review.

Executed: `scripts/qt-desktop.sh test` — exit 0 — verified 734 Rust and 642 QML tests. Two artifact-dependent Rust tests were ignored.
Executed: `python tools/validation/sw_qa.py scientific-smoke --native-python local/api-docs-312/bin/python` — exit 0 — verified three checks.
Executed: `python tools/validation/sw_qa.py scientific-fast --native-python local/api-docs-312/bin/python` — exit 0 — verified four checks including impairment replay.
Executed: `local/api-docs-312/bin/python tools/python/build_api_reference.py` — exit 0 — built Rustdoc and Sphinx. A separate local scan found no broken links across 3,249 HTML pages.

The operation matrix passed for 830 Rust and 719 installed native rows.
[Manual decisions](../high-level-api/qualification.md#merlin-100-candidate)
remain separate from these Linux development checks.

Executed: `python tools/testing/native_api.py --wheel-dir local/qual100/wheels --output local/qual100/parity` — exit 0 — verified 292 installed API cases including downstream Profile Performance and upstream IUC Performance.

The extracted Qt application also built with the pinned Qt 6.8.3 SDK after
setting QMAKE and the SDK paths. No Git source cache was created. The v0.9.2
Git trees for benchmark data and replay code, measurement examples, saved
workbenches and PNM golden fixtures match the candidate. The archive contains
1,360 downstream, 1,432 upstream and 60 impairment trials. Smoke and fast
checks replay selected cases. They do not rerun the entire archive.

Executed: `bash scripts/check-before-push.sh` — exit 0 — verified MERLIN 1.0.0 with formatting, Clippy, tooling, 1,083 workspace tests (four skipped), four example tests, 143 analysis tests, 146 standalone tests including doctests, the release CLI and simulation smokes.

## Initial production JSON baseline

Revision: 2026-12-20. [INPUT-02](../../checklist.md#task-input-02) and
[RAVEN-RXMER-04](../../checklist.md#task-raven-rxmer-04) establish RAVEN
PNM 1.0.0 as MERLIN 1.0.0's sole supported declared producer. Earlier
acceptance records above describe development behavior. The existing
unstamped input paths retain their documented interpretation. A declaration
in a schema 2 request, or on a downstream analysis capture passed to Rust,
Python, Qt or a saved workbench, must satisfy the same Rust policy.

Replayed the pinned codec's three downstream JSON examples against the
original PyPNM binaries. All three output SHA-256 values match the archived
[fixture provenance](../../../../examples/measurements/downstream/single-channel/provenance.json).
The historical request is retained beside the active v1.0.0 import.

Executed: `cargo test --locked -p ofdm-fec-cli --test pnm_import` — exit 0 — verified version and request-schema admission independently, including malformed and missing declarations.
Executed: `cargo test --locked -p pnm-input --test pnm_round_trip --test drop_admission --test high_level_api` — exit 0 — verified six-family binary, typed and codec JSON fidelity and existing measurement admission.

Executed: `python tools/testing/native_api.py --wheel-dir local/pnm100policy/wheels --output local/pnm100policy/parity` — exit 0 — 294 installed Python tests passed, including declared producer and saved-workbench regressions. The consumer examples and independent Rust references passed.
Executed: `scripts/qt-desktop.sh test` — exit 0 — 734 Rust and 642 QML tests passed, including rejected replacement admission. Two artifact-dependent Rust tests were ignored.
Executed: `python tools/validation/sw_qa.py focused --lint-checker` — exit 0 — 14 checks passed including formatting, Clippy and documentation validation.
Executed: `python tools/validation/sw_qa.py scientific-smoke --native-python local/api-docs-312/bin/python` — exit 0 — three checks passed.
Executed: `python tools/validation/sw_qa.py scientific-fast --native-python local/api-docs-312/bin/python` — exit 0 — four checks passed. The original 2,852 trials, golden captures and tolerances are preserved.
