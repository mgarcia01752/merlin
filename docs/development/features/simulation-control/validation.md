# Simulation Control validation

[Architecture](../../../architecture.md#requested-prbs-payload-length) · [Meaningful source requirement](../../../requirements.md#req-prbs-length-01) · [Source task](../../checklist.md#task-prbs-length-01) · [Acceptance matrix](design.md#validation)

## Downstream meaningful source observation

At baseline `8b23dca6`, requesting one continuous PRBS15 bit produced a source-probe event with 14,232 entries. TX and RX still agreed on one meaningful bit. The [channel runner](../../../../crates/ofdm/src/simulation/channel/runner.rs) now uses the advance of the source's own bit cursor to bound the observed slice. The physical encoder still consumes a full information word. This distinguishes simulator source data from BCH input padding under the existing [admitted downstream transport](../../../user/payload-transport/README.md).

The [regression](../../../../crates/ofdm/tests/file_source_channel.rs) selects the entire source event and checks both its declared extent and contents. It exercises the first bit of seed 1 and the eight MSB-first bits of the exact binary file byte 0x96 through the actual waveform. The independent receiver verified one and eight bits respectively with zero errors. The neighboring tests cover file/fill and observer invariance at both subcarrier spacings.

| Command in the working candidate | Observed outcome |
| --- | --- |
| `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test file_source_channel source_probe_excludes_final_bch_padding_for_exact_prbs_and_file_bits` | Failed before the fix. The first source event held 14,232 bits for a one-bit request. |
| `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test file_source_channel --test channel_playback` | All five source-channel and three playback cases passed after the fix. |
| `scripts/cargo-local.sh fmt -p docsis-ofdm-fec -- --check` and `scripts/cargo-local.sh clippy --locked -p docsis-ofdm-fec --all-features --test file_source_channel -- -D warnings` | Both passed. |

This is source-stage and receiver regression evidence for PRBS-LENGTH-01. Full UI, Python, example and cross-direction acceptance belongs to the remaining execution tasks. The observation fix introduces no new DOCSIS packing or FEC rule.
