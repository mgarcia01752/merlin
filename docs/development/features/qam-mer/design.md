# UI-QAM-MER-01 — Calculated constellation MER

The later [run-specific QAM change](../qam-run-results/design.md) adds actual
TX-reference MER as the primary reading. This nearest-point calculator remains
as a separate estimate.

Bring the RAVEN constellation MER implementation into MERLIN's
Apache-2.0 scientific library. Keep original copyright attribution and NOTICE.
The read-only source is `crates/core/src/pnm/analysis/constellation/mer.rs` in
the viewer working tree, SHA-256
`7f0063d40931217564bb4c0aae0253ec224ea22abca1f6fcf374bd055c1173c9`.
Its checkout HEAD is `5fbd5561f3e06b73486546b5ffa520279080a5eb`; the hash identifies
the inspected working-tree file rather than claiming that HEAD contains it.

## Calculation and ownership

`signal_processing::modulation::mer` owns the copied power accumulator,
structured MER/EVM/status model, paired-reference operation and indexed
nearest-reference search. `MerCalculator` binds MERLIN's existing actual
constellation table and explicit reference amplitude. It consumes bounded caller
streams without Qt, capture parsers, Python, paths or UI dependencies. Future
Rust and Python consumers can reuse the same typed operation. No binding is
added here. Row pruning and binary search avoid scanning every QAM reference
for every received sample; non-square tables remain exact.

MER is `10 log10(sum |reference|² / sum |received-reference|²)`.
Never average dB, rescale the received samples, fit gain/phase, or silently discard
invalid samples. Empty, invalid, unsupported, zero-power and perfect-reference
cases remain distinct. Perfect agreement has null dB and zero EVM rather than
an invented finite ceiling or non-JSON infinity. Pilot references retain their
known factor-of-two amplitude. This is a decision-directed estimate, distinct
from imported RxMER and the existing per-bin TX-truth diagnostic. Incorrect
decisions under severe noise can overstate estimated MER.

The receiver adapter uses every retained cell matching role/profile/order/bin/
RX-symbol filters, before the 2048-point display cap. Raw RX-input and equalized
planes report separate readings. Channel Output uses exactly the same raw
selection and estimate as Receiver Raw. Unknown mixed physical TX-bin snapshots
before/after the amplifier have no invented MER because their retained points
lack per-cell reference modulation/role. They still get smaller round markers.
All channel and receiver QAM markers use radius 0.85 logical pixels. Transmitter
stage plots retain their existing symbol-role markers.

QML displays Rust labels and typed results, with hover explanation. Filters clear
unavailable readings, and no query starts a simulation or changes WB JSON.

## Validation

Check independent analytic power/EVM vectors, every supported constellation
against exhaustive nearest-point search, exceptional JSON-safe states, boosted
pilots and measurements beyond the display cap. Adapter tests verify filtering,
raw/equalized separation and actual channel/receiver reading parity. QML checks
cover paired readings, empty filters and marker size. Run scoped core tests,
formatting and warnings-denied Clippy, Qt checks and latest native build. Review
actual dark/light views and update the user-guide captures. Full permutation
simulation sweeps and installed packages are outside this additive diagnostic
change; record actual validation results before marking complete.

## Completed validation

Eight scoped core cases pass: four new arithmetic/index/status cases plus the
existing full-table provenance case and three hard-slicer reference cases. The
new calculator also passes all four new cases without default features; three
existing slicer cases pass there as well. Core all-target Clippy passes with
warnings denied. Qt formatting, Clippy, 62 Rust adapter tests, latest native
build and 54 QML checks pass. The QML test traverses the visual delegate tree
when checking dynamic paired-panel labels and explicitly restores the view.

Owned native Ubuntu dark/light runs verify paired raw/equalized readings,
small markers and Channel Output parity. A pilot-estimated run reports 16.72 dB
Raw and 39.34 dB Equalized across 65,536 cells while displaying only 2,048.
Raw distortion is included, rather than relabeled as post-EQ RxMER. Native logs
are free of QML warnings. Both dark captures are in the user guides; scripts
and intermediate captures stay under ignored `docs/development/local/qam-mer/`.
No full permutation sweep, other platform or installed package was tested.

## Cross-direction QAM readout

