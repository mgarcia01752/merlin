# SEC-01: source and dependency checks

Add two independent, reusable Ubuntu 24.04 workflows. CodeQL owns source analysis
of Rust using build-mode none and security-extended queries. RustSec cargo-audit
owns known-vulnerability checks against Cargo.lock and a freshly fetched advisory
database. Both run on main/master pushes, pull requests, weekly and manually.
Release publication also waits for both reusable checks. Neither extends the
local pre-push gate or repeats the simulation matrix.

`scripts/security-audit.sh` downloads the official cargo-audit 0.22.2 Linux x64
release into ignored local/security-tools, verifies its pinned SHA256 before
extraction, and writes JSON to ignored local/security-audit. It installs nothing
system-wide and does not edit dependencies. Vulnerabilities, download errors and
invalid checksums fail the job. Unsoundness advisories also fail via --deny unsound; other informational
advisories retain RustSec defaults;
there are no ignored advisory IDs. Reports are retained seven days even on audit
failure. The audit token has read-only repository access and creates no issues.

CodeQL has only the additional security-events write permission needed to upload
its scan. Workflows use ordinary pull_request, never pull_request_target. README
badges link to actual repository workflows and do not claim findings are absent
before remote execution. Validate YAML, trigger/permission/publication wiring,
Bash syntax/ShellCheck and an actual local dependency audit; CodeQL itself needs
GitHub execution.

Initial local validation: workflow triggers, permissions and release dependencies pass
structural checks; Bash syntax, ShellCheck and documentation links pass. The
static musl tool works on Ubuntu 22.04 and cached archives are reverified.
RustSec reports zero vulnerability-class advisories and one unsoundness advisory,
RUSTSEC-2026-0097 in rand 0.9.2. The audit intentionally fails on that finding;
no suppression or dependency change is included. CodeQL execution is pending CI.


SECURITY-DEPS-02 extends the audit to the desktop lockfile. The original rand
finding is patched with 0.9.5; the additional cxx unsoundness finding
RUSTSEC-2026-0202 is patched with cxx 1.0.195/cxx-gen 0.7.195. Current local
core and desktop audits report zero vulnerability/unsoundness findings with
no suppressions. Both JSON reports are retained by the security workflow.
See the [desktop delivery record](../ubuntu-desktop/design.md).

## SECURITY-DEPS-03: patched URL dependency

