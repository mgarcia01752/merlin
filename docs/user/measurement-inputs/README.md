# PNM measurement inputs

Drop a **Modulation Profile**, **CM RxMER** or **DS Channel Estimation** file onto the Downstream canvas. MERLIN checks the modem, channel, frequency grid, coverage and applicable time tolerances before adding each file. [Drop measurement files](../workbench.md#drop-measurement-files).

You can also create one synthetic downstream modulation-profile PNM with up to eight profiles in the CMTS wizard. [Design, review and export](../workbench-configuration.md#build-a-downstream-profile-without-a-capture)

Browse the [downstream OFDM fixtures](../../../examples/measurements/downstream/README.md) for CM RxMER, channel estimates and profiles. For CMTS RxMER and CM Pre-Eq, see the [upstream OFDMA collection](../../../examples/measurements/upstream/README.md).

## Native binary measurements

Ideal runs need only transmission settings. For measured runs, the desktop and
[native Rust and Python interfaces](../api/input-admission.md) can read supported
binary captures directly. The bundled **RAVEN Rust library** owns binary
encoding, decoding and typed codec structures. **MERLIN** checks admission
and association, models the channel, runs the PHY and reports results.
No external decoder process or RAVEN application installation is required.

| Capture | What it supplies | What to check |
| --- | --- | --- |
| Downstream modulation profile (PNN10) | Bit loading and skipped carriers | Match the applied profile, occupied spectrum and grid. |
| CM RxMER (PNN4) | [Residual error power](../impairments/rxmer.md) per carrier | Preserve missing readings. Apply the total residual once. |
| DS channel estimate (PNN2) | [Normalized complex response H](../impairments/channel-response.md) | Keep the supplied response distinct from a receiver estimate derived from pilots. |
| CMTS OFDMA RxMER (PNN105) | Upstream observations in quarter-dB steps | Associate the UCD, modem, grid and capture interval. A missing reading (255) cannot supply a noise value. |
| CM current Pre-Eq (PNN6) | Applied s2.13 transmit correction bank | Identify the bank and activation symbol. The bank alone cannot establish physical H. |
| CM last update (PNN7) | s1.14 update coefficients | Retain the base bank, operation, application status and corresponding probe. |

[Upstream admission](../upstream/measurements.md) separates inspection from
simulation. Retain original bytes, hashes, timestamps and gaps. For Pre-Eq
1.x with a nonzero minor, MERLIN uses a bounded compatibility reader and
preserves the original version. Keep [synthetic CMTS files](../upstream/synthetic-rxmer.md)
with their provenance sidecars. A binary header alone cannot establish field origin.

Binary export covers supported downstream modulation profiles and RxMER and
synthetic CMTS RxMER. The [codec checks in the source tree](../../development/features/raven-upstream-rxmer/validation.md#execution)
reconstruct all six families in memory and compare binary, typed and codec JSON
round trips. These checks do not imply public export of channel estimates or
Pre-Eq, or acceptance on every consumer and platform.

## Downstream JSON import

The separate [CLI import path](../impairments/pnm-import.md) takes decoded
analysis JSON for the three downstream captures. INPUT-02 revision 1 accepts
declared producers 0.3.6, 0.8.8 and 1.0.0. Keep analysis JSON separate from internal
lossless codec JSON and saved workbench documents. Rust callers can construct
typed scenarios directly. The diagram illustrates the external conversion
option and its original uniform 256-QAM example.

```mermaid
flowchart LR
    FILES["PNM binaries"] --> DECODE["External pnm-decode"]
    DECODE --> JSON["Current decoded JSON"]
    JSON --> IMPORT["Rust importer / import-pnm CLI"]
    IMPORT --> SCENARIO["Validated scenario types"]
    RUST["Direct Rust caller"] --> SCENARIO
    SCENARIO --> ANALYSIS["Existing scenario analysis"]
    SCENARIO --> CHANNEL["Selected uniform256-QAM measured waveform simulation"]
```

CLI scenario inputs use this repository's own schema. The
[import-pnm command](../impairments/pnm-import.md) converts decoded captures;
[impaired channel requests](../impairments/experiments.md) select an imported
frame/profile/response explicitly. The supported measurement-driven path uses
the applied profile, temporal frames and actual FEC outcomes; see the
[MODEL-06 record](../../development/features/pilot-channel-estimation/implementation.md).
The [input boundary](../../development/checklist.md#task-input-02) records supported
parser versions and provenance; it does not imply support for arbitrary formats.

The [single-channel demo](../../../examples/measurements/downstream/single-channel/README.md)
provides all three decoder outputs and reproducible synthetic RxMER variants,
including the [LTE downlink ingress approximation](lte-ingress.md).
The sanitized modulation_profile.bin is also tracked for the Qt DPD importer;
other original binary copies stay in ignored local development storage. Each source
has a separate timestamp and provenance; the demo does not establish simultaneous
conditions. Imported measurements must preserve grids, nulls and source identity,
and use an explicit association policy rather than rewriting mismatched headers.

Fixture preparation owns only offline test-data generation. It does not parse PNM
binaries, expand profiles, simulate impairments or duplicate a production importer.
The Rust example uses deterministic dB reductions or the shared Rust LTE-inspired
linear-power model and preserves the decoder's document shape. Its precheck rejects
identity/grid/coverage mismatches without changing headers. No extra thermal floor
is added; derived RxMER represents the total residual to apply once later. Review
the demo's provenance before using these inputs as evidence.

The Qt [DPD profile-file dialog](modulation-profile.md) additionally accepts the
binary modulation-profile capture directly through a pinned in-process Rust
decoder. The CLI three-capture importer continues to consume decoded JSON.

The native [RxMER Designer](rxmer-designer.md) creates clearly labeled designed
copies or synthetic flat sequences, with per-effect capture scopes and a shared
original/designed preview. Both RxMER charts shade the profile-derived PLC region.
