# Upstream OFDMA measurements

| Collection | Use |
| --- | --- |
| [UCD](ucd/README.md) | Decode the channel descriptor and scheduled profiles. |
| [CMTS RxMER](rxmer/README.md) | Inspect CCAP 25/50 kHz inputs, generate synthetic PNM or reproduce the full-width references. |
| [CM Pre-Eq](pre-eq/README.md) | Compare the applied correction with the last update. |
| [Capture association](measured/README.md) | Load the complete synthetic capture cohort and run an admitted plan. |

The literal hex and association fixtures originate at source revision `69b38071cd3ebebc4eb96849f82b7871ab8da5ec`, copyright 2026 MORGANA contributors, Apache-2.0. The [source inventory](../../../docs/development/features/ofdma/source-files.json) records the original paths and SHA-256 values. The hex represents the original authored bytes. MERLIN adapted the JSON format identifiers. The generated RxMER collections carry their own MERLIN provenance and hashes.

[Measurement index](../README.md) · [Upstream input guide](../../../docs/user/upstream/measurements.md)
