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

## Shipped exact-payload examples

[REQ-EXEC-CLIENTS](../../../requirements.md#req-exec-clients) · [EXEC-CLIENTS](../../checklist.md#task-exec-clients) · [Saved-project tests](../../../../crates/pnm-input/tests/directional_workbench_examples.rs) · [Example inventory](../../../../examples/workbench/README.md)

The DS single-capture and US ideal 50 kHz bundles each include a 1,500-byte companion. Relative to each original project, the only changed JSON value is the added 12,000-bit policy. Both manifest entries and provenance hashes were checked against the saved files. The two original projects still request allocation-driven execution.

`scripts/cargo-local.sh test --release --locked -p pnm-input --test directional_workbench_examples shipped_payload_workbenches_reopen_and_verify_the_requested_bytes` passed on the combined working candidate for `3c56d346`. The test reopened the serialized projects and ran all four selected downstream profiles and the upstream example. Every run transmitted and independently compared exactly 12,000 bits with zero errors. The packaging suite passed 26 cases. Installer UI and cross-platform example acceptance retain their separate gates.

## One MiB downstream execution under load

[EXEC-PLAN](../../checklist.md#task-exec-plan) · [EXEC-RESULTS](../../checklist.md#task-exec-results) · [Real waveform case](../../../../crates/ofdm/tests/api_full_loop.rs)

The unoptimized workspace run reached the short fixture’s 60-second active host limit and returned `RuntimeExceeded`. For the 1 MiB complete-recovery case, the test now requests the public API’s existing finite default runtime. Short timeout and cancellation tests still exercise their own budgets. The focused rerun under concurrent development load took 82.34 seconds and passed, including pre-cancellation, complete recovery of 8,388,608 bits and zero comparison errors.

```bash
scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --all-features --test api_full_loop payload_policy_one_mib_extends_geometry_and_precancel_preserves_requested_count
```
