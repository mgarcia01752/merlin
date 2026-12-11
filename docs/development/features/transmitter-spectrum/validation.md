# Spectrum Analyzer validation

Validated locally on Ubuntu 22.04 x64 with Qt 6.8.3 on 2026-11-09.

- Scoped numerical tests: 7 passed (spectrum, actual transmitter preview and
  existing waveform transforms). Independent tone power, Parseval normalization,
  Hann bandwidth and both FFT spacings are covered.
- Generic spectrum without simulation features: 2 passed. The existing
  simulation-disabled SymbolPacker dead-code warning remains unchanged.
- Core library Clippy with warnings denied passed; Rust formatting passed.
- Qt check: 9 Rust adapter tests and 21 QML tests passed, including cancellation,
  stale result rejection, immutable axis mapping, bounded views, accepted-input
  readiness, zoom and invalidation. Native executable rebuilt from final source.
- Actual VM review: accepted default PRBS-TX and demo DPD Profile A, observed
  four green source/OCD/DPD/Transmitter blocks, opened SA and generated actual
  TX samples. Reviewed centered baseband and capture frequency axes, zoom and
  full span. Dark screenshots are published in the
  [user guide](../../../user/spectrum-analyzer.md). Start remains disabled while
  remaining workbench inputs and full-loop dispatch are pending.

The preview contains 135168 time samples, 32 averaged FFT windows and a 25 kHz
bin spacing for the demo. The displayed Hann equivalent noise bandwidth is
37.5 kHz. No RF upconversion or calibrated RF power is claimed. Source bit counts
include queued words and do not prove complete transmission or recovery.

Full workspace/DSP testing was not repeated. Ubuntu 24.04/26.04 runtime validation,
additional SA tap wiring and full-loop UI jobs remain pending. Qt now enables the
existing simulation feature and inherits its reviewed dependency graph. The known
rand 0.9.2 RUSTSEC-2026-0097 finding remains open under the security task; no
advisory suppression or new audit-scan result is claimed here.

UI-SA-03 follow-up: removed lower-panel text and updated actual baseband/mapped
VM screenshots. The button now reads Run simulation and its tooltip explains
the transmitter-only scope. The updated QML suite passes all 21 checks. The
latest Qt executable is rebuilt; no signal-processing code or dependency changes were
needed for this presentation revision. UI-SA-04's timing/cable graphic is labeled
a proposal and is not runtime evidence.

## UI-SA-04: Integrated timing/window and cable panel

- Two independent waveform-timing tests pass: known µs/feet results and half-path
  convention, invalid/unknown VF, both FFT spacings, all valid CP/RP pairs, actual
  half-sample window endpoints and bounded display data. The same two tests pass
  without simulation features; the unchanged SymbolPacker warning remains.
- Existing transmitter-preview test passes after retaining frozen settings in
  completed results. No full DSP/workspace suite was repeated.
- Rust formatting and warnings-denied core-library/Qt Clippy pass. Qt validation
  passes 9 Rust tests and 21 QML tests, including cable selection and timing
  invalidation. Accepted inputs and completed samples are unchanged by queries.
- Native Qt 6.8.3 on the Ubuntu 22.04 x64 VM: reviewed PSD plus compact lower
  window panel at 1210×736 and minimum 960×640. Verified preset distances, blank
  custom VF, and a custom VF entry. No native QML diagnostics were emitted.
- Updated actual dark screenshots in the user guide. Latest compiled executable
  is left running with the baseband SA open. Other Ubuntu runtimes remain untested.

The lower plot displays actual TX window coefficients with relative symbol time,
not an IQ amplitude trace or acquired echo. Ideal cable estimates assume a uniform
cable, nominal VF, two-way reflection for spacing and zero reserved timing margin.

## Workbench spectrum acquisition

