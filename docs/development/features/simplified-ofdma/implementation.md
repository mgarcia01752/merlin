# OFDMA implementation and validation

## Basic builder and projects

[OFCFG-M3](../../checklist.md#task-ofcfg-m3) implements
[the M2 contract](m2-contract.md) for ordinary DOCSIS 3.1 scheduled upstream data.

| Local master revision | Component | Requirements and executed validation |
| --- | --- | --- |
| `d32b3d8f` | Continuous execution authorization | OFCFG-M2 approval, REQ-OFCFG-09. Reciprocal milestone/requirement/evidence audit passed. |
| `3856bd2c` | Shared slot geometry and pilot family | REQ-OFCFG-03/04. Twelve canonical configuration and pilot tests, formatting and crate Clippy passed. |
| `4a6fa5fb` | Basic parser, template and physical profile inspection | REQ-OFCFG-02/03/04/05/06/10. Twenty-seven native grid, configuration, pilot, waveform and builder tests passed, including both spacings, Table 31 and the negative vectors. Crate formatting and all-target Clippy passed. |
| `1a5db6b0` | Atomic Apply, Advanced edits, original reconstruction and native Qt project I/O | REQ-OFCFG-02/06. Five schema-4 Rust tests passed. The legacy project and configuration-edit suites passed all ten cases. Three Qt model tests passed, including Basic Load, Advanced edit, Save and reopen, canonical options preservation through a run, and atomic rejection. The original-storage budget test passed. OFDMA and PNM all-target Clippy, workspace formatting and the Qt dependency boundary passed. |

The independent vector sources and CableLabs clause links remain in the
[compliance record](compliance.md). The [milestone matrix](validation.md#requirement-to-evidence-matrix)
owns integrated status. Separate consumer and graphical gates use the repository’s
[testing strategy](../unified-qt-workbench/testing-strategy.md).


The native Python and CLI changes are in `2d4aad66`. The installed CPython
3.10 Linux wheel (SHA-256 `a593cc247b1aeddabda893662db1a4ff7b82f2ba47113a5b2c91457d0339fa72`)
passed all four Basic consumer tests. The CLI passed 15 Basic, dispatch and
existing upstream cases. The two numerical vectors recovered 46,728 and 21,840
source bits at 25 and 50 kHz with zero errors. Tests compared canonical output,
profile inspection, structured rejection, installed API behavior, and native
waveform/verification results. The independent [physical-boundary cases](../../../../crates/ofdma/tests/basic_geometry.rs)
in `897e6e83` cover FFT ends, width thresholds, masks across holes and
underfilled grants. The full OFDMA crate run exercised 173 tests successfully.
Its explicitly ignored host transform benchmark measures performance separately.
See [builder vectors](../../../../crates/ofdma/tests/basic_configuration.rs),
[CLI tests](../../../../crates/cli/tests/basic_ofdma.rs),
[installed Python tests](../../../../bindings/python/tests/test_upstream_basic.py),
[project round trips](../../../../crates/pnm-input/tests/basic_project.rs) and
[Qt project tests](../../../../apps/qt/src/upstream/workbench/saved_draft_policy_tests.rs).


## Basic and Advanced workspace

[OFCFG-M5](../../checklist.md#task-ofcfg-m5) uses the native direction shell,
public profile observations and separately validated draft transactions. Native
operations for passive profile selection and transactional scheduled-IUC changes
landed in `dd2a9934` and `a0da750c`. Installed Python parity landed in `72d32ffa`;
`eeced6c8` records the [operation coverage](operation-test-results.json). The
[workspace](../../../../apps/qt/qml/upstream/OfdmaWorkspace.qml) accepts Basic,
canonical and associated measured input through existing direction-owned paths.
The [native adapter](../../../../apps/qt/src/upstream/workbench/instruments/workspace.rs)
pages formatted canonical text when requested. Measured snapshots label the original
canonical context independently of the effective RF inspection.

The lead inspected six native application PNGs under
`docs/development/local/ui-review/`. `ofcfg-m5-dark-50khz.png`,
`ofcfg-m5-light-25khz.png`, `ofcfg-m5-advanced-50khz.png` and
`ofcfg-m5-invalid-50khz.png` use 1600×900. `ofcfg-m5-narrow-25khz.png`
uses 1000×700 and `ofcfg-m5-scaled-25khz.png` uses 2400×1350 at 150%.
Qt 6.8.3 rendered the actual workbench offscreen with the software backend
and Fusion controls. It opened the shipped mixed 50 kHz project and a schema-4
project made by the installed native API from the shipped mixed 25 kHz recipe.
The field values, separate center and edge units, focusable actions and feedback
fit both window sizes. Rejected input preserved the scheduled IUC and accepted
project. The Advanced text pane scrolls to show the complete document. These
images cover Linux rendering only.

All 131 upstream Qt workbench model tests and all 464 QML records passed.
The Qt all-target Clippy, formatting and final facade-boundary checks passed.
The [transaction cases](../../../../apps/qt/src/upstream/workbench/instrument_view/tests.rs)
and [presentation cases](../../../../apps/qt/tests/upstream/tst_ofdma_workspace.qml) cover
passive views, stale session identity, cancellation, explicit Apply and memory admission.

## UCD frequency plan

[OFCFG-M6](../../checklist.md#task-ofcfg-m6) opens the full native physical
frequency plan from the UCD block or the workspace navigation. The view reads
inclusive spans, the optional per-bin frequency axis and waveform timing from
the accepted profile. Chart interaction changes only the viewport and selected
carrier. The [numerical references](graphical-oracles.md)
identify separately the fixed guards, source exclusions, unused carriers and
unavailable alignment cases.

The lead inspected the real 1600×900 renders `ofcfg-m6-ucd-50khz.png`,
`ofcfg-m6-light-25khz.png` and `ofcfg-m6-exclusion-25khz.png` under
`docs/development/local/ui-review/`. The zoomed 25 kHz view retains bin 308,
62 MHz and the excluded interval 308–339 across native polling. Legend, axes,
selection and full-FFT overview remain legible. The separate 1600×900 Qt
component render `ofcfg-m6-typed-no-alignment.png` shows the public native
typed-only profile, selected bin 99, unknown exclusion cause and index-only
axes. The shipped workbench files all carry RF alignment. Seven chart cases,
including both palette pixel checks, and the existing workspace/startup suites
passed. QtTest reported 9, 9 and 15 passing records respectively with no skips.
Linux software rendering was used. Full packaging is covered by M9.

## IUC modulation groups

[OFCFG-M7](../../checklist.md#task-ofcfg-m7) uses the original physical spans of
each logical group from `Simulation::inspect_profile`. The plotted hole,
zero-loaded group, pilot identifier and source override remain distinguishable.
The scheduled-cell action uses the existing public grid through the original
Qt resource-grid instrument. An advertised but unscheduled IUC has no grant
cell overlay. The [independent references](graphical-oracles.md) record the
actual physical intervals and scheduled pilot-cell oracle for these inputs.

At 1600×900 the lead inspected `ofcfg-m7-mixed-50khz.png`,
`ofcfg-m7-advertised-iuc13.png`, `ofcfg-m7-zero-25khz.png` and
`ofcfg-m7-pilots-25khz.png` under `docs/development/local/ui-review/`.
The mixed profile shows source overrides. The second IUC stays unscheduled.
The light-theme canonical view identifies zero loading over bins 320–351
without claiming an original override. A real grid query on the ideal 25 kHz
project selected a complementary pilot at frame symbol 3, bin 256, with one
coded bit. Rechecking the native renders found no control overlaps or loss of
cursor state after polling. Both issues were corrected before acceptance.
The profile, workspace, resource-grid and startup suites reported 9, 9, 24 and
15 passing Qt records respectively, with no skips. These images show Linux Qt.

## Synthetic MAP grant allocation

[OFCFG-M8](../../checklist.md#task-ofcfg-m8) embeds the existing
[resource grid](../../../../apps/qt/qml/upstream/ResourceGridView.qml) in the
scheduled grant view. The native grid supplies the frame, cell role and coded
bits. The profile supplies physical UCD occupancy and its source. The UI joins
them only for the same admitted session and scheduled IUC. It shows repetitions
separately from the base grant. [Independent numerical references](graphical-oracles.md#m8--grant-extent-and-viewport).

The lead inspected three native 1600×900 Linux PNGs under
`docs/development/local/ui-review/`. In `ofcfg-m8-grant-50khz.png` and
`ofcfg-m8-repeat-50khz.png`, the mixed Basic example reported 12,692 coded
bits per frame and 25,384 per base grant at both one and two repetitions.
The second project came from the installed native API with only the Basic
repetition setting changed. The light-theme `ofcfg-m8-one-cell-25khz.png`
shows one complementary bit at bin 256, frame symbol 3, grant symbol 9,
and prefix sample 38,592. The native snapshot also reported useful sample
38,784. Its full frame and base grant remained 2,558 and 5,116 coded bits.
The frame selector now displays zero on first open in both palettes. The
legend, selected cell and capacity labels fit the viewport. Additional
timing and origin details are available by scrolling.

All 15 native Qt grid-model cases passed. The grid, workspace and upstream
startup QML suites reported 34, 9 and 15 passing records with zero skips.
Coverage includes request bounds, wrong-session suppression, all native cell
roles, UCD overlay colors, index-only input and frame-zero display.

## Integrated acceptance

[OFCFG-M9](../../checklist.md#task-ofcfg-m9) covers the approved ordinary
DOCSIS 3.1 scheduled-data configuration. The [commit record](execution-history.md)
links each implementation and its tests to the [requirement matrix](validation.md#requirement-to-evidence-matrix).
The independent numerical controls and source editions are retained in the
[compliance record](compliance.md) and [M2 fixtures](vectors/expectations.json).

| Gate on Ubuntu 22.04 x86-64 | Execution evidence |
| --- | --- |
| Rust workspace, compatibility and CLI | `scripts/test-local.sh all` exited 0 in 17 min 53 s. The main group passed 959 tests. The four separately scheduled example tests passed, as did all 140 analysis-only tests, doctests and all 14 Rust API example invocations. Workspace formatting and all-target Clippy passed. The analysis-only compiler reported a dead-code warning in the existing downstream timing module. |
| Installed public API | The production CPython 3.10 Linux wheel passed 234 tests with zero skips. All 43 commands in the native gate returned 0, including Rust-derived references, 24 downstream profile selections and all five upstream saved scenarios. The recorded native gate took 1,705 s. The release install smoke and all eight wheel-tool cases passed. |
| Independent scientific checks | The 3.1 MULPI Table 31 fixture encodes six slots as `62 01 81 00 A2 02`. The 25/50 kHz mixed-IUC inputs recovered 46,728/21,840 source bits respectively with zero errors. RF edges, FFT guard limits, splits across holes, pilot family, complementary cells, grants, LDPC capacity and terminal recovery were compared to the independent expectations. |
| Public operations and documentation tools | The inventory reconciled 658 Rust operation rows and 622 installed native operation rows. All 99 documentation/validation tooling tests passed. The focused [example checks](compatibility.md#basic-example-delivery-and-regression-checks) covered 51 CLI inputs and the five upstream projects through native Qt Open, Save As, reopen and run. |

The scientific source tree from the workspace run on `eeced6c8` and the final
application has the same Git tree ID for `crates/`,
`d1cb9f76e22276e7ab56c44ee4c9eb18f2bc1047`. The compiled Python binding
sources were also unchanged. The wheel included the packaging correction in
`03bf60b7`. Its SHA-256 is
`1325fe2d0303e9adc46e02ccff6e87430df75cc76fa080a7e61912ffafe1aa88`.
The native runner's JSON result has SHA-256
`213b49287c32fb5a08421bba6576ec55344cfc8872655134399d8ac030424b8f`.
The runner wrote its successful result and terminal summary before its enclosing
shell ended with status 143. Each command result and all 234 case outcomes
were checked against that record.

The optimized Qt executable embeds the M8 application and QML, SHA-256
`58f5043531a709f56fd4ff1e033363415bf8cc39b428b0e626527792a3efa4eb`.
The final five Linux renders used this executable without a source-QML override.
In `docs/development/local/ui-review/`, the lead inspected
`ofcfg-m9-basic-50khz.png`, `ofcfg-m9-ucd-25khz.png`,
`ofcfg-m9-profile-25khz.png`, `ofcfg-m9-grant-25khz.png` and
`ofcfg-m9-repeated-50khz.png` at 1600×900, 100% scale. The overview
distinguishes centers from edges. The frequency view identifies the 62 MHz
exclusion, and the canonical profile shows the zero-loaded group at bins
320–351. The grant map retains the selected complementary cell and shows
frame 0 on initial open. Legends, controls and selections remained legible
in both palettes. Detailed grid metadata continues below the scroll area.

The Ubuntu amd64 package builder used that optimized executable and staged
the project-local Qt runtime. The DEB is 66,025,668 bytes with SHA-256
`13510e751d46a3ecc91a68ea7524344c1fb0ac302f5d87527f30a59c775cd0cd`.
Both package checksums passed. The extracted application opened all 21 saved
projects, resolved 69 local guide links and passed the executable/library and
notice checks. The packaged Basic example showed 12,692 coded bits per frame
and 25,384 per grant in the inspected 1600×900 PNG
`docs/development/local/ui-review/ofcfg-m9-packaged-map-50khz.png`. Build,
extracted smoke and MAP review took 73, 21 and 6 seconds respectively.
The package was exercised from an isolated extraction. System installation,
updater elevation, hosted CI and Windows desktop execution were outside this
local verification. The DOCSIS evidence covers the simulator's ordinary 3.1
scheduled-data scope. Field interoperability and 4.0 MAC-specific operation
remain unverified.

The first full native Qt run passed 656 cases and exposed two test
environment failures. The downstream worker's first profile delivery used the
control-only timeout while a genuine simulation was still running. The
[regression fix](../../../../apps/qt/src/downstream/simulation/closed_loop/worker/tests.rs)
uses the admitted simulation runtime plus the existing delivery allowance for
that first report. Its real completion, cancellation and dispatch-slot release
assertions remain intact. The focused case passed in 10.98 seconds. The Unix
socket test originally exceeded the OS socket address length under the nested
evidence directory. It passed with a shorter repository-local temporary root.
The [opt-in project-consumer case](../../../../apps/qt/src/bridge/workbench_file/project_consumer_tests.rs)
also passed separately with the retained files produced by the actual GUI
probe and a fresh native reference directory. All 492 Qt/QML records passed
in 129 seconds with zero skips.

The corrected full native Qt run passed all 658 default cases under the same
three-thread load in 354.94 seconds. With the separately run artifact-dependent
case this covers all 659 native Qt cases. Qt formatting, all-target Clippy,
both executable builds and the final dependency check passed. The dependency
check found zero direct scientific dependencies or legacy exceptions.
The worker correction changes test code only. The packaged application and
scientific results above are from the same production sources.
