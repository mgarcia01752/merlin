# Full-width upstream workbench validation

Pre-planning revision `6a71a7df93f9eadac217eb26ec4c7c41be6732fd`. The [architecture](../../../architecture.md#full-width-upstream-workbench-experiment) owns the experiment and [official checklist](../../checklist.md#full-width-upstream-workbench-experiment) owns acceptance.

## Case 01

[WB-US-TEST-01](../../checklist.md#task-wb-us-test-01). Independently verify the 96 MHz nominal envelope, legal encompassed span, complete minislots, advertised loading and pilots at both spacings.

The high-split return path is 5–204 MHz. The nominal envelope is 85–181 MHz, width 96 MHz. It contains 240 geometric 400 kHz positions. PHY I20 §7.2.5.3–4 and §7.3.2 limit encompassed active bandwidth to 95 MHz. Both Basic requests use the half-open **carrier-center** interval [85.600, 180.400) MHz and an FFT bin-zero center of 81.800 MHz. The builder admits 237 complete minislots spanning 94.800 MHz. Physical edges are half a spacing beyond the first and last centers. The preset retains the nominal boundaries separately. See the [pinned PHY I20](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd), [MULPI I25 and configuration evidence](../simplified-ofdma/compliance.md) and [pilot tables and unboosted pattern interpretation](../simplified-ofdma/pilot-pattern-evidence.md).

| Spacing | FFT | Nominal positions | Selected physical indices | Center range (MHz) | Occupied edges (MHz) | Pilot |
| --- | ---: | ---: | --- | --- | --- | ---: |
| 25 kHz | 4096 | 3840 | 152–3943 | 85.600–180.375 | 85.5875–180.3875 | 8 |
| 50 kHz | 2048 | 1920 | 76–1971 | 85.600–180.350 | 85.575–180.375 | 1 |

IUCs 9, 10, 11, 12 and 13 each cover all of those minislots with 11, 10, 9, 8 and 4 bits per ordinary data cell, respectively. Each project schedules a single modem on its selected IUC.

Executed: `scripts/cargo-local.sh test --release --locked -p pnm-input --example full_width_iuc_inputs` — exit 0 — 3 tests passed, including public admission of both physical grids and all ten selected profiles. The exact [label-reduction demapper](../../../../crates/ofdma/src/signal_processing/demapping.rs) checks one distance per constellation point, both bit minima per pair and one parent minimum per non-root pair under the existing per-grant ceiling. [Independent all-order LLR checks](../../../../crates/ofdma/tests/qam_mapping.rs) preserve sign, bit order and clipping. The deliberately oversized grant still rejects.

## Case 02

[WB-US-TEST-02](../../checklist.md#task-wb-us-test-02). Check deterministic 32 dB mean, 0.5 dB population residual SD, −4 dB active-band tilt, quarter-dB deviations, physical grid, provenance and hashes.

The population SD is fitted after removing the mean and linear trend against physical carrier centers. The requested trend-line endpoints are 34 and 30 dB. PNM applies nearest-quarter-dB quantization to individual observations. The complete generator inputs, historical synthetic timestamp, generator seeds, full frequency grid, original binary and decoded statistics are retained per spacing. [CCAP-OSSI I18 binary field ownership and sources](../upstream-synthetic-rxmer/design.md).

| Spacing / seed | Stage | Mean dB | Residual SD dB | Tilt dB | Min–max dB |
| --- | --- | ---: | ---: | ---: | --- |
| 25 kHz / 25181 | Generated | 32.000000 | 0.500000 | -4.000000 | 28.833890–35.412803 |
| 25 kHz / 25181 | Decoded | 32.001516 | 0.504953 | -3.996890 | 28.750000–35.500000 |
| 50 kHz / 50181 | Generated | 32.000000 | 0.500000 | -4.000000 | 28.893135–35.066049 |
| 50 kHz / 50181 | Decoded | 31.998418 | 0.503102 | -4.005964 | 29.000000–35.000000 |

| Capture / verification | PNM SHA-256 |
| --- | --- |
| [25 kHz binary](../../../../examples/measurements/upstream/rxmer/full-width-iuc-performance/25khz/synthetic-cmts-rxmer.bin) · [verification](../../../../examples/measurements/upstream/rxmer/full-width-iuc-performance/25khz/verification.json) | `bed2e5408479b8a26b5d10376e5797c7f0b128fcc96b32a635f3fdb18e171d5b` |
| [50 kHz binary](../../../../examples/measurements/upstream/rxmer/full-width-iuc-performance/50khz/synthetic-cmts-rxmer.bin) · [verification](../../../../examples/measurements/upstream/rxmer/full-width-iuc-performance/50khz/verification.json) | `a30b66a4d6fa812c07e3b661f68dfc64e50290016adedb8b9a9ee5b76fff68a4` |

Regeneration, decoded quarter-dB values, original-byte hashes and independently restored saved inputs are checked by the [scientific fixture tests](../../../../crates/pnm-input/examples/full_width_iuc_inputs.rs). Maximum / RMS quantization errors are 0.124867 / 0.072247 dB for 25 kHz and 0.124960 / 0.072311 dB for 50 kHz. Only active carrier centers have samples. [Measurement inputs and reproduction commands](../../../../examples/measurements/upstream/rxmer/full-width-iuc-performance/README.md).

Executed: `scripts/cargo-local.sh test --release --locked -p pnm-input --example full_width_iuc_inputs` — exit 0 — 3 tests passed for the two deterministic references and ten restored sessions.

## Case 03

[WB-US-TEST-03](../../checklist.md#task-wb-us-test-03). Each file independently opens with all five advertised IUCs, its selected IUC, embedded measurement and 8,388,608-bit request ready for Start.

The [ten saved projects](../../../../examples/workbench/upstream/full-width-iuc-performance/README.md) use the native desktop Save encoder. On independent restore, the [project tests](../../../../bindings/python/tests/test_full_width_workbenches.py) inspect payload, assignment, pilot, modulation, geometry and complete embedded inputs.

Executed: `python3 tools/validation/full_width_iuc_evidence.py docs/development/local/full-width-iuc-performance/runs docs/development/features/profile-performance/full-width-results.json` — exit 0 — verified the ten independent GUI receipts, original native File/Open operations and fresh Save As/reopens. Each selected upstream with its independent settings, exact-bit payload, active measured input and enabled Start. No intervening Validate, Apply or reconfiguration was needed.

To reproduce a desktop run on Linux, use a fresh output directory and invoke the [native chooser and receiver probe](../../../../apps/qt/tests/full_width_review.py). The scenario name selects validation expectations and the visual theme. The loaded file supplies the scientific inputs.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
xvfb-run -a -s '-noreset -screen 0 1800x1100x24' \
  python3 apps/qt/tests/full_width_review.py \
  examples/workbench/upstream/full-width-iuc-performance/50khz/iuc-13.merlin.json \
  full-width-50k-13 docs/development/local/full-width-iuc-performance/new-50k-13
```

## Case 04

[WB-US-TEST-04](../../checklist.md#task-wb-us-test-04). Record every real terminal outcome and actual meaningful-bit coverage. Preserve impairments, loading, pilot and decoder settings across profiles.

A terminal Completed state means the receiver finished processing its scheduled waveform. Decode success is reported separately. The exact request is 1,048,576 bytes per row. Each run begins with its own PRBS15 seed 1, transmitter, receiver and independent source comparator. The preset, six symbols per frame, one synthetic frame per grant, single measured impairment and 50-iteration ceiling persist across all profiles. Both CM Pre-Eq and physical propagation have unity response; normalized noise power comes from the single admitted capture.

Executed: `python3 tools/validation/full_width_iuc_evidence.py docs/development/local/full-width-iuc-performance/runs docs/development/features/profile-performance/full-width-results.json` — exit 0 — ten native executions passed input and counter reconciliation. See the [durable machine-readable receipts](full-width-results.json) and [independent reconciler](../../../../tools/validation/full_width_iuc_evidence.py). The collector verifies File/Open, Save As, reopen, run identity, exact recovered-source counts, per-carrier MER, reference values, native histogram and input hashes.

All ten native runs generated, transmitted, recovered and independently compared 8,388,608 meaningful bits each. Every run finished its schedule with zero untransmitted and zero unverified bits. “Recovered” counts available hard output bits, including erroneous bits. The table shows actual grant/frame and OFDMA-symbol counts. The duration is the native observed sample interval.

| Case | Grants / frames | Symbols | Physical duration (ms) | CW total / clean / CCW / UFEC | Mean LDPC iterations | Bit errors | BER | Actual carrier MER min / mean / max (dB) |
| --- | ---: | ---: | ---: | --- | ---: | ---: | ---: | --- |
| 25K-09 | 39 / 39 | 234 | 9.823125 | 585 / 0 / 0 / 585 | 50.000 | 186,637 | 0.02224886 | 25.413 / 32.375 / 42.770 |
| 25K-10 | 43 / 43 | 258 | 10.830625 | 645 / 0 / 0 / 645 | 50.000 | 58,777 | 0.007006764 | 25.450 / 32.375 / 42.932 |
| 25K-11 | 48 / 48 | 288 | 12.090000 | 624 / 3 / 0 / 621 | 49.760 | 6,702 | 0.0007989407 | 25.234 / 32.374 / 43.057 |
| 25K-12 | 54 / 54 | 324 | 13.601250 | 594 / 385 / 0 / 209 | 17.593 | 295 | 3.516674e-05 | 25.243 / 32.374 / 43.092 |
| 25K-13 | 109 / 109 | 654 | 27.454375 | 763 / 763 / 0 / 0 | 0.000 | 0 | 0 | 25.255 / 32.374 / 42.814 |
| 50K-09 | 81 / 81 | 486 | 10.681875 | 648 / 0 / 0 / 648 | 50.000 | 185,777 | 0.02214634 | 25.765 / 32.347 / 43.590 |
| 50K-10 | 89 / 89 | 534 | 11.736875 | 712 / 0 / 0 / 712 | 50.000 | 56,962 | 0.0067904 | 25.424 / 32.354 / 43.098 |
| 50K-11 | 99 / 99 | 594 | 13.055625 | 594 / 99 / 0 / 495 | 41.667 | 5,614 | 0.000669241 | 25.699 / 32.355 / 43.187 |
| 50K-12 | 112 / 112 | 672 | 14.770000 | 672 / 458 / 0 / 214 | 15.923 | 210 | 2.503395e-05 | 25.596 / 32.355 / 43.429 |
| 50K-13 | 229 / 229 | 1374 | 30.199375 | 916 / 916 / 0 / 0 | 0.000 | 0 | 0 | 25.700 / 32.356 / 43.308 |

## Case 05

[WB-US-TEST-05](../../checklist.md#task-wb-us-test-05). Match the actual selected IUC, RF grid, observed MER, FEC partition, iterations and independently compared bits for every native run.

The receiver diagnostic accumulates reference-aided post-equalization signal and error energy on scheduled data and complementary cells at their physical carrier indices. The displayed mean in this experiment is the unweighted arithmetic mean of the finite per-carrier dB observations. CCW, UFEC, LDPC iterations and independently compared bit errors are whole-run counts. A UFEC word may still yield hard bits for independent comparison; compared bits and error-free recovery are separate facts. [Scientific reference planes and FEC definitions](iuc-validation.md).

Executed: `python3 tools/validation/full_width_iuc_evidence.py docs/development/local/full-width-iuc-performance/runs docs/development/features/profile-performance/full-width-results.json` — exit 0 — passed the independent frequency, per-carrier MER summary, selected input, FEC-partition and BER checks for all ten receiver windows. There were 3,792 finite carrier values at 25 kHz and 1,896 at 50 kHz in every run. The reported end-to-end decoder outcomes cover all grants. The [receipts](full-width-results.json) include the complete LDPC histogram, configured reference statistics, observed duration and exact in-run bit accounting for each project.

## Case 06

[WB-US-TEST-06](../../checklist.md#task-wb-us-test-06). Use real File/Open, Save As/reopen, Start/Stop, configuration and result views. Inspect captures in light/dark themes and at minimum viewport.

The local screenshot register is under `docs/development/local/full-width-iuc-performance/`. Each [per-case receipt](full-width-results.json) identifies its real native PNG, viewport and executable hash. The light 960×640 screenshot for `runs/25k-09/iuc-performance.png` shows the terminal Completed state and all 585 UFEC together. The duration unit wraps at minimum width; counters, controls, full frequency axis and receiver plot remain visible. The remaining full-size captures use 1600×900. Dark and light captures include `runs/25k-13/iuc-performance.png` and `runs/50k-12/iuc-performance.png`. Additional native views are `views/ucd.png`, `views/profile-light.png`, `views/map-schedule-final.png`, `views/pilot-full-width-configured.png` and `views/pilot-full-width-scheduled-light.png`. The two pilot spot checks locate real known pilots at 85.600 MHz, on physical carrier 76 (50 kHz) and 152 (25 kHz).

A dedicated Stop exercise retained 6 completed grants, 24 codewords and 220,608 independently compared bits, with 8,168,000 bits untransmitted. Its receipt is `extra/partial-50k-13/results.json`. Another session reopened the intact project after Save As, completed its first run, started a different run identity, stopped it, rejected malformed JSON while preserving the accepted project and result, then opened 25 kHz IUC 12 after 50 kHz IUC 13. Start was enabled and the previous result was cleared. Its receipt is `lifecycle/complete-stop-switch/results.json`. Temporary X-display failures during early test attempts were preserved locally; a supervised X server allowed the same input and impairment settings to finish.

The Simulation Control Plan/progress popup was inspected on a real 50 kHz project before and after Start (`views/upstream-1-mib-preview-details.png` and `views/upstream-1-mib-details.png`). The finished 16-QAM case shows its 8,388,608 independently compared bits and 229 completed grants. The live popup at `views/upstream-1-mib-live-details.png` showed 7 completed grants and 257,376 compared bits, preserving the pending payload. A separate 50 kHz IUC 10 run opened the all-UFEC decoder detail view at `lifecycle/all-ufec-decoder/iuc-performance.png`. The result dialog uses the embedded configured RxMER automatically. The independent raw-capture viewer accepts a separately selected original binary for inspection. Its light-theme check displayed the 1,896 original values, 2,193 bytes and matching 50 kHz SHA-256 (`lifecycle/standalone-input/original-rxmer.png`). That optional file operation is separate from project restoration and simulation.

Executed: `qmltestrunner -input apps/qt/tests` — exit 0 — 544 QML cases passed. Native execution evidence is in the ten [native receipts](full-width-results.json), the stop/switch receipt, the passive inspection receipt and their screenshots. Native loading, Start, Stop, completed/high-UFEC results, receiver navigation, Save As and light/dark/minimum rendering passed on Ubuntu Qt 6.8.3.

## Case 07

[WB-US-TEST-07](../../checklist.md#task-wb-us-test-07). Exercise invalid inputs, stale state and downstream compatibility, validate ARC history and report actual pass, partial and blocked cases.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma -- --test-threads=2` — exit 0 — 211 tests passed, including configuration, resource allocation, QAM mapping, execution policy, waveform reception and IUC reporting.

Executed: `scripts/cargo-local.sh clippy -p docsis-ofdma --all-targets --locked -- -D warnings` — exit 0 — upstream crate and its targets passed.

Executed: `scripts/cargo-local.sh test -p docsis-ofdm-fec --locked --test public_paths` — exit 0 — 2 downstream public-path tests passed.

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test directional_workbench_examples` — exit 0 — 4 tests passed including package inventory, idle restore, payload and directional recovery. The separate exhaustive downstream comparison run is ignored by this target by default.

Executed: `local/wbfull-python/bin/python -m unittest discover -s bindings/python/tests -p test_full_width_workbenches.py` — exit 0 — 2 installed-wheel tests passed, covering all ten projects, malformed JSON, unknown schema, wrong placement or spacing, missing/corrupt PNM, invalid IUC, modulation and pilot, unallocated minislot, sample budget and preservation of an already admitted project.

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test upstream_association --test upstream_rxmer --test upstream_rxmer_design --test upstream_synthetic_rxmer --test project` — exit 0 — 33 project and measurement regression tests passed.

Executed: `scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml upstream::session::project::tests::` — exit 0 — 17 desktop project tests passed. The named opt-in exporter was separately executed. A second independent generation and desktop export reproduced every saved project, PNM and reference sidecar byte-for-byte.

Executed: `python3 -m unittest discover -s tools/validation -p test_ofcfg_examples.py` — exit 0 — 3 independent inventory and provenance tests passed. The primary manifest lists all ten as measured companions. The inventory now also records the existing 1,500-byte upstream example and the existing IUC report program.

Executed: `python3 -m unittest discover -s tools/packaging -p test_packaging.py` — exit 0 — 8 local packaging checks passed. Hosted installer and device interoperability were outside this local workbench exercise.

Executed: `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — 55 traceability tests passed. The final Qt scientific dependency boundary reported zero direct scientific dependencies and zero frozen legacy files.

Executed: `local/wbfull-python/bin/python -m unittest discover -s bindings/python/tests -p test_upstream_execution_policy.py` — exit 0 — 5 upstream execution-policy tests passed. The corresponding `test_execution_policy.py` suite passed 2 public contract tests against the same installed wheel.

Executed: `scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml -- --test-threads=2` — exit 0 — 675 Qt Rust tests passed. The default suite ignored its two opt-in file/export checks; this exercise separately ran the native full-width exporter and ten real file-picker sessions.

Executed: `qmltestrunner -input apps/qt/tests` with the project-local Qt 6.8.3 SDK, Fusion, offscreen platform and software rendering — exit 0 — 544 QML tests passed. The first full run reported a minimum-window About-dialog width assertion. Its isolated rerun passed, and the subsequent full run from the local graphics evidence directory passed every case. No About-dialog code was changed.

Executed: `python3 tools/validation/feature_documentation.py --arc-base 6a71a7df93f9eadac217eb26ec4c7c41be6732fd` — exit 0 — the complete workbench ARC history reconciled with zero errors. `python3 tools/validation/integration_traceability.py` also passed the implementation-owner, architecture and requirement chains.

**USER IMPLEMENTATION REVIEW REQUIRED.** Scientific and native acceptance apply to this deterministic MERLIN-only simulation on the local Ubuntu desktop. Runtime, receiver MER and decoder results do not establish field performance or external receiver interoperability.

Executed: `scripts/cargo-local.sh clippy --manifest-path apps/qt/Cargo.toml --all-targets --locked -- -D warnings` — exit 0 — the repository’s standard Qt development profile passed Clippy. An earlier optional release-profile Clippy invocation was interrupted before it produced a result. Workspace and Qt formatting checks passed.

## Third party

[API-US-THIRDPARTY-01](../../checklist.md#task-api-us-thirdparty-01) was deferred during the original desktop milestone. The authorized [standalone acceptance record](third-party-api.md) now owns the independent consumer results, installations and runnable examples.

## Selectable IUC master projects

[WB-US-IUC-SELECT-01](../../checklist.md#task-wb-us-iuc-select-01) links the [selection requirement](../../../requirements.md#req-wb-us-iuc-select-01) and [session design](../../../architecture.md#upstream-workbench-transmit-iuc). Both masters use the exact saved IUC 9 starting document for their spacing. The historical individual projects and their previous results remain independently reproducible.

Executed: `scripts/cargo-local.sh test --release --manifest-path apps/qt/Cargo.toml --locked -- --test-threads=2` — exit 0 — 694 passed and two opt-in exports were ignored. Coverage includes actual selection, busy and paused state, asynchronous finite-budget rejection with rollback, immutable assignments, edited RxMER, retained source identity, downstream isolation and saved-project restoration.

Executed: `scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml export_full_width_iuc_projects -- --ignored` — exit 0 — the native exporter reproduced both masters and all ten individual fixtures byte for byte from the existing measured inputs. The exported directories were compared with the delivered projects.

Executed: `qmltestrunner -input apps/qt/tests` — exit 0 — 574 passed in the Qt 6.8.3 software renderer. Keyboard selection dispatched the requested IUC, showed the previously accepted one until adoption, and remained disabled during a run. The downstream controls retained their existing layout.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma -p pnm-input --locked --release -- --test-threads=2` — exit 0 — 354 tests passed, two opt-in cases ignored. The installed native Python full-width project suite passed three tests. The directional saved-file parity suite passed against a fresh independently generated Rust reference. Clippy for the two crates and all Qt targets passed with warnings denied. Workspace and Qt formatting passed.

The local acceptance scope is the optimized Ubuntu Qt desktop, native project admission and the existing finite 1 MiB PHY configuration. Full release packaging, hosted CI and other operating systems are separate gates.

### Sequential native runs

#### Inspect the 50 kHz receiver frames

Open the [IUC 9 workbench](../../../../examples/workbench/upstream/full-width-iuc-performance/50khz/iuc-09.merlin.json)
or the [IUC 13 workbench](../../../../examples/workbench/upstream/full-width-iuc-performance/50khz/iuc-13.merlin.json)
and select **Start**. Open **CMTS Receiver → IUC Performance** after completion.
Both send 1 MiB with the same synthetic CMTS RxMER input (32 dB target mean,
−4 dB tilt), 237 minislots and pilot pattern 1. Enable **Configured RxMER
reference** to overlay the input in purple on the receiver's post-equalization MER in teal. The dashed loading reference uses the same dB axis. It sits at 33.11 dB for IUC 9 (2048-QAM) and 11.76 dB for IUC 13 (16-QAM).

| IUC 9 · 2048-QAM | IUC 13 · 16-QAM |
| --- | --- |
| [![IUC 9 receiver MER trace with 648 uncorrectable words](../../../images/workbench/upstream-50khz-iuc9-performance.png)](../../../images/workbench/upstream-50khz-iuc9-performance.png) | [![IUC 13 receiver MER trace with 916 clean words](../../../images/workbench/upstream-50khz-iuc13-performance.png)](../../../images/workbench/upstream-50khz-iuc13-performance.png) |
| [![IUC 9 decoder histogram showing 648 words at the 50-iteration limit](../../../images/workbench/upstream-50khz-iuc9-decoder.png)](../../../images/workbench/upstream-50khz-iuc9-decoder.png) | [![IUC 13 decoder histogram showing all 916 words at zero iterations](../../../images/workbench/upstream-50khz-iuc13-decoder.png)](../../../images/workbench/upstream-50khz-iuc13-decoder.png) |

Select **Decoder details** for the lower pair of frames. IUC 9 reached the
50-iteration limit on all 648 words and produced **185,777 errors in 8,388,608
compared bits**. IUC 13 delivered all 916 words clean with **zero errors in
8,388,608 compared bits**. Select an image to inspect the full-size frame.
The [50 kHz master workbench](../../../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json)
lets you repeat both runs in one session using **Simulation Setup → Transmit IUC**.

For a single codeword, open **CMTS Receiver → LDPC decode → FEC Monitor**.
The frames below show word 0 of original grant 1. The IUC 9 word failed parity
after 50 iterations. The IUC 13 word passed its first parity check at zero
iterations. The histograms above cover every completed word in each run.

| FEC Monitor · IUC 9 | FEC Monitor · IUC 13 |
| --- | --- |
| [![IUC 9 first retained LDPC word with failed convergence and parity](../../../images/workbench/upstream-50khz-iuc9-fec.png)](../../../images/workbench/upstream-50khz-iuc9-fec.png) | [![IUC 13 first retained LDPC word with passing convergence and parity](../../../images/workbench/upstream-iuc13-fec-dark.png)](../../../images/workbench/upstream-iuc13-fec-dark.png) |

#### Results across all profiles

Executed: `xvfb-run -a -s '-noreset -screen 0 1600x900x24' python3 apps/qt/tests/iuc_selection_review.py 25 docs/development/local/ui-review/iuc-selection/verified-25khz` — exit 0 — all five independent master selections and the reopened IUC 13 run passed. Each terminal receiver report matched the corresponding individual fixture.

Executed: `xvfb-run -a -s '-noreset -screen 0 1600x900x24' python3 apps/qt/tests/iuc_selection_review.py 50 docs/development/local/ui-review/iuc-selection/verified-50khz` — exit 0 — all five independent master selections and the reopened IUC 13 run passed. Each terminal receiver report matched the corresponding individual fixture.

Both native processes used the optimized desktop executable with SHA-256 `c1c968e475a3ba1c29308d684b5b6c1bc9a86023ffe37725cce71352917761e1`. Each original session retained its project identity across generations 0–4 and application run tokens 1–5. Each reopened project used a new session identity. All rows completed and compared 8,388,608 meaningful source bits. The physical duration covers the observed burst samples. Wall time measures Start to terminal status on this VM. Receiver MER is the unweighted mean of finite native per-carrier dB observations. The input reference averaged 32.0015 dB at 25 kHz and 31.9984 dB at 50 kHz.

| kHz | IUC | Grants | Physical ms | Wall s | TotalCW | CleanCW | CCW | UFEC | Mean LDPC iterations | Bit errors | BER | RX MER dB |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 25 | 9 | 39 | 9.823125 | 103.2 | 585 | 0 | 0 | 585 | 50.000 | 186,637 | 0.022248864 | 32.375 |
| 25 | 10 | 43 | 10.830625 | 118.5 | 645 | 0 | 0 | 645 | 50.000 | 58,777 | 0.0070067644 | 32.375 |
| 25 | 11 | 48 | 12.090000 | 115.9 | 624 | 3 | 0 | 621 | 49.760 | 6,702 | 0.00079894066 | 32.374 |
| 25 | 12 | 54 | 13.601250 | 42.0 | 594 | 385 | 0 | 209 | 17.593 | 295 | 3.516674e-05 | 32.374 |
| 25 | 13 | 109 | 27.454375 | 5.4 | 763 | 763 | 0 | 0 | 0.000 | 0 | 0 | 32.374 |
| 50 | 9 | 81 | 10.681875 | 106.0 | 648 | 0 | 0 | 648 | 50.000 | 185,777 | 0.022146344 | 32.347 |
| 50 | 10 | 89 | 11.736875 | 114.7 | 712 | 0 | 0 | 712 | 50.000 | 56,962 | 0.0067903996 | 32.354 |
| 50 | 11 | 99 | 13.055625 | 97.6 | 594 | 99 | 0 | 495 | 41.667 | 5,614 | 0.00066924095 | 32.355 |
| 50 | 12 | 112 | 14.770000 | 44.2 | 672 | 458 | 0 | 214 | 15.923 | 210 | 2.5033951e-05 | 32.355 |
| 50 | 13 | 229 | 30.199375 | 5.2 | 916 | 916 | 0 | 0 | 0.000 | 0 | 0 | 32.356 |

File → Save As retained IUC 13, its assigned grant, the original embedded measurement, source, receiver and execution policy. File → Open established a fresh session at IUC 13. Start ran immediately in each reopened project.

- 25 kHz reopened at session 4 and completed 109 grants in 5.6 wall seconds with 0 bit errors. Saved file SHA-256 `fb4fae3f86214dbf94b862bf90330b71577a1a6f7206cdf60ac6ab03b43aa3bf`.
- 50 kHz reopened at session 4 and completed 229 grants in 5.4 wall seconds with 0 bit errors. Saved file SHA-256 `4c7e7818eb5a26fa10cc94459463d306b959d5ce419f7d680ebbffe6a9921148`.

Each local evidence directory contains `results.json`, one original receiver viewport per run and the native PNGs. Inspect `selector.png` (1600×900 dark), `selector-light-compact.png` (960×640 light), `selector-iuc-9-performance.png` (stress) and `selector-iuc-13-reopened-performance.png` (clean replay). At minimum width all five choices and the run controls fit. The existing signal-path canvas clips its wider diagram at this size. The [original standalone selector capture](../../../images/workbench/upstream-transmit-iuc-dark.png) shows the native 50 kHz master.

The first native attempt stopped at an assertion that compared the workbench dispatch token with the scientific report ID. The corrected driver checks each identifier against its own native owner. The passing runs above use that corrected executable; the earlier attempt is excluded from the results. User implementation review remains pending.