[WB-SPECTRUM-RBW-01](../../checklist.md#task-wb-spectrum-rbw-01) · [Requirement](../../../requirements.md#req-wb-spectrum-rbw-01) · [Architecture](../../../architecture.md#shared-spectrum-acquisition).

On Ubuntu with Qt 6.8.3, the shared DSP tests checked the Hann 30/60/120 kHz
vectors at both clocks and the Hamming, Blackman and Rectangular ENBW, unit-tone
peak and integrated power. The 26 downstream waveform, full-loop observation and
preview cases passed. The 30 upstream Qt instrument tests and 90 affected QML
tests passed. A freshly built Linux Python wheel passed the upstream report and
downstream preview acquisition tests. Both legacy PSD queries retained their
original numerical contracts. The Qt API-boundary audit found zero direct
scientific dependencies.

The Linux desktop rendered the 30 kHz Hann receiver trace from the full-width
50 kHz IUC 13 project and the 30 kHz downstream transmitter trace. Both showed
Details immediately before Close. The upstream popup contained the acquisition
rows and the downstream popup displayed a fresh Hamming measurement at a
requested 60 kHz. [Downstream trace](../../../images/workbench/sa-tx-baseband-dark.png)
· [Upstream trace](../../../images/workbench/upstream-spectrum-dark.png).
Local full-resolution popup captures are under
`docs/development/local/ui-review/spectrum-windows/`.

Shipped upstream projects reserve 6,144 entries per selected tap, enough for
the longest of these four windows at 30 kHz on the upstream sample clock.
Their embedded scientific input documents remain byte-identical. Projects saved
with smaller limits can select a wider RBW. A short or discontinuous record
never supplies invented time samples. Packaging and hosted OS jobs were outside
this local acquisition check.

The final native IUC 13 review changed RBW and window, zoomed and restored
the RF span, opened the other instruments, and replaced the active project.
It verified 11 required PNGs. The additional Details PNG is in
`spectrum-windows/reviewed-50k/cmts-receiver-50k-13-rx_input-details.png`
under the local UI review directory.

Executed: `python3 apps/qt/tests/cmts_receiver_review.py 50k-13 docs/development/local/ui-review/spectrum-windows/reviewed-50k` — exit 0 — verified native RX spectrum, Details, bandwidth/window changes and replacement with the opposite-numerology project.

## Window selection

Independent reference coefficients and leakage vectors use periodic SciPy 1.15.3 definitions. [Reference definitions](https://github.com/scipy/scipy/blob/v1.15.3/scipy/signal/windows/_windows.py)

[WB-SPECTRUM-WINDOW-01](../../checklist.md#task-wb-spectrum-window-01) · [Requirement](../../../requirements.md#req-wb-spectrum-window-01) · [Architecture](../../../architecture.md#shared-spectrum-windows).

Executed: `cargo test --release --locked -p merlin-dsp -p pnm-input --lib` — exit 0 — verified eight independent coefficient, gain, scalloping and sidelobe vectors, time-domain versus PSD noise power, both sample clocks, valid and invalid JSON, and directional settings through a combined project.

Executed: `cargo test --release --locked -p docsis-ofdm-fec --features high-level-api --test api_transmitter_preview --test api_full_loop_observations` — exit 0 — 24 public downstream preview and retained-observation tests passed.

The installed CPython 3.10 wheel exercised all eight windows against both native
directional reports, the Python string enum, independent combined-project settings
and separate Rust transmitter and full-loop reference processes. All 11 Python cases passed.

Executed: `cargo test --release --locked -p pnm-input --test directional_workbench_examples` — exit 0 — verified native admission, source recovery and the 30 kHz Hann plus legacy PHY FFT on the shipped upstream bundles. The original saved-example test assumed one PHY FFT per tap. Its revised assertion checks the shipped 6,144-point retention budget and both actual spectrum operations. The exhaustive downstream profile sweep remains opt-in.

Executed: `python3 apps/qt/tests/cmts_receiver_review.py 50k-13 docs/development/local/ui-review/spectrum-windows/final-upstream` — exit 0 — verified live bandwidth and Kaiser changes on one completed 50 kHz IUC 13 run and subsequent opening of the 25 kHz project.

All 92 affected QML cases passed across the shared plot, upstream instruments and shell. The Qt Rust checks passed 30 upstream instrument cases, nine downstream project-file cases, 17 upstream project transport cases and the native save/new/open regression. The upstream transport suite retains one opt-in reference generator. The native desktop review also captured downstream baseband, mapped, zoom and Details views. The downstream and upstream Details captures show Kaiser with β = 12, 6.25 kHz FFT bin spacing and approximately 60 kHz effective noise bandwidth.

The Linux scopes include root/Qt formatting, formatting of changed native Python sources, Clippy and the Qt dependency audit. The audit found zero direct scientific-engine dependencies. Package publication, hosted platforms and unrelated FEC development are outside this local instrument change.

## RX FFT Bin Power PLC band

[SA-PLC-01](../../checklist.md#task-sa-plc-01) · [Requirement](../../../requirements.md#ds-sa-plc-01).

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked accepted_measurements_run_real_closed_loop_and_invalidate_views` — exit 0 — the retained RX result matched the independently selected PLC carrier roles at full span, a clipped edge, a singleton, outside PLC and with a nonzero observation origin. Original per-bin power and frequency readouts passed.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked plc_bounds_follow_spacing_layout_and_clipped_viewports` — exit 0 — both PHY spacings and two PLC placements passed on the carrier grid and the finer PSD grid.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked both_numerologies_use_actual_linear_psd_and_original_frequency_bins_without_plc_overlay` — exit 0 — both upstream numerologies retained their original, PLC-free spectrum.

Executed: `QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software "$QT_SDK_DIR/bin/qmltestrunner" -input apps/qt/tests/tst_control_palette.qml` — exit 0 — all five Qt Test checks passed, including sampled PLC shading in dark and light themes. The separate shared SpectrumPlot suite passed all seven checks.

Native Ubuntu review opened the [single downstream Workbench](../../../../examples/workbench/downstream/single/workbench.merlin.json), ran it to completion, and selected **CM Receiver → FFT Bins**. Full span showed the PLC label and edges at physical bins 788–803. Wheel zoom widened the same band behind the trace. The 1600 × 900 native captures are under `docs/development/local/ui-review/rx-fft-plc/` as `full-span.png` and `zoom.png`.

## Spectrum details grid

[Official checklist](../../checklist.md#task-wb-spectrum-rbw-01).

Executed: `qmltestrunner -input apps/qt/tests/tst_spectrum_plot.qml` — exit 0 — eight cases passed, including the calibration grid, exact string identity, duplicate bin-spacing suppression, Kaiser controls and scale changes. The downstream Workbench analyzer navigation case also passed.

Executed: `python3 apps/qt/tests/cmts_receiver_review.py 50k-13 docs/development/local/ui-review/cmts-return-grid` — exit 0 — actual Spectrum Details displayed a 30 kHz Hann acquisition, 6,250 Hz FFT bin spacing and an effective noise bandwidth of 30,000 Hz. The reviewed PNG is `cmts-receiver-50k-13-rx_input-details.png` in that run directory.

### Main-panel RBW

[Official checklist](../../checklist.md#task-wb-spectrum-rbw-01).

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_instruments.qml` — exit 0 — 26 passed. With a short RX recording, the main-panel selector requested 60 kHz for the original tap and run while Details stayed closed.

Executed: `qmltestrunner -input apps/qt/tests/tst_spectrum_plot.qml` — exit 0 — 8 passed.
