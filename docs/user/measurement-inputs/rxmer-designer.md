# RxMER Designer

This guide describes the **Downstream** Designer. The
[Upstream RxMER Designer](../upstream/synthetic-rxmer.md#upstream-rxmer-designer)
uses CMTS file metadata and OFDMA grids; it has no PLC region or PLC controls.

Open **RxMER → RxMER Designer**. With an accepted profile, start from
loaded captures or choose **New flat sequence**. The flat sequence uses the exact
profile grid and keeps excluded carriers unavailable. Its profile epoch is only
an association anchor; it is not a measured acquisition time.

![Imported downstream RxMER with PLC shading and a 256-QAM reference at 24.07 dB](../../images/workbench/rxmer-designer-dark.png)

The preview shows the Designer's starting-variation and frequency-effect controls.
The controls obtain recipe limits from the public Rust backend. If that report is
unavailable, Apply, Save, value-edit addition and effect stepping are disabled.
Rust validates all typed values before generating or staging captures. Reopening
and changing a recipe always derives from its original baseline.

## Starting values and random variation

Choose **New flat sequence**, set **Flat RxMER (dB)** (for example 43), then
enable **Random variation**. Set **Std deviation (dB)** to 1.5 and choose a
**Random seed**. The small stacked arrows adjust deviation by 0.5 dB; the text
field also accepts fractional values. Deviation is bounded to 0–20 dB and the
seed is an integer from 0 through 4294967295.

Each subcarrier receives an independent normal offset with the same distribution
across the entire channel. There is no frequency weighting or smoothing:

$$
R_k = B_k + \sigma Z_k, \qquad Z_k \sim \mathcal N(0,1).
$$

Here B is the flat starting level, sigma is the standard deviation in dB,
and Z is an independent standard-normal draw. A 43 dB baseline and 1.5 dB
deviation produce scatter around 43 dB. A later 33 dB notch lowers that scatter
to approximately 10 dB without changing its offsets. These are synthetic RxMER
values, not waveform-time noise; the channel simulator separately generates
signal noise from the resulting RxMER. The sample mean need not equal 43 exactly.

**Imported captures** disables random variation and its controls, using existing
captured values as the starting point. It does not flatten or randomize imports.
Other effects remain available. Switching back to a new flat sequence retains
the current random-control draft. Random variation applies to all newly generated
captures; each capture has its own seeded pattern. The same seed, settings and
capture index reproduce the same pattern on preview, Apply, Save and reopen.
Missing samples remain missing without shifting the pattern on other carriers.

```mermaid
flowchart TD
    A[Choose baseline] --> B{Source}
    B -->|New flat sequence| C[Set capture count and flat RxMER]
    C --> D[Optional random variation: deviation and seed]
    B -->|Imported captures| E[Use existing values; random controls disabled]
    D --> F[Optional tilt: direction and dB]
    E --> F
    F --> G[Optional ripple: depth and spacing or echo helper]
    G --> H[Optional notch: center, width, depth and edge]
    H --> I[Optional exact value replacements]
    I --> J[Preview capture and chart]
    J --> K[Apply to stage, Save binary or JSON, or Cancel]
```

## Frequency effects

Enable the effects you need. When **RxMER tilt** is unchecked, its value,
arrows, direction button and capture-range controls are disabled. Their settings
are retained and restored when you check it again. With tilt enabled, the text box remains
editable; the small **▴ / ▾** buttons are stacked beside it, with increase
on top and decrease below. Either arrow or the field’s Up/Down keys adjusts
the current value by exactly **1 dB**.
Fractional typed values remain supported. Steps beyond ±60 dB or from invalid
text are disabled. Press the **Low → High / Low ← High** button before the
field to reverse the tilt direction
by changing its sign: **−5 dB ↔ +5 dB**. Positive tilt raises the high-frequency
edge; negative tilt lowers it. The arrow points toward the higher MER edge.
The direction button preserves magnitude, capture scope and zoom,
and is disabled for zero or invalid text.

Ripple and notch fields use the same small stacked **▴ / ▾** controls.
Ripple peak-to-peak and notch depth step by **1 dB**; crest spacing and notch
center, width and edge step by **1 MHz**. Direct fractional entry and the
field’s Up/Down keys remain available. Arrows are disabled until the effect is
enabled, and cannot step outside valid bounds. Crest-spacing arrows are inactive
when the echo-distance helper is selected. A notch must remain inside the
capture frequency range, with edge width no greater than half its total width.
Changing a field preserves the capture range and chart zoom. With larger fonts
or a narrow editor, notch controls stack one label/field/arrow group per row so
the arrows remain inside the visible editor.

The preview overlays the original dashed curve and
the designed solid curve on the same RxMER axis. A single shaded **PLC** region
runs from the first to the last PLC carrier in the accepted modulation profile.
The main RxMER chart uses the same region, clipped when zoomed. At full span,
a narrow PLC may cover only one or two pixels. Press **Zoom to PLC** in either
view to frame it with nearby carriers. Scroll over the chart to zoom around the
pointer, drag horizontally to select a range, or focus the chart and use **+ / −**.
**Full Span** or **Home** restores the whole frequency band. The Designer keeps
zoom when changing capture or effect controls. The first/last PLC frequency
readout is below the chart; shading and border lines retain their true positions.

![RxMER Designer zoomed to the PLC region](../../images/workbench/rxmer-designer-plc-zoom-dark.png)

No PLC region is guessed from the RxMER shape; a missing or incompatible profile has no overlay.

| Control | Effect |
| --- | --- |
| RxMER tilt | Signed high-edge minus low-edge change in dB, anchored at the low edge. |
| Ripple | A cosine-shaped MER change with independent peak-to-peak depth and crest spacing. |
| Echo-distance helper | Suggests crest spacing from distance and cable velocity factor under a round-trip cavity assumption. It does not determine depth or phase. |
| LTE / 5G-style notch | Reduces MER within a center/width band, with flat interior and optional raised-cosine edges. It does not generate a cellular RF waveform. |
| Replace subcarrier values | Sets a final MER value at one exact carrier-center frequency or an inclusive frequency range. Missing samples remain missing. |

Tilt, ripple, notch and value replacements each have their own **Capture range**. Leave it unchecked for all captures.
Check it for one-based inclusive first/last capture numbers. Equal numbers select
one capture. For example, **10 to 20** of 50 affects exactly 11 captures. These
capture numbers are separate from subcarrier frequencies. Move **Preview capture**
to inspect the sequence and use the timeline to see where each effect applies.

Effects apply in order: random variation, tilt, ripple, notch, then listed value replacements.
The supported limits are 256 captures, 4 million values, 32 value ranges, ±60 dB tilt,
0–60 dB ripple/notch depth and final MER −30 through 120 dB. Invalid combinations
reject without clipping or changing original input files. Hover or focus known
recipe errors for help; click or press Enter/F1 to open the offline FAQ.

![Main RxMER chart with the same PLC region and zoom controls](../../images/workbench/measurement-mouse-zoom-dark.png)

**Apply** builds the designed collection on a cancellable Rust worker and stages
it in Capture Configuration. Progress counts completed captures. Then select the
captures and playback mode, check the workbench capacity guidance, and press the
parent **Apply** to accept them for simulation. A generated sequence defaults to
Replay · hold; its interval may need reducing to fit the configured observation
window. The Designer never bypasses association, grid or playback validation.

**Cancel** or X discards the Designer operation. Parent Cancel preserves the
previously accepted measurements. Workbench Save embeds designed envelopes,
original capture bytes or synthetic templates, and the recipe. These are
MERLIN-specific JSON records, not new PNM binary captures. Reopening a coherent
designed collection restores its recipe and original baselines, so repeated Apply
does not compound the edits. Reordered or mixed recipes start a fresh recipe
against their retained baselines.

The distance helper uses `spacing = 299792458 × VF / (2 × distance_metres)` in Hz,
rounded to integer Hz. The round-trip assumption follows the echo-cavity discussion
in [CableLabs PNM Guidelines, pp78–80](https://account.cablelabs.com/server/alfresco/4f3782eb-a1d7-4398-bc21-6d12bb70f915#page=78).
Ripple depth depends on noise placement and cannot be inferred from spacing alone.
These controls edit an RxMER residual profile; the
[measurement channel](../channel-measurements.md) converts the resulting total
MER to residual error power once. They do not estimate a complex channel response.

## Save designed captures

Choose **Save** in Designer. In the popup, select **Preview capture**, **All
captures**, or an inclusive **Capture range**, then choose a format:

- **PNM binary** opens the native file manager for a `.bin` destination. Values
  round to the nearest 0.25 dB, with half steps upward. Values outside 0–63.5 dB
  block this option unless you explicitly enable **Clamp to PNM range**. Review
  the rounded/clipped counts and maximum change before saving.
- **JSON** opens the native file manager for a `.json` destination. This is
  decoded PNM-compatible JSON retaining full-precision finite values and missing
  readings as `null`. It never rounds or clamps, including when binary export
  would exceed its range. It can be opened again as an RxMER capture.

Both save the **full original subcarrier grid**, regardless of chart zoom, and
preserve device/channel identity, capture time and missing readings. Saving
neither applies the draft nor starts simulation. It leaves the Designer open.

![Save format and capture scope](../../images/workbench/rxmer-designer-save-dark.png)

For a collection, the native file manager selects a parent folder. MERLIN creates
a new subfolder with numbered capture files and `merlin-export.json`. A single
file receives a `<filename>.merlin.json` provenance sidecar. Keep these manifests
with the captures: they label generated data as synthetic/designed, record source
hashes, recipe, selected positions and output hashes. JSON additionally includes
an embedded generated-data label and source provenance; it is not a raw modem
measurement. Existing files and folders are never overwritten.

Conversion, validation and saving run in Rust with capture progress and
cancellation. Both Designer and the reusable crate independently guard export.
Invalid metadata, nonfinite values or excessive work block either format. The
same 256-capture / four-million-value application limits apply. **Cancel** or X
cancels the save operation without changing source files or accepted inputs.
A native chooser must be dismissed separately if it is already open.

PNM output supports file format 1.0 and 25/50 kHz grids. The field contract uses
DOCSIS 3.1 CM-OSSI I27 D.2.8/Table 68 text evidence and the pinned Apache Rust
reader's byte order; no DOCSIS 4.0 format equivalence is claimed. See the
[export design and validation](../../development/features/rxmer-designer/pnm-export-plan.md).
Workbench **Save** remains the editable recipe/baseline record described above.

## Use a designed capture from Rust or Python

The [designed-RxMER example collection](../../../examples/measurements/downstream/rxmer/designer/README.md)
contains an exported PNM binary and its unchanged recipe/provenance sidecar.
Matching [Rust and Python API examples](../../../examples/api/README.md#custom-designed-rxmer)
load that binary, discover all profiles from its compatible modulation-profile
capture and explicitly run each one. They use the encoded values directly;
they neither reapply the recipe nor start simulation while loading. Native
binary loading does not automatically read the sidecar, so keep it alongside
the binary to preserve the synthetic-origin declaration and design settings.

The Basic Rust API exposes `RxMerDesign::limits() -> RxMerDesignLimits` through
`merlin::downstream::inputs`; the Basic Python API mirrors it as
`merlin.downstream.RxMerDesign.limits() -> dict`. This passive report names the
existing MER, collection/value/edit, variation, tilt/ripple/notch and echo-distance
bounds, with units in the field names. It starts no design or simulation and
changes no validation rule. Returned native dictionaries are independent copies.
The Designer collection-value ceiling is separate from playback and UI budgets.

### Compare configured profiles with RxMER

Open **RxMER Designer** and check the desired **OFDM Profiles**. The selected
transmit profile is visible initially. Read the profile steps on the same dB scale as RxMER. The right-hand labels identify the modulation at its ideal Shannon minimum.
Protected and excluded carriers interrupt the modulation line. Zoom to inspect
alternating MainModulation and SkipModulation carriers. Hover over a carrier
to read its identity, original and designed RxMER, and the selected loadings.
The original and designed checkboxes control their traces independently.

A standalone flat design uses the default synthetic downstream grid. Opening
an imported source preserves its own grid and original data. Incompatible CM,
channel or tuning identities suppress the affected overlay. Apply in the
measurement editor still performs the normal association checks before use.


In this wizard-created profile, the selected span alternates 1024-QAM and
64-QAM. At full span, several adjacent carriers can fall in the same pixel.
Zoom into the band to inspect each step and its original carrier center.

![Downstream Designer showing the ideal minima for adjacent 64-QAM and 1024-QAM skip assignments](../../images/workbench/rxmer-designer-skip-loading.png)
