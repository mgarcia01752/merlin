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

[IUC-PERF-COMPARE](../../checklist.md#task-iuc-perf-compare). Deferred. A passive selection of past runs would require immutable independently identified reports, an aggregate retention limit, consistent physical plane, carrier and grant scope, and explicit sample populations. The current session presents one selected IUC per simulation. No additional simulation is launched from the receiver instrument.
