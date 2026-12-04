# Measurement inputs

Choose the direction of the transmission. The downstream CM measures the received OFDM channel. Upstream collections include CMTS RxMER, cable-modem transmit pre-equalization, and the UCD used to associate those inputs.

## Downstream OFDM

| Measurement or experiment | What to open |
| --- | --- |
| [Single-channel captures](downstream/single-channel/README.md) | Decoded RxMER, channel estimate and modulation profiles on the same grid, plus the original DPD and derived impairments. The three capture times differ. |
| [24 and 90 MHz channel widths](downstream/channel-widths/README.md) | Generated flat RxMER, unity response and four profiles per grid. |
| [RxMER Designer export](downstream/rxmer/designer/README.md) | Synthetic PNM binary and its recipe sidecar. |
| [RxMER and FEC stress](downstream/rxmer/fec-stress/README.md) | Baseline PNM and four synthetic alternatives for the same capture. |

## Upstream OFDMA

| Measurement or experiment | What to open |
| --- | --- |
| [CMTS RxMER](upstream/rxmer/README.md) | Literal CCAP decoder vectors, generated 25/50 kHz binary captures and full-width IUC references. |
| [CM Pre-Eq](upstream/pre-eq/README.md) | Applied coefficients and last-update coefficients in separate PNM records. |
| [UCD](upstream/ucd/README.md) | Minimal and scheduled channel descriptors as literal MAC management bytes. |
| [Capture association and playback](upstream/measured/README.md) | Self-contained synthetic plans and the inputs that identify their channel, grid and correction. |

Open a [saved workbench](../workbench/README.md) for a ready-to-run desktop session. The [examples index](../README.md) also locates standalone CLI requests and Rust/Python clients in source and CLI distributions. Licenses, source hashes and interpretation accompany each collection.
