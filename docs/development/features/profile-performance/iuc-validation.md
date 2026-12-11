# Upstream IUC Performance validation

Pre-planning revision `7c02c62d90b7beb0fd1401d38bebcd50d465aba6`. The [receiver architecture](../../../architecture.md#upstream-iuc-performance) and [official checklist](../../checklist.md#upstream-iuc-performance) own this feature.

## Contract

[IUC-PERF-CONTRACT](../../checklist.md#task-iuc-perf-contract). The upstream [closed-loop observer](../../../../crates/ofdma/src/simulation/run.rs) already had same-cell ideal and equalized pairs and the [linear energy metric](../../../../crates/ofdma/src/instruments/metrics.rs). The [scheduled pilot view](../../../../crates/ofdma/src/resources/pilot_view.rs) supplies the actual grant geometry. [Independent source verification](../../../../crates/ofdma/src/instruments/recovery.rs) supplies the meaningful-bit denominator. The [Qt adapter](../../../../apps/qt/src/upstream/workbench/instruments/performance.rs) selects a viewport and formats the immutable report. No receiver decision consumes the ideal TX reference.

| Scientific reference | Scope applied here |
| --- | --- |
| CableLabs PHY 3.1 I20 §7.4.16 and §§8.2.2–8.2.3 | Eligible ordinary and data-bearing complementary cells, pilot boost conventions and physical carrier coordinates. The [pilot evidence](../simplified-ofdma/pilot-pattern-evidence.md#sources-and-scope) pins the source and its independently checked pattern geometry. |
| PHY 3.1 I20 §9.4.8 and PHY 4.0 I07 §7.2.8 | Triggered CMTS RxMER is a probe measurement. Scheduled payload MER here is a separate simulation diagnostic. A configured capture can provide a reference with its own identity. [DOCSIS 3.1 PHY](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd#page=196). |
| MULPI 3.1 I25 §6.4.3.4.1 and §6.4.4 | The channel can advertise several profiles. The scheduled grant selects which one is associated with these observations. [Profile and grant source references](../simplified-ofdma/pilot-pattern-evidence.md#sources-and-scope). |

Executed: `python3 tools/validation/feature_documentation.py --arc-base 7c02c62d90b7beb0fd1401d38bebcd50d465aba6` — exit 0 — verified four new requirements and seven tasks against pre-planning history, with the existing scientific sources and evidence routes intact.

## Sci

[IUC-PERF-SCI](../../checklist.md#task-iuc-perf-sci). [Independent Rust vectors](../../../../crates/ofdma/tests/iuc_performance.rs) exercise the following scopes.

| Run or check | Observable outcome |
| --- | --- |
| Mixed 25 and 50 kHz projects | First group starts at 58 MHz in both numerologies, on physical bins 148 and 74 respectively. The second starts at 62.8 MHz. Excluded, unused, unallocated and zero-loaded rows retain their original indices. Known pilots contribute no matched data. |
| AWGN and a delayed second channel tap | For each eligible cell, the test independently associates transmitted and received I/Q, recomputes the linear energy sums and checks the projected carrier MER. The receiver performs its own estimation and decoding. |
| Noiseless, noisy and zero-transfer runs | Completed valid words with unchanged hard decisions are clean. Actual changed hard decisions produce CCW under seeded noise. Zero transfer produces decoder failures and bit errors while preserving unavailable per-carrier MER. Post-FEC BER uses independently compared source bits. |
| Configured reference | Single and averaged inputs have explicit provenance and missing carriers. Hold and interpolation expose the actual target at physical playback symbol zero, labeled with policy, original source IDs and participating linear-power weights. |
| Partial and streamed runs | The [partial-frame test](../../../../crates/ofdma/src/simulation/frame_observation.rs) checks the equalized prefix present at Stop. The [session retention tests](../../../../crates/ofdma/src/api/session/report_retention.rs) check whole-run accumulation beyond retained grant details. Fixed per-FFT and per-iteration allocations are included in admission. |
| Changed IUC and report lifetime | The test changes the selected IUC from 5 to 13 and transmits 13 meaningful bits. Both reports retain their original run ID, loading and source scope. |


Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma -- --test-threads=2` — exit 0 — 210 tests passed. The existing host timing benchmark is opt-in and was ignored. The final run includes the seven new public projection cases, the independent partial-frame receiver test and streamed retention. This full-crate run preceded the final time-varying reference addition. All-target OFDMA Clippy with warnings denied and workspace formatting passed.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test iuc_performance --test measurement_playback --test rxmer_channel` — exit 0 — all 10 affected tests passed after adding the explicit time coordinate to the configured reference. At carrier 128 the shipped changing target is 35 dB from source 1 at symbol zero and 45 dB from source 2 at symbol six. Averaged targets keep both half-weight contributors. All-target OFDMA Clippy passed against the final projection.

## Api

[IUC-PERF-API](../../checklist.md#task-iuc-perf-api). The [public operation matrix](../high-level-api/compatibility-matrix.md#upstream-iuc-performance) names Rust and installed native Python contracts. The Rust [separate-process example](../../../../crates/ofdma/examples/upstream_iuc_performance.rs) runs both shipped ideal configurations. Their full physical-bin views are compared with independent executions in the installed wheel. The [parity test](../../../../bindings/python/tests/test_upstream_iuc_performance.py) checks run IDs, configuration generations and elapsed time against their own process scope and compares the remaining fields including every carrier and decoder outcome directly.

Executed: `MERLIN_UPSTREAM_RUST_IUC_PERFORMANCE_JSON="$PWD/local/iuc-performance-rust.json" local/iuc-performance-python/bin/python -m unittest discover -s bindings/python/tests -p test_upstream_iuc_performance.py -v` — exit 0 — all four installed-wheel tests passed, including selectable hold and interpolated inputs at symbol zero. Both separate processes agreed across 4,096 bins at 25 kHz and 2,048 at 50 kHz including UCD channel 1, decoder counters and independently verified payloads of 4,216 and 1,976 bits.

Executed: `scripts/cargo-local.sh run --locked -p docsis-ofdma --example upstream_iuc_performance > local/iuc-performance-rust.json` — exit 0 — generated both direct Rust comparison reports. The native export audit verified 636 class operations and two module functions. Locally built CPython 3.10 wheel SHA-256 `c5ed0d419032057f425a06f9a2a2f3815f4d62d74fd0a73e5a9ce84635426f0f`. The standard native acceptance runner generates the same reference before test discovery.

## Nav

[IUC-PERF-NAV](../../checklist.md#task-iuc-perf-nav). The [native model test](../../../../apps/qt/src/upstream/workbench/instrument_view/tests.rs) compares the viewport with the actual Rust report, attempts access before and during a run, invalidates a prior successful report after a newer failed attempt and reopens a project. [QML lifecycle checks](../../../../apps/qt/tests/upstream/tst_iuc_performance.qml) additionally exercise original identities, direction switching and releasing an invalidated presentation.

Executed: `python3 tools/validation/qt_api_boundary.py --final` — exit 0 — verified zero direct scientific dependencies and zero frozen legacy files. The Qt request uses the public upstream report.

The focused native lifecycle test `iuc_performance_belongs_to_current_run_and_does_not_survive_project_reopen` also passed. It compares plotted points and whole-run counters to the original Rust object, checks selector identity and preserves the downstream session during upstream project replacement.

## View

[IUC-PERF-VIEW](../../checklist.md#task-iuc-perf-view). The [native review probe](../../../../apps/qt/qml/validation/IucPerformanceReviewProbe.qml) opens the CMTS Receiver from a real saved project and checks its read-only result against the terminal report. The [review input builder](../../../../apps/qt/tests/iuc_performance_review_inputs.py) varies only the input fixture for the destructive, FEC-only, cancelled and alternate-IUC runs. The chart preserves RF holes. The decoder view uses the existing count chart. The screens distinguish measured MER, configured playback and missing observations. See the screenshot register below.

Executed: `local/qt/6.8.3/gcc_64/bin/qmltestrunner -input apps/qt/tests` — exit 0 — 543 QML tests passed, with zero skipped across the upstream and downstream workbenches. The final dynamic-reference addition also passed all six targeted dialog checks including its selectable time-labeled input curve.

## Accept

[IUC-PERF-ACCEPT](../../checklist.md#task-iuc-perf-accept). Local receiver validation uses the admitted synthetic data path. The scientific runs exercise MERLIN’s own transmitter, receiver and decoder. External device interoperability and hosted package publication have separate acceptance gates.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --features high-level-api --test api_full_loop_observations --test api_result_retained_bound` — exit 0 — 27 downstream tests passed, including Profile Performance and retained-result coverage.

Executed: `scripts/cargo-local.sh test --locked -p merlin --test namespaces` — exit 0 — 13 facade compatibility tests passed. Both directions retained their original namespace and types.

Executed: `local/iuc-performance-python/bin/python -m unittest discover -s bindings/python/tests -p test_full_loop_instruments.py -v` — exit 0 — five downstream instrument tests passed, including Profile Performance parity. The run supplied fresh independent Rust outputs through `MERLIN_PROFILE_PERFORMANCE_REFERENCE` and `MERLIN_FULL_LOOP_PARITY`.

Executed: `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — 55 validator tests passed. `integration_traceability.py` also passed.


Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --release --locked -- --test-threads=2` — exit 0 — 675 Qt Rust tests passed in 44.82 seconds. The existing opt-in native project parity fixture was ignored. In an earlier unoptimized run four downstream worker watchdogs expired during concurrent builds. A serial debug retry of the request-retention watchdog also expired. The optimized suite includes those same tests. The timeouts remain recorded and the tests and their deadlines are unchanged.

Executed: `scripts/qt-desktop.sh build` — exit 0 — optimized desktop executable built successfully. The mixed-IUC and interpolated-reference native review probes also passed against the optimized executable. Qt all-target Clippy with warnings denied, binding Clippy, formatting and the final Qt dependency boundary passed.

Executed: `python3 tools/validation/feature_documentation.py --arc-base 7c02c62d90b7beb0fd1401d38bebcd50d465aba6` — exit 0 — verified the new scientific ownership, requirements, tasks and local evidence against the actual pre-planning revision. Full workspace packaging, remote CI and interoperability are outside this local instrument validation. Manual graphical approval is pending.

### Native screenshot register

The eight initial screenshots and the additional optimized captures came from the built Qt 6.8.3 application with embedded QML, Fusion controls, the software renderer and the offscreen platform. The originals and the corresponding machine-checked terminal summaries are in the local checkout at `docs/development/local/ui-review/iuc-performance/final/`. Each native render was inspected. The 960 × 640 windows fit the plotting area, loading strip, recovery text and Close control. Manual design approval is pending.

| Native PNG | Verified state |
| --- | --- |
| `entry-disabled-dark.png` | Before Start, IUC Performance is disabled in CMTS Receiver. |
| `entry-enabled-light.png` | A completed 25 kHz run enables the same action, with 4,216 compared bits. |
| `mixed-dark.png` | Transmitted IUC 5 at 50 kHz, 16/64/256-QAM in separate bands, a physical exclusion and unused carriers. Five clean words and zero errors in 21,840 compared bits. |
| `alternate-iuc-light.png` | The same channel schedules IUC 13 and shows QPSK, two clean words and 864 compared bits. |
| `reference-light.png` | At carrier 256, measured equalized MER is 38.98 dB and the configured single-source reference is 40.00 dB. |
| `dynamic-optimized.png` | Optimized build with interpolation selected. On carrier 128, the actual observation is 40.69 dB. The configured reference is labeled symbol zero, 35.00 dB, from source 1 with weight one. |
| `failure-decoder-light.png` | All three LDPC attempts reached iteration limit two. UFEC is three and 950 of 1,976 compared bits differ. |
| `fec-only-minimum.png` | At 960 × 640, three clean codewords and 1,976 compared bits are visible with an explicit disabled-equalized-tap message. |
| `partial-minimum-light.png` | At 960 × 640, Stop produced one completed grant of two started, three clean words, 1,976 compared bits and 1,976 unverified bits. The exact stopped prefix can vary with the timing of Stop. |

The optimized mixed example also rendered as `mixed-optimized.png` with the same five clean codewords and 21,840 compared bits. For a fresh native capture use the [probe](../../../../apps/qt/qml/validation/IucPerformanceReviewProbe.qml) with `merlin-qt --workbench INPUT --iuc-performance-review CASE NEW.png`. Use the filename stem for the eight initial captures. The optimized mixed and changing-reference captures use the case names `mixed-dark` and `dynamic-reference-light`, respectively. `entry-disabled-dark`, `entry-enabled-light`, `mixed-dark` and `reference-light` use the shipped ideal, mixed and synthetic-RxMER workbenches. For the other cases the [input builder](../../../../apps/qt/tests/iuc_performance_review_inputs.py) writes new saved configurations into an empty review directory. The probe requires a fresh output path.

## Compare

[IUC-PERF-COMPARE](../../checklist.md#task-iuc-perf-compare). Historical decision during single-run acceptance: deferred. A passive selection of past runs would require immutable independently identified reports, an aggregate retention limit, consistent physical plane, carrier and grant scope, and explicit sample populations. The current session presents one selected IUC per simulation. No additional simulation is launched from the receiver instrument.


### Historical comparison implementation

Revision 2026-12-03, from `0636f4d2`. [IUC-PERF-COMPARE](../../checklist.md#task-iuc-perf-compare) activates the previously deferred [history requirement](../../../requirements.md#req-iuc-perf-04).

| Owner | Reuse and acceptance scope |
| --- | --- |
| [Scientific collection](../../../../crates/ofdma/src/instruments/iuc_performance/history.rs) | Reuses the whole-FFT IUC projection, original terminal identity and execution ledger. The charge covers the collection, its reserved slots, original-bin vector capacity, iteration histogram and configured-reference source/contributor capacities. Allocator bookkeeping and transient projection scratch are outside the retained-byte budget. |
| [Compatibility](../../../../crates/ofdma/src/instruments/iuc_performance/history/compatibility.rs) | Every selected pair must agree on original RF/grid, waveform, exclusions, allocation, pilots, grant geometry, reference method, configured RxMER playback, channel, CM Pre-Eq and receiver. Different modulation loading is the experimental variable. Differing observation populations, partial coverage or provenance envelopes qualify results. Baseband-only runs have no absolute RF overlay. Digests identify frozen scientific settings, original configuration bytes and measured source envelopes. |
| [Qt lifecycle](../../../../apps/qt/src/upstream/workbench/history.rs) | Worker projects a terminal report before publication. The host checks the session/run identity, moves an admitted projection into the project collection and budgets queued and collection ownership separately. Switching tabs preserves it. Successful upstream project replacement clears it. The existing single-run view remains independent. |
| [Native Python](../../../../bindings/python/src/upstream/iuc_history.rs) | Runs the Rust collection and compatibility query. Caller-owned Python dictionaries are independent copies. |
| [Rust tests](../../../../crates/ofdma/tests/iuc_history.rs), [native experiment](../../../../apps/qt/tests/iuc_selection_review.py) | Check boundaries, real independent results, two full-width five-IUC selections, per-carrier measurements, partial coverage, incompatible RxMER and GUI rendering. |

Executed: `scripts/cargo-local.sh test --release --locked -p docsis-ofdma -- --test-threads=2` — exit 0 — 216 tests passed, one opt-in case ignored. The history tests check byte-exact scientific projection equivalence, zero BER, high UFEC, actual partial cancellation, absence of receiver measurements, mixed grids, changed settings and transactional count/byte rejection.

Executed: `python -m unittest discover -s bindings/python/tests -p 'test_upstream_iuc*.py'` — exit 0 — six installed CPython 3.10 wheel tests passed, including inspection of retained baseband-only science without an RF overlay, with a fresh reference from the Rust `upstream_iuc_performance` example. Existing and historical projections matched the original carrier values, including unavailable states.

Executed: `qmltestrunner -input apps/qt/tests` — exit 0 — all 589 Qt 6.8.3 QML checks passed on the Ubuntu software renderer. The full native experiment below is separate from these QML tests.

[REQ-IUC-PERF-05](../../../requirements.md#req-iuc-perf-05) uses the [same line renderer](../../../../apps/qt/qml/upstream/IucPerformancePlot.qml) in Current run and Compare IUCs. The [QML path regression](../../../../apps/qt/tests/upstream/tst_iuc_performance.qml) checks adjacent carrier centers, missing samples, an isolated final bin, zero dB and nonfinite values. Its drawing context accepts only line path operations. Exact zero error remains in the separate +∞ band.

Executed: `merlin-qt --workbench examples/workbench/upstream/synthetic-rxmer-25khz/workbench.merlin.json --iuc-performance-review reference-light NEW.png` — exit 0. The [native single-run capture](../../../images/workbench/upstream-iuc-mer-lines-light.png) shows the measured line stopping across the zero-loaded interval while the configured 40.00 dB reference continues. Carrier 256 measured 38.98 dB.

For each master the native Workbench executed IUCs 9–13 independently. Each row requested and compared exactly 8,388,608 meaningful bits. The regression checked the stored receiver MER and separately identified configured reference at every in-allocation RF center against the original single-run viewport. The MER column is the arithmetic mean of finite native per-carrier dB values, not a channel-wide power ratio.

| Spacing (kHz) | IUC | QAM | Grants | Frames | Symbols | Observed ms | TotalCW | CleanCW | CCW | UFEC | Mean LDPC iterations | Bit errors | BER | Mean RX MER (dB) |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 25 | 9 | 2048 | 39 | 39 | 234 | 9.823125 | 585 | 0 | 0 | 585 | 50.000 | 186637 | 0.022248864 | 32.375 |
| 25 | 10 | 1024 | 43 | 43 | 258 | 10.830625 | 645 | 0 | 0 | 645 | 50.000 | 58777 | 0.0070067644 | 32.375 |
| 25 | 11 | 512 | 48 | 48 | 288 | 12.090000 | 624 | 3 | 0 | 621 | 49.760 | 6702 | 0.00079894066 | 32.374 |
| 25 | 12 | 256 | 54 | 54 | 324 | 13.601250 | 594 | 385 | 0 | 209 | 17.593 | 295 | 3.516674e-05 | 32.374 |
| 25 | 13 | 16 | 109 | 109 | 654 | 27.454375 | 763 | 763 | 0 | 0 | 0.000 | 0 | 0 | 32.374 |
| 50 | 9 | 2048 | 81 | 81 | 486 | 10.681875 | 648 | 0 | 0 | 648 | 50.000 | 185777 | 0.022146344 | 32.347 |
| 50 | 10 | 1024 | 89 | 89 | 534 | 11.736875 | 712 | 0 | 0 | 712 | 50.000 | 56962 | 0.0067903996 | 32.354 |
| 50 | 11 | 512 | 99 | 99 | 594 | 13.055625 | 594 | 99 | 0 | 495 | 41.667 | 5614 | 0.00066924095 | 32.355 |
| 50 | 12 | 256 | 112 | 112 | 672 | 14.770000 | 672 | 458 | 0 | 214 | 15.923 | 210 | 2.5033951e-05 | 32.355 |
| 50 | 13 | 16 | 229 | 229 | 1374 | 30.199375 | 916 | 916 | 0 | 0 | 0.000 | 0 | 0 | 32.356 |

Executed: `scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml -- --test-threads=2` — exit 0 — 705 Qt Rust tests passed and two opt-in cases were ignored. This included direction isolation, project restoration, unchanged saved bytes, dropping stale callback history, removing/clearing an archive and preserving the active receiver on history rejection. An earlier full run timed out waiting for the live pause/resume test and an isolated retry also timed out. After the VM restarted the same test passed individually, on ten consecutive repeat executions and in the full suite. The wait helper now reports the caller on timeout. The failure did not recur, so its precise transition remains unconfirmed.

Executed: `scripts/cargo-local.sh clippy --release --locked --manifest-path apps/qt/Cargo.toml --all-targets -- -D warnings` — exit 0 — Qt production and test targets passed. The matching warnings-denied checks for the upstream science crate and native Python manifest also passed. Workspace/Qt formatting, changed Python-binding Rust formatting and the final Qt API boundary passed.

Executed: `scripts/cargo-local.sh test --release --locked -p merlin --test namespaces` — exit 0 — 13 facade tests passed. Both PHY namespaces and existing downstream imports remained usable. The final Qt boundary audit reported zero direct scientific dependencies. The integration traceability suite passed all 55 tests.

Executed: installed-wheel `test_namespaces.py` (4 passed), `test_api.py` (12 passed) and `test_project.py` (6 passed). The initial project invocation lacked its required independent Rust reference. After `scripts/cargo-local.sh run --release --locked -p pnm-input --example run_project` generated that reference, all six passed with `MERLIN_UPSTREAM_RUST_PROJECT_JSON` set. The saved downstream and upstream experiments matched their Rust reports.

The first five-run native sessions produced both qualified comparisons. The renderer probe attempted to set a read-only checkbox alias and stopped before saving overlay PNGs. Offline comparison of their emitted historical rows against the ten original native single-run viewports passed for every allocated carrier. The checkbox was corrected. A VM restart interrupted the subsequent capture attempt during its first IUC. Neither interrupted attempt counts as graphical acceptance.

Executed: `xvfb-run -a -s '-noreset -screen 0 1600x900x24' python3 apps/qt/tests/iuc_selection_review.py 25 docs/development/local/ui-review/iuc-history/lines-25khz --history` — exit 0. The corresponding 50 kHz command used spacing `50` and directory `lines-50khz` and also exited 0. The two independent native sessions ran for 501 and 478 seconds respectively using executable SHA-256 `0cd4f5e5969aa45febd6fba65bbcd3b1a9642cdc2b0db9c8fe21120942cb7b8b`. Each output directory contains the original scientific projections, five verified history rows, 11 native PNGs and the machine-checked `results.json` receipt.

Both five-IUC selections were **qualified**. The original measurement envelopes and observed sample or grant counts differ. Each comparison used the original bins at its own spacing. Save As and Open restored IUC 13 in a fresh session and cleared the prior five results. The reopened run reproduced the original outcome. A second IUC 13 run after an explicit RxMER Designer edit gave **incompatible** at both spacings. Both summaries remained visible and the overlay was withheld. The review probe waits for Start to re-enable after the edit and viewer closure.

Visual review covered the [50 kHz dark overlay](../../../images/workbench/upstream-iuc-comparison-dark.png), both light 960×640 comparisons, both incompatible selections, the stressed 2048-QAM run and clean 16-QAM run. The compact view fits all five rows with readable independent column headings. The overlapping receiver traces can be isolated using their row selectors. The corresponding native files are `selector-comparison-dark.png`, `selector-comparison-light-compact.png`, `selector-comparison-incompatible.png`, `selector-iuc-9-performance.png` and `selector-iuc-13-performance.png` in each numerology’s output directory.

Scope: this instrument reads existing terminal measurements and extends the upstream receiver API. Full upstream and Qt crate suites, QML, native receivers on Ubuntu, facade compatibility, installed Python and ARC are the acceptance gates for this task. CLI execution, scientific algorithms, project schemas, packaging and installed desktop lifecycle did not change. A hosted or release gate was outside this local delivery.

**USER IMPLEMENTATION REVIEW REQUIRED**

### Scheduled IUC loading line

[Official checklist](../../checklist.md#task-iuc-perf-view).

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_iuc_performance.qml` — exit 0 — 10 passed. The step-path regression checks mixed loading, zero loading, and gaps at excluded, unused and unallocated carriers. Inspected native Qt captures from the 50 kHz mixed workbench at 960 × 640 and the 25 kHz configured reference in the light theme. The right axis shows bits/cell and the left axis shows dB. [Current single-run capture](../../../images/workbench/upstream-iuc-mer-lines-light.png).

The [shared Shannon minimum revision](../rxmer-designer/validation.md#shannon-minimum-overlay) supersedes the bits-per-cell axis recorded above.
