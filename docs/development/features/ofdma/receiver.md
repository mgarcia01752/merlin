# OFDMA received-sample receiver contracts

Active feature detail, subordinate to [canonical architecture](../../../architecture.md#unified-upstream-processing-order).
The [requirements baseline](../../../requirements.md) owns mandatory behavior; the
[official checklist](../../checklist.md) owns completion. [DOC-ORG-01](../../checklist.md#doc-org-01) accepts
documentation only. Current integration evidence is never inferred from source checkmarks.

## Support, inputs and outputs

The typed upstream receiver is implemented with [local received-only and waveform-loop evidence](design.md#int-us-rx-01-received-only-receiver-implementation-unit).
Combined task acceptance now passes locally under INT-US-RX-01. Its standalone LDPC
leaf has INT-FEC-01 evidence. Normal RX gets received indexed samples and legitimate
accepted receiver configuration; it receives no original bits/PRBS seed, injected
H/C, noise/RNG parameters, expected transmitted cells or hidden scheduler truth.
The independent verifier/observer owns those comparisons outside RX.

## Ordered stage boundaries

| Stage | Representation and local responsibility |
| --- | --- |
| RX-01 | Received blocks → configured burst intervals; retain exact coordinates, continuity and rejected coverage. |
| RX-02 | Framed intervals → complete useful-symbol windows using accepted prefix/window geometry. |
| RX-03 | Useful samples → raw centered physical FFT bins with independent unitary sign/scale checks. |
| RX-04 | Received pilots/bins → effective C×H estimate and equalized cells; supplied-truth reference mode stays labeled separately. |
| RX-05 | Physical cells → grant order by exact inverse roles/interleaving without compacting exclusions. |
| RX-06 | Equalized cells → finite positive-for-zero MSB-first LLRs with an explicit supported variance policy. |
| RX-07 | Soft bits → inverse PHY randomization by sign changes; erasures remain zero and transmitted pad clocks correctly. |
| RX-08 | Retained LLRs → once-restored shortening and actual LDPC decisions/iterations/flags. |
| RX-09 | Information decisions → meaningful recovered extents after receiver-known fill removal; retain partial/failed coverage. |

Configured timing is not blind acquisition. Wider acquisition/tracking/confidence
policies in the retained receiver extension design are deferred; they require their
own independent vectors, ambiguity/rejection, bounds and calibration evidence.

## State and honesty of results

Preserve absolute sample/bit coordinates across arbitrary input blocks. Missing,
duplicate or reordered input cannot become invented zeros or a silently repaired
PRBS phase. Invalid admission changes no accepted state. Reports distinguish no-lock,
unsupported, missing, partial and failed decoding from a complete successful result.
Convergence/parity/known-zero consistency do not prove original-source equality.

Pilot estimation observes the received effective channel, including applied C.
No injected noise variance or exact H enters an estimator disguised as measured
confidence. Keep raw FFT, equalized cells and receiver decisions distinct so taps
can identify their reference planes and actual availability without rerunning science.

## Planned acceptance and norms

Use independently calculated impulse/tone/pilot/resource/soft-bit vectors, noiseless
source recovery, controlled errors, invalid/ambiguous inputs, interrupted coverage,
failed decisions and bounded cancellation between completed calls. The minimum
integrated acceptance is MERLIN source → TX → channel → RX → original comparison.
External interoperability remains separate optional evidence, not a prerequisite.

PHY 3.1 I20 §7.4.3–10 and §7.4.16 provide code/transmitted geometry/pilot evidence;
receiver estimator algorithms are explicitly documented engineering choices, not
claimed mandated implementations. Ranging acquisition has its own §7.4.15 design.

## Requirement, task and implementation traceability

Each task link contains its authoritative acceptance criteria. Existing tests are
linked; nonexistent local paths are explicitly planned, not passing evidence.

| Stable requirement | Delivery / acceptance | Implementation and test owner |
| --- | --- | --- |
| [REQ-US-RX-01](../../../requirements.md#req-us-rx-01) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/receiver/framing.rs`; Test: `crates/ofdma/tests/rx_framing.rs` |
| [REQ-US-RX-02](../../../requirements.md#req-us-rx-02) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/receiver/framing.rs`; Test: `crates/ofdma/tests/rx_framing.rs` |
| [REQ-US-RX-03](../../../requirements.md#req-us-rx-03) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/signal_processing/transform.rs`; Test: `crates/ofdma/tests/transforms.rs` |
| [REQ-US-RX-04](../../../requirements.md#req-us-rx-04) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/signal_processing/estimation.rs`; Test: `crates/ofdma/tests/rx_estimation.rs` |
| [REQ-US-RX-05](../../../requirements.md#req-us-rx-05) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/receiver/mod.rs`; Test: `crates/ofdma/tests/waveform_loop.rs` |
| [REQ-US-RX-06](../../../requirements.md#req-us-rx-06) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/signal_processing/demapping.rs`; Test: `crates/ofdma/tests/qam_mapping.rs` |
| [REQ-US-RX-07](../../../requirements.md#req-us-rx-07) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/bit_processing/randomizer.rs`; Test: `crates/ofdma/tests/randomization.rs` |
| [REQ-US-RX-08](../../../requirements.md#req-us-rx-08) | [INT-FEC-01](../../checklist.md#int-fec-01) | Module: [crates/fec-codec/src/upstream_ldpc/codec.rs](../../../../crates/fec-codec/src/upstream_ldpc/codec.rs); Test: [crates/fec-codec/src/upstream_ldpc/tests/source_audit.rs](../../../../crates/fec-codec/src/upstream_ldpc/tests/source_audit.rs); Test: [crates/fec-codec/src/upstream_ldpc/tests.rs](../../../../crates/fec-codec/src/upstream_ldpc/tests.rs) |
| [REQ-US-RX-09](../../../requirements.md#req-us-rx-09) | [INT-US-RX-01](../../checklist.md#int-us-rx-01) | Module: `crates/ofdma/src/receiver/framing.rs`; Test: `crates/ofdma/tests/rx_framing.rs` |

Related delivery gates: [INT-US-RX-01](../../checklist.md#int-us-rx-01), [INT-FEC-01](../../checklist.md#int-fec-01), [INT-DEFER-01](../../checklist.md#int-defer-01).

## Supporting records and validation evidence

- [unified-backend/references/upstream-stage-contracts.md#rx-01-burst-framing-and-timing](../unified-backend/references/upstream-stage-contracts.md#rx-01-burst-framing-and-timing).
- [unified-backend/references/upstream-stage-contracts.md#rx-09-information-deframing](../unified-backend/references/upstream-stage-contracts.md#rx-09-information-deframing).
- [unified-backend/references/extension-designs-receiver.md](../unified-backend/references/extension-designs-receiver.md).
- [unified-backend/references/upstream-stage-contracts.md#rx-02-useful-symbol-extraction](../unified-backend/references/upstream-stage-contracts.md#rx-02-useful-symbol-extraction).
- [unified-backend/references/upstream-stage-contracts.md#rx-03-fft](../unified-backend/references/upstream-stage-contracts.md#rx-03-fft).
- [unified-backend/references/upstream-stage-contracts.md#rx-04-channel-estimation-and-equalization](../unified-backend/references/upstream-stage-contracts.md#rx-04-channel-estimation-and-equalization).
- [unified-backend/references/upstream-stage-contracts.md#rx-05-resource-extraction-and-inverse-interleaving](../unified-backend/references/upstream-stage-contracts.md#rx-05-resource-extraction-and-inverse-interleaving).
- [unified-backend/references/upstream-stage-contracts.md#rx-06-soft-qam-demapping](../unified-backend/references/upstream-stage-contracts.md#rx-06-soft-qam-demapping).
- [unified-backend/references/upstream-stage-contracts.md#rx-07-phy-soft-derandomization](../unified-backend/references/upstream-stage-contracts.md#rx-07-phy-soft-derandomization).
- [unified-backend/references/upstream-stage-contracts.md#rx-08-shortening-restoration-and-ldpc-decoding](../unified-backend/references/upstream-stage-contracts.md#rx-08-shortening-restoration-and-ldpc-decoding).

Normative lookup: [pinned PHY 3.1 I20 guidance](../../../../skills/docsis-phy-3-1-i20/SKILL.md).
Retained source records describe their original checkout and limitations; test
paths above do not claim a new pass. Final integrated backend acceptance stays open.

## Graphical CMTS receiver

[US-CMTS-RX-UI-01](../../checklist.md#task-us-cmts-rx-ui-01) follows the stage boundaries above. The Qt receiver landing window reuses stage chips, the shared plots and the existing upstream instrument windows. Its configuration action retains the existing native receiver draft. The Qt worker projects current public report data and carries session/run identity. A configured timing window supplies no acquisition trace. Deinterleaved cells and verifier results are labeled according to what the public report retains. No increase in scientific retention is part of this task.

| Stage or action | Public source and projection | Scope or missing history |
| --- | --- | --- |
| Burst input | `BatchReport::spectrum(RxInput, numerology)` and the shared Spectrum plot | Contiguous RX window, linear normalized power per Hz. The frozen IUC carrier grid supplies RF coordinates when available. |
| Framing and timing | Receiver configuration editor | Configured burst intervals and symbol windows. No blind acquisition or timing-error trace. |
| FFT | `BatchReport::qam(RxFft, …)` | First bounded visits for the card. The instrument identifies original symbol, physical carrier, role and complex bin. Guard and unvisited bins carry no received I/Q. |
| Pilot estimate | `BatchReport::receiver_estimate` | Received effective C×H for a retained frame. The instrument shows amplitude/phase and original gaps. Individual pilot residuals are unavailable. |
| Equalization | Raw `RxEqualized` for the thumbnail and `qam_constellation` for the instrument | Retained equalized data with canonical markers for its loading. Actual pairs require matching grant, symbol and carrier. |
| Resource reordering | Existing grant-map viewer | Configured allocation is available. There is no intermediate inverse-order capture. |
| Soft decisions | `soft_cells` and the existing FEC soft-word selector | Demapper LLR by coded-bit position. Decoder input has its own retained-word selector. |
| LDPC decisions | IUC Performance and FEC word reports | Whole-run iteration histogram and TotalCW/CleanCW/CCW/UFEC. Detail pages show actual completed words. |
| Recovery | `BatchReport::verification` and PRBS-RX | Whole-run correct/error counts and BER on independently compared meaningful bits. Zero compared bits leaves BER unavailable. |

The [Qt report adapter](../../../../apps/qt/src/upstream/workbench/instruments/receiver.rs)
and [receiver dialog](../../../../apps/qt/qml/upstream/CmtsReceiverWorkbench.qml) own display
projection and navigation. The [public-report comparisons](../../../../apps/qt/src/upstream/workbench/instruments/receiver_tests.rs)
exercise retained, absent and partial results. The [native review driver](../../../../apps/qt/tests/cmts_receiver_review.py)
opens saved projects and checks instrument outputs, actual run identity and replacement.

### Native receiver review

The optimized Ubuntu Qt 6.8.3 desktop opened the full-width saved projects. All runs below use the original 1 MiB payload policy. The no-history case uses a temporary copy of the 50 kHz project with detailed observation retention disabled. Original example hashes were checked after inspection.

| Project and outcome | Independently compared bits | Errors | TotalCW / CleanCW / CCW / UFEC |
| --- | ---: | ---: | --- |
| 25 kHz, IUC 9, 2048-QAM, completed | 8,388,608 | 186,637 | 585 / 0 / 0 / 585 |
| 50 kHz, IUC 13, 16-QAM, completed | 8,388,608 | 0 | 916 / 916 / 0 / 0 |
| 50 kHz, IUC 13, stopped after a completed prefix | 110,304 | 0 | 12 / 12 / 0 / 0 |
| 50 kHz, IUC 13, completed with detailed history disabled | 8,388,608 | 0 | 916 / 916 / 0 / 0 |

RX input spectrum used the retained rectangular-window complex-baseband PSD. The current [shared Y-axis](#spectrum-display-scales) offers both density scales. The full FFT covers 81.8–184.175 MHz at 25 kHz and 81.8–184.15 MHz at 50 kHz. This includes the guards around the configured 85–181 MHz channel. The first active center is 85.6 MHz. The native review verified zoom and full-span restoration, raw FFT carrier coordinates, received-pilot magnitude and phase, received QAM and canonical markers, demapper and decoder-input LLRs, LDPC words and IUC Performance. Matched data came from the same run. File → Open of the other numerology removed that run. A missing RX window produced an unavailable spectrum even when source verification succeeded.

Native PNGs and original logs are under `docs/development/local/ui-review/cmts-receiver/`. Directories `25k-09`, `50k-13`, and `50k-13-partial` each contain the desktop path, compact light layout and seven instruments. The `50k-13-no-history` directory contains the explicit missing-history views. The [desktop screenshot](../../../images/workbench/upstream-cmts-receiver-dark.png) is the tracked gallery copy.

Executed: `xvfb-run -a -s '-noreset -screen 0 1800x1100x24' python3 apps/qt/tests/cmts_receiver_review.py 25k-09 docs/development/local/ui-review/cmts-receiver/25k-09` — exit 0 — verified nine native views and project replacement. The same driver passed for 50k-13, 50k-13-partial and 50k-13-no-history.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked instruments:: -- --test-threads=2` — exit 0 — 95 instrument tests passed. The private receiver adapter regression used 1,501 meaningful bits with all five QAM orders and compared against public reports. The complete 1 MiB checks above ran through the desktop.

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --locked --test api_qam_views --test api_receiver_estimates --test api_soft_observations --test api_recovery_views --test iuc_performance --test stage_boundaries` — exit 0 — 34 scientific and API checks passed. The independent constant-tone PSD normalization and continuity vector also passed.

The full upstream and shell QML suites passed 289 and 70 checks. After distinguishing the reference and received QAM colors, all 24 instrument QML checks passed again. The first native compact screenshot exposed a clipped run label. The compact layout now puts run and IUC identity beside the heading. A focused regression checks that label against the visible viewport and preserves arrow-key and instrument navigation.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked upstream::workbench -- --test-threads=2` — exit 0 — 156 upstream workbench tests passed. The focused missing-window diagnostic regression also passed after adding its retained-sample requirement to the human-readable message.

The final optimized build was rendered at 1600×900 and 960×640. The inspected light compact image shows the run identity, both stage rows, six diagnostic buttons and Close within the viewport. The final no-history run identified the missing contiguous 2,048-sample RX window. Both final native runs cleared stale results after File → Open. The final image sets are `docs/development/local/ui-review/cmts-receiver/final-50k-13/` and `docs/development/local/ui-review/cmts-receiver/final-no-history/`.

Executed: `xvfb-run -a -s '-noreset -screen 0 1800x1100x24' python3 apps/qt/tests/cmts_receiver_review.py 50k-13 docs/development/local/ui-review/cmts-receiver/final-50k-13` — exit 0 — final desktop, compact, seven instrument views and project replacement passed. The final no-history driver passed with three screenshots and replacement.

The Qt manifest formatting and all-target Clippy checks passed with warnings denied. The release desktop build, final public-API boundary check, integration traceability, ARC history comparison from `3a610383` and 55 traceability validator tests passed locally.

The checklist stays open for user review. [Architecture](../../../architecture.md#upstream-cmts-receiver-workbench) · [Requirement](../../../requirements.md#req-us-cmts-rx-ui-01) · [Official task](../../checklist.md#task-us-cmts-rx-ui-01).

This work changes the Qt presentation and passive projection of public observations. The public Rust/Python interface, simulator, examples and persistence schema have no changes. Python wheel, CLI, packaging, hosted and cross-platform suites were outside this focused validation.

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_workbench.qml` — exit 0 — 17 receiver/navigation and upstream canvas cases passed again at the selectable-IUC integration gate.

### Single-row receiver layout revision

[US-CMTS-RX-UI-01](../../checklist.md#task-us-cmts-rx-ui-01) revises the visual layout following the initial native review. RX input sits on the right and source verification on the left. The nine stage chips retain their native processing order in the model. Left and Right move focus in the direction indicated by the key. Selecting a stage exposes its description and action. Once a run is available, its observation cards provide direct instrument access. The header keeps Configure Receiver and IUC Performance available in the same positions before and after a run.

The [navigation regression](../../../../apps/qt/tests/upstream/tst_upstream_workbench.qml) verifies ordered positions, viewport bounds, pre-run presentation, selection and stage navigation. The [native review](../../../../apps/qt/qml/validation/CmtsReceiverReviewProbe.qml) additionally checks the right-to-left path when capturing the pre-run view and the minimum-width result.

The 17 upstream navigation checks passed at 960, 1177 and 1280 logical pixels. Five shared button checks and 60 downstream workbench checks passed after making the shared chip highlight the selected stage. The native API boundary check found zero direct scientific dependencies. This revision changes QML layout and routing to existing actions. Scientific algorithms, public contracts, saved data and packaging are outside the change, so their full regression suites were not repeated.

Executed: `xvfb-run -a -s '-noreset -screen 0 1800x1100x24' python3 apps/qt/tests/cmts_receiver_review.py 50k-13 docs/development/local/ui-review/cmts-receiver-single-row/reviewed-50k-13` — exit 0 — the optimized 50 kHz IUC 13 project produced ten native PNGs and cleared its receiver data on replacement. Visual inspection confirmed one readable right-to-left row before Start in the 1177 px dark window and after completion in the 960×640 light window. The selected-stage detail and Close button fit in both. The [desktop gallery image](../../../images/workbench/upstream-cmts-receiver-dark.png) shows the completed run. User visual approval remains pending.

The user subsequently approved this revision in the selectable-IUC task brief. The [receiver task](../../checklist.md#task-us-cmts-rx-ui-01) is complete.

### Spectrum display scales

[WB-SPECTRUM-SCALE-01](../../checklist.md#task-wb-spectrum-scale-01) covers the shared TX/RX spectrum viewer. Both Workbenches use the same radio buttons and Rust axis bounds. The upstream report owns normalized complex-baseband PSD. Downstream publishes the calibrated logarithmic bucket extrema when the transmitter level is configured. The plot converts these once to linear mV²/Hz and uses the existing calibrated extrema directly in dBmV/Hz. An absent electrical calibration selects the shared explicit 1 mV RMS display reference. With an explicit RMS voltage reference `r` in mV per normalized unit and positive density `p`, display `10 log10(p) + 20 log10(r)` in dBmV/Hz. The logarithm of exact zero has no finite coordinate. Both scales refer to the same rectangular-window bins. [Amplitude reference, equation 4-2](https://download.ni.com/evaluation/rf/Super_Heterodyne_Signal_Analyzers.pdf#page=34) · [PSD units](https://www.ni.com/docs/gd-GB/bundle/labview-api-ref/page/vi-lib/measure/maspectr-llb/fft-power-spectrum-and-psd-for-1-chan-vi.html).

Executed: `qmltestrunner -input apps/qt/tests/tst_spectrum_plot.qml` — exit 0 — six tests passed on Qt 6.8.3. Both radio buttons changed the unit, readout and coordinates at the same selected bin. Linear zero and the logarithmic gap remained distinct. Offscreen Qt also passed 24 upstream instrument tests, four downstream control-palette tests and 60 downstream Workbench tests.

Executed: `scripts/cargo-local.sh test --release --manifest-path apps/qt/Cargo.toml --locked -- spectrum instruments::receiver_tests closed_loop::tests` — exit 0 — 18 native adapter and scientific comparison tests passed, including the calibrated downstream TX spectrum at four stages and the shared 0 and −20 dBmV/Hz reference vectors. Eight upstream instrument tests also passed in the same release test binary, including 2048- and 4096-bin source comparisons and budget admission. Only the scientific display scale changes. The public observations, acquisition window, gain settings, integrated power and Workbench file formats have their existing owners.

Executed: `python3 apps/qt/tests/cmts_receiver_review.py 50k-13 docs/development/local/ui-review/spectrum-scale/rx-50k` — exit 0 — the native 50 kHz CMTS receiver review passed 11 screenshot and project-replacement checks on X11. The same received bins were rendered in dBmV/Hz and mV²/Hz before zooming and restoring the full span. Four additional native CMTS transmitter captures used `--execution-review downstream-spectrum-{baseband,linear,mapped,zoom}` with the downstream single-capture project. The inspected default views are published in the [downstream analyzer guide](../../../../docs/images/workbench/sa-tx-baseband-dark.png) and [upstream instrument guide](../../../../docs/images/workbench/upstream-spectrum-dark.png). Local receipts and both linear PNGs are under `docs/development/local/ui-review/spectrum-scale/`.

The Qt API boundary reported zero direct scientific dependencies. This Linux desktop change has no public simulation API or saved-file changes. New Python wheels, packaging and hosted platform regressions were outside the focused validation.

Executed: `scripts/cargo-local.sh clippy --release --locked --manifest-path apps/qt/Cargo.toml --all-targets -- -D warnings` — exit 0 — Qt Clippy passed. Formatting and integration traceability passed. The functional ARC range check from `f81ea3fa12d99ac534c7d715d1a72ac2ebe2b915` verified the linked requirement, implementation and receipts.

## Receiver navigation and reports

[Official checklist](../../checklist.md#task-us-cmts-rx-ui-01).

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_workbench.qml` — exit 0 — 18 cases passed including receiver-stage retention, child close, focus and a fresh receiver-path request. The upstream response, QAM/instrument and resource-grid suites also passed 20, 25 and 34 cases respectively, including exact identifiers, complex zero and missing observations.

Executed: `python3 apps/qt/tests/cmts_receiver_review.py 50k-13 docs/development/local/ui-review/cmts-return-grid` — exit 0 — exercised receiver instruments on the 50 kHz IUC 13 run, captured 11 required native views, and opened the 25 kHz replacement project. The refreshed [receiver estimate](../../../images/workbench/upstream-response-dark.png) shows missing amplitude and phase as unavailable, with baseband and RF coordinates retained.
