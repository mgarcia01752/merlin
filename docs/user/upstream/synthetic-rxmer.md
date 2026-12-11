# Synthetic CMTS RxMER

Generate offline upstream RxMER files in the CCAP-OSSI format using native Rust
or the installed native Python package. Generation creates data for testing;
it does not contact a CMTS, perform averaging or run a PHY simulation.

The [bundled requests and outputs](../../../examples/measurements/upstream/rxmer/generated/README.md)
cover both 25 kHz and 50 kHz carrier spacing. Each output directory contains:

- `synthetic-cmts-rxmer.bin`: the standard binary input.
- `synthetic-cmts-rxmer.bin.merlin.json`: synthetic origin, original request,
  decoded metadata/readings, conversion counts and the binary SHA-256.

Keep the sidecar with the binary. The standard binary header has no field that
distinguishes generated data from a field measurement.

## Export the configured measurement from a workbench

Open a saved upstream project, click **RxMER** on the canvas, then choose **Export PNM Binary**. If the project contains multiple captures, select an individual source on the left first. For a single source the effective view can export it directly. The file contains all represented carriers, including any unavailable positions outside the visible graph. You can export before pressing Start.

![Export PNM Binary in the configured upstream RxMER viewer](../../images/workbench/upstream-rxmer-input-dark.png)

Choose a new filename in the native save dialog. MERLIN writes the binary and a sibling named `<filename>.merlin.json`. Keep both files together. A name collision with either file prevents publication. Cancel returns to the graph.

The 25 and 50 kHz full-width masters reproduce their embedded synthetic PNM files byte-for-byte. An applied Designer edit exports the accepted readings with the original capture header, including after saving and reopening the project. IUC and payload changes do not alter those readings. The sidecar identifies the original and active inputs, quarter-dB readings, physical grid and checksum. If a model-only source needs wire conversion, the sidecar also identifies its synthetic metadata defaults and records rounding. For captures without a source-bound origin declaration, origin is recorded as unspecified.

