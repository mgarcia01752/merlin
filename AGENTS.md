# DOCSIS OFDM Channel Sim

## Additive engineering workflow

For all MERLIN development, `docs/architecture.md`, `docs/requirements.md` and
`docs/development/checklist.md` are the canonical architecture, requirements
baseline and delivery checklist. Reconcile both source repositories through the
[unified documentation record](docs/development/features/unified-backend/design.md).
Preserve original IDs, technical references and independent vectors. Source-only
passes or completed source design gates never establish MERLIN runtime acceptance.
Current integration evidence and final skill/module/user-document correspondence
are linked from that record and the official checklist. Keep historical planning
states separate from current support.

Use the [local skill catalog](skills/README.md) for task-specific guidance.
Apply [development-workflow](skills/development-workflow/SKILL.md) to planning
and changes to existing owners: Architecture → Requirements → Checklist →
Implementation → Tests → Evidence → Acceptance. Link new or materially revised requirements,
task dependencies, owner/file maps and acceptance evidence while preserving
existing IDs and status owners. A planning record does not authorize implementation.
Apply [external-change-review](skills/external-change-review/SKILL.md) when
adopting unfamiliar work from other sessions, developers or tools; preserve the
index/unrelated changes and inspect untracked contents explicitly.

For every functional change, read the canonical documents above, the
[current status](docs/development/status.md), applicable feature design and
validation. Confirm the approved architecture, requirement IDs, checklist IDs,
dependencies, file ownership and acceptance criteria before implementing.
Each requirement must lead to the task, source owner, tests and execution
evidence, or carry an explicit pending/deferred disposition. Tasks link back
to requirements, architecture and applicable pinned scientific sources. The
integration lead owns the canonical records and acceptance. Specialists report
their assigned IDs, changed files, actual tests, artifacts and outstanding gaps.
Run the [documentation checks](docs/development/checklist-review.md#repeatable-audit)
and record scoped evidence before checking an item. Preserve historical evidence.

Every agent and subagent follows the [ARC change rules](skills/development-workflow/SKILL.md#arc-change-rules).
Every functional addition, modification or removal updates the affected original
architecture, requirements and official checklist. The integration lead exclusively
edits and reconciles these three records and records acceptance. Specialists work
in assigned source/test/evidence files and report architecture anchors, requirement
and task IDs, changed files, executed tests, evidence, gaps and deprecations.
The subordinate Qt checklist provides details under its official parent.
Preserve IDs, prior completion and executed evidence when behavior changes.
Use the [functional range gate](docs/development/checklist-review.md#repeatable-audit)
from the pre-planning revision before accepting delivery.

These additions clarify the repository-specific rules below. Foundation defaults
do not replace MERLIN's scope, pinned evidence, licensing, Rust/Python contracts,
Qt conventions, validation gates or Git/release helpers. Keep evidence and
changeable-source claims scoped through the workflow's
[evidence reference](skills/development-workflow/references/evidence.md).

## Repository scope and implementation

DOCSIS OFDM Channel Sim is a standalone DOCSIS simulation
library and CLI. Work exclusively in this repository unless scope is changed.
For Qt framework reuse, inspect pinned RAVEN upstream source and provenance;
all modifications remain in MERLIN. Use RAVEN as the upstream project name.
Builds and tests must work without a RAVEN checkout. Follow coding-style for reuse and licensing.

Preserve the implemented downstream OFDM and upstream OFDMA backend scopes in
`docs/architecture.md`. The approved unified Qt phase follows the UIU tasks in
`docs/development/checklist.md`; both direction adapters use the `merlin` facade.
Downstream simulation modes are the
ideal/reference experiment and measurement-driven analysis using RxMER, downstream
channel estimates and an applied modulation profile. Support is developed against
pinned DOCSIS3.1/4.0 evidence up to16384-QAM; do not equate a recognized order with
an implemented full coding chain or assume an optional modem capability.

The [upstream skill migration](docs/development/features/upstream-skills/design.md)
adds integration guidance under the existing signal-processing, scientific-testing
and public-API skills. Use their upstream references for explicitly scoped work.
That guidance migration is historical; subsequent backend acceptance belongs to
the unified checklist. Source-repository permissions and pass states do not transfer.
The historical backend execution authorization is retained in
`docs/development/backend-execution-authorization.md`; it records the earlier backend-only phase. Current user authorization permits
focused local commits and continuation of the approved unified Qt tasks; pushes,
merges, releases and system installation still require separate authorization.

The minimum engine is a MERLIN-only closed loop: source → MERLIN TX → channel
model → MERLIN RX → compare recovered bits against the original source. Another
implementation or external interoperability dataset is not an acceptance
prerequisite. Preserve normative/source-table checks and honest decoder outcomes;
do not describe closed-loop results as external interoperability evidence.

The CLI functional MVP is complete within its documented supported scope.
The native Qt UI remains presentation only. Upstream Qt was excluded from the
historical backend-only phase; the approved unified Qt phase now includes its
native configuration, lifecycle, instruments, files and restart recovery. Follow
the UI section in docs/architecture.md and docs/development/ui-checklist.md,
starting left to right with OFDM Channel Descriptor (OCD). The Qt workbench
shell, Rust-validated timing/interleaving editor, PRBS-TX source editor and DPD
binary/JSON capture importer are implemented. Source and OCD/profile readiness
are connected. A shared Spectrum Analyzer now shows actual complex-baseband TX
output with derived Transmitter readiness. Channel Estimate/RxMER now share
native input viewers with exact DPD validation, flat/unity response and Rust
combination/playback previews. Channel readiness reflects accepted configuration.
Receiver workbench navigation, NCP/PLC/profile QAM selectors and RX SA test-point
routing are implemented. A bounded Rust closed-loop worker drives Start/Stop/
Pause/Resume, accepted Receiver/PRBS-RX readiness and actual payload/PLC QAM, RX SA
and BER/FEC results. Native Open/Save/Save As persist self-contained workbench JSON.
Matched NCP/pilot I/Q and retained-data selectors, response/echo, slicer/LLR and
detailed FEC instruments are implemented for the supported transport;
The high-level Rust API under crates/ofdm/src/api and optional native Python
adapter under bindings/python reuse the same engine. Keep both Qt-independent.
API requests, including documentation and examples, cover both Rust and Python
unless the user explicitly limits the language.
Shared capabilities requested through Python must land in the public Rust API
first with matching validation/domain semantics, then be exposed by Python.
Discover capture inventories through Rust; do not hardcode profile catalogs in
examples that promise all profiles. See the high-level API requirements.
CLI/native Python depend on the thin `merlin` facade and `pnm-input`; the CLI
retains its direct downstream dependency for legacy handlers. Independent PHYs
depend on common API/DSP/FEC leaves; neither PHY depends on the facade, Python,
Qt or the other PHY. See the canonical dependency graph.

Apply skills/coding-style, skills/scientific-testing, and the applicable versioned
PHY skill. Apply skills/public-api to public models and operations and
skills/docsis-signal-processing to signal-processing changes. All saved-workbench
JSON, schema, embedded-payload and persisted-setting changes must follow the
saved-workbench compatibility contract in skills/public-api for both Rust and
Python, including UI-generated Designer recipes. Keep canonical skills under skills/ with relative discovery links
under .agents/skills/ and .claude/skills/.

- All signal processing, channel models, modulation/demapping, FEC and simulation
  orchestration are 100% Rust, including dependencies providing those algorithms.
  Do not add C/C++ DSP/codec implementations, native FFI or Python calculations.
  Keep simulation crates free of unsafe code. CXX-Qt/native icon interop is confined
  to the separate GPL Qt presentation adapter. Development tooling may use Python.
- Reusable code and tools are Apache-2.0. Preserve copied copyrights and third
  party licenses, including the Rust-adapted MIT BCH implementation and ldpc-toolbox.
- Every project-owned Rust domain type, public or private, requires a one-line Rustdoc definition explaining its meaning. Reuse centrally owned types for equivalent quantities throughout the repository, including adapters, tools, examples and tests. See [type ownership](docs/architecture.md#repository-domain-types).
- Follow meaningful domain aliases, descriptive variables/lifetimes and multiline
  public API documentation. New implementations belong in focused modules.
- Preserve exact source grids, nulls, excluded carriers, hashes and timestamps.
  Applications retain original capture bytes; decoded input contracts preserve provenance.
- Keep measured observations, analytical screening and simulated FEC outcomes
  distinct. Do not claim a DOCSIS receiver from a generic coding experiment.
- Record pinned normative evidence. Never infer missing shortening, interleaving,
  scrambling or waveform behavior from generic DVB support.
- Bound files, trials, iterations, runtime and memory. Preserve completed FEC
  trials on cancellation. Never overwrite user inputs or export destinations.
- Keep private PDFs and source captures under ignored docs/development/local/. Do not ship
  migration prototypes, private evidence, Cargo caches or build outputs.
- Plan ongoing implementation under docs/development/features/<feature>/; keep
  public plans, design notes and validation summaries tracked and linked from
  docs/development/README.md. Keep specs, captures and generated artifacts under
  ignored docs/development/local/<feature>/. Maintain user guides under docs/user/.
  Update the architecture when ownership or input contracts change.
- No SNMP/TFTP, device capture/control, network analysis or Python sidecars.
- No commits, pushes, publication or system-wide installation without explicit
  authorization. Supply commands when asked for commit/push commands.

Development setup uses `./install.sh --development` on the initial Ubuntu x64
targets, with read-only `--check` and `--dry-run` modes. The PNM Rust decoder
and its licensed test closure live under third-party/raven/pnm with immutable source
provenance and original notices. Setup, builds, packaging and runtime must not
require another project repository, sibling checkout, repository token or Git
dependency cache. Normal locked registry packages and project-local toolchains
remain supported. Preserve imported scientific source unless a separately reviewed
correction is required. Keep provenance, prerequisites and setup docs current.
No setup invocation or system package installation is implied by ordinary UI work.

Validation scope:

Unified Qt integration follows the [three-level risk-based testing strategy](docs/development/features/unified-qt-workbench/testing-strategy.md):
Level 1 uses targeted functionality tests, formatting, relevant Clippy and API
boundary checks for each focused commit. Level 2 runs complete relevant feature/
crate, affected Qt/QML, compatibility and traceability checks before checking an
official UIU task. Level 3 runs full applicable workspace/Qt/Python/CLI/project/
packaging regressions at major integration milestones and final acceptance.
Shared science, API compatibility, CXX-Qt registration, project serialization
and cross-direction lifecycle changes expand testing to all affected consumers
at every level. Record executed checks, not-required checks with reasons, and
deferred acceptance gates separately. Do not label an unexecuted suite passed.
Existing tests, vectors, acceptance, push/release and hosted gates remain intact.

Apply skills/ui-design for Qt editor actions and layout.
For UI-only work, use scripts/qt-desktop.sh build/check and targeted Qt tests.
Do not rebuild or retest the non-Qt workspace on every UI iteration. Broaden
validation when simulation/shared code, dependency contracts, or integration
changes make it necessary. Release/push gates retain their required checks.
Preserve Cargo target artifacts and the stable build profile so unchanged code
is ready for reuse/linking; do not routinely clean or delete build outputs.
Keep the Qt executable built for the latest UI changes before handing off.

Full simulation/shared-code validation when applicable at the task/milestone
gate; focused commits select affected checks under the strategy above:

```bash
scripts/cargo-local.sh fmt --all -- --check
scripts/cargo-local.sh test --workspace --locked
scripts/cargo-local.sh clippy --workspace --all-targets --locked -- -D warnings
scripts/cargo-local.sh test -p docsis-ofdm-fec --no-default-features --locked
```

Local full Rust validation uses `scripts/test-local.sh all`: checksum-pinned
nextest runs independent cases in separate processes, four concurrently by
default. Set `MERLIN_TEST_THREADS` to override the 1..32 process budget. Preserve
doctests, examples and analysis-only coverage and the serialized pause case.
Use `scripts/cargo-local.sh` for local Cargo builds. Its
[build CPU budget](docs/development/build.md#build-cpu-budget) reserves half the
development VM's logical CPUs even when multiple compiler processes are active.
Qt/QML checks remain separate. Hosted native jobs use the same bounded runner.
Keep only Master (ci.yml) and Release (release.yml) entry points. Release calls
shared validation and adds optimized packaging/publication; preserve every
test, CodeQL, audit and installed lifecycle gate.
See docs/development/features/parallel-local-tests/design.md for measurement.

The initial toolkit version is 0.1.0. Source packages and VERSION must agree.
Native CLI package builders/workflows are prepared locally. Cross-platform
runtime, native installer lifecycles and remote publication remain unverified.

## Git and releases

Work in the primary MERLIN checkout on `master`. Create or use a topic branch,
scratch checkout or linked worktree only when the user explicitly requests it.

Apply skills/git-workflow and skills/toolkit-release for these operations.
Use tools/git/git-save.sh --commit-msg and tools/git/git-push.sh. Inspect all
tracked/staged/untracked changes before writing a message. Format Feature:,
BugFix: or Documentation:, followed by - detail lines and - Tests:, at most60
characters per message line. Supply commands unless asked to execute.
Begin Git command blocks with cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&.

For a new tagged release the first line is `Release MERLIN <tag>`. Follow a
blank line with change bullets and a final `- Tests:` line naming the local
validation performed. Ordinary development commits use the prefixes above.

VERSION is canonical. tools/bump-version.sh synchronizes every local package and
Cargo.lock. Combined --tag-patch/--tag-minor/--tag-major modes require clean master,
validate the bumped candidate, commit version files and the generated Python
integration guide, annotate and atomically push.
Ordinary branch pushes may automatically skip local builds/tests only for
verified documentation-only outgoing commits; see skills/git-workflow. Initial
pushes and tag/release modes default to full validation. Explicit `--skip-test`
omits local Rust tests and simulation smokes only; version, tooling, style,
Clippy, release build and Git guards remain. Hosted CI remains mandatory. No Git force-push. --force permits a fresh release only
from an already published clean HEAD. --tag retries without another bump.
Prepared native validation/publication workflows live under .github/workflows/.
Keep them local until the user requests pushing; file presence is not runtime
evidence. Native CLI packaging lives under tools/packaging/.

## Source module ownership

Keep fec-codec split into parameters, BCH, LDPC and concatenated codec modules.
The concatenated path must be usable without modulation, noise or capture models.
In ofdm, scenario owns observations/grids/association; profile owns hypotheses
and evaluation; signal_processing owns numerical algorithms; simulation owns
source generation, job orchestration and results. Keep CLI main focused on
startup, with arguments, commands and bounded JSON I/O in separate modules.
Preserve existing public imports with re-exports rather than duplicate logic.
Use docs/architecture.md as the canonical design and
docs/development/checklist.md as the official progress/TODO list. Update them
when stage ownership, test points or implementation status changes. At feature
completion and each commit-msg request, review both documents, update them where
needed before returning the command, and keep partial work explicitly unchecked.
Do not edit them solely to record that a review occurred.
PRBS15 is a separate continuous test source, not a label for the existing
seeded random generator or a substitute for PHY scrambling. Preserve its
explicit recurrence, seed/bit order and independent post-decode verification.

When the user says "next", implement the next unfinished item in the official
checklist/architecture in dependency order. Keep its status accurate and report
any prerequisite gaps rather than substituting unrelated work.


## Current desktop delivery scope

Ubuntu 24.04/26.04 amd64 and Windows x64 are the native desktop package targets.
Windows delivers only the Qt UI MSI; Windows CLI assets are excluded and macOS
remains deferred. Follow the Windows desktop design/build guide and
skills/toolkit-release and the Ubuntu desktop design for DEB/workflow work.
Keep update HTTP, metadata checks and global preferences in the application
adapter, separate from simulation and WB JSON. Use a quiet bounded worker and a right-aligned Update chip on the main
menu row. The installed Ubuntu app downloads a verified DEB, requests
polkit authentication, installs and restarts as the desktop user. Source
checkouts must never elevate or install packages. Preserve accepted WB settings
for restart; keep failures visible and the original process open until handoff.
Windows Update downloads and verifies the full stable MSI, saves accepted WB
recovery and uses a normal-user helper to close/install/reopen through ordinary
UAC for msiexec only. Native updater lifecycle/UAC verification remains pending;
development support and existing CLI validation are separate. Audit both locks
without suppressions; only report installed/hosted behavior with actual evidence.

## Example folders

Keep standalone CLI JSON requests and sample payloads under `examples/cli/`,
with a README explaining each file, use case and command. UI-ready saved
workbenches belong in `examples/workbench/`; shared capture/provenance fixtures
belong in `examples/measurements/`. Maintain `examples/README.md` as the index.
Desktop packages exclude the CLI folder; standalone CLI packages retain it.
Update commands, includes, tests and package inventories when paths change.

## Downstream Python installation documentation

Every guarded push must refresh or validate docs/user/python/integration.md
through the separate tools/python/update_integration_doc.py script. Save includes
the refresh; bump releases include it in the validated release commit. Branch
pushes stop if refresh creates uncommitted changes. Dry runs and existing tags
check without writing. Resume accepts only exact version-and-guide candidates.
Edit tools/python/templates/integration.md.in, not the generated guide. Never infer
published wheels, hashes or supported platforms from a version/tag alone.
Keep generated/downloaded archives and wheels ignored; required source fixtures
need an explicit reviewed exception.

## Development checkout root

Use `MERLIN_PROJECT_ROOT` in user-facing cd commands, for example
`cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&`.
`install.sh --register-env` registers the current physical checkout without
dependency setup. Successful development setup does the same. Preserve unrelated
Bash startup content and distinguish registration from loading the current shell.
See [docs/development/project-environment.md](docs/development/project-environment.md); helper scripts still derive their own roots.

For Python changes, run the [coding-style QA gate](skills/coding-style/SKILL.md#python-software-qa)
before reporting completion. Development setup supplies the private interpreter.
A plain local save skips SW-QA. Its optional `--test` and `--lint-checker` flags select the corresponding focused checks. Release CI inherits the
comprehensive preflight and platform jobs from the Master workflow.
