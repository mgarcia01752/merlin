# RXMER-DESIGN-01: RxMER Designer

Status: implemented and locally validated on 2026-11-12.
See [validation](validation.md) and the [user guide](../../../user/measurement-inputs/rxmer-designer.md).

Add RxMER Designer to Capture Configuration. Imported originals are immutable.
Each designed capture is a versioned MERLIN JSON envelope containing its original
baseline (or a synthetic flat template), recipe and collection position. It is
not a PNM binary layout. Its derived hash/name/kind identify designed data; original
bytes, identity, grid and capture timestamps remain available inside the envelope.
WB persistence reuses the existing bounded original-file sections. Reopening the
Designer recovers baselines and a coherent recipe, never compounds prior Apply.
Designer Apply stages a parent draft; the parent Apply accepts playback normally.
Cancel/X at either level preserves the corresponding previous state.

Rust `signal_processing/rxmer_designer` owns signed MER tilt, magnitude ripple,
notch shapes, capture scopes, point/range replacement and distance/velocity spacing.
Edits are deliberate dB profile modifiers, not a physical echo or cellular waveform.
No phase input or VSWR-to-MER inference. Crest anchored at the first source-grid
frequency. Tilt then ripple then notch then explicit value edits is deterministic.
Each effect has independent one-based inclusive capture scope; frequency ranges
remain a separate physical-Hz domain. Missing/excluded samples remain missing.

Application limits: 256 captures, 4 million values, 32 value-edit ranges, ±60 dB tilt,
0–60 dB ripple/notch depth, and finite designed MER from −30 to 120 dB. No silent
clipping. Native envelopes and original payloads retain existing 16 MiB per-file /
64 MiB collection limits. Recipes and viewport requests are bounded. Batch staging
runs on a cancellable worker with actual completed-capture progress and atomic
adoption; original/session changes invalidate stale completion.

```mermaid
flowchart LR
  BASE[Original capture or flat DPD template] --> CORE[Shared Rust recipe]
  RULES[Frequency rules and capture scopes] --> CORE
  CORE --> PREVIEW[Bounded original/designed preview]
  CORE --> WORKER[Cancellable derived-capture staging]
  WORKER --> DRAFT[RxMER draft and existing selection/capacity checks]
  DRAFT --> APPLY[Parent Apply and WB persistence]
  APPLY --> RUN[Existing residual-power playback and actual FEC]
```

Source distinction: PHY 3.1 I20 §9.3.6 defines RxMER from equalized error power.
CableLabs CM-GL-PNM-3.1-V01-200506 pp78–80 describes noise-placement-dependent
RxMER ripple and echo-cavity spacing. Distance helper uses the SI light speed and
an explicit round-trip cavity assumption; depth remains a user-selected profile
edit. These are engineering controls, not a prescribed DOCSIS impairment model.

PLC overlay: one continuous shaded frequency region from the first to the last
PLC carrier in the accepted modulation profile, rather than separate carrier
marks. Shared Rust annotation clips it to zoom and omits incompatible sources.
The main RxMER chart, capture animation and Designer all use that helper.

Validation: independent numerical anchors; scope boundaries 10–20 of 50;
missing/gap preservation; invalid ranges and bounded work; repeatability; original
and derived provenance; cancellation/stale-result safety; WB roundtrip; actual
residual playback/FEC; Qt checks, native dark/light interaction and guide captures.

## RXMER-DESIGN-02: zoom and visible PLC context

Add shared wheel/drag/keyboard navigation to Designer previews, Full Span and
Zoom to PLC actions to both RxMER views, and a Rust-formatted first/last PLC
frequency readout. Rust clips and decimates both original/designed curves onto
one requested source window and shared vertical scale. Capture/effect changes
retain zoom; reopening resets it. The PLC shortcut frames the actual profile
region with bounded context; shading retains its true width. Slightly stronger
fill and endpoint borders improve visibility at full span without widening data.
Validate clipped curves, out-of-range requests, shortcut bounds, persistent zoom,
Full Span and native narrow-PLC rendering. No scientific recipe changes.

## RXMER-DESIGN-03: one-dB tilt controls

