# Upstream scientific replay

[Architecture](../../../architecture.md#upstream-scientific-replay) · [REQ-US-AUDIT](../../../requirements.md#req-us-audit) · [Official tasks](../../checklist.md#upstream-scientific-replay) · [Open CPU-FEC-10](../cpu-fec/design.md#cpu-fec-10)

## Owners

| Existing owner | Contract and gap | Decision |
| --- | --- | --- |
| [CPU replay](../../../../tools/testing/fec_benchmark/cpu_replay.py) and [differences](../cpu-fec/data/differences.csv) | Complete scientific comparison without intermediate samples | REUSE unchanged for acceptance. Independently join by input digest. |
| [Snapshot builder](../../../../tools/testing/fec_benchmark/cpu_build.py) | Exports a locked revision with optional observations | ADAPT in test tools to record exact words and components only in ignored exports. |
| [Residual generator](../../../../crates/ofdma/src/channel/residual.rs) and [receiver](../../../../crates/ofdma/src/receiver/framing.rs) | Ordered samples and payload recovery | REUSE production path. Compare before and after each suspected operation. |
| [Codec](../../../../crates/fec-codec/src/upstream_ldpc/codec.rs) | Public decode boundary hides iterative state | REUSE with independent budgets and fresh instances. No third-party edits. |

Start on clean master at 29427372d87358d91c16a375ba0351fc6bf944ed, also origin/master. Branch investigation/upstream-fec-scientific-discrepancies. Keep generated engines, raw observations and logs under ignored docs/development/local. Each section below refers to its official task. Leave CPU acceptance open pending exact qualification.

## US-AUDIT-01

[Task](../../checklist.md#task-us-audit-01)

## US-AUDIT-02

[Task](../../checklist.md#task-us-audit-02)

## US-AUDIT-03

[Task](../../checklist.md#task-us-audit-03)

## US-AUDIT-04

[Task](../../checklist.md#task-us-audit-04)

## US-AUDIT-05

[Task](../../checklist.md#task-us-audit-05)

## US-AUDIT-06

[Task](../../checklist.md#task-us-audit-06)

## US-AUDIT-07

[Task](../../checklist.md#task-us-audit-07)

## US-AUDIT-08

[Task](../../checklist.md#task-us-audit-08)

## US-AUDIT-09

[Task](../../checklist.md#task-us-audit-09)

## US-AUDIT-10

[Task](../../checklist.md#task-us-audit-10)