[REQ-QAM-MER-01](../../../requirements.md#req-qam-mer-01) extends the historical downstream result to every QAM analyzer. [QAM-MER-01](../../checklist.md#task-qam-mer-01) owns implementation and acceptance. The upstream unit-reference view currently overlays the full mapper constellation. That overlay identifies possible symbols but does not identify which symbol was transmitted in each cell.

Reuse the DS matched-cell query and the US [energy accumulator](../../../../crates/ofdma/src/instruments/metrics.rs) with [physical cell pairing](../../../../crates/ofdma/src/instruments/pairing.rs). Only reuse an IUC performance aggregate when its tap, normalization, filters and population match the analyzer selection. A reference-only or TX-only view without an independent comparison reports MER unavailable. Preserve the separate nearest-point estimate where the selected geometry and scale support it. A wrong decision can make that estimate optimistic.

For implementation, the retained upstream TX grid covers only the first symbol of a frame. Equalized observations can cover every symbol. The passive recorder therefore associates each retained cell with its transmitted reference while the same physical frame is available. This also supports an RX-only retention policy. Raw taps use the transmitted role gain and equalized taps remove it. Charge the private reference storage to the report budget. Paired views use the existing coordinate join and accumulate both taps before the display cap.

The pooled-power acceptance vector uses two groups with equal total reference energy at 20 and 40 dB. Their combined MER is approximately 22.97 dB. Also vary the pair counts and reference energies independently. For the upstream receiver case, select IUC 12, eight payload bits per cell (256-QAM), and `RxEqualized` in a run retaining those observations. Compare the displayed MER and count against an independent sum over the same matched cells, including matches beyond the plot cap. Checking only the displayed marker subset or an imported CMTS RxMER reading cannot establish this result. Repeat with 25 and 50 kHz workbenches and verify the existing DS reading. Execution results appear in the verification record below. [Energy-ratio definition, ETSI TR 101 290 V1.4.1, Annex C.1](https://www.etsi.org/deliver/etsi_tr/101200_101299/101290/01.04.01_60/tr_101290v010401p.pdf#page=122).

### Cross-direction implementation and verification

[QAM-MER-01](../../checklist.md#task-qam-mer-01) uses [the upstream Rust readout](../../../../crates/ofdma/src/instruments/qam_mer.rs) and the existing DS matched-reference and nearest-point operations. The recorder stores an optional independent reference only for a retained Pre-Eq output, received FFT bin or equalized cell. A frame mismatch leaves the reference absent. The bounded private storage participates in report admission, compaction and actual retained-byte accounting. The public observation JSON and saved-workbench format continue to use their existing fields. QAM pairing results add a separate reading per tap.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test api_qam_views -p docsis-ofdm-fec --test constellation_mer` — exit 0 — all 13 cases passed in the combined targeted Cargo run. Both directions use matched linear energies for RMS EVM. The upstream paired FFT result agreed with separately summed point errors, perfect agreement returned 0% and a missing reference returned no value. The new overlay replaces the historical MER-only header.

Executed: `python -m unittest test_qam_decision_grid test_upstream_qam_views test_loaded_rxmer_design` — exit 0 — seven cases passed against the rebuilt and installed CPython 3.10 Linux wheel from the working tree based on `5712944c`. An independent Rust process supplied the upstream comparison data at 25 and 50 kHz. The wheel exposed both directional finite display grids and the recovered-cell MER and RMS EVM readings.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --lib --test report_retention --test api_qam_views --test iuc_performance` — exit 0 — 62 tests passed. The filtered 25 kHz case contained 1,500 selected cells versus 1,518 across all loadings. The full population matched the grant's accumulated energies. Comparing each population against its own reference exposed the difference. RX-only retention, changed LLR variance, pooled energy, both spacings, mixed loading, empty selections, perfect correction, capped pairs and private-storage accounting passed.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test constellation_mer --test paired_constellation` — exit 0 — 11 existing downstream scientific cases passed, including paired selection and bounded capture.

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_instruments.qml` — exit 0 — 25 upstream presentation checks passed, including zoom stability and clearing the retired MER on run replacement. The shared QAM plot suite passed all 16 cases. The focused downstream workbench suite passed six checks including navigation and transmitter/channel tap selection.

Executed: `python -m unittest test_upstream_qam_views` — exit 0 — four installed-wheel tests passed. The suite compared the Python result to the independent Rust process output of `upstream_qam_views` using `MERLIN_UPSTREAM_RUST_QAM_VIEWS_JSON` at both spacings. Pairing counts and energy fields agreed.

Executed: `python3 apps/qt/tests/channel_workbench_review.py docs/development/local/ui-review/qam-mer-release --case output-qam-iuc12-50khz --case output-qam-iuc12-25khz --case downstream-qam --case input-qam-light --case output-qam --case input-qam-zoom` — exit 0 — the optimized Qt application passed six native XCB scenarios on an isolated display. With 1,501 requested payload bits, IUC 12 at eight bits per cell showed 32.70 dB over 5,868 pairs at 50 kHz and 33.30 dB over 6,004 pairs at 25 kHz. Both plots drew 2,048 markers. The zoom and raw-channel paths passed. The narrow 960×640 light view displayed perfect agreement over 192 pairs. The [IUC 12 readout](../../../images/workbench/upstream-qam-mer-iuc12-dark.png) and [DS raw/equalized readouts](../../../images/workbench/receiver-qam-mer-dark.png) were inspected at 1600×900. A separate [IUC 11 capture](../../../images/workbench/upstream-qam-dark.png) retained the 512-QAM decision grid and showed 32.75 dB over 5,868 pairs.

Formatting passed for the workspace, Qt and the Python binding. Warnings-denied Clippy passed for the affected Rust crates, the native Python binding and Qt. The Qt API dependency check reported zero direct scientific dependencies. The release-mode desktop was rebuilt for the native checks. Full-workspace, hosted-platform and installer suites were outside this focused analyzer change.

Executed: `scripts/cargo-local.sh test --locked --manifest-path apps/qt/Cargo.toml upstream::workbench::instruments` — exit 0 — all 30 Qt adapter tests passed. The full-width receiver test compared the analyzer text against the public report for five QAM orders at both upstream spacings. The downstream Qt test `mer_uses_selected_cells_beyond_display_cap_and_separate_reference_planes` also passed.

## Scientific type ownership

[QAM-TYPES-01](../../checklist.md#task-qam-types-01) · [REQ-QAM-TYPES-01](../../../requirements.md#req-qam-types-01) · [Architecture](../../../architecture.md#qam-domain-types). The review base is `7e94d854`. Centralize quantities in the shared DSP leaf, use them in each PHY, then verify the public Rust, Python and Qt consumers. Preserve the distinct counts of supplied, selected and actually matched observations. Downstream invalidates the measurement on a bad sample. Upstream rejects a nonfinite pair before committing an update. Preserve those policies and verify the public numbers at their existing boundaries. [Repository-wide delivery](../../checklist.md#task-rust-types-01).

### Repository coverage

[REQ-RUST-TYPES-01](../../../requirements.md#req-rust-types-01) and
[RUST-TYPES-01](../../checklist.md#task-rust-types-01) apply the definition and
reuse rule to every MERLIN-owned Rust source file. Run
`python3 tools/validation/rust_domain_types.py` at the checkout root. Its source
inventory includes tracked files and new, non-ignored files in every directory.
The [regression tests](../../../../tools/validation/test_rust_domain_types.py)
run in the existing validation-tool suite. The check finds a missing definition.
Reviewers verify the definition's meaning, unit, population and choice of owner.

| Meaning | Definition and consumers |
| --- | --- |
| Reference and error sums | [Shared QAM types](../../../../crates/dsp/src/types/qam.rs). Both PHYs collect the energies of the same paired population. One reference contributes `Iref² + Qref²`. Its received symbol contributes `(Irx − Iref)² + (Qrx − Qref)²` to the error total. The typed EVM operation rejects swapped sums at compile time. Public measurement fields retain their names and numeric representation. |
| Frequency and bandwidth | [RF units](../../../../crates/dsp/src/types/rf.rs). Carrier frequency and separation, channel bandwidth, sample clock, requested resolution bandwidth and FFT bin spacing have distinct definitions. A requested spectrum bandwidth can produce an FFT whose bin spacing differs from the requested bandwidth. |
| Capture and document identity | [Common API types](../../../../crates/phy-api/src/types.rs). Captures and projects share the existing representations of MAC addresses, original capture time and document revisions. The six-byte RPD identifier has its own semantics. The downstream legacy import paths re-export the shared definitions. |
| Source and scheduling | The [shared PRBS15 owner](../../../../crates/dsp/src/prbs15.rs) defines the source seed. The [upstream PHY](../../../../crates/ofdma/src/types/mod.rs) owns IUC, burst profile ID, pilot pattern, base grant ID and the distinct scrambler seed. The [downstream owner](../../../../crates/ofdm/src/types/mod.rs) preserves one-byte encoded profile IDs alongside the existing checked public API. |
| Geometry and presentation | Build-time tables use the shared lattice and scale definitions. Both PHYs and their public facade preserve mapper coordinates. Only the [Qt projector](../../../../apps/qt/src/shared/presentation/qam_grid.rs) owns plot positions. A Wilson confidence interval has separate semantics even though its raw representation also contains two floats. |
| Private, test and adapter models | CLI requests, Qt workers, PyO3 classes, serde wire models, FEC fixtures and reference tests describe the operation or data they own. Fixed-width file fields retain their original widths. Pure loop indices, byte buffers and foreign ABI types retain their native representation. |

The original 27-file QAM review covered downstream and upstream mapper tables,
both build scripts and the shared footprint generator, MER and EVM calculations,
facade references and geometry tests, native Python namespace registration and
reference bindings, both Qt instrument adapters, transmitter and channel routing,
execution-status tests and the loaded-RxMER design regression. Routing-only
callers use the owners through their existing imports. Generated table products
are checked through their generator. The repository-wide inventory additionally
covers core and independent crates, build sources, all examples, unit and integration
tests, Qt and native Python adapters. Imported source and its checksum manifest
remain governed by the existing provenance check.


Executed: `python3 tools/validation/rust_domain_types.py` — exit 0 — verified 1,450 authored Rust type declarations in 1,181 source files, including new and private types. All carried definitions. The figure counts macro declarations at their templates and includes Rust-Qt bridge declarations.

Executed: `python3 -m unittest discover -s tools/validation -p test_rust_domain_types.py` — exit 0 — all three source discovery, documentation syntax and full-checkout cases passed.

Executed: `qmltestrunner -input apps/qt/tests/tst_qam_plot.qml` — exit 0 — 16 shared QAM presentation checks passed on Qt 6.8.3. The upstream instrument suite also passed all 25 cases.

Executed: `python3 tools/validation/integration_traceability.py` — exit 0 — task, requirement, architecture and recorded implementation chains passed. The Qt API boundary audit found zero direct scientific dependencies.

Executed: `scripts/cargo-local.sh test --locked -p merlin-dsp --doc` — exit 0 — the compile-fail example passed. Rust rejected reversing the reference and error sum arguments. The independent complex pair in the DSP unit test contributed 25 squared reference units and one squared error unit, yielding 20% RMS EVM. Downstream constellation MER, upstream QAM views and the facade decision-grid tests passed 5, 8 and 3 cases respectively.

Executed: `python -m unittest test_qam_decision_grid test_upstream_qam_views test_loaded_rxmer_design` — exit 0 — seven cases passed in a fresh environment with the local CPython 3.10 wheel installed. The parity test read the original 25 and 50 kHz observations from a separate invocation of the Rust upstream QAM example.

Executed: `python3 -m unittest discover -s tools/validation -p 'test_*.py'` — exit 0 — 134 validation-tool tests passed. The independent pinned PNM source inventory and the final Qt facade boundary check also passed. The Rust compiler accepted the facade with no default features, downstream only and upstream only.

Executed: `scripts/cargo-local.sh test --locked --manifest-path apps/qt/Cargo.toml qam` — exit 0 — 18 Qt Rust cases passed. Clippy passed with warnings denied for the workspace, Qt and native Python targets. Formatting passed for all three manifests.

Executed: `scripts/qt-desktop.sh build` — exit 0 — the optimized desktop build passed. Ran the native channel-workbench review against the rebuilt binary and inspected both 1600×900 captures under `docs/development/local/ui-review/qam-domain-types/`. The downstream 4096-QAM equalized view showed 40.27 dB MER and 0.97% RMS EVM. The upstream IUC 12 equalized view at 25 kHz showed 33.30 dB and 2.16%.

Executed: `scripts/test-local.sh all` — exit 100 — 1,039 of 1,041 executed workspace cases passed on the concurrent run, with four skipped. Two downstream pause/stop cases exceeded their worker-boundary wait while builds were also running. The helper stopped at that phase.

Executed: `MERLIN_TEST_THREADS=1 scripts/test-local.sh workspace -E 'test(=acknowledged_pause_resume_cancel_retains_completed_comparisons) | test(=exact_payload_pause_resume_and_stop_preserve_the_remaining_source_count)'` — exit 0 — both cases passed on the serial retry in 9.1 and 9.7 seconds respectively. The workspace doctests passed. The tests, runtime deadlines and worker code were unchanged.

Executed: `scripts/test-local.sh example` — exit 0 — all four example regression tests and all 14 public API example executions passed.

Executed: `scripts/test-local.sh analysis` — exit 0 — all 140 downstream tests passed with default features disabled.
