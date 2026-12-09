# PNM measurement inputs

Drop a **Modulation Profile**, **CM RxMER** or **DS Channel Estimation** file onto the Downstream canvas. MERLIN checks the modem, channel, frequency grid, coverage and applicable time tolerances before adding each file. [Drop measurement files](../workbench.md#drop-measurement-files).

You can also create one synthetic downstream modulation-profile PNM with up to eight profiles in the CMTS wizard. [Design, review and export](../workbench-configuration.md#build-a-downstream-profile-without-a-capture)

Browse the [downstream OFDM fixtures](../../../examples/measurements/downstream/README.md) for CM RxMER, channel estimates and profiles. For CMTS RxMER and CM Pre-Eq, see the [upstream OFDMA collection](../../../examples/measurements/upstream/README.md).

Ideal/reference simulation needs transmission settings, not PNM captures.
Measurement-driven operation accepts current `pnm-decode` JSON through an importer for three
capture types: downstream RxMER, downstream channel estimation and the applied
downstream modulation profile. Direct Rust callers will use the same typed
scenario model without a decoder subprocess.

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
