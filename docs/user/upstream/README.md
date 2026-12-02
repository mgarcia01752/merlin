# Upstream OFDMA

The independent upstream Rust engine has local synthetic backend acceptance:

- [Native workbench scientific instruments](instruments.md).
- [Configuration and continuous source](configuration.md).
- [Transmitter](transmitter.md).
- [Configured resource grid](resource-grid.md).
- [Pilot pattern diagrams for 25 and 50 kHz, with a worked IUC 5 profile](pilot-patterns.md).
- [Channel and reference planes](channel.md).
- [Configured response and periodic impulse](response.md).
- [Received-only receiver](receiver.md).
- [Actual received-pilot estimate retention](receiver-estimates.md).
- [Actual receiver soft observations](soft-observations.md).
- [QAM references and actual stage pairs](qam-views.md).
- [Bounded sessions and reports](session.md).
- [Retained resource metadata](../api/retained-resources.md).
- [Recovery and decoder views](recovery.md).
- [CMTS Receiver IUC Performance](recovery.md#read-iuc-performance).
- [Measurement admission](measurements.md).
- [Synthetic CMTS RxMER generator and Designer](synthetic-rxmer.md).
- [Directional CLI](cli.md).

Native PNM capture-backed runs, the public Rust facade,
[native Python namespaces](../python/upstream.md) and directional CLI have local
acceptance, including complete unified Rust regressions and existing downstream Qt
compatibility. To open a configuration and inspect its accepted IUCs, follow the
[upstream Workbench guide](../upstream-workbench.md). The source checkout records
acceptance in `docs/development/checklist.md`.
