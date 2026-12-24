# Upstream CMTS configuration wizard

[Architecture](../../../architecture.md#upstream-cmts-wizard) · [Requirements](../../../requirements.md#req-us-cmts-wizard) · [Delivery](../../checklist.md#us-cmts-wizard)

The baseline is v0.8.0, c1bd66fa. The existing simplified OFDMA feature owns the [wire contract](../simplified-ofdma/m2-contract.md), [field mapping](../simplified-ofdma/m2-field-ledger.md), [scientific constraints](../simplified-ofdma/compliance.md) and [historical validation](../simplified-ofdma/validation.md). The [downstream wizard](../downstream-cmts-wizard/design.md) supplies navigation and validation interaction conventions.

| Page | Existing owner and contract | Guided workflow gap and acceptance |
|---|---|---|
| Existing inputs | BasicOfdmaConfiguration::from_json, original_bytes and original_sha256, upstream project admission and measured source import | Start a detached candidate from a valid recipe or exact current source. Retain canonical and measured fields through Advanced when Basic cannot express them. Cancel must leave prior bytes intact. |
| Channel plan | configuration/builder/geometry.rs, channel fields in ofdma-v1.schema.json | Edit exact integer-Hz center intervals [lower, upper), exclusions and unused bands. Preserve the last valid projection when editing fails. Check both FFT sizes and reject partial slots. |
| Symbol timing | Canonical ConfigurationDocument and effective settings, upstream waveform numerology | Edit through the canonical owner where Basic lacks a field. Compare Rust timing summaries at 25 and 50 kHz. Preserve original Basic bytes and effective settings together. |
| IUC burst profiles | builder/profiles.rs, inspect_profile and OfdmaProfileView.qml | Edit advertised profiles and whole-slot overrides. Basic v1 requires exactly one IUC 13. Inspecting an unscheduled profile must preserve assignment and selected IUC. |
| CM assignment and grants | simulation.assigned_iucs and selected_iuc, native grant planner and Simulation Setup | Edit the single-CM synthetic schedule. Compare whole-schedule resource and LDPC counts to native preparation. Meaningful compared bits become available during execution. |
| Resource allocation | OfdmaFrequencyView, OfdmaProfileView, OfdmaPilotView and OfdmaGrantSchedule | Bind bounded queries to the checked draft. Current workspace queries use accepted session and generation identities. Prevent stale responses from replacing a newer projection. |
| Review and Apply | Native upstream session preparation, project/upstream/basic.rs and Qt preparation/project.rs | Admit the whole candidate before atomic replacement. Reject obsolete drafts and incompatible retained inputs. Verify independent-process reopen and original measurement identity. |

## Public contract and acceptance order

Use the existing immutable Basic input, ConfigurationDocument, native Simulation preview and structured BasicOfdmaError (pointer, field, interval and IUC). Page numbers and navigation state belong in Qt. Rust and the installed Python package must expose equivalent source construction, inspection, diagnostics and final preparation. Review the actual public operations before adding any further types.

1. Review this owner map and ARC.
2. Exercise detached Rust construction, page diagnostics and final admission, including edits over canonical sources.
3. Verify both spacings and equivalent errors and serialization through the installed Python wheel.
4. Verify seven native pages, dependency invalidation, keyboard access, both themes and 150% scaling on real examples.
5. Verify atomic Apply, Cancel, stale generation rejection, retained captures and cross-process reopen through the public project API.
6. Run bounded real CM transmission and CMTS reception for both spacings, recording source comparisons, BER, FEC and iterations. Exercise existing CLI, DS and US projects, and inspect native screenshots.

Export Basic, canonical and Workbench JSON through their existing serialization owners. Capture byte retention does not establish a binary UCD encoder. Binary UCD export requires independent golden vectors and decoder agreement. Synthetic grants have no claimed MAP wire representation.

## Planning evidence

[US-CMTS-A](../../checklist.md#task-us-cmts-a) maps the existing upstream configuration owners to the seven guided pages.

Executed: `python3 tools/validation/integration_traceability.py` — exit 0 — verified the canonical integration chains. Scientific and desktop acceptance remain pending.

## Detached preparation evidence

[US-CMTS-B](../../checklist.md#task-us-cmts-b) uses the same immutable Basic source and native session construction for passive preparation and Apply. Inspections preserve the accepted source and execution policy. Invalid recipes return BasicOfdmaError before they reach either operation.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test basic_geometry --test basic_configuration --test grant_plan` — exit 0 — all 15 tests passed, including independent pilot and minislot controls, candidate versus applied preview and source identity at both spacings.

Executed: `scripts/cargo-local.sh clippy --locked -p docsis-ofdma --all-targets -- -D warnings` — exit 0 — downstream clients can use the existing facade export. Workspace formatting passed.

## Installed native parity

[US-CMTS-C](../../checklist.md#task-us-cmts-c) exposes detached preparation through the [native extension](../../../../bindings/python/src/upstream/simulation.rs). The [paired API guide](../../../user/python/upstream.md) describes preview and Apply.

Executed: `python -I -m unittest discover -s bindings/python/tests -p test_upstream_basic.py` — exit 0 — seven installed-wheel tests verified exact source retention, canonical controls, IUC inspection, grant capacity, error coordinates and rejected replacements. Mixed 25 and 50 kHz sources recovered 46,728 and 21,840 independently compared bits with zero errors.
Executed: `python tools/python/check_binding.py` — exit 0 — eight installed ABI wheel smoke tests and three public examples passed on Linux x86-64, CPython 3.12.
Executed: `python tools/python/build_api_reference.py --python-only` — exit 0 — 219 public imports documented, including the installed upstream Simulation.prepare_basic member.

## Native wizard pages

[US-CMTS-D](../../checklist.md#task-us-cmts-d)

Open the guided editor from the upstream configuration workspace. Source selection prepares a detached Basic candidate. Later edits invalidate advancement until Check accepts the edited source. Channel, IUC, scheduled grants and pilots share the existing instrument components. Inspecting another IUC preserves the transmitting IUC. Graphs and execution capacity come from public Rust queries.

Executed: `scripts/qt-desktop.sh check` — exit 0 — 727 Qt Rust tests and 630 QML cases passed. Two existing artifact-driven Qt tests were ignored. The Qt API boundary, formatting and Clippy passed. The navigation test activated Next with the keyboard, rejected an invalid frame count, retained the prior plot, corrected the draft and exercised all seven pages, Back, Apply and Cancel.

Executed: `python3 apps/qt/tests/upstream_wizard_review.py` — exit 0 — inspected the dark 50 kHz pilot and review pages, and the light 25 kHz compact window at 150% scale. The allocation, exact minislot detail, scheduled profile and footer fit. Local screenshots are under `docs/development/local/upstream-cmts-wizard/`.

## Workbench restoration

[US-CMTS-E](../../checklist.md#task-us-cmts-e)

The model compares the exact checked recipe and upstream project revision before installing a replacement. Canonical and measured inputs with independent settings stay available in Advanced. Existing project admission validates retained measurement compatibility. A running session rejects wizard configuration requests.

Executed: `python3 apps/qt/tests/upstream_wizard_review.py` — exit 0 — verified both numerologies. The native Linux app selected IUC 13 from two advertised profiles, saved schema 4 through the native picker, verified the Basic source SHA-256, opened the file in a fresh process and started a closed loop. The 25 kHz case compared 18,096 bits and the 50 kHz case 8,240 bits. Both completed with zero errors and full reference recovery.

Executed: `scripts/qt-desktop.sh check` — exit 0 — covered rejected edits, guarded replacement, Cancel, downstream isolation, canonical sources and measured plans. See the [user instructions](../../../user/upstream/configuration.md#upstream-cmts-wizard).

Executed: `python -I examples/api/python/run_third_party_upstream.py saved` — exit 0 — an independent installed Python consumer opened both wizard-generated projects, planned two LDPC words per input and reproduced the native 18,096 and 8,240 compared-bit totals with zero errors.

## Waveform and decoder observations

[US-CMTS-F](../../checklist.md#task-us-cmts-f)

The mixed 25 and 50 kHz examples were executed through the installed native wheel. Both profiles used the configured grant and the simulated CM transmitter, channel and CMTS receiver. Counts in this table are actual complete-run results. All codewords converged on the initial LDPC hard decision, so the observed iteration total is zero.

| Spacing | Scheduled IUC | Independently compared bits | Errors | Completed codewords | BER |
|---|---:|---:|---:|---:|---:|
| 25 kHz | 5 | 46,728 | 0 | 4 | 0 |
| 25 kHz | 13 | 18,096 | 0 | 2 | 0 |
| 50 kHz | 5 | 21,840 | 0 | 5 | 0 |
| 50 kHz | 13 | 8,240 | 0 | 2 | 0 |

Executed: installed Python `Simulation.prepare_basic`, `run` and `fec_summary` — exit 0 — checked independent source recovery and agreement with the previewed source count in all four runs. The [fresh-process Workbench tests](#workbench-restoration) exercised both native desktop configurations.
Executed: `scripts/test-local.sh all` — exit 0 — 1,073 workspace tests passed, four excluded by the repository test profile. Four example tests, workspace doctests, public API example executions and 143 analysis-only tests passed. The analysis-only downstream build emitted the existing scattered_visits dead-code warning.

Executed: `python -I -m unittest discover -s bindings/python/tests -p 'test_upstream*.py'` — exit 0 — 91 installed native tests passed with the independent Rust reference files from the local native acceptance inventory. The initial run without those files reported ten missing-reference errors and nine skips. The rerun supplied all reference files and skipped no cases.

Executed: packaging contract tests — exit 0 — 27 cases passed. This Linux development acceptance includes installed-wheel and native Qt execution. Native Windows execution and hosted publication were outside this local run.

Two additional installed-wheel runs used IUC 13 as the only advertised and assigned burst profile. The CMTS completed both planned LDPC words at each spacing, comparing 18,096 bits at 25 kHz and 8,240 bits at 50 kHz.

## Regional channel and review enhancements

Baseline 6ed26e41, primary master checkout. The seven-page dialog and detached worker exist. At that baseline Step 1 selected example spacing, Step 4 accepted arbitrary pattern text and Step 7 displayed a field table. The frequency, configured-pilot and grant inspectors already consume native plans.

PHY 3.1 I20 §§7.2.4–7.2.5 and the [compliance matrix](../simplified-ofdma/compliance.md) govern physical edges, guards and whole minislots. Each ordinary slot spans 400 kHz. A continuous fully loaded default therefore tops out at 94.8 MHz. An interior exclusion can affect eligible resources without reducing encompassed bandwidth. FDD PHY 4.0 I07 §7.3.2 distinguishes 5–85 MHz from 108 MHz up to the selected 300/396/492/684 MHz upper edge. These modes and FDX remain unavailable in the ordinary-coax template. No user-selectable interleaver is introduced.

The performance numerator is planned meaningful source bits. Its denominator is the execution planner’s physical duration including applicable transmission boundaries. Keep capacity, codewords and post-run recovery separate. Use the existing configured pilot inspection for unscheduled IUCs. Retain the accepted projection after rejection. Validate both spacings, existing source hashes, closed-loop recovery, display scaling and installed Python parity separately from historical gates.

[USW-ENH-A](../../checklist.md#task-usw-enh-a) owner and dependency reconciliation.

Executed: `python3 tools/validation/integration_traceability.py` — exit 0 — verified requirement and architecture links.

### Regional geometry validation

[USW-ENH-B](../../checklist.md#task-usw-enh-b) uses the Basic geometry and waveform bandwidth owners. At 25 and 50 kHz, contiguous LS/MS/HS widths are respectively 36.8/79.6/94.8 MHz. Regional defaults avoid half-bin edge escape and preserve the FFT guards. Source recipes without a region retain legacy admission.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --locked --lib region_defaults` — exit 0 — verified all six placements, exact admitted source bytes and explicit UHS rejection.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test basic_geometry --test basic_configuration --test grant_plan` — exit 0 — verified legacy sources, RF holes, independent capacity and native admission.

Executed: `apps/qt/tests/upstream_wizard_review.py` — exit 0 — verified High-Split wizard creation, invalid timing rejection, Save and fresh-process Open at both spacings on an isolated 1600×900 X11 display. IUC 13 recovered 77,880 meaningful bits at 25 kHz and 37,248 at 50 kHz with zero bit errors. The 25 kHz run used 150% scaling. Native reports and PNGs are under `docs/development/local/upstream-cmts-wizard/region-private-{25,50}/`.

### Pilot and grant validation

[USW-ENH-C](../../checklist.md#task-usw-enh-c)

The profile picker filters the native numerology inventory by other nonzero assignments in the channel. Zero loading requires pattern 0. The configured preview retains original resource coordinates and the last successful Check. Grant counts, frames, codewords and payload capacity are taken from the scheduled plan.

Executed: `qmltestrunner -input apps/qt/tests/tst_upstream_wizard.qml` — exit 0 — verified cross-profile pilot choices, zero loading, scheduled IUC isolation and navigation.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --test basic_configuration --locked partial_grants_invalid_families_and_holes_remain_distinct` — exit 0 — verified native family and physical-hole rejection at both spacings.

### Graphical review and rate validation

[USW-ENH-D](../../checklist.md#task-usw-enh-d)

The final checked page uses the scheduled IUC and an exact minislot. The primary view distinguishes coded rate, meaningful payload throughput, TX duration and receiver-only drain. The timeline bounds the displayed grant and frame IDs. Advanced details preserves exact geometry, measurement identity and receiver settings.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --locked --test basic_configuration planned_rate_uses_meaningful_bits_and_exact_emitted_samples` — exit 0 — verified one and three mixed grants, explicit guard, zero interval and distinct inter-grant drain. Independent controls at 25/50 kHz yielded 46,728/21,840 source bits over 51,520/26,944 TX samples, or 92.8755/83.0024 Mbit/s.

Executed: `python3 apps/qt/tests/upstream_wizard_review.py` — exit 0 — verified two-grant native review, details and reopen. The 50 kHz dashboard is under `docs/development/local/upstream-cmts-wizard/accepted-50/create/wizard.png`. Both spaced inputs were also verified through the installed Linux wheel.

### Installed and graphical acceptance

[USW-ENH-E](../../checklist.md#task-usw-enh-e)

Executed: `python3 apps/qt/tests/upstream_wizard_review.py` — exit 0 — created both regional projects, edited a mixed advertised profile, used two RF holes and two scheduled IUC 13 grants, saved original and generated hashes, reopened in another process and ran the actual receiver. The review probe asserts that both visible assigned and scheduled IUC editors match the validated source.

Executed: `python -I examples/api/python/run_third_party_upstream.py saved` — exit 0 — an independent installed-wheel client consumed each native saved project and verified the following totals.

| Spacing (kHz) | Grants | Frames | Emitted duration (ns) | Completed LDPC words | Compared source bits | Errors |
|---:|---:|---:|---:|---:|---:|---:|
| 25 | 2 | 4 | 1,006,250 | 10 | 143,376 | 0 |
| 50 | 2 | 4 | 526,250 | 8 | 68,480 | 0 |

Executed: `python -I -m unittest discover -s bindings/python/tests -p test_upstream_basic.py` — exit 0 — nine installed-wheel tests included original source retention, both native reference runs, pilot families and three rate measurements.

Native screenshots reside under `docs/development/local/upstream-cmts-wizard/verified-50/create/` (1600×900 and 1280×720, dark, 100%) and `verified-25/create/` (960×640 logical, light, 150%). Each directory includes the operating region, valid wide and limited channel placement, rejected draft, configured pilot preview, mixed override, grant summary, allocation, dashboard and Advanced details. Each sibling `reopen/native.log` contains actual recovery. At minimum size the review stacks and scrolls while the footer remains fixed.

The local Linux gates cover installed Python, Rust workspace, Clippy, Qt, QML and ARC. The prior native Windows relocated file-picker failure retains its separate disposition.

### User guide and FEC acknowledgments

[USW-ENH-F](../../checklist.md#task-usw-enh-f)

The [wizard guide](../../../user/upstream/configuration.md#upstream-cmts-wizard), [Rust execution contract](../../../user/upstream/session.md), [Python guide](../../../user/python/upstream.md) and [root README](../../../../README.md) identify supported regions, exact rate semantics, persistence and FEC ownership. NOTICE and FEC manifests corroborate the LDPC dependency and BCH provenance.

Executed: `python3 tools/validation/integration_traceability.py` — exit 0 — verified the enhancement requirements and bidirectional checklist links.
Executed: `python3 tools/validation/feature_documentation.py` — exit 0 — verified linked feature evidence and preserved historical acceptance.

Executed: centralized SW-QA via the local save helper — exit 0 — 16 checks, including Clippy, 1,075 workspace tests (four excluded by the repository profile), four example tests, 143 analysis-only tests, 727 Qt Rust tests (two ignored) and 631 QML tests. Python lint, mypy, formatting, API boundaries, implementation evidence and documentation gates passed. The strengthened Save/Open assertion initially exceeded the lint complexity limit and passed after splitting the diagnostic by field group.

Executed: the optimized Linux wheel was built with the repository packaging helper on Ubuntu 24.04 amd64. Its notices and SHA-256 were validated. In a fresh Ubuntu 24.04 container the wheel passed 291 installed Python cases, every shipped Python example and the public export inventory using the separate native Rust reference processes. The earlier development-profile wheel reached the downstream control's terminal state before a pause in the broader suite. One intermediate check paired the Ubuntu 24.04 wheel with a reference from Ubuntu 22.04 and exposed a floating-point difference in downstream carrier error power. The complete Ubuntu 24.04 run regenerated its own Rust references and exercised the original assertions. An optimized installed-suite attempt also observed completion before an asynchronous upstream cancellation was issued. The fresh installed run repeated the entire suite against the same Ubuntu 24.04 references. Local logs and case identities are in `local/usw-u24-installed-verification/results.json`.

The [native rate owner](../../../../crates/ofdma/src/simulation/request.rs), [installed Python contract](../../../../bindings/python/python/merlin/upstream.pyi) and [Qt dashboard](../../../../apps/qt/qml/upstream/WizardReviewDashboard.qml) share the admitted plan. For source bits *B*, emitted samples *N* and sample rate *f*, estimated PHY payload rate is *Bf/N*. Gross rate uses all scheduled coded positions in the numerator. Whole-schedule rate adds intervening receiver drain to the sample interval. None of these estimates uses the measured post-decoder error count.

## Frame length help

[US-CMTS-D](../../checklist.md#task-us-cmts-d) implements the [wizard requirement](../../../requirements.md#req-us-cmts-wizard). The waveform owner supplies PHY I20 Table 51 bounds for the checked channel. The wizard displays the definition on hover and opens a read-only grid from the question-mark button.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test basic_geometry` — exit 0 — four tests passed. The frame-length test checks both spacings at the 48 and 72 MHz transitions, interior exclusions, both endpoints, and rejection outside the allowed range.

Executed: `qmltestrunner -input apps/qt/tests/tst_upstream_wizard.qml` — exit 0 — four cases passed, including hover, opening the help grid by click and keyboard, Escape, unchanged draft and continued navigation. The shared tooltip suite passed all seven cases.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked checked_source_is_exact_and_cancel_preserves_both_directions` — exit 0 — verified the 24 MHz, 25 kHz example projects 6–18 symbols per frame from its real Rust configuration. The Qt fixture render was inspected at `docs/development/local/ui-review/upstream-symbols-per-frame-help.png`.

## Minislot override and grant help

[US-CMTS-D](../../checklist.md#task-us-cmts-d) implements [REQ-US-CMTS-WIZARD](../../../requirements.md#req-us-cmts-wizard). [WizardBands](../../../../apps/qt/qml/upstream/WizardBands.qml) describes the [Basic profile builder](../../../../crates/ofdma/src/configuration/builder/profiles.rs) rules before and after an override is added.

Executed: `qmltestrunner -input apps/qt/tests/tst_upstream_wizard.qml` — exit 0 — six cases passed. The tests open minislot help before adding a row and from the keyboard with a populated row, and exercise grant labels, value hover and keyboard focus without changing the draft. The shared tooltip suite passed seven cases.

## Channel and IUC review grids

[Official checklist](../../checklist.md#task-usw-enh-d).

Executed: `python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/debug/merlin-qt docs/development/local/ui-review/us-cmts-review-grid-50 50` — exit 0 — the native High-Split review displayed the 94.8 MHz channel and separate IUC 5 and 13 rows. Save and fresh-process Open completed two grants and verified 68,480 bits with zero errors. The full-size and 1280-wide review images are in the run's create directory.

Executed: `qmltestrunner -input apps/qt/tests/tst_upstream_wizard.qml` — exit 0 — seven tests passed, including binding checked payload and coded rates, source and capacity bit counts, LDPC codewords, duration and a conditional inter-grant gap rate to separate grid cells.

Executed: `python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/ui-review/us-dashboard-grid-50 50` — exit 0 — inspected the dark dashboard. The six throughput cells show 130.13 and 148.31 Mbit/s, 68,480 planned and available bits, eight codewords and 526.250 µs. Reopening and running verified all 68,480 bits.

Executed: `python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/ui-review/us-dashboard-grid-25 25` — exit 0 — inspected the light dashboard and verified all 143,376 bits after reopening. The lower timeline and chart scroll inside the dashboard while the navigation footer stays visible.

## FM exclusion

[US-FM-01](../../checklist.md#task-us-fm-01) · [REQ-US-FM-01](../../../requirements.md#req-us-fm-01) · [Architecture](../../../architecture.md#fm-exclusion-in-the-upstream-channel-plan)

Level 2, working tree based on `ec4d3711`. The [US allocation](https://www.law.cornell.edu/cfr/text/47/73.201) supplies the two RF edges. The guard and outward rounding are MERLIN planning choices. The ordinary PHY I20 §7.4.16 minislot families and [Basic geometry limits](../simplified-ofdma/compliance.md) remain unchanged. No FDX or UHS extension.

| Path and symbol | Current contract and evidence | Requirement gap | Decision / destination |
|---|---|---|---|
| `crates/ofdma/src/configuration/builder/geometry.rs` Geometry, `configuration/waveform.rs` slot_starts | Basic raster, fixed guards, bounded interval masks and complete slot checks | Need overlap at physical half-bin edges before slot validation | ADAPT geometry and add `builder/fm.rs`, export through builder and configuration modules. REUSE waveform validation and facade. Test in `crates/ofdma/tests/basic_geometry.rs`. |
| `bindings/python/src/upstream/basic.rs` PyBasic | default_channel projects native center bounds | Same planned optional interval | ADAPT with plan_fm_exclusion, edit `python/merlin/upstream.pyi` and `tests/test_upstream_basic.py` under the binding. |
| `apps/qt/src/upstream/workbench/wizard.rs` Model::wizard | bounded detached check then atomic apply | Passive channel preview | ADAPT existing action and bridge. Edit `apps/qt/qml/upstream/UpstreamCmtsWizard.qml`, add `WizardFmExclusion.qml` beside it and register the QML file in `apps/qt/build.rs`. Reuse WizardBands and FrequencyUnitPicker. No new CXX bridge. |
| `apps/qt/tests/tst_upstream_wizard.qml` and `apps/qt/qml/validation/UpstreamWizardReview.qml` | navigation, invalid drafts and native review | Toggle, clipping, guard and exact reopened source | ADAPT with `apps/qt/tests/upstream_wizard_review.py` and both native sizes. Edit `docs/user/upstream/configuration.md` and Python guide. |

The draft owns guard and enabled state only until source switch or close. A generated row joins the manual rows only in the submitted copy. Conflicts, malformed fields, no eligible slots and failed full checks retain the last successful projection. An empty intersection adds nothing. Basic v1 and Workbench schema 4 store the same ordinary explicit intervals as before. No new source keys or inferred intent on reopen.

### FM validation on Linux

Uncommitted candidate based on `ec4d37116ea0bf4c4efa2a5f613857101afe08be`, 2026-12-23. [User workflow](../../../user/upstream/configuration.md#exclude-the-fm-broadcast-band) · [API mapping](../high-level-api/compatibility-matrix.md#guarded-upstream-fm-exclusion) · [US-FM-01](../../checklist.md#task-us-fm-01). The preset protects the physical [US FM band](https://www.law.cornell.edu/cfr/text/47/73.201) with an engineering guard. No change to the waveform, admission thresholds or scientific baselines.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test basic_geometry` — exit 0 — seven passes. The first manual-boundary test attempted assignment beyond a JSON array. Appending the test row fixed the fixture construction. Exact edge contact, one Hz overlap, interior and end clipping, exhausted spectrum, both manual roles and both spacings are covered.

Executed: `local/fm-venv/bin/python -I -m unittest discover -s bindings/python/tests -v -p 'test_upstream*.py'` — exit 0 — 94 installed-wheel passes. An initial unconfigured discovery lacked Rust reference paths. The first reference run also lacked the options file. Generated fresh [upstream references](../../../../tools/testing/native_api.py) and set `MERLIN_OPTIONS_RUST_REFERENCE_JSON` to the file from `scripts/cargo-local.sh test --release -p docsis-ofdma --test api_options --locked` before repeating the suite.

Executed: `local/fm-venv/bin/python -I local/fm-sweep.py` — exit 0 — 2,010 additional local comparisons against direct physical intersection of each original 400 kHz slot. Both grids used 15 guards including exact touches and one-Hz neighbors. Counts were 835 disjoint, 485 clipped at the lower edge, 214 at the upper edge, 416 interior and 60 expected rejections with no complete slots. The durable boundary cases are in [basic_geometry.rs](../../../../crates/ofdma/tests/basic_geometry.rs).

Executed: `local/fm-venv/bin/python tools/python/build_api_reference.py` — exit 0 — Rustdoc and Sphinx generated without warnings, 220 Python imports checked. The [guide example](../../../user/python/upstream.md#plan-an-fm-exclusion) ran against the installed wheel and passed strict mypy.

Executed: `python3 tools/validation/api_operation_matrix.py --exports local/fm-rust.json --native-exports local/fm-native.json` — exit 0 — fresh rustdoc and installed native inventories matched 831 Rust and 720 native operation rows.

Executed: `python3 tools/validation/rust_domain_types.py` — exit 0 — 1,521 declarations with no missing definitions.

Executed: `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — 55 checks passed. The first ARC audit found a missing open-task disposition, recorded in the [review](../../checklist-review.md) before repeating the range check.

Executed: `bash local/fm-qml.sh` — exit 0 — nine focused cases including the empty placeholder, guard units, spacing edits, conflict feedback, manual row isolation and reset. An initial native review exposed an unavailable TextField focus property. Replaced it with keyboard focus reasons and checked both subsequent native logs for warnings.

The [native review driver](../../../../apps/qt/tests/upstream_wizard_review.py) retains its original cases and adds `--fm`. The dark 1600×900 and light 960×640 channel pages showed all values and accessible footer controls. A 100 kHz guard on a new High-Split plan retained 207 slots at each spacing. The next steps verified no FM row at Low-Split, returned to High-Split, added manual excluded and unused rows, and saved a mixed profile with two grants on IUC 13. The driver verified the original and generated digests and exact intervals before a fresh process reopened and ran each project.

| Spacing | Physical exclusion (MHz) | Removed carriers | Reopened bits compared | Bit errors |
|---|---|---:|---:|---:|
| 25 kHz | 87.8125–99.8125 | 480 | 122,848 | 0 |
| 50 kHz | 87.825–99.825 | 240 | 59,280 | 0 |

Executed: `scripts/qt-desktop.sh build` — exit 0 — built the optimized embedded Qt desktop on Linux x64 with Qt 6.8.3. Its [50 kHz screenshot](../../../images/workbench/upstream-fm-exclusion.png) matched the source-QML capture byte for byte.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/upstream-cmts-wizard/fm/optimized-guarded-25 25 --fm` — exit 0 — the guarded 25 kHz project passed save, reopen, IUC performance and both grant comparisons.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/upstream-cmts-wizard/fm/optimized-guarded-50 50 --fm` — exit 0 — the guarded 50 kHz case passed the same checks. Repeating both with the preset disabled returned the earlier 143,376 and 68,480 bit counts, respectively, with zero bit errors. A second pass over all four cases reproduced those results.

Executed: `local/fm-venv/bin/python -I examples/api/python/run_third_party_upstream.py saved docs/development/local/upstream-cmts-wizard/fm/optimized-guarded-50/channel.merlin.json` — exit 0 — the installed client independently opened the Qt project and reproduced the IUC 13 result above. Repeated with `optimized-guarded-25/channel.merlin.json` with the same cross-consumer agreement.

Separate observation. A startup log check found intermittent undefined theme properties in the shared `StageChip.qml` before the first wizard stage on 25 kHz review launches, with and without FM selected. The diagnostic check failed despite successful save, reopen and receiver outcomes. Reproduced before opening the wizard with both the retained December 19 binary (SHA-256 `5f565155b5fc1f2e40b97e6059531ea36e9c6b8702027733069293ac4b6e567b`) and this build. The initial comparison accidentally targeted a test executable which rejected the review flag. The desktop comparison logs are in `docs/development/local/upstream-cmts-wizard/fm/comparison/`. Shared startup theming remains outside this change.

Executed: `scripts/test-local.sh all` — exit 0 — 1,086 workspace tests passed, four skipped by the project, four example cases passed, 14 standalone API examples ran, 143 analysis-only tests passed and doctests completed. No baseline or tolerance edits.

Executed: `scripts/cargo-local.sh clippy --workspace --all-targets --locked -- -D warnings` — exit 0 — workspace Clippy passed.

Executed: `scripts/qt-desktop.sh check` — exit 0 — boundary, formatting and Clippy checks passed, 734 Qt Rust tests passed with two artifact-dependent cases ignored. The initial QML run passed 643 checks before adding the extra placeholder case.

Executed: `python3 tools/validation/feature_documentation.py --arc-base ec4d37116ea0bf4c4efa2a5f613857101afe08be` — exit 0 — the open-task review and functional range passed after recording the pending disposition. Hosted CI, platform packaging, Windows desktop and external hardware acceptance are separate from this local wizard change.

Executed: `PATH="$PWD/local/qa/bin:$PATH" local/qa/bin/python tools/validation/sw_qa.py focused --lint-checker` — exit 0 — 16 checks passed. The original combined run inherited system Python 3.10 for PyO3 Clippy. The same binding command passed with `PYO3_PYTHON="$PWD/local/qa/bin/python"` and the complete lint group passed with the normal development PATH. The project interpreter was Python 3.12.16 with mypy 1.18.2, Pylint 3.3.9, Ruff 0.14.10, maturin 1.16.0 and coverage.py 7.13.1.

Executed: `local/qa/bin/python tools/python/check_binding.py` — exit 0 — nine fresh wheel smoke tests, five strict consumer files and three Python examples passed as part of the focused QA run. Tooling line coverage was 55.6% across 8,405 statements, recorded under `local/qa-coverage/focused-3dddaflg/coverage.json`. This is the tooling measurement only.

Executed: `local/fm-venv/bin/python -B tools/validation/sw_qa.py scientific-fast` — exit 0 — all four installed-wheel scientific controls, replay, sensitivity and shaped replay checks passed. The sensitivity cases detected deliberately perturbed inputs. This gate exercises the pinned subset. It does not regenerate or execute the entire benchmark archive.

Executed: `scripts/qt-desktop.sh check` — exit 0 — final rerun with both FM cases passed 644 QML checks and 734 Rust checks with two ignored. The enclosing `local/qa/bin/python tools/validation/sw_qa.py focused` invocation reported 27 of 28 checks passed. Only binding Clippy selected the system interpreter. Its successful isolated retry and all 16 lint checks above resolve the environment failure. The retry covered the entire lint group. Local acceptance covers the FM feature only.

## Bandwidth lock

[US-OBW-01](../../checklist.md#task-us-obw-01) · [REQ-US-OBW-01](../../../requirements.md#req-us-obw-01) · [Architecture](../../../architecture.md#upstream-bandwidth-lock)

Level 2 Qt change on the uncommitted FM candidate based on `ec4d3711`. The lock applies to the original requested channel span. An edge exclusion can shorten the effective checked bandwidth. Inputs remain half-open carrier centers in integer Hz. Lock state, width anchor and empty editor rows are local draft state. Cancel and failed checks retain the accepted session. No scientific or serialization contract changes.

| Path and symbol | Current contract and evidence | Requirement gap | Decision / destination |
|---|---|---|---|
| `apps/qt/qml/upstream/UpstreamCmtsWizard.qml` Field and bandwidth editor | Forward edit from lower bound, checked width after exclusions | Inverse entry, stable width and clear meaning under FM | ADAPT the draft editors. REUSE FrequencyUnitPicker and the existing Rust Check and FM preview. |
| `apps/qt/qml/upstream/WizardBands.qml` BoundEditor | Empty rows use nulls | Prevent empty submissions while retaining incomplete edits | ADAPT manual row input and share cleaned channel projection across preview and Check. Keep IUC overrides separate. |
| `apps/qt/tests/tst_upstream_wizard.qml`, `apps/qt/qml/validation/UpstreamWizardReview.qml` | Native save and recovery, FM checks | Edit from either bound and test the reported placeholder case | ADAPT both tests. REUSE `apps/qt/tests/upstream_wizard_review.py` at both spacings. Edit `docs/user/upstream/configuration.md`. |

### Local validation of the bandwidth lock

Executed: `QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_QUICK_CONTROLS_STYLE=Fusion "$QT_SDK_DIR/bin/qmltestrunner" -input apps/qt/tests/tst_upstream_wizard.qml` — exit 0 — 11 passed using Qt 6.8.3. Keyboard edits exercised both bounds, switching the fixed bound, changing units, zero and fractional-Hz widths, negative lower centers, grid and split conflicts, unlocking and source reset. With FM enabled, a blank row passed Check. Typing one endpoint or reversing an interval produced a row-specific diagnostic. Correcting the interval retained its exact endpoints.

Early test runs exposed a display unit left in kHz between cases and a Qt layout crash when the fixture replaced the region list on a hidden page. Restoring test units and supplying regions with the opening response matched normal wizard initialization. Three consecutive focused runs passed before the additional invalid-width and interval keyboard assertions. The expanded run also passed.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/debug/merlin-qt "docs/development/local/upstream-cmts-wizard/fm/obw1-$spacing" "$spacing" --fm` — exit 0 — both 50 and 25 kHz with source QML. Review identified a truncated fixed-bound label. The selector now sizes to its widest choice.

Executed: `scripts/qt-desktop.sh build` — exit 0 — optimized desktop with the revised selector. The [guide](../../../user/upstream/configuration.md#lock-bandwidth-and-enter-either-bound) includes the [50 kHz capture](../../../images/workbench/upstream-bandwidth-lock.png) from this build.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt "docs/development/local/upstream-cmts-wizard/fm/obw-final-$spacing" "$spacing" --fm` — exit 0 — 50 and 25 kHz on Linux. With a 100 kHz guard per edge, moving the upper bound up 10.4 MHz moved the lower center by exactly 10.4 MHz and placed FM inside the channel. Rust checked 94.8 MHz. Restoring the lower center restored the upper bound, 82.8 MHz checked bandwidth and 207 eligible minislots, even with an empty unused row. Both optimized captures show the complete fixed-bound label.

Save and fresh-process Open verified source and generated digests, manual bands and a single automatic interval. At each grid the debug and optimized digests matched. Two reopened IUC 13 grants yielded 59,280 tested bits at 50 kHz and 122,848 at 25 kHz with zero errors and zero unverified source bits. The previously recorded shared StageChip theme diagnostic recurred at 25 kHz before the first marker in each process. No additional diagnostics followed the first marker. Shared startup theming is outside this channel editor task.

Scope is local Linux Qt acceptance. The editor reuses the existing FM planner and Basic admission contract. There were no further PHY, Python or serialization changes for this task, so the non-Qt suites were not repeated. Hosted and release gates remain separate.

### Closest settings in the Check dialog

The reported 80–175 MHz request leaves a partial minislot. ADAPT the Qt adapter’s `region_catalog` in `apps/qt/src/upstream/workbench/wizard.rs` to project minislot width using the existing Numerology methods. REUSE the wizard’s diagnostic dialog and Rust Check. Round the lower carrier center up and the exclusive upper bound down within the entered interval and physical split, then fit the greatest available number of whole minislots. Prefer the fixed bound. Offer the result explicitly without editing on dismissal. Preserve manual allocations and never apply a project from this dialog. Cover both anchors, non-grid values, split edges, insufficient room and the reported example in the existing Qt and native review tests.

Executed: `scripts/qt-desktop.sh check` — exit 0 — prior bandwidth lock revision, 734 Rust tests passed, two ignored and 646 QML tests passed on retry after a terminated compile (exit 143). The dialog addition requires a separate rerun.

Executed: `QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_QUICK_CONTROLS_STYLE=Fusion "$QT_SDK_DIR/bin/qmltestrunner" -input apps/qt/tests/tst_upstream_wizard.qml` — exit 0 — 12 passed with the closest settings button. Early simulated clicks raced the changed button geometry. The test now waits for rendering before each click. Cancel retained the original 80–175 MHz draft. Confirmation checked 80–174.8 MHz. Holding the upper bound produced 80.2–175 MHz. Tests cover the high split edges, both grids, insufficient room and manual interval preservation.

Executed: `scripts/qt-desktop.sh build` — exit 0 — optimized desktop with the closest settings dialog and the per-spacing minislot width from the Qt adapter.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt "docs/development/local/upstream-cmts-wizard/fm/closest-$spacing" "$spacing" --fm` — exit 0 — both 25 and 50 kHz. Before enabling FM, the [pop-up](../../../images/workbench/upstream-closest-settings.png) offered 80–174.8 MHz for 80–175 MHz. The button updated the draft, and native Check admitted the 94.8 MHz channel at both spacings. The review then exercised the lock with FM, internal holes and a blank unused row. The reopened receiver verified 122,848 and 59,280 bits respectively.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt "docs/development/local/upstream-cmts-wizard/fm/closest-standard-$spacing" "$spacing"` — exit 0 — 25 and 50 kHz without FM. The reopened receiver verified 143,376 and 68,480 bits respectively. All four runs completed two grants each with zero bit errors and zero unverified source bits. Saved Basic, generated and document digests matched the respective earlier runs (`obw-final` with FM, `optimized-standard` without). The existing StageChip startup issue recurred before the first marker at 25 kHz. No diagnostic followed the first marker in any run.

Executed: `scripts/qt-desktop.sh check` — exit 0 — the final Qt API boundary, formatting and Clippy checks passed. Rust passed 734 tests with two ignored (fixture-dependent native parity and example export). QML passed 647 tests with no failures or skips, including keyboard entry, blank intervals and the closest settings dialog.

Executed: `python3 tools/validation/integration_traceability.py && python3 tools/validation/feature_documentation.py --arc-base ec4d37116ea0bf4c4efa2a5f613857101afe08be && python3 -m unittest discover -s tools/validation -p 'test_*traceability.py' && git diff --check` — exit 0 — the pre-acceptance mapping and range checks passed with no documentation errors, 55 passing traceability tests and clean whitespace. Local acceptance covers US-OBW-01 only.

## Upstream symbol timing and echo protection

[Architecture](../../../architecture.md#upstream-symbol-timing-and-echo-protection) · [REQ-US-SYMBOL-TIMING-01](../../../requirements.md#req-us-symbol-timing-01) · [US-SYMBOL-TIMING-01](../../checklist.md#task-us-symbol-timing-01)

The downstream [two-window view](../symbol-timing-popup/design.md) is the presentation reference for step 3. The [pinned PHY I20 text](../../../../skills/docsis-phy-3-1-i20/references/sections/07-4-upstream-transmit-and-receive.md), CM-SP-PHYv3.1-I20-230419 §7.4.10 through §7.4.10.2, pp. 66–70, Tables 9 and 10, specifies upstream CM prefix extension and tapering and the CMTS configuration constraints. This work covers ordinary scheduled upstream data with roll-off shorter than the prefix. Initial ranging is outside the wizard. Source review used the local text extraction.

At 102.4 Msamples/s, let N be the useful FFT length, C the prefix and R the roll-off in samples. Each window has N + C + R weights. Adjacent starts differ by N + C. The first R samples of the second prefix coincide with the first symbol's tail. The remaining C − R samples are the flat guard. Its duration in seconds times light speed and the selected cable velocity factor gives the ideal extra path. Half that path is the one-way distance for a single round trip. This is an engineering estimate with uniform cable and zero reserved margin, independent of grant guards and frame length. No receiver performance is inferred.

| Path and symbol | Current contract and evidence | Requirement gap | Decision / destination |
|---|---|---|---|
| `crates/ofdma/src/configuration/waveform.rs` Waveform, `crates/ofdma/src/signal_processing/transmit_window.rs` transmit_window, `crates/ofdma/src/transmitter/assembly.rs` BurstAssembler | Accepted upstream geometry and exact half-sample weights | Qt requires facade access | REUSE these owners. Re-export the existing weight function via `crates/ofdma/src/api/mod.rs` and the existing propagation constants via `crates/merlin/src/lib.rs`. No new simulation operation or serialized input. |
| `apps/qt/src/downstream/instruments/spectrum/symbol_timing.rs` project, plot | Bounded points include taper endpoints, stable axes and guard labels | Direction-specific clock and padding | SHARE the rendering projection in `apps/qt/src/shared/presentation/symbol_timing.rs`, register in `mod.rs`, move generic drawing constants out of `apps/qt/src/downstream/common/constants.rs`. Keep separate padding per PHY. |
| `apps/qt/qml/downstream/instruments/spectrum/SymbolTimingCharts.qml` and `SymbolTimingPlot.qml` | Downstream wizard, panel and dialog share a canvas | Need identical semantics for two PHYs | SHARE in `apps/qt/qml/shared/instruments/`. Update imports in `CmtsWizard.qml`, `SymbolTimingPanel.qml`, `SymbolTimingDialog.qml` and resources in `apps/qt/build.rs`. |
| `apps/qt/src/upstream/workbench/wizard.rs` and `apps/qt/qml/upstream/UpstreamCmtsWizard.qml` | Detached Basic candidate, checked clock and frame limits | No preview during edits | ADAPT with a read-only timing request and new `wizard/timing.rs` adapter and `WizardSymbolTiming.qml` panel. Keep timing and cable preview local, clear on exit and use presentation admission. Preserve step navigation and existing frame help. |

### Upstream timing validation

[US-SYMBOL-TIMING-01](../../checklist.md#task-us-symbol-timing-01) · Pre-planning base `ec4d37116ea0bf4c4efa2a5f613857101afe08be`.

Compare both upstream spacings and all supported C/R pairs against the CM window and independent time checks. Exercise the existing `crates/ofdma/tests/transmit_window.rs` and downstream chart regressions. For C = 192, R = 64 expect 1.875 µs prefix, 0.625 µs overlap, 1.25 µs guard and 21.875 or 41.875 µs between starts. VF 0.82 gives about 1,008 ft extra path and 504 ft reflector separation. Check unknown VF, rectangular windows, invalid edits, cancellation, changed timing and source reset in `apps/qt/tests/tst_upstream_wizard.qml`. Extend `apps/qt/qml/validation/UpstreamWizardReview.qml` and run `apps/qt/tests/upstream_wizard_review.py` for dark and compact light layouts. Review `docs/user/upstream/configuration.md` with the captured diagram before acceptance.

The [shared renderer](../../../../apps/qt/qml/shared/instruments/SymbolTimingCharts.qml) and [plot](../../../../apps/qt/qml/shared/instruments/SymbolTimingPlot.qml) consume the same [sample projection](../../../../apps/qt/src/shared/presentation/symbol_timing.rs) in both directions. The upstream [adapter](../../../../apps/qt/src/upstream/workbench/wizard/timing.rs) validates the draft with the current checked channel bandwidth. It projects samples directly from the existing CM function. The [timing page](../../../../apps/qt/qml/upstream/WizardSymbolTiming.qml) keeps one admitted preview, falls back to the checked timing on a rejected edit and resets the example velocity factor on source change. The downstream configuration, sample rate and latency calculation remain independent.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma -p merlin --locked` — exit 0 — 242 tests passed, one host-performance benchmark ignored. The independent numbered window and burst assembly case also passed in isolation.

Executed: `scripts/cargo-local.sh fmt --all -- --check` — exit 0 — workspace formatting passed.

Executed: `scripts/cargo-local.sh clippy -p docsis-ofdma -p merlin --all-targets --locked -- -D warnings` — exit 0 — upstream and facade checks passed.

Executed: `scripts/cargo-local.sh doc -p docsis-ofdma -p merlin --no-deps --locked` — exit 0 — generated both Rustdoc references.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --features high-level-api --test waveform_timing --test api_transmitter_preview` — exit 0 — three downstream timing and five preview checks passed. The initial default-feature run selected only the three timing cases. Enabling the high-level API included the preview tests.

Executed: `QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_QUICK_CONTROLS_STYLE=Fusion "$QT_SDK_DIR/bin/qmltestrunner" -input apps/qt/tests/tst_upstream_wizard.qml` — exit 0 — 13 tests passed in the initial Qt review, including draft and checked source changes, velocity removal and invalid roll-off recovery.

Executed: `scripts/qt-desktop.sh build` — exit 0 — rebuilt the optimized Linux executable. An early optimized screenshot showed adjacent summary values touching. Equal-width cells and a lower chart minimum height keep the two axes and footer visible in the compact window. A subsequent intermediate build and the first Qt check were interrupted by SIGTERM (143). The final build and native tests below used the revised QML.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt "docs/development/local/upstream-cmts-wizard/timing/accepted-$spacing" "$spacing" --fm` — exit 0 — both 50 and 25 kHz. Reviewed dark 1600×900 and light 960×640 views, including zero roll-off. The [guide](../../../user/upstream/configuration.md#symbol-timing-and-echo-protection) includes the [50 kHz capture](../../../images/workbench/upstream-symbol-timing.png). The review checks fit, actual FFT sample count, empty velocity, draft rectangular windows, invalid roll-off recovery, existing frame rejection and original timing restoration. Fresh processes reopened both saved projects. Basic, generated and document SHA-256 values exactly matched the previous closest-settings runs at each spacing. Both IUC 13 runs completed two grants with zero bit errors and no unverified source bits (59,280 bits at 50 kHz and 122,848 at 25 kHz). Neither final run logged a startup or wizard diagnostic.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/cmts_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/upstream-cmts-wizard/timing/accepted-ds` — exit 0 — downstream timing and interleaver edit checks, native profile export, project save and open passed using the shared charts.

Executed: `python3 -m unittest discover -s tools/validation -p 'test_qt_api_boundary.py'` — exit 0 — all 20 boundary tests passed.

Executed: `python3 tools/validation/integration_traceability.py && python3 tools/validation/feature_documentation.py --arc-base ec4d37116ea0bf4c4efa2a5f613857101afe08be && python3 -m unittest discover -s tools/validation -p 'test_*traceability.py' && git diff --check` — exit 0 — no range or link errors, 55 traceability tests passed and whitespace checks were clean.

Executed: `QT_SCALE_FACTOR=1.5 xvfb-run -a -s "-screen 0 2560x1600x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/upstream-cmts-wizard/timing/scaled-25 25` — exit 0 — the 1440×960 light capture shows both plots, four separated time values and the complete footer. Fresh-process reception verified 143,376 bits with zero errors. This separate 150% run logged 13 startup theme diagnostics before each first wizard marker in ContextualStatus, ChannelModelCard and WorkbenchActionButton. After normalizing source roots and line numbers, the messages match the earlier December 10 `region-private-25/reopen/native.log`. Six subsequent startup probes of the same optimized executable were clean. This intermittent shared startup issue remains outside timing acceptance.

Executed: `scripts/qt-desktop.sh check` — exit 0 — the second attempt stopped during QML testing with SIGTERM (143). The complete rerun passed the API boundary check, formatting, Clippy and debug build. The Qt Rust suite passed 736 tests with two ignored. All 648 QML tests passed with no skips.

## Editing upstream configuration tabs

[US-TAB-EDIT-01](../../checklist.md#task-us-tab-edit-01) implements [REQ-US-TAB-EDIT-01](../../../requirements.md#req-us-tab-edit-01) under the [workspace routing contract](../../../architecture.md#editing-upstream-configuration-tabs).

On the original workspace, inspecting IUC 13 and reopening the wizard displayed IUC 5 first. [OfdmaWorkspace](../../../../apps/qt/qml/upstream/OfdmaWorkspace.qml) already owns the inspected IUC and the admitted session. Reuse its tab state and readiness checks. [UpstreamCmtsWizard](../../../../apps/qt/qml/upstream/UpstreamCmtsWizard.qml) owns all draft fields and resolves the requested profile by IUC on open. Preserve [wizard_source](../../../../apps/qt/src/upstream/workbench/wizard.rs), generation checks, the native candidate and the original application path. Preserve the read-only charts, independent Advanced editors, simulation and project formats.

### Tab editing validation

[US-TAB-EDIT-01](../../checklist.md#task-us-tab-edit-01) covers each tab, a second advertised profile, missing or protected inputs, Cancel, Check and Review, and edits after saving and reopening both channel grids.

Executed: `"$QT_SDK_DIR/bin/qmltestrunner" -input apps/qt/tests/upstream/tst_ofdma_workspace.qml` — exit 0 — 27 cases passed with Qt 6.8.3, Fusion, software rendering and the offscreen platform. The tests cover every Basic route, routing to Advanced numeric editors, stale and missing inputs, cancellation, and ordinary wizard entry after a shortcut. The first display synchronization test exhausted the fixture's three presentation owners. The expanded test uses the same 12-view test budget as the other nested editor cases. Application limits are unchanged.

Executed: `scripts/qt-desktop.sh build` — exit 0 — optimized Linux desktop rebuilt after a first interrupted build (SIGTERM). An early compact screenshot showed the selector updating one frame before the profile summary. [OfdmaProfileView](../../../../apps/qt/qml/upstream/OfdmaProfileView.qml) now includes the displayed IUC in its admitted labels. Edit waits for that IUC to match the inspected profile. All nine profile fixture cases passed.

Executed: `xvfb-run -a -s "-screen 0 1920x1080x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt "docs/development/local/upstream-cmts-wizard/tabs/final-$spacing" "$spacing" --fm` — exit 0 — both 25 and 50 kHz. The [native review](../../../../apps/qt/qml/validation/UpstreamWizardReview.qml) saved and reopened the checked project with FM and manual bands, then verified 122,848 and 59,280 bits respectively, with no bit errors. The new steps cancelled a change to IUC 13, inspected IUC 5, changed its default to 256-QAM and extended a 16-QAM override to two minislots. Review projected the scheduled IUC 13. Reopening the editor after Apply showed the edited range and unchanged QPSK on IUC 13. Reviewed the 960×640 light and 1600×900 dark layouts and added the [Burst profiles screenshot](../../../images/workbench/upstream-edit-iuc.png) to the [editing guide](../../../user/upstream/configuration.md#edit-an-existing-upstream-configuration). Both 25 kHz starts logged the existing 13 theme diagnostics before the first wizard marker, as in the earlier timing review. Neither 50 kHz start reported them. No wizard diagnostics occurred.

No Rust, persistence, API, scientific or packaging behavior changed. No Python wheel or backend simulation suite is required for these Qt controls. Native verification here covers Linux only.

Executed: `QT_SCALE_FACTOR=1.5 xvfb-run -a -s "-screen 0 2560x1600x24" python3 apps/qt/tests/upstream_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/upstream-cmts-wizard/tabs/scaled-25 25 --fm` — exit 0 — the compact light view retained the editable range fields and all navigation including Review. Recovery verified 122,848 bits. Existing theme diagnostics also occurred at startup.

Executed: `scripts/qt-desktop.sh check` — exit 0 — API boundary checks, formatting, Clippy and debug build passed. The Linux Qt Rust suite passed 736 cases with two ignored. QML passed 663 with no failures or skips, including the new display synchronization case.