The receiver’s **IUC Performance** instrument reports MER from a simulation run. The export button in **RxMER** always uses the configured impairment input. [Native export and validation](../../development/features/upstream-synthetic-rxmer/design.md#configured-source-export)

## Generate a file

From the MERLIN repository root, choose a new output directory whose parent
already exists. Both examples refuse to overwrite an existing directory,
including an empty one.

```bash
scripts/cargo-local.sh run -p pnm-input --example generate_upstream_rxmer --locked -- \
  examples/measurements/upstream/rxmer/generated/us-50khz.json \
  local/synthetic-rxmer-rust
```

With MERLIN's native wheel installed in your Python environment:

```bash
python examples/api/python/generate_upstream_rxmer.py \
  examples/measurements/upstream/rxmer/generated/us-50khz.json \
  local/synthetic-rxmer-python
```

Substitute `us-25khz.json` and a different new directory for the other spacing.
Both examples call the same Rust generator and print its provenance JSON.
If a write fails, a new incomplete directory may remain; success is reported
only after both files are written.

## Request and conversion

Use the versioned request format in the examples. Identity, timestamp, upstream
interface, RPD, CM MAC, Pre-Eq state, number of averages and physical grid are
explicit inputs. No identities or times are discovered automatically. An
integrated CCAP uses an all-zero RPD ID and port zero. Number of averages is
positive unsigned-byte metadata, not a claim that probes were executed.

The `values` object accepts either:

```json
{"kind":"flat","mer_db":35.0,"count":512,"missing_subcarriers":[160,161]}
```

or explicit contiguous readings, with `null` for an unavailable position:

```json
{"kind":"samples","readings_db":[23.75,null,35.0,63.5]}
```

Physical indices begin at `first_active_subcarrier`; missing positions stay in
the sequence. The extent must fit the selected 4096-carrier 25 kHz or
2048-carrier 50 kHz grid. The file stores a quarter-dB octet per position:
0–63.5 dB maps to 0–254, and 255 means unavailable. Values are rounded to the
nearest quarter dB, with positive half-ties rounded up. The default
`range_policy: "reject"` rejects finite out-of-range readings; explicit `"clamp"`
clips them and records the changes. Nonfinite values always reject.

Requests are limited to 256 KiB, sequences to 4096 entries, and CCAP identifiers
to 255 UTF-8 octets without embedded NUL. Unknown fields, unsupported request
versions, duplicate missing indices and invalid metadata reject through shared
structured API errors. No resampling, channel fitting or FEC is performed.

Rust owns `pnm_input::upstream::{SyntheticRxmerRequest, SyntheticRxmerValues,
SyntheticRxmerCapture}`. `generate(&request)` accepts typed inputs and
`from_json(&str)` is the bounded transport adapter. Python exposes
`merlin.upstream.SyntheticRxmerCapture.from_json(request)`;
`original_bytes()` and `to_json()` return owned binary/provenance results.

## Interpretation and parser follow-up

The file describes upstream probe RxMER at the CMTS receiver, associated with
the declared Pre-Eq state. It is not a physical-channel response H or a transmit
correction C. Generation alone does not admit a measured experiment: that still
requires the [explicit association contract](measurements.md).

The format authority is CableLabs `CM-SP-CCAP-OSSIv3.1-I18-200610`,
sections 7.3.2.5 and 7.3.5.5, Table 410. MERLIN generates major 2/minor 0
`0x504E4E69` with its existing explicit most-significant-octet-first profile.
The [design and validation record](../../development/features/upstream-synthetic-rxmer/design.md)
pins the source and distinguishes this adapter profile from unspecified
wire-convention assumptions.

The exported pair is available for a separate RAVEN application import and comparison. MERLIN verifies the binary with its bundled CMTS decoder.
The [upstream Designer extension](../../development/features/upstream-synthetic-rxmer/designer.md)
adds native editing separately from the original generator acceptance. The generated examples
are not field interoperability evidence and do not replace independent parser
test vectors.

## Designed CMTS RxMER

The Basic Rust API adds `SyntheticRxmerCapture::design(&request, &recipe)` and
`design_from_json(&str)`. The Basic Python API mirrors
`SyntheticRxmerCapture.design_from_json(request)`. Both use the same Rust effect
kernel for seeded variation, signed tilt, ripple, notch and exact value edits.
Upstream uses its physical OFDMA grid; there is no PLC region or PLC control.

The version-1 `merlin.upstream.rxmer-design` envelope contains `request` (the
existing explicit metadata/baseline) and `recipe`. See
[25 kHz](../../../examples/measurements/upstream/rxmer/generated/design-us-25khz.json)
and [50 kHz](../../../examples/measurements/upstream/rxmer/generated/design-us-50khz.json)
examples. Effects apply to the original requested values before quarter-dB
conversion. Each operation starts from the baseline, preserves gaps and records
the baseline/recipe alongside the generated binary's conversion summary.

Use the same examples with `--design`, choosing a new output directory:

```bash
scripts/cargo-local.sh run --release -p pnm-input --example generate_upstream_rxmer --locked -- \
  --design examples/measurements/upstream/rxmer/generated/design-us-25khz.json \
  local/designed-rxmer-rust

python examples/api/python/generate_upstream_rxmer.py --design \
  examples/measurements/upstream/rxmer/generated/design-us-25khz.json \
  local/designed-rxmer-python
```

`apply_to_configuration(document)` returns a new validated **synthetic** upstream
configuration using the actual exported readings and retaining other settings.
The grid must match and every scheduled carrier must have a value; existing
channel/Pre-Eq admission restrictions remain. The original document is unchanged,
and no simulation starts. This does not associate a measured capture. Saved
configuration JSON retains the materialized readings; retain the exported
sidecar separately for the original editing recipe and synthetic file metadata.

## Upstream RxMER Designer

Open an upstream workbench, click **RxMER**, then **RxMER Designer**. The editor
uses the downstream Parameter, Value and Unit layout. Enter a value or use
the adjacent arrows to step an effect. Compare the baseline and designed curves
on the same axes. The CMTS metadata fields describe the upstream capture.
There is no PLC shading, PLC zoom or downstream modulation-profile prerequisite.

When the project contains an RxMER, the Designer opens on its actual readings. A single source opens directly. When several sources contribute to playback, first select the individual source you want to edit in the RxMER viewer. The original source ID, physical grid and missing bins stay bound to the design.

![Seeded random variation on the loaded 25 kHz CMTS source with IUCs 9 through 13 overlaid](../../images/workbench/upstream-rxmer-designer-loaded-dark.png)

Enable an effect, type a value or use its step arrows. The solid curve updates automatically after a short pause in typing. For an exact carrier or frequency band, enter the bounds and replacement level, then choose **Add value edit** or **Update value edit**. **Apply** uses the edited source in this workbench. Other sources keep their original playback order and timing. Save the workbench to reopen the edit later. The measured project keeps its original capture bytes and records the derivative separately. **Cancel** discards the draft.

![Live random variation and tilt on a 50 kHz synthetic source with the ideal Shannon minima for IUC 5 and IUC 13](../../images/workbench/upstream-rxmer-designer-dark.png)

When the project has no configured RxMER, the Designer opens with a flat starting level across the entire CMTS channel. **Full Span** restores those endpoints after zooming. The Basic example below includes unused carriers and an interior exclusion. The gap remains visible.

![Flat 35 dB RxMER and two IUC references on the same dB axis, with gaps at excluded carriers](../../images/workbench/upstream-rxmer-designer-cmts-default-dark.png)

For a new design, choose **New flat sequence** or **Explicit readings**. With an accepted channel, the CMTS configuration fixes the spacing, first physical carrier, reading count, carrier-zero frequency, excluded carriers and assigned CM MAC. Change these in the CMTS configuration. You can still edit the RxMER level, per-carrier readings and effects. Explicit readings need one entry per channel position and a null at each excluded carrier. A standalone Designer lets you set your own grid. Use **CMTS Metadata and Advanced Inputs** for CCAP/CM/RPD
identities, upstream interface, epoch, Pre-Eq flag, averages metadata, missing
indices and explicit JSON values. MAC/RPD identities use colon-separated hex
octets; missing readings use JSON `null`. Metadata does not perform averaging or
claim a real acquisition.

Optional controls mirror the downstream effects: independent seeded random
variation for flat input or an individual loaded RxMER source (enable **Random variation**, then change **Standard deviation** or **Random seed** to update the curve), signed tilt, ripple with crest spacing or the echo
helper, notch center/width/depth/edges and exact value edits. Frequency fields use
MHz where labelled. Advanced exact edits retain the API's Hz fields. Each update
starts from the original baseline and preserves unavailable physical positions.

The dashed starting curve and solid designed curve share one axis and
show the measured source’s quarter-dB readings or the configured synthetic model’s native precision. Wheel zoom, drag selection and **Full Span**
operate on original physical records. You can keep editing while Rust calculates the curve.
**Apply** and **Save** become available when the latest valid edit finishes.
An incomplete field or rejected calculation leaves the last valid curve visible.
Correct the field to resume live updates.
The CMTS wire range is 0–63.5 dB; **Reject** reports out-of-range values, while
explicit **Clamp** records clipping in the sidecar.

**Apply** uses the exact captured upstream configuration draft and validates a
new synthetic target before adoption, preserving accepted runtime and receiver
observation settings. Grid/coverage/channel incompatibility,
stale drafts and Cancel preserve accepted settings. In a measured workbench, Apply validates a derivative against the specific
associated capture. Use **Start** to run the updated channel.

**Save** asks for a parent directory and creates the named new output folder with
the current design’s binary and provenance sidecar. Existing folders and files are
refused. A failed write can leave a new incomplete folder; success appears only
after both files are written. Closing the editor does not delete written files.
Workbench Save retains applied materialized values for Rust/Python use; save the
exported sidecar separately to preserve the editing recipe and CMTS file metadata.

### Inspect IUC modulation while editing RxMER

Under **OFDMA IUC Profiles**, check one or more advertised IUCs to show their
configured modulation before a simulation. The scheduled IUC is checked on
first use. Checking another IUC leaves assignment, scheduling and the draft
unchanged. In the [50 kHz mixed example](../../../examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json), IUC 13 stays at QPSK (4.77 dB) across its allocated carriers. IUC 5 steps from 16-QAM (11.76 dB) to 64-QAM (17.99 dB) or 256-QAM (24.07 dB) in its override regions. Use **Full Span** or zoom to compare default loading and minislot
overrides. Gaps indicate physical resources without payload modulation. Hover
over a carrier to distinguish excluded, unused and zero-loaded resources.

Read each IUC step on the RxMER dB axis. The step shows the ideal AWGN Shannon minimum for the gross bits per data cell. QPSK (2 bits) gives 4.77 dB and 16-QAM (4 bits) gives 11.76 dB. The measured or designed trace can lie above or below these levels. Coding overhead and modem implementation margin are excluded. **Original RxMER** and **Designed
RxMER** independently control the loaded-source and edited traces. Original
measurement bytes and metadata are preserved. A standalone design remains
editable without a CMTS profile overlay.
