# Workbench example bundles and installed Open defaults

## UI-EXAMPLES-04: VM launch and block exercise follow-up

The December 1, 2026 follow-up reproduces the reported
`upstream/ideal-25khz/workbench.merlin.json` through the actual VM File/Open path,
then Start and PRBS-RX. The current checkout loads accepted inputs, completes
4,216 compared bits and shows zero unverified bits and errors. All four upstream
saved projects pass the existing production Qt model's Open/run/resource-grid/
QAM/spectrum/response/FEC test. All twenty saved projects pass native admission;
their bytes still match the earlier scenario execution evidence.

The VM also has a separate installed desktop executable reporting 0.3.6; the
checkout executable reports 0.5.1. This does not prove which executable was used
in the user's earlier session. No current example or loader defect was reproduced,
so saved inputs, scientific behavior and readiness rules are preserved. Add the
[direct full-scenario command](../../commands.md#open-a-complete-upstream-example-on-the-vm)
and [block walkthrough](../../../user/workbench-examples.md#exercise-the-upstream-blocks)
to make the selected executable and optional ideal-channel input explicit.

Requirement, architecture and task ownership remain
[REQ-UI-EXAMPLES-04](../../../requirements.md#req-ui-examples-04),
[curated examples](../../../architecture.md#curated-workbench-examples-and-open-location)
and [UI-EXAMPLES-04](../../checklist.md#task-ui-examples-04); no historical
acceptance is replaced. The [follow-up receipt](readiness-review.json) records
executed checks, reuse boundaries and the remaining startup notice separately.

## UI-EXAMPLES-04: Complete example execution and truthful readiness

Every runnable manifest entry, including its saved companions, must support
Open → Start → completed scientific results using its saved settings. The
inventory contains eight primary projects plus twelve downstream companions.
Verify all selected downstream profiles and all four upstream projects; keep
impairment outcomes distinct from successful
source recovery. Loading remains idle. Optional absent RxMER in an ideal channel
and verification awaiting execution must not look like missing configuration or
claim completed recovery. Actual failures remain visible.

Reuse the existing public project/full-loop APIs and direction-owned Qt models.
No new scientific algorithms, public operations or saved-file schema are needed.
Preserve original captured bytes, upstream source documents and historical
acceptance. Review each example's expected source/FEC coverage and document any
deliberate impairment limitations; correct actual execution defects before
accepting this task.

| Owner / symbol | Existing contract and gap | Disposition |
| --- | --- | --- |
| `crates/pnm-input/tests/directional_workbench_examples.rs` | Actual upstream runs, but downstream inventory only checks admission. | EXTEND execution coverage to every selected downstream profile and retain compact outcomes. |
| `bindings/python/tests/test_workbench_scenario_acceptance.py` | Existing installed wheel shares the unchanged Rust project engine. | ADD explicit acceptance against independently executed downstream references; reuse the existing upstream parity test. |
| `apps/qt/src/upstream/workbench/{configuration_view,measured_view,execution_view}.rs` | Optional RxMER and not-yet-run verification use attention indicators. | ADAPT presentation states while preserving scientific readiness and report authority. |
| `apps/qt/qml/shared/components/WorkbenchBlock.qml` | Shared completed/error/attention indicator. | EXTEND explicit neutral states without changing downstream status meanings. |
| `apps/qt/src/upstream/workbench/project_tests.rs`, upstream QML tests | Existing real Open/run and fixture presentation checks. | EXTEND readiness and successful-result assertions. |
| `examples/workbench/`, `docs/user/{workbench-examples,upstream-workbench,terminology}.md` | Runnable inventory and scientific provenance. | DOCUMENT expected execution, optional inputs and actual verification. |
| `tools/packaging/{test_packaging,desktop_smoke}.py` | Primary bundles have package integrity/admission coverage. | EXTEND inventories and native admission to every saved companion. |

Requirement: [REQ-UI-EXAMPLES-04](../../../requirements.md#req-ui-examples-04).
Task: [UI-EXAMPLES-04](../../checklist.md#task-ui-examples-04).
Architecture: [curated examples](../../../architecture.md#curated-workbench-examples-and-open-location).

Acceptance covers actual saved-file execution for every runnable entry,
affected native Python reuse/parity, native Qt Open/Start/readiness, relevant
Qt/QML and input-crate tests, boundary, formatting, Clippy, links and packaging
checks. No full unrelated workspace or wheel rebuild is required for unchanged
science/bindings. Record executed checks, outcomes and any remaining gaps here.
The exhaustive downstream acceptance case is explicitly selected with
`cargo test -p pnm-input --release --test directional_workbench_examples every_downstream_saved_example_executes_each_selected_profile -- --ignored`.
It is a release-mode feature acceptance gate, separate from ordinary per-commit
debug tests: the twenty saved projects include long, deliberately impaired
decoder experiments. Preserve their original durations and iteration limits.
The installed-wheel exhaustive downstream case requires the separate Rust
reference in `MERLIN_DOWNSTREAM_EXAMPLES_RUST_REFERENCE_JSON`; ordinary native
runs explicitly skip that additional long scenario gate when no reference is
provided. The [complete native parity runner](../../../../tools/testing/native_api.py)
runs the release-only Rust scenario and supplies its JSON to the installed wheel.
It also generates independent upstream RxMER Designer outputs at both spacings.
The complete gate requires every discovered native case to execute.

The initial expanded Qt acceptance found `spectrum.unavailable` for the 25 kHz
ideal project: its old 4,096-point aggregate across two taps retained only 2,048
time samples, short of its 4,096-sample FFT. All four saved projects now retain
six taps (`TxOutput`, `RxInput`, `TxGrid`, `TxPreEq`, `RxFft`, `RxEqualized`).
Their aggregate limits are derived as six times the numerology FFT length:
24,576 points at 25 kHz and 12,288 at 50 kHz. No scientific implementation or
source document changes. Bundle README/hash inventories describe that explicit
saved-option override. Actual public TX/RX spectra and four QAM taps are checked;
Qt opens resource-grid, QAM, spectrum, response and FEC instruments after each
saved project runs. Scientific configurations, decoder word outcomes and source
verification match the original retention-independent references exactly.

Accepted local feature evidence is recorded in
[scenario-acceptance.json](scenario-acceptance.json). All twenty saved files admit,
24 selected downstream profile runs and four upstream runs match independent
installed-native Python execution, and every upstream project opens the resource
grid and QAM/spectrum/response/FEC views through its production Qt model. Complete
Qt tests pass 649 cases, with one existing GUI-artifact case explicitly ignored;
181 upstream and 55 downstream QML cases pass. Packaging passes 26 cases; relevant
formatting, Clippy, public-boundary and documentation checks pass. Native VM
File/Open/Start produces all-green complete-scenario indicators and verifies
4,216 source bits without errors or unverified bits. New dark screenshots show
both neutral ideal readiness and actual complete verification. Full input-crate
coverage passed 126 cases before the observation-budget correction; the complete
saved-example feature suite and native parity were rerun after it. The exhaustive
downstream test was separately executed in release mode, not inferred from its
ordinary ignored status. Unrelated full workspace/CLI, wheel rebuilds and installed
OS/publication gates were not required and are not reported as passed here.

## UI-EXAMPLES-03: Directional bundles and runnable upstream projects

The user requires delivery on `master`. Local merge `bc37be7c` preserves both
parent histories and brings the accepted unified Qt application to master. Its
existing public `merlin::common::Project` / native `merlin.common.Project` admit
direction-tagged schema-3 files. Do not introduce another loader or public API.

Move existing downstream bundles under `examples/workbench/downstream/` without
changing saved documents, original captures, hashes or licenses. Add
`examples/workbench/upstream/` with four independently saved, self-contained
projects: ideal 25/50 kHz and synthetic measured-RxMER 25/50 kHz. Reuse the
existing admitted configuration and measured-plan fixtures exactly; no new
scientific modes, algorithms or public API are needed. Loading remains idle.

The root manifest remains schema 1, adds an explicit direction per bundle and
uses paths relative to the common examples root. Preserve downstream bundle IDs
and the deferred multiple-response scenario. Native Open still starts at that
root. Update source examples, tests, guides, installer inventories and path
references. Keep historical acceptance states and numerical evidence intact.

| Owner / symbol | Existing contract and gap | Disposition |
| --- | --- | --- |
| `examples/workbench/*` | Four runnable downstream bundles and one deferred folder; no upstream saved projects. | MOVE under `downstream/`; ADD four `upstream/` bundles with source documents and provenance. |
| `examples/cli/upstream/us-{25,50}khz.json` | Supported generic synthetic configurations with explicit modes/budgets. | REUSE unchanged as embedded configuration originals. |
| `examples/measurements/upstream/measured/capture-driven*.json` | Complete synthetic measured cohorts with explicit identities/reference planes. | REUSE unchanged; retain original capture bytes and synthetic limitations. |
| `crates/pnm-input/src/project` and facade re-export | Existing idle original-preserving schema-3 admission and independent sessions. | REUSE; add fixture acceptance and separate-process example reference. |
| `crates/pnm-input/tests/directional_workbench_examples.rs`, native `test_directional_workbench_examples.py` and `tools/testing/native_api.py` | New file-based admission, original identity, four complete upstream runs and separate-process native parity. | ADD/ADAPT; retain all prior tests. |
| Native `merlin.common.Project` | Same shared Rust validation and execution. | REUSE installed wheel; add direct saved-file parity cases. |
| `apps/qt/src/upstream/workbench/project_tests.rs` | Production asynchronous file/session owner. | ADD one test opening idle and completing all four actual saved examples. |
| `apps/qt/src/downstream/workbench/project_file.rs` | Curated test assumes every manifest row is downstream. | ADAPT test selection by direction; no simulation behavior changes. |
| `tools/packaging/{test_packaging,desktop_smoke}.py` | Inventories and provenance check four downstream bundles. | ADAPT to both directions; retain integrity/license/admission gates. |

Requirement: [REQ-UI-EXAMPLES-03](../../../requirements.md#req-ui-examples-03).
Task: [UI-EXAMPLES-03](../../checklist.md#task-ui-examples-03).
Architecture: [curated examples](../../../architecture.md#curated-workbench-examples-and-open-location).

Acceptance: preserve downstream binary/WB hashes across relocation; resolve
active paths and internal links; load all manifested saved projects through the
public Rust owner; execute all upstream projects with actual decoder/source
comparison; verify native Python against separately executed Rust outcomes and
settings, round-trip ownership and original provenance; validate Qt saved-file
admission and actual upstream Open/readiness; run affected packaging/resource,
formatting, Clippy and traceability checks. Reuse caches and the installed native
wheel built for the integrated master candidate. The prerequisite merge makes
this a Level 3 milestone: run the full applicable combined regressions once,
then reuse the matching artifact for the saved-file cases. Record
executed evidence and deferred gates before checking the task.

### UI-EXAMPLES-03 executed validation

Accepted on master after the integrated Level 3 gates in the
[execution receipt](directional-examples-evidence.json). All 930 workspace cases,
140 analysis-only cases, four preparation cases, 14 API examples and the doctest
pass. Optional facade native-input contracts pass all 29 cases. Complete Qt
acceptance passes 648 Rust cases and 441 QML records; the separately invoked
actual GUI artifact gate passes, followed by three installed-native project
comparisons. The optimized 0.5.1 executable admits all eight workbenches.

All 221 installed-wheel tests pass, including four new upstream file runs. Fresh
compiler/native exports and 417 exact executed Rust case mappings validate the
637 Rust / 608 native operation rows. The decoder workspace passes 102 cases;
packaging passes 26 cases. Real native Open/Save/dirty/cancel/rejection operations,
scientific CLI smokes and the extracted portable CLI archive pass. Its eight
bundles retain all manifested bytes, hashes and legal files. All 186 relocated
non-Markdown downstream files match the original baseline; 43 example links
resolve. Registry identities/checksums remain unchanged across all three locks.

The first installed run failed nine cases through one stale fixture root. The
complete corrected run reuses the exact wheel and successful Rust references;
no failed run is reported as passed. Other compilation/harness corrections and
existing unsuppressed warnings are retained in the receipt. Three existing host
benchmark skips remain explicit; the ordinary ignored GUI artifact case was
executed separately against fresh desktop exports. Hosted/Windows/installed
lifecycles and publication are separate gates. The source checkout's latest
production executable is built. No release/tag/version change is made.

Branch cleanup preserves unique commits in a verified Git bundle and retains
all dirty auxiliary worktrees, with source patches and untracked-file archives
under ignored `docs/development/local/directional-workbench-examples/branch-backup/`.

## UI-EXAMPLES-01: Curated runnable bundles

Organize `examples/workbench/downstream/single/` with one modulation-profile PNM, one RxMER
PNM, one DS channel-estimate PNM and self-contained `workbench.merlin.json`.
`multi-rxmer/` contains the same DPD and channel estimate with several compatible
RxMER inputs and its own WB. Reuse existing sanitized bytes and synthetic stress
variants; preserve original capture epochs and label synthetic inputs honestly.
Default the multi-RxMER WB to average linear residual power, not invented capture
time evolution. Keep CLI/scenario examples in their existing locations.

Extract exact baseline originals from the existing saved WB, verifying them
against tracked upstream provenance. Move that WB into the single bundle and
regenerate its display basenames to match the adjacent capture files. Include
per-bundle LICENSE/NOTICE and provenance hashes, plus an inventory manifest.
Production Rust project validation and full request preparation must accept both
bundles, including actual DPD role/grid compatibility. No PNM binary decoding or
DSP is implemented in development Python tooling.

## UI-OPEN-01: Relocatable examples directory

All native Open pickers initially show the curated examples root, independently
of current working directory. Rust resolves it relative to the executable:
portable `files/examples/workbench`, Linux `../share/merlin/examples/workbench`,
or macOS `../Resources/examples/workbench`. Development builds locate the marked
source examples root through executable ancestors. Save/Save As retain native
destination behavior. The isolated GTK chooser receives the resolved directory
only for Open; no Qt file-browser fallback or system installation is introduced.

## INSTALL-EXAMPLES-01: Application installer contract (pending)

Future native desktop installers must ship the curated runnable folders, WB
files, manifest, notices and provenance into the matching resource layout. Install
tests must verify hashes, license inclusion, offline WB restore, OFDM compatibility
and default Open directory from an unrelated working directory. Existing CLI
staging already copies `examples/`; this does not establish desktop installer or
installed-OS runtime validation. Do not build/install/publish OS packages here.

## CH-EST-PLAYBACK-01: Multiple channel-estimate inputs (deferred)

Reserve `multi-rxmer-dschan/` as a documented future scenario. Do not ship a fake
runnable WB or silently choose one response. Define response time alignment,
complex-coefficient interpolation, update cadence, receiver reference versus
estimated response, lifecycle, schema and tests in a later task. Current response
selection accepts one estimate (or flat/unity). Mark the scenario planned and
exclude it from installer runnable inventory until implemented.

## Validation

Use scoped Qt adapter tests for production WB/request validation, inventory
integrity and Open-directory resolution. Run read-only capture hygiene and hash
checks, then native Open/restore review and targeted UI checks. Preserve retained
build artifacts. No full non-Qt simulation suite is required for example layout
and native picker defaults. Update architecture, main/UI checklists and user docs.

## Implementation and evidence

UI-EXAMPLES-01 and UI-OPEN-01 are complete. Each runnable bundle has one DPD,
one supplied response and its original RxMER files beside the embedded WB.
`multi-rxmer` includes baseline plus four existing synthetic stress inputs.
Original SHA-256 values match tracked provenance, and display basenames match
adjacent files. The former root WB moved into `single`; CLI examples stay put.

Production Rust tests restore both WBs, verify every RxMER/response key equals
the DPD key, check the 7,480-position/25 kHz grid, prepare valid full requests,
match embedded originals to loose files and validate provenance hashes/notices.
Directory tests exercise portable, Linux share, macOS bundle, source and missing
resource layouts without consulting the working directory. The Qt check passed
formatting, warnings-denied Clippy, 16 Rust adapter tests and 26 QML checks.
The targeted package-resource staging test passes and checks example hashes and
license inclusion; its placeholder executable is not installed-app evidence.

Read-only hygiene found 10 binary captures, one sanitized modem and zero files
needing changes. The existing external sanitizer was used read-only; no reference
repository or capture contents were changed.

Actual Ubuntu 22.04 VM: copied the built executable and curated resources into an
ignored portable layout and launched from an unrelated directory, using the
development Qt SDK. Native Open selected the staged examples root, and the
multi-RxMER WB restored all five compatible inputs in average-power mode.
Restarted the regular development executable from the same unrelated directory:
File Open and RxMER Open both selected the source examples root. The relocated
single WB restored accepted readiness. Native logs contain no QML warnings.
Actual dark native screenshots are in the user guide. The current executable is
built/running; no system installation or non-Qt workspace test run occurred.
Local evidence is under `docs/development/local/workbench-examples/` and
`docs/development/local/visual-workspace/workbench-examples-*`.

INSTALL-EXAMPLES-01 and CH-EST-PLAYBACK-01 remain unchecked. Local staged path
validation does not establish installed-OS behavior, pristine offline setup,
multi-response playback or runtime support on the other target OS versions.

## UI-EXAMPLES-02: Channel 193 measured RxMER collection

Add `multi-rxmer-2` from the pinned public PyPNM demo: all 132 channel 193
RxMER binaries and its companion modulation profile. Preserve original epochs,
Git blob identities, source/current SHA-256 and upstream notices. The profile
header retains an unsanitized MAC while all RxMER headers use the demo alias;
normalize all bundled copies to `00:ca:00:00:00:01`. Only the evidenced six-byte
MAC field changes; reverse reconstruction must reproduce each source hash.
Verify grid/device/channel association and selected profile through the existing
Rust importer and full request preparation. No matching DS channel estimate is
available; persist `response: null` (flat/unity), never substitute channel 34.

Raise the shared capture-count limit from 64 to 256 across core playback,
project restore, staging and native selection; retain 64 MiB original-input and
4,000,000 carrier-value limits. Validate the new count boundary and this actual
collection. Default to average linear residual power: original captures include
a long gap, and fixed-symbol playback is an explicit simulation clock rather
than the irregular acquisition cadence. Include installer inventory and a guide.


UI-EXAMPLES-02 is complete. The collection restores all 132 distinct RxMER
captures with Profile A/ID 0 and a common 7,600-position/25 kHz grid spanning
835.000–1024.975 MHz. Original PNM header epochs span 1764820676–1764824335;
the profile epoch is 1764824372 (37 seconds after the last RxMER). An explicit
7,200-second association tolerance covers the collection. Original timestamps
are slightly earlier than filename times. The gap is preserved in the source
history; average-power mode does not invent a playback cadence.

Validation: all 23 Qt adapter tests pass, including full request preparation
for all three bundles, every grid/identity, embedded-versus-loose bytes and
reconstruction of all 133 upstream SHA-256 values after undoing only the MAC
alias. All three focused core playback tests pass, covering 256 accepted versus
257 rejected captures and the unchanged four-million-value limit. All six
packaging resource tests and 29 QML checks pass; Qt and focused core Clippy
and formatting pass.
The Qt executable is rebuilt. Native interaction automation did not establish
Open/restore on this VM; no screenshot from that attempt is used as evidence.
No whole-workspace test run, installer or publication was performed. Logs and
unchanged upstream originals remain under ignored
`docs/development/local/multi-rxmer-2/`.


## Windows native Open regression

The Windows acceptance probe reads the initial filesystem path in the displayed
Common Item Dialog on each route. The test opts in to the first
[Shell folder-change event](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifiledialogevents-onfolderchange).
The picker reads its current folder there and writes one UTF-8 observation to
the test's evidence directory under its process ID. The driver independently
checks the exact expected path and both visible direction folders before it
navigates or cancels. The same opt-in driver records the native Save result by picker PID.

[UI-OPEN-01](../../../requirements.md#ds-ui-open-01) owns the initial folder.
[REQ-WB-OPEN-01](../../../requirements.md#req-wb-open-01) owns both entry
routes and Cancel. The [architecture](../../../architecture.md#curated-workbench-examples-and-open-location)
and [installed acceptance task](../../checklist.md#task-install-examples-01)
cover the shared resolver and platform-specific native dialog.

Reuse the manifest-based `example_directory::locate` resolver, the picker
process launched by `native_file_picker.rs`, the Open routes in `Main.qml`
and the installed MSI resource layout. Verify the Windows shell item passed
to the native dialog, exercise the real initial folder, and retain native OS
fallback when the optional directory disappears. Acceptance covers a clean
launch, both direction folders, opening a relative example, cancellation,
writable Save As and an unrelated launch directory.

The v0.6.0 MSI contains the manifest and both direction folders. File → Open
and Configure WorkBench → Open Existing both enter the same project loader.
That loader explicitly sets the discovered directory in the child environment.
Rust's Windows canonical path carries the extended-length prefix. In an A/B
test of the published Windows picker under Wine 10, the same existing directory
produced `E_INVALIDARG` (0x80070057) in `SHCreateItemFromParsingName` with
the prefix and `S_OK` without it. The first dialog showed Desktop. The second
showed the bundled examples. The original adapter discarded the folder setup
result and decoded a narrow environment value as UTF-8.

The [Windows adapter](../../../../apps/qt/src/platform/windows_file_picker.h)
reads the wide environment and uses pinned Qt's native path conversion for
drive and UNC paths before creating the Shell item. It checks both the parse
and `SetFolder` results. When the optional folder cannot be set, the dialog
still opens and its diagnostic includes the HRESULT. The existing
[resolver](../../../../apps/qt/src/platform/example_directory.rs) requires an
absolute executable path and the manifest. The project actions, Save protocol,
GTK implementation and package layout continue to use their existing owners.
[Rust canonicalization](https://doc.rust-lang.org/std/fs/fn.canonicalize.html) ·
[Qt 6.8.3 path conversion](https://github.com/qt/qtbase/blob/v6.8.3/src/corelib/io/qdir.cpp#L895-L901) ·
[Windows SetFolder](https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ifiledialog-setfolder).

Local regression evidence for [UI-OPEN-01](../../checklist.md#task-ui-open-01)
from the v0.6.0 baseline on December 4, 2026 follows.

Executed: `python3 -m unittest discover -s tools/packaging -p 'test_*.py'` — exit 0 — all 26 packaging tests passed.

Executed: `scripts/qt-desktop.sh check` — exit 0 — Qt formatting, Clippy, the API boundary, 716 Rust tests and 610 QML checks passed. Two opt-in Rust cases for scientific example export and native Python parity artifacts remained ignored. The change affects the desktop picker and its acceptance workflow.

Executed: `bash /evidence/after_utf8.sh` — exit 0 — under Wine the rebuilt Qt 6.8.3 Windows adapter selected a relative downstream example from the relocated Unicode folder. Its returned file URI matched the absolute path, including the accented and Japanese characters. The ordinary Program Files layout also passed. A removed folder emitted 0x80070002 and Cancel returned an empty selection.

Executed: `python3 tools/testing/gtk_workbench_open.py /usr/bin/merlin /usr/lib/merlin/files/examples/workbench local/open-picker-061` — exit 0 — both Open routes in the installed Ubuntu v0.6.0 app displayed downstream and upstream. A relative selection loaded the project. Cancel preserved it and Save As wrote a writable copy with the same sections and transmission settings. Original example bytes were identical.

Executed: `python3 tools/testing/gtk_workbench_open.py apps/qt/target/debug/merlin-qt examples/workbench local/open-picker-061` — exit 0 — the rebuilt checkout passed the same native dialog and project checks. The isolated GTK process received the checkout examples path in both routes.

Executed: `scripts/qt-desktop.sh build` and `python3 tools/testing/gtk_workbench_open.py apps/qt/target/release/merlin-qt examples/workbench local/open-picker-061` — exit 0 — the optimized desktop also passed both native Open routes, Cancel and Save As from a fresh directory.

Executed: `python3 tools/validation/integration_traceability.py` and `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — the integration audit and all 55 traceability tests passed.

Executed: `python3 tools/validation/feature_documentation.py --arc-base d0123544` — exit 0 — the original requirement owners, return links, functional change range and protected history passed the ARC audit.

The Windows adapter's Save dialog returned the chosen user Documents URI under Wine even with an inherited Open hint. All three Windows scripts parsed in PowerShell. Actionlint 1.7.12 reported the same three Ubuntu 26.04 runner-label diagnostics on the original and revised workflow.

The [GTK regression](../../../../tools/testing/gtk_workbench_open.py) takes the executable, expected examples directory and writable evidence directory. It uses a separate working directory and profile on a private display. Run it with `xvfb-run -a dbus-run-session -- python3`, with X11, xdotool and Python AT-SPI available. For a development build, pass `apps/qt/target/release/merlin-qt` and `examples/workbench`.

The [Windows regression](../../../../scripts/windows/test-open-picker.ps1)
uses UI Automation on the actual helper, verifies its address and both
direction folders, opens a relative project, then cancels and saves a copy.
The [Windows build check](../../../../scripts/windows/qt-desktop.ps1) runs this
against a relocated Unicode path. The [MSI lifecycle](../../../../scripts/windows/test-installed.ps1)
runs it via the installed Start menu shortcut and directly from an unrelated
working directory. Before tagging, the
[Master workflow](../../../../.github/workflows/ci.yml) can be dispatched with
`windows_msi_review=true` on the pushed correction. Read the resolved paths
for each route in `picker.txt` in the QML and installer evidence artifacts.
The release workflow retains its separate tag and publication gates.

On December 4, 2026, both the [v0.6.1 Release job](https://github.com/mgarcia01752/merlin/actions/runs/47410426304/job/145313218103)
and [Master job](https://github.com/mgarcia01752/merlin/actions/runs/47410426311/job/145313283459) passed 706 Rust and 610 QML tests on Windows.
Both native checks found the two visible direction folders, then timed out reading the
Configure / Open Existing address. The release artifact recorded only the launch paths.
The MSI validation step did not run. The revised probe checks the visible toolbar
before requesting keyboard input and logs the toolbar names, focused control and edit
value if it cannot confirm the directory. The Workbench picker uses the existing implementation.

Executed: `pwsh -NoProfile -File local/open-picker-061/picker-ci-followup/check.ps1` — exit 0 — seven local PowerShell cases using UI Automation test doubles passed. They covered toolbar and editor reads, Unicode and case, a wrong folder, focus in another process, a hidden toolbar and a missing direction. These cases exercise test logic. Native Windows execution of the revised probe is pending.

Executed: `python3 -m unittest discover -s tools/packaging -p 'test_windows_desktop.py'` — exit 0 — all five Windows packaging-tool tests passed on Ubuntu.

Both [Master](https://github.com/mgarcia01752/merlin/actions/runs/47423518110/job/145359415265)
and [Release v0.6.2](https://github.com/mgarcia01752/merlin/actions/runs/47423517560/job/145359121088)
reported only the Command Module toolbar and pane 41477 after confirming both
direction folders. Neither runner exposed an address value. The revised probe
reads the Shell folder from the live dialog and independently matches the picker
process ID, Unicode path and visible folders. The driver invokes the native
file acceptance button after setting the filename.

Executed on Ubuntu: the PowerShell parser and seven focused driver cases passed
(exact Unicode, case-insensitive match, similar wrong folder, Shell error, other
process, missing upstream folder and incomplete observation). The five Windows
packaging-tool tests, Qt Rust formatting, source and integration traceability
checks passed. Native dialog and installed MSI execution require the Windows
runner. The local simulation suite does not exercise this platform adapter.

The [next Windows run](https://github.com/mgarcia01752/merlin/actions/runs/47437650484/job/145407938352)
confirmed the exact relocated Unicode folder and both visible directions for
Configure / Open Existing. Its accessibility provider did not expose a button
named Cancel. The driver now closes the owned dialog through Windows' normal
Cancel path, uses the native filename control and OK command for selection,
and retains the app and picker control inventories on failure. The portable
picker runs as soon as the desktop executable is built; the full Rust and QML
checks still run on the passing path. Local checks covered PowerShell parsing,
the C# test driver compilation and the seven focused folder checks.

[Windows validation on 71b9a329](https://github.com/mgarcia01752/merlin/actions/runs/47444827975/job/145432433684)
verified both Open routes, both visible folders, relative project loading and
cancellation. Save As exposed its filename as a pane of native class `Edit`
with ID 1001. Its address toolbar shared that ID. The driver now recognizes
the unique visible Save edit by native class and ID, while retaining the
standard Open and Save filename controls. Local verification covered the
captured control arrangement, duplicate and hidden edits and Open isolation.

The [7c0e844e Windows evidence](https://github.com/mgarcia01752/merlin/actions/runs/47447690343/job/145442335239)
showed the new scratch path in the Save field, but the Shell still requested
overwrite confirmation for the selected source example. The probe did not
confirm it. Save now activates its native filename edit, verifies keyboard
focus, pastes the new path and verifies the text before sending Enter. The
existing saved-content comparison and original hash check remain required.

The [0bb52b15 Windows run](https://github.com/mgarcia01752/merlin/actions/runs/47450465070/job/145451436808)
confirmed native keyboard focus. A desktop-wide paste left the default filename
in place and the driver stopped before submitting it. Save now sends UTF-16
characters directly to the focused edit and reads back its text, including any
unexpected suffix, before submitting Enter to that window. Focus and the
actual saved file and source contents are independently checked. Local driver
checks cover Unicode, key delivery, exact readback and loss of focus.

[Windows validation on 5d100e18](https://github.com/mgarcia01752/merlin/actions/runs/47452676696/job/145459066076)
read back the exact typed filename, but did not observe the saved copy. The
test now clicks the native Save button and checks the returned file URI
independently of project I/O. It retains dialog results, application errors
and owned windows to distinguish cancellation, path mismatch, process exit
and failure to write or restore the project.

The [db86eab3 Windows run](https://github.com/mgarcia01752/merlin/actions/runs/47455252681/job/145467760448)
confirmed both Open routes. Save readback showed only the suffix of the
destination during character-by-character entry. The driver now replaces the
entire selected filename in one Unicode edit operation before checking the
full value and pressing the native Save button.

[Windows on aca04a4a](https://github.com/mgarcia01752/merlin/actions/runs/47457668915/job/145476115236)
confirmed the complete Save filename. The helper did not return its URI within
the deadline and neither window responded to the subsequent accessibility
inspection. Downstream Save As waited synchronously on Qt's GUI thread. Its
existing project worker now owns destination selection as well as writing,
including the first Save. Native acceptance checks that the workbench pumps
messages while the Shell dialog is still visible. The Windows automation client
runs separately in a multithreaded COM apartment. See [Microsoft UI Automation threading](https://learn.microsoft.com/en-us/windows/win32/winauto/uiauto-threading).

Executed on Ubuntu: the preceding optimized executable timed out querying the
Qt window's live geometry during native Save As. The rebuilt debug executable
passed the same query, both native Open routes, cancellation of Open and Save
As, copy contents and original hash using `tools/testing/gtk_workbench_open.py`.
The Qt Rust `bridge::workbench_file` filter passed 23 tests; one existing
native-artifact-dependent case was ignored. The Windows test driver compiled,
its PowerShell entry points parsed, and seven folder-observation cases passed.

### Native Windows picker acceptance on master

The [Master workflow](https://github.com/mgarcia01752/merlin/actions/runs/47461055562)
passed on `495c36f625d64a656df4d362882ea4a2ecc89b8c`. Its
[Windows Server 2022 desktop job](https://github.com/mgarcia01752/merlin/actions/runs/47461055562/job/145487341406)
passed 706 Qt Rust tests (two existing ignores), all 610 QML tests, native
picker validation, MSI installation, repair, shortcut checks and uninstall.

The relocated executable, installed Start menu shortcut and installed executable
each opened from a separate working directory. File → Open and Configure →
Open Existing displayed each installation's examples directory, including both
direction folders. The relative downstream project loaded. Cancelling Open
preserved it. During Save As, the main window answered a native message, the
Shell returned the exact requested local file URI, the saved copy retained the
accepted sections and transmission settings, and the source hash matched.
The workflow artifacts `merlin-windows-qml-evidence` and
`merlin-windows-installer-evidence` contain the per-launch records.

The rebuilt optimized Ubuntu desktop also passed both Open routes, the live
window query during Save As, cancellation and the saved-content comparison.
This closes automated acceptance for the native picker correction.
Interactive Windows 11 user review remains separate.