Release run [45698604799](https://github.com/mgarcia01752/merlin/actions/runs/45698604799)
failed the Qt dependency audit on `url` 2.5.8. Pin 2.5.9 in
`apps/qt/Cargo.toml` and regenerate only its locked resolution.
[RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html)
identifies 2.5.9 as patched. Preserve Rust 1.85.1, dependency notices, all audit
graphs and the existing failure policy. No advisory suppression is permitted.

Owner: [security architecture](../../../architecture.md#security-validation).
Requirement: [REQ-SEC-URL-01](../../../requirements.md#req-sec-url-01).
Task: [SECURITY-DEPS-03](../../checklist.md#task-security-deps-03).
Acceptance: core, Qt, Python and imported-decoder audits pass without vulnerability/unsoundness
findings; existing Qt update URL tests, compilation and Clippy pass on the
patched graph. The corrected patch run supplies the
[hosted acceptance](#patch-051-hosted-acceptance) below.

## CI-SOURCE-01: repository-owned PNM source closure

The same release failed both wheel builds and all four Python installer jobs
before compilation. They could not authenticate to RAVEN's repository,
which was private at the time. Its exact pinned commit exists;
successful jobs using warm source caches do not prove clean-runner access.

The user requires MERLIN to build independently of other project repositories.
Import the Apache-2.0 core, original tests/examples, logging test dependency and
licensed MAC-sanitized fixture closure under `third-party/raven/pnm`. Preserve the
original source/resource/test bytes and per-file source hashes. The local test
workspace excludes upstream desktop applications. Existing MERLIN consumers use
local Cargo paths; imported package versions retain their upstream identity.
Only the nine licensed capture files referenced by the original fixture crate
are imported; unrelated demos and Python test-reference data are excluded.
Three readmes have local links/commands adapted, with their original bytes
preserved as hash-verified `README.upstream.txt` records. Executable source and
numerical resources/test vectors remain unchanged.

| Owner | Disposition | Contract |
| --- | --- | --- |
| `third-party/raven/pnm` | Add | Unchanged reusable source/test closure, full notices, source inventory and standalone test workspace. |
| `crates/pnm-input/Cargo.toml`, `apps/qt/Cargo.toml` and all locks | Edit | Same decoder types and version through local paths; no Git dependency sources. |
| `tools/development/check_sources.py` | Adapt | Validate local source hashes and consumer paths without caches or network access. |
| `tools/packaging/notices.py` | Adapt | Include third-party path dependencies in every package's notice inventory. |
| Existing Rust/Python/Qt/CLI consumers | Reuse | Preserve scientific behavior, independent vectors and public contracts. |

No source credential, new authentication flow or repository visibility change is
needed. Normal locked registry packages and local toolchain downloads remain
supported. Preserve imported bytes across Windows checkout conversion. Setup,
skills and development commands must refer to MERLIN-owned sources and SDKs.

Owner: [shared CI architecture](../../../architecture.md#shared-master-and-release-validation-ci-consolidate-01).
Requirement: [REQ-CI-PNM-01](../../../requirements.md#req-ci-pnm-01).
Task: [CI-SOURCE-01](../../checklist.md#task-ci-source-01).
Acceptance: verify imported hashes, original decoder tests, local package notices
and every consumer dependency graph. Extract the complete source into a clean
directory, use an empty Cargo cache and prohibit Git network transports; fetch
and build the actual native wheel, then test its installation. All hosted
installer variants, wheel builds and publication remain required. Fixes use a new authorized patch tag,
preserving existing tags and the separate unmerged Qt branch.

### RAVEN contributor attribution

MERLIN credits the upstream contributors as RAVEN in distributed source headers,
notices and the decoder component license guide. The contributor group, dates,
SPDX license identifiers and PyPNM acknowledgments are preserved. The pinned
decoder revision is still `5fbd5561f3e06b73486546b5ffa520279080a5eb`.
For each renamed file the [source inventory](../../../../third-party/raven/pnm/provenance.json)
records the original SHA-256 and Git blob alongside the distributed SHA-256.
RAVEN uses this attribution in its own [component license guide](https://github.com/PyPNMApps/raven/blob/d4b81a3b3fa5c3fd22ede83ae6d39bce8df8acc1/LICENSE).

Attribution coverage for [CI-SOURCE-01](../../checklist.md#task-ci-source-01), [UI-DPD-VIEW-01](../../checklist.md#task-ui-dpd-view-01), [UI-DPD-VIEW-02](../../checklist.md#task-ui-dpd-view-02), [UI-RXMER-ANIM-01](../../checklist.md#task-ui-rxmer-anim-01), [UI-QAM-MER-01](../../checklist.md#task-ui-qam-mer-01). Earlier feature acceptance remains recorded in each task’s design.

Executed: `python3 tools/development/check_sources.py` — exit 0 — verified distributed decoder hashes. All 101 renamed decoder files also matched their original pinned Git blobs after reversing the contributor rename.

Executed: `git diff --exit-code -I "Copyright.*contributors" 926f62d8 -- "*.rs" "*.qml" "*.py" "*.sh" "*.h"` — exit 0 — verified that all 167 changed source files differ only in copyright headers.

The CLI, desktop and Python notice collectors each packaged the component license, Apache-2.0 terms, notice and provenance inventory byte-for-byte. All five updated workbench NOTICE files matched the lengths and digests in their example inventories.

### MERLIN upstream contributor attribution

The same MERLIN contributor group developed both PHY directions. The OFDMA
engine, LDPC, fixtures and native bindings carry the MERLIN credit. RAVEN,
PyPNM, CableLabs and other third-party credits keep their original ownership.
The root and example notices retain the scientific source revision and hashes.
Original names, commands, paths and license qualifications remain accessible
in the [archived source and notice record](https://github.com/mgarcia01752/merlin/blob/926f62d862ff869dc00424566ff831a384a6e379/NOTICE).
Revised historical records link to their exact originals in that Git tree. [CI-SOURCE-01](../../checklist.md#task-ci-source-01) covers the package notices.

Executed: `git diff --check bbe35a52` — exit 0 — verified the attribution edit. All 123 affected Rust and Python files also matched their previous contents after applying only the approved comment and copyright-line edits. The five shipped example notices matched their inventories.

### Vendored source layout

[CI-VENDOR-01](../../checklist.md#task-ci-vendor-01) extends [CI-SOURCE-01](../../checklist.md#task-ci-source-01) and moves the existing RAVEN
decoder under its upstream project. Its package name, version and upstream
revision stay fixed. The three adapted READMEs use the new repository paths,
with their original documentation bytes retained beside them. The index links
to component records so future imports can be tracked the same way.

On 2026-12-07, the existing coding-style reuse audit and external-change review
added project-specific directory ownership, update review and packaged evidence.
REQ-CI-VENDOR-01 extends CI-SOURCE-01 across direct imports in any language.
The migration keeps the decoder at its existing revision. Registry libraries
continue to use their language-native lockfiles. The component index supplies
the adoption procedure and a worked example for future integrations. Both updated skill definitions pass the skill-format validator.

Executed: `python3 tools/development/check_sources.py` — exit 0 — verified RAVEN’s version, digests, layout, consumer paths and provenance index.
Executed: `python3 -m unittest discover -s tools/development/tests -p test_repository_sources.py` — exit 0 — seven source regression tests passed, covering Windows-style Git checkout conversion, flat source, missing index links, omitted notices, unowned files, invalid repository URLs, missing update instructions, redirected ownership and altered or absent decoder bytes.
Executed: `scripts/cargo-local.sh test --manifest-path third-party/raven/pnm/Cargo.toml --workspace --locked` — exit 0 — 102 standalone decoder tests passed.
Executed: `scripts/cargo-local.sh check --workspace --locked` — exit 0 — both PHY build scripts and the application crates compiled against the relocated source.
The relocation accounts for all 145 previously tracked files. The four adapted READMEs, provenance, decoder Cargo manifest and lockfile are the only content changes inside the import. The verifier distinguishes locally owned integration files from upstream files. The upstream decoder source, tests, numerical resources and fixture bytes match the pre-move revision.

The first audit on 2026-12-07 reported RUSTSEC-2026-0649 and RUSTSEC-2026-0650 against serde_json 1.0.145. The exact pin was raised to 1.0.157 in the consumers and the decoder manifest. The component inventory retains the upstream and distributed manifest hashes. All five checked-in lockfiles resolve the patched version, including the standalone Rust example.

Executed: `scripts/security-audit.sh` — exit 0 — the core, Qt, Python and decoder graphs reported zero vulnerabilities after the update. RustSec also reported informational warnings for yanked pin-project-lite versions and unmaintained humantime in applicable graphs.
Executed: `python3 -m unittest discover -s tools/packaging` — exit 0 — 28 packaging tests passed. The generic component collector verifies nested legal files and ships their paths alongside provenance. Real collections for CLI, Qt and Python included the component license, Apache terms, PyPNM acknowledgment and current provenance. The desktop offline About acknowledgment matches the imported NOTICE.
Executed: `scripts/cargo-local.sh check --locked --manifest-path examples/api/third-party-upstream-rust/Cargo.toml` — exit 0 — the standalone consumer built with its own lockfile.

The locked workspace nextest run passed all 1,052 selected tests with four skipped.
Executed: `scripts/qt-desktop.sh check` — exit 0 — 721 native adapter tests passed, two were ignored, and all 621 QML tests passed.
Executed: a fresh extracted Linux source tree with an empty Cargo home and Git network transports disabled built the locked CLI and native CPython 3.10 wheel with `tools/python/build_wheel.py`. The installed-wheel tests and both direction examples passed via `tools/python/smoke_wheel.py`. The wheel contained byte-identical nested resource terms and the component provenance. No Cargo Git cache was created.
Executed: `local/qa/bin/python tools/validation/sw_qa.py ci` — exit 0 — 23 checks passed, including Python packaging and API tests, Pylint, mypy, Ruff, coverage, workspace formatting and Clippy.
Executed: `python3 tools/validation/feature_documentation.py --arc-base fefcb434fbc76ca049b675231b35aee209056b42` — exit 0 — no ARC errors. The separate integration traceability check and 55 traceability regression tests passed.

## Local validation before the patch release

- All 138 selected original files are inventoried. Executable Rust, numerical
  resources and nine capture fixtures retain their original bytes; three readme
  adaptations retain independently verified original copies.
- All 102 original decoder tests pass in the standalone imported workspace.
- Source/setup tests: 10 pass. Packaging tests: 26 pass, including collection of
  license/NOTICE material for third-party path dependencies.
- Core, Python, Qt and decoder dependency graphs resolve for both Linux x64 and
  Windows MSVC x64 from extracted source. The Cargo cache was initially empty,
  Git network transports and credentials were disabled, and no Git source cache
  was created. Native wheel construction, actual installed-wheel execution and
  bundled PNM license/NOTICE/provenance checks pass on the local Linux host.
- The first metadata probe requested unfetched platforms after a target-filtered
  fetch. Selecting the matching platform corrected that validation harness; it
  was not an application source-access failure.
- All four RustSec audits pass without vulnerability/unsoundness findings or
  suppressions. The existing `humantime` maintenance warning remains visible in
  application graphs under the unchanged policy. Unrelated Qt dependency edges
  were preserved; `url` and its required `form_urlencoded` update are isolated.
- Documentation links/fragments, integration traceability, skill metadata,
  Bash/ShellCheck and generated Python-guide freshness pass. Source archives,
  detailed commands/timings and reports are retained under ignored
  `docs/development/local/release-ci-repair/`.

These pre-release local results alone did not establish native Windows
compilation, Qt consumer acceptance or publication. Both task boxes remained
open at that checkpoint. The subsequent guarded release and hosted results below
supply acceptance. Existing task states above retain their historical meaning.
No Qt feature branch is merged here.

<a id="patch-051-hosted-acceptance"></a>
## Hosted patch acceptance: v0.5.1

On 2026-11-25, source repair commit
`16b36a9a0a47ff318e453211e1419dae88c51843` passed the complete guarded patch
release gate. The helper created release commit
`31a67e63f79fa5fe4db489cddd3b5fe897672ff0` and annotated tag `v0.5.1`, then
atomically pushed both. Remote `master` and the peeled tag were verified against
that commit. The previous tag and separate unmerged Qt branch were unchanged.

- [Master run 45713370282](https://github.com/mgarcia01752/merlin/actions/runs/45713370282)
  completed successfully: 12 successful jobs; its two release-only jobs were
  skipped by their existing conditions.
- [Release run 45713370030](https://github.com/mgarcia01752/merlin/actions/runs/45713370030)
  completed successfully: all 18 jobs passed, including publication.
- [Published v0.5.1](https://github.com/mgarcia01752/merlin/releases/tag/v0.5.1)
  is stable and not a draft. All eight assets have uploaded state and SHA-256
  digests: Linux CLI archive/DEB, Ubuntu desktop DEB and compatibility alias,
  Windows desktop MSI, Linux/Windows CPython 3.10 wheels and `SHA256SUMS`.
  The desktop alias and canonical DEB have identical digests.

| Acceptance surface | Executed evidence |
| --- | --- |
| Local release gate | 190 Python tooling cases; 605 workspace, four preparation-example, 139 analysis-only and 102 imported-decoder Rust tests passed; doctest phases, 12 Rust API example invocations, formatting, Clippy, optimized CLI and simulation/file-recovery smokes passed. The three existing ignored performance cases were not executed. Total helper time: 19 min 20 s. |
| Source closure | Local extracted-source builds prohibited Git network transports and credentials; hosted source verification/original decoder tests passed. The Ubuntu 26.04 installer log compiles `pnm` from `third-party/pnm/crates/core`. All four installer jobs and both wheel jobs passed without a source credential. |
| Scientific/CLI consumers | Full relevant simulation/feature-boundary tests and native CLI checks passed on Ubuntu 22.04, 24.04 and 26.04. |
| Qt and dependency compatibility | Ubuntu and Windows adapter/QML checks, Clippy and native builds passed on the patched dependency graph. Windows reports 83 Rust and 89 QML tests passing. |
| Security | CodeQL and all four RustSec graphs passed. No vulnerability/unsoundness suppression was added; the pre-existing `humantime` maintenance warning remains visible under the unchanged policy. |
| Installed delivery | Ubuntu desktop install/reinstall/remove and Windows installed UI/repair/uninstall passed. Original Ubuntu 22.04 desktop/wheel artifacts passed installation and execution on Ubuntu 24.04 and 26.04. |
| Python | Source installers passed with Python 3.10, 3.12 and 3.14 across the configured Ubuntu/Windows matrix. Both release wheels passed the actual installed API example. |

This evidence accepts `CI-SOURCE-01` and `SECURITY-DEPS-03`. It does not change
macOS's deferred scope, establish external PHY interoperability or accept work
that exists only on the separate Qt integration branch. The failed `v0.5.0`
run remains historical evidence; it was replaced by this new patch, not relabeled.

Ignored detailed evidence resides under
`local/releases/v0.5.1-fqibloze/` and
`docs/development/local/release-ci-repair/`. Public workflow/job links above
identify the independently inspectable hosted results. This acceptance update
changes documentation only; rerunning numerical suites or wheel builds is not
required. Validate documentation links, traceability and guide freshness instead.

## Post-repair timing review

The successful runs provide a measured baseline, not a demonstrated speedup.
Release elapsed time was 23 min 1 s; Master elapsed time was 10 min 12 s.
Summed job elapsed times were approximately 88.8 and 54.1 runner-minutes,
respectively; these are not billing measurements and include overlapping jobs.

| Observed cost | Measured evidence | Candidate next investigation |
| --- | --- | --- |
| Windows release critical path | Desktop job: 20 min 59 s. Optimized compilation alone: 8 min 3 s. Rust test execution: 89.88 s; QML: 25.286 s. Separate Clippy, test compilation and debug application builds also occur. | Preserve the actual tests, Clippy and installed release checks. Check whether the final debug application build is redundant in release mode, and investigate reusable artifacts for the distinct compiler profiles. |
| Duplicate same-commit validation | Atomic master/tag publication triggered both Master and Release; Release already invokes the shared validation workflow. | Investigate validated same-SHA reuse or safe trigger coordination. Preserve ordinary master/PR validation, both entry points, every OS/security check and all release publication dependencies. No current run was canceled or bypassed. |
| Ubuntu 22.04 scientific phase | 10 min 31 s including compilation; workspace execution: 395.456 s; API examples: 124.31 s; analysis-only execution: 1.550 s. | Use existing nextest case timings to identify the longest cases and measure bounded scheduling with the same vectors, seeds, assertions and inventories. Keep exclusive pause testing. |
| Python packaging | Ubuntu release wheel job: 86 s; Windows: 194 s. All source installers: 66–135 s. | Keep wheel rebuilds scoped to packaging/native API changes during focused local work. Retain all installed-wheel and installer release gates. |

No test, numerical limit, tolerance, acceptance gate, workflow trigger, cache key
or scheduling behavior changes in this review. A later optimization must compare
the same test inventory and acceptance outcomes against this baseline, and report
build, execution and total job time separately. Preserve the user's three-level
testing policy, the
[scoped validation workflow](../../../../skills/development-workflow/SKILL.md#validate-and-reconcile)
and the existing [parallel runner](../parallel-local-tests/design.md). The Qt
integration branch's additional planning documents are not merged by this review.

## Distribution notice inventory

[CI-NOTICE-01](../../checklist.md#task-ci-notice-01) · [REQ-CI-NOTICE-01](../../../requirements.md#req-ci-notice-01) · [Architecture](../../../architecture.md#consolidated-third-party-notices)

The Cargo collector owns source selection and reviewed fallbacks. Qt notice collection owns the four SDK source bundles. The inventory generator joins the five locked source graphs, vendored provenance, source-specific notices, Python build and development pins and platform records. Check the complete publication against its sources before changing the reviewed inventory. Shipping code stages the reviewed documents offline. The native CLI, desktop and Python packaging paths retain their existing license collectors, checksums and smoke checks.

### Review and regeneration

The [component index](../../../../THIRD_PARTY_NOTICES.md) and its two linked text appendices are generated. Maintain the [overview](../../../../tools/packaging/resources/inventory/overview.md.in), the original legal files and the reviewed sources in the same directory. Check versions, upstream revisions, license expressions, owners, modified files and changes to distribution scope before updating the publication. Never replace a missing notice with an inferred license. The [graph reader](../../../../tools/packaging/license_graph.py) checks archive digests across the five locks. The [publisher](../../../../tools/packaging/license_inventory.py) checks the Python pins, Qt archive identities, vendored notices and output hashes.

Run from the checkout with the development interpreter. The first command needs no SDK, registry or network. For a full comparison, first fetch each locked workspace with `scripts/cargo-local.sh fetch --locked --manifest-path PATH` using the root, Qt, Python, external Rust example and vendored PNM manifests. The collector reuses the four Qt source archives in `local/release-sources` and downloads missing tags. Review the source archive digests in `qt.json` before accepting an update.

```bash
local/qa/bin/python tools/packaging/license_inventory.py verify
local/qa/bin/python tools/packaging/license_inventory.py check
```

After an intentional source update, use `local/qa/bin/python tools/packaging/license_inventory.py write`, review all three generated files and `publication.json`, then repeat both checks and the affected packaging tests. The source overview, content-addressed texts and component-specific credits must travel together. Git preserves whitespace in the supplied terms. The desktop About notice identifies the installed index. Source checkouts include all three documents. No separate Python source distribution is published by this workflow.

### Local verification at 0.8.4

Executed: `local/qa/bin/python tools/packaging/license_inventory.py check` — exit 0 — regeneration matched all three documents. The five lockfiles contributed 118 core, 200 desktop, 120 wheel, 112 example and 27 PNM registry identities before deduplication. The union has 219 versions, 32 with direct edges and 187 transitive only. One inactive cxx tool comes from the lock and its verified source archive. The other 218 appear in Cargo metadata.

Executed: `local/qa/bin/python tools/development/check_sources.py` — exit 0 — the vendored decoder source passed its integrity checks. The rendered Markdown contained 219 Rust rows, 4 Qt module rows with 68 distinct attribution IDs, and 29 Python tool rows. The two appendices retained 180 and 153 distinct text entries respectively. GitHub-Flavored Markdown rendering preserved all 13 README tables and prior links. The 111 distinct README links and local inventory references were checked for internal targets.

Executed: `local/qa/bin/python -m unittest discover -s tools/packaging` — exit 0 — 35 tests passed, including missing text, incorrect version, missing attribution, stale input and output, invalid reference, wrong distribution scope, Qt file lists and actual WiX file authoring with a fixture executable.

Executed: `local/qa/bin/python tools/python/build_wheel.py --release --out docs/development/local/license-inventory/wheel` — exit 0 — the Ubuntu 24.04 build produced a cp312-abi3 Linux x86-64 wheel. Archive inspection verified its extension, metadata, three exact documents and 94 product notice records.

Executed: `local/qa/bin/python tools/packaging/package.py --output docs/development/local/license-inventory/cli-archive` — exit 0 — the Linux CLI archive passed SHA-256 verification and matched all three published files. The CLI and shared desktop staging paths retained their own Cargo manifests with 93 and 168 records respectively. Local Qt 6.8.3 deployment scanned the QML imports and staged 41 libraries including ICU and 10 plugins. These are observations of the local payload. The actual installed closure depends on the target.

The inventory distinguishes credits for adaptations and reference data from package counts. It cannot establish redistribution rights for the proprietary Microsoft CRT or the Apple SDK question in the inactive objc2 notice. Qt records without a separate version use their source module revision and path. Native Windows installation, hosted packaging and a new installed desktop lifecycle were outside this local check. No simulation or FEC behavior changed.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — all 11 checks passed including 25 Python packaging and 35 native packaging tests, lint with no new findings, both type gates, traceability and documentation. A separate offline Cargo metadata check with `--filter-platform x86_64-pc-windows-msvc` collected 173 desktop and 96 wheel records, including vendored components. The Windows check verifies target dependency notices and WiX authoring only.
