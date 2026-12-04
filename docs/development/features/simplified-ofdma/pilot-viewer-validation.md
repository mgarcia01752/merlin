# Upstream pilot viewer validation

Pre-planning revision `8d96e63c395a4656e8decf9f604aea5f04c9cf57`.

## Spec

[US-PILOT-SPEC](../../checklist.md#task-us-pilot-spec). See the [pinned editions, clauses, independent vectors and orientation qualification](pilot-pattern-evidence.md).

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --locked --test pilot_viewer_vectors --test upstream_pilots` — exit 0 — three initial source-mask tests passed across all fourteen supported data patterns, edge/body cases and symbol bounds.

## Api

[US-PILOT-API](../../checklist.md#task-us-pilot-api).

The public [Rust operation](../../../../crates/ofdma/src/api/session.rs) streams bounded symbols and carrier bins using the [shared resource owner](../../../../crates/ofdma/src/resources/pilot_view.rs). Legacy grid, profile grouping and transmission continue to use their original contracts. The [operation matrix](../high-level-api/compatibility-matrix.md#upstream-pilot-pattern-inspection) links the installed Python binding.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --locked` — exit 0 — 199 upstream tests passed. One existing host-performance benchmark remained ignored.

## Sci

[US-PILOT-SCI](../../checklist.md#task-us-pilot-sci).

The [independent scientific record](pilot-pattern-evidence.md) identifies all 14 masks, 140 edge/body, numerology and frame-length combinations, fixed physical-coordinate oracles, deliberately invalid requests and the limits of the absolute-orientation evidence.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --locked --test pilot_viewer_vectors --test upstream_pilots --test api_resource_grid --test basic_configuration --test effective_profile` — exit 0 — 22 native tests passed across five targets.

## Qt

[US-PILOT-QT](../../checklist.md#task-us-pilot-qt). The upstream workspace worker forwards the viewed IUC, mode and bounded viewport to the public facade. The native canvas shares the existing role palette with the scheduled grid. Seven legend entries include unused carriers and unallocated cells. Aggregate stripes represent counts within the returned interval.

Executed: `local/qt/6.8.3/gcc_64/bin/qmltestrunner -input apps/qt/tests/upstream/tst_pilot_view.qml` — exit 0 — 8 Qt Test cases passed using Qt 6.8.3 offscreen with the software renderer. Checks cover paired plot bounds, aggregate counts, exact metadata, hover, mouse selection, keyboard fit, wheel zoom, retention through a passive refresh and selection of minislot zero from a physical hole.

Executed: `local/qt/6.8.3/gcc_64/bin/qmltestrunner -input apps/qt/tests/upstream/tst_pilot_minislot.qml` — exit 0 — 9 cases passed. Every coordinate was hit-tested in the 36×8 and 18×16 maximum geometries, a short frame and a single-carrier gap at a chart size of 380×190. Pixel tests checked all seven roles and the selected-cell outline in both themes.

## Nav

[US-PILOT-NAV](../../checklist.md#task-us-pilot-nav). The workspace uses its existing viewed IUC and accepted session. Opening the pilot tab, choosing a new IUC and zooming require no Start or Apply. The independent accepted-report assertion also verifies downstream session identity and no upstream run.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked pilot_detail_` — exit 0 — 4 worker tests passed. The complete frame and original carrier positions were retained at both spacings. Checks covered a physical hole, a sparse grant starting at a zero-loaded slot, selector limits and exact grant/frame IDs above the JavaScript safe integer range.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked pilot_` — exit 0 — all five current debug navigation and worker tests passed, including the unscheduled IUC check against the accepted session.

## Vis

[US-PILOT-VIS](../../checklist.md#task-us-pilot-vis).

Executed: `apps/qt/target/release/merlin-qt --workbench examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json --ofcfg-review pilot-50-unscheduled-minimum docs/development/local/ui-review/pilot-pattern/review/pilot-50-unscheduled-minimum.png` — exit 0 — the minimum-size render passed. The four other renders passed using the same native probe and their corresponding scenario arguments. Inputs came from `examples/workbench/upstream/`. The probe checks original physical coordinates and the unchanged session generation before capturing. The fitted views were inspected at native size. Each shows the navigation, both axes, complete frame, seven-role legend, selected-cell readout and Close action inside the dialog.

| Example | Scenario and PNG basename | Verified selection |
| --- | --- | --- |
| `ideal-25khz` | `pilot-25-zero-dark.png` | 4,096 carriers, IUC 5, minislot 4. Carrier 320 at symbol 0 is zero-loaded. |
| `ideal-25khz` | `pilot-25-scheduled-light.png` | IUC 5, grant 1, frame 1. Carrier 256 at symbol 3 is complementary in pattern 8. |
| `basic-mixed-50khz` | `pilot-50-mixed-dark.png` | 2,048 carriers, IUC 5, minislot 10, group 1. Carrier 174 at symbol 2 is a known pilot in pattern 2. |
| `basic-mixed-50khz` | `pilot-50-masks-light.png` | Both exclusion and unused counts appear in the overview. Carrier 370 is unused and has no assigned minislot. |
| `basic-mixed-50khz` | `pilot-50-unscheduled-minimum.png` | IUC 13, pattern 1, no grant. Carriers 74–81 and all six symbols are individually inspectable at 960×640. |

The five final images and their native logs are under `docs/development/local/ui-review/pilot-pattern/review/`. The other four windows were 1600×900. The channel view aggregates carrier bands by role count. The detail view shows one exact square for every reported symbol/carrier pair of a minislot, or a single carrier when inspecting a gap. The numerical qualification on physical row orientation is recorded with the [independent figure checks](pilot-pattern-evidence.md#independent-expectations).

## Accept

[US-PILOT-ACCEPT](../../checklist.md#task-us-pilot-accept).

An installed CPython 3.10 wheel (SHA-256 `21e1f316b50972cc4ced913514cf9ffd1eab340d7cbfe92e105cadcd9b150da9`) passed four new pilot tests, four existing resource-grid tests, six Basic configuration tests and twelve downstream API tests. Native export inventory passed with 634 class operations and two module functions. The new tests compare Python and a separate Rust process at both spacings.

Executed: `scripts/cargo-local.sh test -p docsis-ofdm-fec --locked --test public_paths` — exit 0 — both downstream public-path compatibility tests passed. The library reported two existing dead-code warnings in the default-feature build.

Executed: `local/qt/6.8.3/gcc_64/bin/qmltestrunner -input apps/qt/tests` — exit 0 — all 538 QML cases passed using Qt 6.8.3, Fusion, the offscreen platform and the software renderer. This includes both directions and the shared workbench components.

Executed: `python3 tools/validation/qt_api_boundary.py --final` — exit 0 — the Qt dependency audit found zero direct scientific dependencies and zero frozen legacy files.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --release --locked -- --test-threads=2` — exit 0 — all 674 enabled Qt Rust tests passed, including the downstream retention watchdogs and the idle upstream pilot-navigation case. One existing file-parity test requires separately generated native project-file artifacts and stays ignored in this suite. Qt Clippy with warnings denied and Rust formatting passed. This read-only addition leaves project serialization, CLI execution and packages untouched. Release packaging and hosted validation were outside the local viewer milestone.

Eight downstream watchdogs timed out in the initial unoptimized broad run during a concurrent release build. A serial debug retry passed six. After the builds finished, a one-thread debug rerun of the remaining two passed both with the original deadlines. The local logs are `pilot-pattern/downstream-serial.log` and `pilot-pattern/review-debug-watchdogs.log` under `docs/development/local/ui-review/`.

Executed: `python3 tools/validation/feature_documentation.py --arc-base 8d96e63c395a4656e8decf9f604aea5f04c9cf57` — exit 0 — documentation links, checklist receipts for all seven tasks and the pre-change history passed. The separate `integration_traceability.py` check passed.

User implementation review is required for the native visual design.

## Installed pilot guide navigation

[US-PILOT-ACCEPT](../../checklist.md#task-us-pilot-accept) · [REQ-US-PILOT-VIEW-02](../../../requirements.md#req-us-pilot-view-02). During v0.6.0 preflight the Ubuntu 22.04 candidate DEB exposed a source-only link in the installed workbench guide. The user guide now reaches the bundled diagrams offline and the diagrams link to a pinned copy of the development evidence on GitHub.

Executed: `python3 tools/packaging/desktop_smoke.py --deb <candidate.deb> --output <fresh-directory>` — exit 0 — the rebuilt 0.5.1 pre-tag DEB passed 105 local guide and anchor checks, packaged workbench admission, private ELF dependency resolution and offscreen Qt startup on Ubuntu 22.04.
