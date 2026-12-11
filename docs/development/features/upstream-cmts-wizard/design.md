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