Keep the editable signed tilt field and add shared compact up/down action buttons.
Each enabled click or Up/Down key in the field changes the draft by exactly 1 dB
and refreshes the preview. Preserve fractional typed values and zoom. Disable
steps from invalid text or beyond the existing ±60 dB limits; Rust remains the
scientific validation authority. Verify typed values, both directions, keyboard,
boundaries and invalid drafts, then rebuild the native UI and update its capture.

## RXMER-DESIGN-04: low-to-high button order

Order the tilt actions left to right as decrease (↓), then increase (↑), next
to the editable value. This is a presentation ordering change. Verify both
controls remain connected to their signed 1 dB actions and rebuild the UI.

## RXMER-DESIGN-05: reverse tilt direction

Add an explicit Flip action beside the editable value and 1 dB controls. It
negates a valid nonzero draft tilt (−5 ↔ +5 dB), refreshes the current preview,
and retains magnitude, capture scope and zoom. Disable it for zero or invalid
text. Existing Rust recipe validation and low-frequency anchoring remain the
scientific authority. Verify both directions, fractional magnitude, bounds,
keyboard activation and retained zoom; rebuild and capture the native window.

## RXMER-DESIGN-06: disable inactive tilt controls

Gate the tilt value/action row and capture scope on the RxMER tilt checkbox
in RxmerDesignerDialog.qml. Dim inactive controls, preserve their draft values
and keep Ripple and Notch independent. Guard stepping while tilt is off.
Verify default disabled state, mouse toggling, retained values/scope and preview
omission/restoration in QML; rebuild and inspect the native window. Scientific
validation, persistence and Rust ownership remain unchanged.

## RXMER-DESIGN-07: direction button replaces tilt label

Replace the High − low edge label and separate Flip action with one compact
direction button before the signed dB field. Display Low → High for positive
values and Low ← High for negative values, pointing toward the higher MER edge.
Clicking reverses the sign without changing magnitude, scope or zoom. Retain
the signed field, dB unit, step actions and unchecked/invalid/zero guards. QML
owns this presentation; Rust recipe semantics remain unchanged. Verify labels
and keyboard/mouse reversal, rebuild and update the native guide capture.

## RXMER-DESIGN-08: compact stacked tilt arrows

Replace the two side-by-side shaft-arrow actions with a compact vertical column
of small triangle arrows beside the dB field: increase above decrease. Reuse
WorkbenchActionButton, retaining object names, one-dB handlers, focus/tooltips,
text entry and all existing enable/boundary guards. Keep the column close to
the field and within the original row height. Verify the existing Designer
interaction tests, narrow layout and dark/light appearance, rebuild the native
application and refresh the dark user-guide captures. No Rust recipe changes.

Validation: the full Qt helper passed formatting, Clippy, all 80 adapter tests
(54.32s), the native build and 72 QML checks (16.082s). The focused Designer
suite passed 9 checks, including vertical alignment and the original input,
keyboard, bounds and disabled behavior. Native VM dark/light inspection
confirmed readable small triangles; mouse clicks changed -4 to -3 and back
to -4 dB. Refreshed the normal/PLC-zoom dark guide captures. Review used owned
application instances and isolated preferences; the existing user app was
preserved. No core signal-processing or recipe behavior changed.

## RXMER-DESIGN-09: ripple depth and spacing steppers

Reuse the compact stacked triangle controls for ripple peak-to-peak depth and
explicit crest spacing. Steps are 1 dB and 1 MHz respectively; retain fractional
text entry, Up/Down keys, capture scope and zoom. Extract the existing visual
stack as a local inline component so tilt and ripple share dimensions, theme,
focus and tooltip behavior. New step guards require enabled Ripple and valid
current/next values within the existing Rust recipe domain. The spacing control
is inactive in echo-distance mode. Rust remains the admission authority. Validation is recorded below alongside
RXMER-DESIGN-10.

## RXMER-DESIGN-10: notch field steppers

Apply the same shared stack to center, width, depth and edge. Frequency steps
are 1 MHz; depth steps are 1 dB. Keep fractional editing and keyboard stepping.
Guard the proposed notch against existing Rust bounds: its band stays within
the capture grid, edge is at most half the width, and depth is 0–60 dB. Zero
edge is allowed. Disabled effects retain their drafts. No numerical model or
recipe schema changes. Cover bounds, scope and zoom in QML and inspect native
dark/light rendering alongside RXMER-DESIGN-09.

