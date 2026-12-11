# Accepted upstream RxMER viewer

The previous [native full-width inspection](../profile-performance/full-width-validation.md#case-06) verified the simulation reference and a separately opened raw file. Selecting RxMER on the startup canvas still showed only a summary. This correction gives that block the same chart-first workflow as downstream.

| Owner | Reuse decision |
| --- | --- |
| Native upstream session and instrument worker | Read accepted input with its scientific grid and source identity before execution. Queue bounded view queries under the existing session key. |
| Downstream measurement viewer and shared MeasurementPlot | Reuse chart interactions and control layout. Keep the direction’s own measurement source, physical coordinates and PLC applicability. |
| Passive input inspector, RxMER Designer and CMTS Receiver | Retain separate original-file, design and observed-result operations. |

[Architecture](../../../architecture.md#workbench-rxmer-input-viewers) · [Requirement](../../../requirements.md#req-us-rxmer-view-01) · [Official task](../../checklist.md#task-us-rxmer-view-01).

When no RxMER is loaded, a fresh Designer preview uses the CMTS configuration’s complete channel, including eligible spectrum outside the scheduled burst. Existing explicit designs retain their declared first carrier and count. [Designer requirement](../../../requirements.md#req-us-rxmer-design-02).

## Channel extent

A blank draft asks the native session for its effective UCD through `inspect_profile`. The selected IUC identifies the admitted inspection request. The frequency span comes from the UCD channel geometry, independently of the IUC loading and the MAP grant. The Designer’s first physical index, count and missing indices refer to that same grid. Initial preview and Full Span share its endpoints. A standalone explicit shorter design keeps its own extent during preview, zoom and export. New drafts take their defaults from the current project.

| Saved configuration | First through last carrier | Count | First through last center (MHz) |
| --- | ---: | ---: | ---: |
| Ideal 25 kHz | 256–1055 | 800 | 6.400–26.375 |
| Ideal 50 kHz | 128–527 | 400 | 6.400–26.350 |
| Basic mixed 50 kHz | 74–553 | 480 | 58.000–81.950 |
| Full-width 25 kHz | 152–3943 | 3792 | 85.600–180.375 |
| Full-width 50 kHz | 76–1971 | 1896 | 85.600–180.350 |

In the Basic example, the interior exclusion at 62.000–62.750 MHz remains a gap. Unused carriers at 72.800–73.550 MHz are still in the CMTS-configured channel. In the full-width projects the UCD declares 94.8 MHz within the 96 MHz nominal envelope. The table lists carrier centers. [Full-width fixture geometry](../profile-performance/full-width-validation.md#case-01).

## Validation

[US-RXMER-VIEW-01](../../checklist.md#task-us-rxmer-view-01).

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked -- --test-threads=2` — exit 0 — 680 tests passed, two opt-in artifact probes ignored.

Executed: `qmltestrunner -input apps/qt/tests` — exit 0 — 560 tests passed with the pinned Qt 6.8.3 SDK and offscreen software rendering.

The [playback regressions](../../../../crates/ofdma/tests/measurement_playback.rs) and [IUC Performance regressions](../../../../crates/ofdma/tests/iuc_performance.rs) passed all 10 tests. They cover raw source selection, effective power-domain combination, nulls and the receiver’s existing comparison. The release wheel installed into an isolated environment passed four tests across [configured RxMER inspection](../../../../bindings/python/tests/test_configured_rxmer.py) and [saved full-width workbenches](../../../../bindings/python/tests/test_full_width_workbenches.py). The installed binding compared each effective and original reading with independently stored fixture data at both spacings.

The complete offscreen QML suite passed 560 tests. The [Designer cases](../../../../apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml) exercised automatic initial preview, explicit edits, cancel and stale drafts, read-only measured projects, bounds-aware step buttons, both themes and narrow layout. The [viewer cases](../../../../apps/qt/tests/upstream/tst_upstream_rxmer_input.qml) exercised pre-run inputs, individual navigation, absent input and invalidation across sessions and directions.

The following viewer and blank-design results were recorded at `133581b6`. The subsequent source-edit milestone below changes how the Designer opens a measured project.

The [native screenshot probe](../../../../apps/qt/qml/validation/ConfigurationGridProbe.qml) opens each saved project through the desktop workbench. The default Designer scenario waits for the first preview without clicking Preview or setting a field. The reset scenario zooms in and activates the real Full Span control before capturing. Generated PNGs and logs are under `docs/development/local/ui-review/rxmer-input/`. With the release binary built, the following command reproduces the dark blank Designer on a source-free Basic configuration from a VM desktop terminal. Use a fresh output filename.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
mkdir -p docs/development/local/ui-review/rxmer-input &&
qt_sdk="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64" &&
LD_LIBRARY_PATH="$qt_sdk/lib" QT_PLUGIN_PATH="$qt_sdk/plugins" QML_IMPORT_PATH="$qt_sdk/qml" \
  ./apps/qt/target/release/merlin-qt \
  --workbench "$MERLIN_PROJECT_ROOT/examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json" \
  --ofcfg-review grid-upstream-designer-fallback-dark \
  "$MERLIN_PROJECT_ROOT/docs/development/local/ui-review/rxmer-input/review-50khz-new.png"
```

The complete native Qt Rust suite passed 680 tests. Two existing opt-in artifact probes were ignored. Ten embedded release screenshots exercised downstream viewer and Designer, both upstream spacings, the empty ideal viewer, a narrow light zoom/reset, Basic interior gaps and both blank and edited Designer states. The initial 50 kHz plot fills the graph from carrier 76 through 1971. The 25 kHz narrow view restores 152 through 3943 after zoom. The shared labels, value fields, arrows, axes and footer fit. The [README gallery](../../../../README.md#rxmer-designers) contains native 1600×900 images. The narrow capture was 960×640.

Rust formatting, Clippy for OFDMA, Python and Qt, the facade-boundary check, ARC history and integration traceability passed. No transmitter, receiver processing or saved-project schema changed in this milestone. Full workspace, packaging and hosted release gates were outside its scope.

## Editing an associated source

[REQ-US-RXMER-EDIT-01](../../../requirements.md#req-us-rxmer-edit-01) · [US-RXMER-EDIT-01](../../checklist.md#task-us-rxmer-edit-01).
The input worker prepares the selected source’s full native Designer envelope before presenting it. Its decimal ID and baseline digest bind preview and Apply to one source revision. A single input opens directly. Combined playback needs an individual selection. The linked source and grid are immutable in the editor. Exact-value rows, tilt, ripple and notch reuse the shared recipe. Cancel and failed validation preserve the accepted session.

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test upstream_loaded_rxmer_design` — exit 0 — five tests passed in the combined targeted run. Both 25 and 50 kHz measured fixtures produced deterministic variations, changed with a second seed, returned to baseline at zero deviation, reopened the applied curve and retained the original capture bytes.

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml` — exit 0 — all 30 cases passed, including live checkbox, deviation and seed editing on a loaded source with a missing carrier.

Executed: `merlin-qt --workbench examples/workbench/upstream/full-width-iuc-performance/25khz/iuc-09.merlin.json --ofcfg-review grid-upstream-designer-variation-dark <fresh.png>` — exit 0 — the optimized desktop loaded source 1, enabled random variation, and drew the edited curve on the same 3,792 positions, carriers 152 through 3943. The 1600 × 900 native capture shows the original and edited curves, editable seed and standard deviation, and Apply. [Inspected Designer](../../../images/workbench/upstream-rxmer-designer-loaded-dark.png).

Measured projects keep `contents.input.kind = "measured"`. When edits exist, its document is a version 1 `merlin.upstream.derived-measured-experiment` with the original measured JSON and a bounded collection of source edits. Rust validates the original source SHA-256, derived data and grid at Open. Each edit retains the source header, missing bins and playback associations. Restoring the original readings removes that source’s derivative. Older readers reject this new document kind. Unedited projects retain their existing format. Generic and Basic projects retain their existing source/document compatibility rules. [Measured owner](../../../../crates/pnm-input/src/upstream/association/derived.rs) · [Public parity matrix](../high-level-api/compatibility-matrix.md#editing-an-individual-upstream-rxmer).

Native model sources retain full precision for Preview and Apply. Export performs the wire encoding as a distinct operation. The measured wire path retains quarter-dB readings and the capture’s original header. A newly opened draft starts with the currently materialized readings and an empty recipe.

Executed: `scripts/cargo-local.sh test -p pnm-input --locked` — exit 0 — 141 passed, one opt-in downstream exhaustive test ignored. The final source, synthetic Designer and wire-generator suites passed 15 cases after adding opaque-header coverage. The [individual-source tests](../../../../crates/pnm-input/tests/upstream_loaded_rxmer_design.rs) cover both numerologies, multiple sources, precision, missing bins, stale edits, exact headers, edit removal and tampering.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked -- --test-threads=2` — exit 0 — 684 passed, two existing artifact-generation probes ignored. The final measured round trip exercised the native worker’s source-bound Apply and restored the edited workbench.

Executed: `qmltestrunner -input apps/qt/tests` — exit 0 — 565 passed. The final upstream Designer and input suites passed 25 and 10 cases respectively. Ten native Designer tests passed, including separate model-precision and measured wire-value previews. The [native project test](../../../../apps/qt/src/upstream/workbench/saved_draft_policy_tests.rs) exercised Preview, Cancel, Apply, Save and Open with a real 50 kHz workbench.

Executed: `python -m unittest discover -s bindings/python/tests -p '*rxmer*.py'` — exit 0 — 12 passed against the installed Linux release wheel and recorded Rust reference outputs. The two full-width project tests also passed. The [installed-source regression](../../../../bindings/python/tests/test_loaded_rxmer_design.py) compared all original and reopened readings at both spacings, edited 85.600 MHz to 37.25 dB, and checked the configured reference on the actual IUC receiver report. In separate 1,500-byte runs on the edited IUC 9 examples, both receivers compared 12,000 meaningful bits. The 25 kHz run reported 114 bit errors and the 50 kHz run reported 130.

Executed: `scripts/cargo-local.sh test -p ofdm-fec-cli --locked --test upstream --test basic_ofdma` — exit 0 — 12 passed. The Qt facade-boundary audit found zero direct scientific dependencies. The integration traceability audit and its 55 tests passed. The historical-fingerprint validator regression passed 10 cases at `43f6e1f3`. A four-thread Qt attempt against an earlier candidate was interrupted after timing failures during simultaneous compilation. The complete two-thread run above passed with the corrected Apply implementation. Formatting and warnings-denied Clippy covered the affected native adapters. The scoped acceptance uses existing Linux development and wheel installations. Hosted builds, installers and unrelated whole-workspace regressions belong to their release gates.

Five release renders were inspected. The loaded 50 kHz [initial curve](../../../images/workbench/upstream-rxmer-designer-loaded-dark.png) and [tilt preview](../../../images/workbench/upstream-rxmer-designer-dark.png) show all 1,896 captured readings by physical position; the dashed and solid curves separate after editing. The light 960×640 capture at 25 kHz displays all 3,792 positions with the source ID, full-span button and footer in view. The [source-free Basic example](../../../images/workbench/upstream-rxmer-designer-cmts-default-dark.png) shows 480 positions and its interior exclusion. The source-free 50 kHz ideal narrow case restores all 400 positions after zoom. Exact unscaled PNGs and probe logs use `release-grid-upstream-designer-*-reviewed` under `docs/development/local/ui-review/rxmer-input/`. The published loaded-source screenshot is the final release render (`release-grid-upstream-designer-loaded-50-dark-final.png`). At narrow sizes the parameter column scrolls to the lower effects while the plot and action buttons remain visible.

## Live Designer checks

[US-RXMER-LIVE-01](../../checklist.md#task-us-rxmer-live-01) implements [REQ-US-RXMER-LIVE-01](../../../requirements.md#req-us-rxmer-live-01) under the [live Designer architecture](../../../architecture.md#live-upstream-rxmer-editing). The [Designer](../../../../apps/qt/qml/upstream/UpstreamRxmerDesignerDialog.qml) lets engineers edit throughout the native calculation. The [shell adapter](../../../../apps/qt/qml/shell/directions/DirectionShellHost.qml) returns live validation to the editor and preserves the popup for an explicit export failure.

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml` — exit 0 — 29 [Designer tests](../../../../apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml) passed.

Executed: `qmltestrunner -input apps/qt/tests/shell/tst_shell_host.qml` — exit 0 — 15 [shell-host tests](../../../../apps/qt/tests/shell/tst_shell_host.qml) passed.

Both suites ran on 2026-12-02 against the working tree based on `e2e6f6c3` using Qt 6.8.3 offscreen with the software renderer and Fusion controls. Cases cover keystrokes during a native calculation, incomplete input, worker rejection, retries after correction, retained curves, an identical request reopened under a new token, and Apply, Save and Cancel. The shell suite emitted two focus warnings in its existing contextual-keyboard-help case. Local test logs are `qml-designer.log` and `qml-shell-host.log` under `docs/development/local/ui-review/rxmer-live/`.

The native debug Workbench with the current Rust adapter loaded the working-tree QML using `--ofcfg-review` and `--review-source-qml`. The [review probe](../../../../apps/qt/qml/validation/ConfigurationGridProbe.qml) clicked the tilt control and waited for the visible native curve to differ from the baseline. Four inspected renders, together with their JSON logs, are under `docs/development/local/ui-review/rxmer-live/`.

| Workbench | PNG | Visual and native check |
| --- | --- | --- |
| Full-width IUC 9, 50 kHz, source 1 | [Loaded curve](../../../images/workbench/upstream-rxmer-designer-loaded-dark.png) · `grid-upstream-designer-loaded-50-dark-current.png` | 1600×900 dark. All 1,896 readings from carriers 76–1971 fit. The chart spans 85.600–180.350 MHz. |
| Same source with tilt enabled | [Edited curve](../../../images/workbench/upstream-rxmer-designer-dark.png) · `grid-upstream-designer-loaded-effects-dark-current.png` | 1600×900 dark. The solid curve updates below the dashed original as frequency increases. Save, Apply and Cancel remain visible. |
| Full-width IUC 9, 25 kHz, source 1 | `grid-upstream-designer-loaded-25-light-narrow-current.png` | 960×640 light. All 3,792 readings from carriers 152–3943 fit. The chart and its footer remain visible while the parameter column scrolls. |
| Basic mixed, 50 kHz without loaded RxMER | [CMTS default](../../../images/workbench/upstream-rxmer-designer-cmts-default-dark.png) · `grid-upstream-designer-fallback-dark-current.png` | 1600×900 dark. The CMTS default extends across carriers 74–553 and preserves the interior exclusion. |

Executed: `python3 tools/validation/qt_api_boundary.py --final` — exit 0 — verified zero direct scientific dependencies.

Executed: `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — 55 traceability tests passed.

This QML change reuses the accepted Rust operation and saved-project contract. Scientific, Python wheel, packaging and release suites are outside its validation scope.

## Configured grid ownership

[US-RXMER-VIEW-01](../../checklist.md#task-us-rxmer-view-01) enforces the [CMTS Designer grid contract](../../../requirements.md#req-us-rxmer-design-02). The native draft supplies the grid and CM identity to preview and application. Loaded captures retain their own source contract. Standalone designs retain explicit geometry.

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml` — exit 0 — all 30 cases passed, including read-only CMTS coordinates, editable level, live curves, loaded capture behavior and Save/Apply request identity.
