# Combined downstream and upstream Workbench

Open [ds-us-full-workbench.merlin.json](ds-us-full-workbench.merlin.json) using File → Open. Choose either configured tab and press Start. Save As writes a new paired project. Both original documents and their measurements are embedded.

| Tab | Configuration and original provenance | Receiver instrument |
| --- | --- | --- |
| Downstream | [Single-capture OFDM, 1,500-byte payload](../downstream/single/README.md), including modulation profile, RxMER and channel estimate | PRBS-RX / Recovered Data |
| Upstream | [Full-width 50 kHz master](../upstream/full-width-iuc-performance/README.md), nominal 85–181 MHz, synthetic CMTS RxMER, five advertised IUCs, IUC 9 selected, 1 MiB | CMTS Receiver → IUC Performance |

The example embeds the direction files byte-for-byte. The original [downstream notices](../downstream/single/NOTICE) and [upstream fixture documentation](../upstream/full-width-iuc-performance/README.md) apply. See the [project API guide](../../../docs/user/api/projects.md#combined-workbench) for access from Rust and installed Python.