Validation for RXMER-DESIGN-09/10: Qt formatting, Clippy, native build, all
80 adapter tests (63.90s) and all 74 QML checks (19.383s) passed. The focused
Designer suite passed 11 checks (1.140s), covering fractional and keyboard
steps, disabled guards, notch band/edge limits, capture scope and zoom. Native
VM dark/light inspection confirmed all stacks fit within the existing left
column. Native mouse stepping exercised ripple and all four notch fields;
normal and PLC-zoom dark guide images were refreshed. Isolated review app
instances were closed without applying drafts or changing user preferences.
Qt owns these edit conveniences; Rust recipe admission and numerical models
are unchanged, so no architecture ownership change was needed.

## RXMER-DESIGN-11: binary and JSON save

The [save design](pnm-export-plan.md) records format evidence, conversion policy,
metadata/provenance, limits and publication behavior. Designer **Save** opens a
popup with preview/all/range scope and **PNM binary** / **JSON** actions, followed
by the native file manager. JSON retains finite precision and nulls; PNM uses
explicit quarter-dB rounding and reject/clamp policy. A binary range error does
not block JSON. The stable range diagnostic links to the offline FAQ.

`pnm-input::rxmer_export` owns both encoders and create-new publication. Qt's
Rust worker materializes a complete immutable recipe snapshot without applying
it; preflight controls both buttons and the crate revalidates at save. QML owns
only controls, progress and returned summaries. Python methods reuse the same
crate operation with structured errors and detached interpreter lock. Source
bytes, exact grids, null positions, identity and timestamps remain unchanged.

Single-file save publishes sidecar first, data last, cleaning its own sidecar on
failure; two paths cannot be one portable atomic operation. Collection save uses
no-replace directory publication on Linux/Windows. See the save design for crash
and native-picker cancellation boundaries and unverified platforms.

