# MERLIN — v1.0 Release Qualification Status

19 December 2026 · Decision for the 31 December target · **Engineering freeze BLOCKED**

The DOCSIS engines, six measurement families and native consumers passed their
automated gates. Interactive upgrade and user acceptance remain open. No fixed
integration revision is authorized for RAVEN. Keep feature development on hold.
Publication, version advancement and signing decisions remain separate.

## Candidate and evidence boundary

V1-QUAL-01 through V1-QUAL-12 below are report references only. The
[architecture](../../../architecture.md), [requirements](../../../requirements.md)
and [checklist](../../checklist.md) retain authority. No task or requirement
was renumbered, closed or moved.

* V1-QUAL-01 began on clean master at `6ee5a0f69958cec094b2af3566da913b7c58dce4`,
  matching origin/master at refresh. [Published v0.9.0](https://github.com/mgarcia01752/merlin/releases/tag/v0.9.0)
  resolves to `9c97479672f5359fa4652335a2a6c4519fc39ba4`.
  Twenty Markdown paths differ through consolidation and consumer acceptance.
  Packaged guide content can differ. Algorithms, APIs, codecs, dependency locks,
  build definitions, target support and scientific inputs are identical.
* [Release](https://github.com/mgarcia01752/merlin/actions/runs/50543657599)
  passed 29/29. [Master](https://github.com/mgarcia01752/merlin/actions/runs/50559267124)
  passed 24 jobs with two release installation jobs skipped. These runs cover
  the named commits. They predate the local qualification edits.
* Final local state is master at the same SHA with documentation, API evidence,
  reference generator, validators and regression tests changed. The report and
  named execution record are new. No staged changes, commit, tag, push, version
  change or RAVEN edit. Generated files and logs remain disposable under
  `local/api-reference` and `local/qual09`. The implementation SHA identifies
  the tested source only. A future checkpoint needs its own recorded identity.

## Acceptance matrix

| Area | Disposition | Evidence and boundaries |
| --- | --- | --- |
| Downstream engine | PASS | Ideal PRBS15 controls and saved profile executions, including impaired outcomes |
| Upstream engine | PASS | Actual 25 and 50 kHz loops, loaded grids and IUC history |
| BCH and LDPC processing | PASS | Downstream BCH and LDPC, upstream LDPC. Decoder and source outcomes retained separately |
| Independent payload verification | PASS | Source comparisons and false-recovery negative control |
| Scientific baseline integrity | PASS | V1-QUAL-06, manifest and unchanged data hashes |
| Scientific smoke regression | PASS | Three checks including sensitivity |
| Scientific fast regression | PASS | Four checks including shaped replay |
| Native Windows scientific regression | PREVIOUSLY ACCEPTED | Server 2022 installed parity, [hosted evidence](../raven-upstream-rxmer/validation.md#platform-and-scientific-disposition) |
| RAVEN PNM integration | PREVIOUSLY ACCEPTED | V1-QUAL-07, RAVEN-RXMER-01 through 04 |
| Six-family PNM round-trip | PASS | 27 targeted PNM tests, including five round-trip and scientific cases |
| Rust API | PASS | Fresh compiler inventory, operation and compiled-case checks, optional input feature |
| Installed Python API | PASS | 292 installed tests, real native module and public examples |
| Qt application | PASS | 734 Rust and 642 QML results, earlier actual GUI probes. Scope excludes unresolved user reviews |
| Standalone CLI | PREVIOUSLY ACCEPTED | Extracted release client and analysis JSON workflows, current workspace CLI tests |
| Rustdoc | PASS | Six crates with warnings denied and two doctests |
| Sphinx | PASS | Installed 0.9.0, 220 import entries, warnings denied |
| Documentation preservation | PASS | V1-QUAL-04, verified original paths and historical records |
| Visual asset preservation | PASS | Original hashes and diagram bodies matched |
| Worked examples | PASS | V1-QUAL-05, 11 public Python consumers and saved scenario validation |
| Native platform acceptance | PREVIOUSLY ACCEPTED | Supported native CI builds, wheels and tests only |
| Installation acceptance | BLOCKED | Automated package lifecycle passed. Interactive checks below remain open |
| API-only deployment | PASS | Independent Rust client and native Python without Qt |
| Packaging | PASS | V1-QUAL-08/09, six verified 0.9.0 downloads. Future release assets remain unbuilt |
| Dependency and licensing | PASS | Five lock audits and 219 registry identities. Maintenance notices retained below |
| ARC integrity | PASS | V1-QUAL-10, preserved canonical text and compiled acceptance |
| Engineering freeze | BLOCKED | V1-QUAL-12 requires closure of remaining gates |

## Public contract and generated references

[INT-API-MAP-01](../../checklist.md#int-api-map-01) · [REQ-COM-API-09](../../../requirements.md#req-com-api-09)

Executed: `python tools/validation/integration_traceability.py --acceptance --rust-exports local/qual09/rust.json --native-exports local/qual09/native.json --cargo-metadata local/qual09/metadata.json --test-catalog local/qual09/fullcatalog.json --qt-cargo-metadata local/qual09/qtmeta.json --qt-test-catalog local/qual09/qtcatalog.json` — exit 0 — verified fresh compiler, installed native and active compiled test correspondence.

V1-QUAL-02/03. The [single matrix](compatibility-matrix.md#release-qualification-on-090)
and [exact rows](operation-matrix.json) identify signatures, units, source owners,
errors, lifetimes, tests and evidence. Rustdoc discovered 425 downstream,
178 upstream, 53 common and 172 native-input operations. The installed Python
inventory covers 83 downstream, 38 upstream and seven common class exports,
710 member operations and nine functions. Root Simulation, Merlin and Workbench
compatibility remains. The facade exposes merlin::downstream, merlin::upstream
and merlin::common. The corresponding importable Python modules and Qt delegate
to Rust. The installed namespace and stub tests check aliases, types, constants,
defaults and structured errors. Configuration, admitted data and reports
retain their documented ownership. Idle preview, execution, cancellation and
partial results have separate outcomes. Use actual compared bits for BER and
keep profile and IUC results separate.

The initial live comparison failed despite successful stored-row validation.
The compiler owner lookup omitted merlin-dsp, cached dependent pages lacked
source links and declarations included an information icon. A separate
documentation cache, explicit DSP and native-input selection and compiler
link regression tests corrected discovery. Staged pages now point hidden
ownership-walker references to compiler source and expose a crate index.
The validator now checks the later execution records alongside the original
catalog and resolves active unit tests from Cargo roots to declaring modules,
including Qt's independent workspace. Prior revised rows remain in the matrix.
No API or runtime implementation changed.

Follow the [reference procedure](../../../reference/api-reference.md) with
CPython 3.12.16 and pinned Sphinx 8.1.3. The isolated source build at
`56a15aeeb7baae9e680c19e278bee81d2d2ee8ea` differs only by acceptance Markdown.
Wheel SHA-256 is `d84f0d442df1f016a84ec5c0e82d525213c7c30de27211c70f872533f121256a`.
Installed extension SHA-256 is `ac0241c6fb20a59a00d4467048b1fe9367203effee0336ccbe39dab3f0e0441b`.
The new local 0.9.0 index replaces the stale 0.7.1 build. Local HTML scan
covered 3,249 pages and 137,109 distinct source/target/fragment combinations
with zero unresolved references after accounting for source line ranges.
External availability, runtime-generated navigation and exhaustive browser
rendering were not tested. Existing equation and diagram rendering evidence
applies to the unchanged 101 display blocks and 178 Mermaid diagrams.

## Examples, science and measurements

V1-QUAL-05. The [examples](../../../../examples/api/README.md) and
[workbenches](../../../user/workbench-examples.md) use repository fixtures.
The installed runner executed single-capture, channel-estimate, multi-RxMER,
designed channel, all-profile and upstream consumers. Ideal controls recovered
the source. The separately executed release-mode downstream scenario test
retained independent successes and failures. Both upstream spacings exercised
measured association, signed Pre-Eq coefficients, cancellation and independent
IUC statistics. [Earlier native acceptance](../raven-upstream-rxmer/validation.md#consumer-matrix)
covers actual Save As, reopen, cross-consumer results, CLI analysis inputs and
the standalone Rust client with 8,388,608 meaningful bits at 25 kHz.

V1-QUAL-06. The [scientific record](../fec-benchmark/design.md) retains
1,360 downstream runs including 21 acquisition failures without BER, 1,432
upstream runs including 86 failed-word outcomes without observed bit errors,
and 60 shaped or physical cases. The 2,852 original trials, manifests, seeds,
golden fixtures, plots and confidence methodology remain intact. No full rerun
was warranted. Replayed controls, archived flat cases and impairments passed.
Sensitivity diagnostics are intentional negative controls. The Windows
one-adjacent-value allowance remains limited to verified cosine-derived dB
targets for ripple16, notch15, protected and regions-notch. No changes to
tolerances, denominators or classification. Internal validation establishes
neither hardware correlation nor DOCSIS interoperability or certification.

V1-QUAL-07. [Codec and consumer evidence](../raven-upstream-rxmer/validation.md#six-family-verification)
confirms RAVEN 0.8.8 at `efb533c429d653f8aaca830b3f5c392eedba0224`.
RAVEN owns binary codecs and typed structures. MERLIN owns identity, grid
association, design and PHY science. Original bytes, typed round trips,
lossless JSON, independent literals and rejection checks cover DS profile,
RxMER and estimate plus US CMTS RxMER, current and last-update Pre-Eq.
Preserve the bounded Pre-Eq 1.x minor-version handling. Only supported DS
profiles and DS/US RxMER have public binary writers. Inspectable missing data
does not authorize simulation. No separate RAVEN checkout or process is required.

## Platforms, packages and measurements

V1-QUAL-08/09/11. [Installation](../../../user/install/README.md) distinguishes
Ubuntu 24.04/26.04 x64 desktop and CLI, Windows x64 desktop, and API-only
standard GIL-enabled x64 CPython 3.12–3.14 on both platforms. Stable ABI
cp312-abi3 uses PyO3 0.30.1 and Maturin 1.16.0. Rust development and MSRV
are 1.100.1. A matching wheel needs neither Rust nor Qt, QML, CLI or desktop.
Independent Rust builds use the locked source including retained dependencies.
The nine hosted wheel installations cover all three interpreters across
the three hosts. Wine is not native evidence. Windows standalone CLI and
macOS delivery are NOT APPLICABLE.

All six [published downloads](https://github.com/mgarcia01752/merlin/releases/tag/v0.9.0)
matched release metadata and SHA256SUMS. Both wheels passed ZIP integrity and
contain native binaries and notices. The [release template](../../../user/install/release-notes.md)
now includes engineering scope, examples and reproducibility. The preview
used real 0.9.0 artifacts and the existing generator. Actual v1.0 assets,
checksums, installation and publication remain separate release work.

| v0.9.0 artifact | Measured download bytes | Additional boundary |
| --- | ---: | --- |
| Ubuntu desktop DEB | 72,965,904 | Control metadata reports 185,574 KiB installed |
| Windows desktop MSI | 75,166,564 | Interactive installed footprint open |
| Linux CLI DEB | 36,710,044 | 61,888,175 summed archive member bytes |
| Linux CLI archive | 39,928,555 | Portable distribution |
| Linux wheel | 4,473,984 | 12,942,348 uncompressed member bytes |
| Windows wheel | 4,416,700 | 13,093,239 uncompressed member bytes |

Calculated from Git blobs at the starting SHA, 3,560 paths total 99,983,973
bytes. The 1,856 Rust, Python, stub, C++, header, QML, shell and PowerShell
files sum to 14,329,976 bytes including tests and retained code. The docs tree
is 63,623,315 bytes. All 623 Markdown files total 9,919,021 bytes. The 186
images total 41,215,186 bytes. The benchmark has 26 data files of 1,860,060
bytes and eight plots of 2,666,973 bytes. Categories overlap.

Ubuntu 22.04.5 x64 VMware development exception, 16 logical CPUs on Intel
Core Ultra 9 290HX Plus, Qt 6.8.3. Earlier isolated release Rust client
took 2.45 s with 30,504 KiB peak RSS. The local installed test process took
271.78 s for 292 cases. Neither figure is a native-hardware baseline.
Comprehensive resource characterization is DEFERRED WITH JUSTIFICATION
pending suitable native hardware.

[Notices](../../../../THIRD_PARTY_NOTICES.md) and [source provenance](../raven-upstream-rxmer/validation.md#independent-source-and-licensing)
cover 219 locked registry identities. Libraries, Python and CLI use Apache-2.0,
the adapted BCH code retains MIT terms and the Qt application uses GPL-3.0-only.
Original third-party terms continue. The workspace, Qt, bindings, external Rust
example and retained PNM locks returned zero vulnerabilities under cargo-audit
0.22.2 with the local 1,663-advisory snapshot and unsound findings denied.
Yanked pin-project-lite remains in all five graphs and unmaintained humantime
in four excluding PNM. These are unresolved maintenance warnings, not a waiver.
Retain version pins and repeat the current advisory gate before release.

## Preservation and verification

V1-QUAL-04/10. The ARC comparison required a linked evidence route for the validator changes.
Only additive evidence references were made under the existing API section,
REQ-COM-API-09 and INT-API-MAP-01. Original text and statuses remain intact.
The consolidation inventory matched the 186 images, two HTML previews,
four embedded PNGs and 178 Mermaid bodies by SHA-256. The 43 historical
agent handoffs remain. Original headings, picture blocks, assets and diagrams
were checked against the inventory. New records are additive. The
[README](../../../../README.md) leads from scope and installation through
workspaces, analyzers, validation, measurements, examples, APIs and developer
resources to acknowledgments and licenses. AI assistance remains secondary.

Local verification used the following commands from the checkout root with
the project environment loaded. Counts overlap across targeted and suite runs.

```bash
q=local/qual09
scripts/cargo-local.sh fmt --all -- --check
scripts/cargo-local.sh clippy --workspace --locked --all-targets -- -D warnings
scripts/cargo-local.sh test --locked --workspace --lib --tests --no-fail-fast
scripts/cargo-local.sh test --locked --workspace --doc
scripts/cargo-local.sh test --locked -p merlin --features native-input --tests
scripts/qt-desktop.sh test
python tools/development/check_sources.py
python tools/packaging/license_inventory.py verify
python tools/python/update_integration_doc.py --check
python -m unittest discover -s tools/packaging -p 'test_*.py'
python tools/validation/sw_qa.py focused
python tools/validation/feature_documentation.py --arc-base 6ee5a0f69958cec094b2af3566da913b7c58dce4
scripts/cargo-local.sh metadata --format-version 1 --locked > "$q/metadata.json"
scripts/cargo-local.sh nextest list --workspace --features merlin/native-input,high-level-api --locked --message-format json > "$q/fullcatalog.json"
scripts/cargo-local.sh metadata --manifest-path apps/qt/Cargo.toml --format-version 1 --locked > "$q/qtmeta.json"
scripts/cargo-local.sh nextest list --manifest-path apps/qt/Cargo.toml --locked --message-format json > "$q/qtcatalog.json"
```

Use the [fresh export check](compatibility-matrix.md#release-qualification-on-090)
after both discoveries. Workspace tests passed 1,083 cases. Four ignored cases
were three manual microbenchmarks and the separately executed saved-scenario
test. Optional facade tests passed 36 cases. The two ignored Qt cases need GUI
probe files and explicit fixture export respectively. Earlier actual GUI
evidence applies and no fixture regeneration was necessary. Packaging passed
39 cases. Analysis-only, clean independent builds and installer evidence
were reused from the unchanged release implementation. Initial inventory,
link, lint and evidence navigation failures were corrected locally.

## Open checklist dispositions and release decision

The following groups cover all 35 unchecked top-level entries at the starting
revision, including subordinate work. They do not change acceptance states.

* **Mandatory release gates** — QA-07, UI-MSI-09, UI-WIN-UPDATE-02 and
  WIN-UPDATE-03 native verification. Retain Windows 11 wizard, icons, security
  prompts, upgrade/downgrade, data preservation, UAC approval/cancellation,
  failure/rollback, 3010, shortcut/location and update reporting evidence.
  Hosted installation, repair and pickers cover only automated scope.
* **User implementation review outstanding** — US-PREEQ-PLAY-01,
  WB-US-RXMER-EXPORT-01, API-US-THIRDPARTY-01, US-CHANNEL-WB-01,
  WB-US-CONTROLS-01, WB-US-IUC-SELECT-01 and WB-PNM-DROP-01, including
  interactive Explorer drag and drop. **User visual review outstanding** —
  US-PREEQ-VIEW-01. Obtain and record decisions before final acceptance.
* **Previously accepted in applicable scope** — UI-01 through UI-04 have
  later workspace evidence. INSTALL-EXAMPLES-01 has
  [actual picker evidence](../workbench-examples/design.md#native-windows-picker-acceptance-on-master).
  UI-MSI-10 has successful package lifecycle evidence. A separate retry
  demonstration remains open. None of these facts closes the parent items.
* **Accepted with limitations** — WB-TX-RX-ACTIVITY-01 retains the
  comparison-disabled Start restriction. UI-FREQ-UNITS-01 has partial editor
  evidence, with cross-direction persistence still open. PY-TYPES-02 retains
  wider strict tool and harness diagnostics outside the current gate.
* **Superseded or outside current release support** — LATER-01 by OFDMA,
  UI-DEB-02 and UI-UPDATE-QA-01 specifically target 22.04. Preserve their
  interactive upgrade, authentication cancellation, APT failure and restart
  gaps. Obtain applicable native upgrade evidence on supported Ubuntu before
  claiming that lifecycle. DEV-03 pristine provisioning remains separate.
* **Deferred with justification** — INT-DEFER-01 residual PHY work,
  CH-EST-PLAYBACK-01 varying estimates, RF-POWER-01 full port/AGC,
  REQ-DS-FIELD-FEC-01 field correlation and LATER-02 bonding/FDX exceed
  supported models. BUILD-01 through BUILD-04 are independent build optimization.

V1-QUAL-12. Retain the validated API and pinned dependency as review inputs.
Close the native and user gates, record the final checkpoint and rerun affected
checks after any material change. Do not point RAVEN at moving master.
No integration handoff, freeze declaration or publication approval is issued.

**MERLIN is not qualified for v1.0 release.**

The [v0.9.1 desktop check](https://github.com/mgarcia01752/merlin/actions/runs/50571132223/job/156043144152)
found a link to CLI examples excluded from desktop packages. Publication stopped.
The [original worksheet](acceptance-0.9.1.md)
remains with that tag. Use the [v0.9.2 manual acceptance worksheet](acceptance-0.9.2.md)
for the corrective release. Manual decisions remain open.

## MERLIN 1.0.0 candidate

Revision: 2026-12-20. The [frozen PNM verification](../raven-upstream-rxmer/validation.md#frozen-pnm-100)
updates V1-QUAL-07. The [prior dispositions](#open-checklist-dispositions-and-release-decision)
continue to apply. Local tests do not close any manual checklist item.

Use the [v0.9.2 worksheet](acceptance-0.9.2.md) as the procedure for a fresh
record per candidate host. Substitute the actual v1.0.0 candidate artifacts
and hashes and test upgrades from v0.9.2. Retain the older records separately.
Windows 11 installation, permission prompts, cancellation, rollback and restart
behavior, Ubuntu 24.04 and 26.04 upgrades and saved-workbench preservation
still require evidence. Seven implementation reviews and the Pre-EQ visual
review remain open. Record the exact revision, host and reviewer before
sign-off. Hosted validation and approval for publication and RAVEN consumption
remain pending.
