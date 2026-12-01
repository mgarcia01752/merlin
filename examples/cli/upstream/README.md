# Upstream configuration inputs

## Basic recipes

The four small `merlin.ofdma` recipes describe a synthetic channel, the profiles
it advertises and the IUC scheduled for a simulated cable modem.

| Loading | 25 kHz | 50 kHz |
| --- | --- | --- |
| Uniform within each advertised IUC | [Uniform 25 kHz](basic-uniform-25khz.json) | [Uniform 50 kHz](basic-uniform-50khz.json) |
| 16-QAM with 64-QAM and 256-QAM frequency overrides on IUC 5 | [Mixed 25 kHz](basic-mixed-25khz.json) | [Mixed 50 kHz](basic-mixed-50khz.json) |

Run `upstream preview` on the chosen file to inspect the allocation. Use
`upstream inspect-profile --input INPUT --iuc 13 --output NEW_FILE` to inspect
the uniform QPSK profile while IUC 5 remains scheduled. The
[50 kHz Workbench starter](../../workbench/upstream/basic-mixed-50khz/README.md)
contains the same mixed recipe and its generated configuration.

## Canonical inputs

These synthetic inputs use `merlin.upstream.configuration` v1.

| File | Purpose |
| --- | --- |
| [us-50khz.json](us-50khz.json) | 2K/50 kHz scheduled data with discoverable profiles |
| [us-25khz.json](us-25khz.json) | 4K/25 kHz scheduled data |
| [us-synthetic-playback.json](us-synthetic-playback.json) | Explicit synthetic correction/residual playback settings |
| [us-controls-inspection.json](us-controls-inspection.json) | Retained optional MAC controls for inspection; execution rejects |

The 25 kHz canonical IUC 5 has three loading groups, including zero loading.
The 50 kHz canonical IUC 5 has uniform loading. Rust exposes each document's
advertised profile inventory. The vendor/template numbers identify their sources.

The canonical Rust API accepts these bytes through
`docsis_ofdma::api::Simulation::configure_json`; loading remains idle until `run`.
Run actual bounded acceptance with:

```bash
scripts/cargo-local.sh test -p docsis-ofdma --locked --test configuration_json
```

Use the same existing executable for idle preview and execution:

```bash
target/debug/ofdm-fec upstream preview --input examples/cli/upstream/us-50khz.json --output upstream-preview.json
target/debug/ofdm-fec upstream run --input examples/cli/upstream/us-50khz.json --output upstream-report.json
```

Choose new output paths; existing files are never replaced. The
[CLI guide](../../../docs/user/upstream/cli.md) explains captured plans, raw input
inspection and nonzero status with retained incomplete reports. The
[installed native Python example](../../api/python/run_upstream.py) uses the same
Rust engine. The
[upstream user guide](../../../docs/user/upstream/README.md) describes current support.

Adapted from Apache-2.0 source revision
`69b38071cd3ebebc4eb96849f82b7871ab8da5ec`. Only the format identifier was translated;
field values and independent expectations were retained. Original source hashes:
[adaptation inventory](../../../docs/development/features/ofdma/source-files.json).