Validation: all 547 Rust tests, 82 Qt adapter tests and 76 QML checks passed;
workspace/binding/Qt formatting and Clippy passed. Native dark/light, actual
single JSON/binary and two-capture collection saves, and installed viewer decode
were verified. Python export/lifecycle/selection parity passed with a rebuilt
local cp310 Linux wheel. See [validation](validation.md#rxmer-design-11-binary-and-json-save)
for timings, evidence boundaries and unverified targets.

## RXMER-DESIGN-12: font-aware notch field layout

Release v0.3.0 Windows QML testing failed the notch width mouse step (10 remained
10 instead of 11). Reproduced locally with an 18 px dialog font: the six-column
notch grid extends its width arrow beyond the clipped 400 px editor. Preserve
all validation and actions. Measure the two groups from label/field/arrow widths
and grid spacing, then select six columns only when they fit; otherwise use
three columns, one label/field/arrow group per row. Test the actual mouse actions
and clip bounds at a larger font as well as the existing normal-font sequence.
Run native Qt checks and retain layout screenshots. Scientific behavior is unchanged.

The effects column is explicitly sized from ScrollView.availableWidth. Reflow
uses that available width rather than the grid's own implicit width, avoiding a
self-constraining layout. Regression coverage checks a 12 px font in a 600 px
editor (six columns) and an 18 px font in a 350 px editor (three columns), then
verifies visible arrow bounds and mouse steps on all four fields.

## RXMER-DESIGN-13 — Flat-baseline random variation

Add optional independent Gaussian dB offsets before frequency effects, only for
new flat sequences. Existing imported baselines remain unchanged by this option.
Rust owns validation and seeded ChaCha8/StandardNormal generation; QML presents
an enable checkbox, standard deviation (default 1.5 dB) and seed (default 41).
Use a separate stream per capture and consume one draw per grid position,
including missing positions, so gaps do not shift later offsets. Persist the
recipe in existing designer envelopes. No simulation RNG is consumed.

Flow: baseline choice → flat + optional random variation / imported unchanged
→ tilt → ripple → notch → explicit value replacements → preview → Apply/Save.
Seeded preview, export and reopening must reproduce identical values. Existing
recipes default to no variation. Reject nonfinite/out-of-range deviation,
imported recipes with variation, and out-of-range output without clipping.
Test reproducibility, missing-value alignment, moments, notch offset preservation,
source guards, QML controls and native screenshots. This is synthetic RxMER
variation, not an RF waveform or a calibrated model of field variability.

Implementation and local validation are complete; see [validation](validation.md#rxmer-design-13-seeded-starting-variation) and the [user workflow](../../../user/measurement-inputs/rxmer-designer.md). Random dependencies are shared by the numerical Designer even in analysis-only builds; Qt remains optional.

### Modulation overlay owners

[Architecture](../../../architecture.md#rxmer-designer-modulation-overlays) · [Requirement](../../../requirements.md#req-rxmer-overlay) · [Reuse assessment](../../checklist.md#task-rxmer-overlay-a)

The downstream profile catalog exposes resolved source frames, identifiers, grid and per-carrier roles. The current downstream Designer requires an accepted profile even for its synthetic baseline. A standalone baseline therefore needs a real measurement grid or an explicit independent grid. Upstream configuration exposes original minislot starts, width and loading for every advertised IUC. The existing upstream Designer already supports an independent flat grid. Post-run performance views depend on receiver observations and cannot supply a pre-run inventory. Both directions already project before/after measurements into MeasurementPlot. Keep visibility outside the workbench document and use each direction's existing admission path. No PHY algorithm or wire parser changes are required.

Executed: `git diff --check` — exit 0 — passed. Reviewed the native profile catalog, upstream minislot and CMTS grid, both Designer bridge paths and MeasurementPlot. Projection, interaction, persistence and native screenshot acceptance remain pending.

### Modulation overlay milestone B

[RXMER-OVERLAY-B](../../checklist.md#task-rxmer-overlay-b)

Executed: `scripts/cargo-local.sh test --release --manifest-path apps/qt/Cargo.toml --locked modulation_overlay` — exit 0 — both native adapter tests passed. Compared the per-bin projection with the accepted DS catalog and upstream minislot owner. A changed upstream RF origin disabled the overlay. The optimized desktop build also passed.

### Modulation overlay milestone C

[RXMER-OVERLAY-C](../../checklist.md#task-rxmer-overlay-c)

Executed: `qmltestrunner -input apps/qt/tests/tst_rxmer_designer.qml` — exit 0 — 23 QML checks passed. The optimized native Designer suite passed 37 cases, including independent flat/imported sources and original bytes. Inspected native captures of the imported four-profile project, the eight-profile synthetic project and its mixed MainModulation/SkipModulation assignments with all profiles selected.

### Modulation overlay milestone D

[RXMER-OVERLAY-D](../../checklist.md#task-rxmer-overlay-d)

Executed: `qmltestrunner -input apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml` — exit 0 — 31 upstream checks passed. Reviewed one and multiple IUCs, imported 25/50 kHz measurements and the minimum window at 150% scaling. Three native projection/association checks and 24 downstream QML checks passed. Full desktop regression belongs to milestone E.

### Modulation overlay milestone E

[RXMER-OVERLAY-E](../../checklist.md#task-rxmer-overlay-e)

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — 3 centralized gates passed. The Qt gate passed 734 Rust and 641 QML cases, with two opt-in Rust jobs ignored. Native Linux wheel checks passed in both directions. See the [scientific and native review evidence](validation.md#configured-modulation-in-the-rxmer-designers).

### Shared Shannon reference

Both Designers, DS Profile Performance, US IUC Performance and its comparison view
use the same Rust capacity bound for the gross modulation loading of a data cell.
An ideal complex AWGN channel has spectral efficiency $b = \log_2(1+S/N)$.
At 35 dB RxMER, a 16-QAM step stays at 11.76 dB even when it is the only
checked modulation. The bound omits coding overhead and receiver margin.
Gaps represent carriers without a positive data loading. The comparison uses
each run's original loading. QML controls selection, labels and pixel mapping.
See the [architecture](../../../architecture.md#rxmer-designer-modulation-overlays),
[acceptance](validation.md#shannon-minimum-overlay) and
[MIT digital communications notes, chapter 3](https://ocw.mit.edu/courses/6-451-principles-of-digital-communication-ii-spring-2005/cc4381c9d29759cab78daa5bd1405664_chap_3.pdf).
