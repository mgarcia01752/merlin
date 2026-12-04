# Upstream workbenches

Open a saved `.merlin.json` file from one of these folders. The Upstream tab restores
an idle configuration; Start runs the native MERLIN transmitter → channel →
receiver loop. PRBS-RX shows the actual recovered-source comparison and FEC result.

For the complete input scenario, choose **synthetic-rxmer-25khz** or
**synthetic-rxmer-50khz**. Both embed their UCD, synthetic 40 dB CMTS RxMER,
Pre-Eq and execution settings. All input blocks are accepted after Open; press
Start to produce the actual independently verified result.

Ideal examples are also complete runnable scenarios. They do not require an
RxMER measurement: **Not used** is a neutral indicator. Before any run,
PRBS-RX shows neutral **Awaiting results**. A green PRBS-RX indicator requires
successful actual source verification; cancelled, incomplete or failed recovery
remains explicit.

| Bundle | Channel spacing | Input |
| --- | --- | --- |
| [Full-width IUC Performance](full-width-iuc-performance/README.md) | 25 and 50 kHz | Two master projects with five selectable IUCs and ten individual regression fixtures. Each run requests 1 MiB over a nominal 85–181 MHz channel with a tilted 32 dB RxMER target. |
| [Measured six-snapshot playback](pre-eq-packed-snapshots/README.md) | 50 kHz | Six measured channel 6 banks, packed onto their true physical bins. |
| [Captured multipart ranging](pre-eq-multipart-ranging/README.md) | 50 kHz | Captured Type 51 UCD, twelve ranging parts and independent PNM witnesses. |
| [basic-mixed-50khz](basic-mixed-50khz/README.md) | 50 kHz | Basic recipe with two frequency overrides, independent IUC inspection and an ideal waveform run. |
| [ideal-50khz](ideal-50khz/README.md) | 50 kHz | Ideal synthetic channel. |
| [ideal-25khz](ideal-25khz/README.md) | 25 kHz | Ideal synthetic channel. |
| [synthetic-rxmer-50khz](synthetic-rxmer-50khz/README.md) | 50 kHz | Synthetic 40 dB CMTS RxMER, UCD and admitted Pre-Eq. |
| [synthetic-rxmer-25khz](synthetic-rxmer-25khz/README.md) | 25 kHz | Synthetic 40 dB CMTS RxMER, UCD and admitted Pre-Eq. |

Each saved file embeds its exact source document and finite run/instrument
budgets. Companion source documents and binary captures retain their original
bytes and hashes. The synthetic RxMER and ideal examples use authored inputs.
No new RxMER/Pre-Eq/channel combination
is implied. The backend preserves correction C, physical H and effective C×H.

[All workbenches](../README.md) · [Upstream guide](../../../docs/user/upstream-workbench.md).
