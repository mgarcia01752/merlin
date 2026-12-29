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

[Inventory](data/inventory.csv) uses zero-based upstream CSV indices paired with the immutable input SHA-256. Words are ordered within one grant as family/K/N/retained/wire/shortening. The trial total includes repeat grants. Archived iterations are histograms, not chronological word logs. The [SHA-256 ledger](data/artifacts.csv) covers drivers, inputs, executables, lockfiles, checkpoints by input/result digest in the inventory, and audit partitions. Binary outputs stay local.

Verified ancestry d61ce9ce21c782e0c42ab25c2ceba4488b2f20c3 → 48c4f30d00fd799bac3ef95328aba03bff103e97 → 29427372. Production crates and Python inputs match between the latter two. Rebuilt 322203dc7c3699f4252288639341317cd2ad3b10 and 29427372 using [cpu_build](../../../../tools/testing/fec_benchmark/cpu_build.py) with --plain --revision. Replayed the archived wheel with driver 777018508f8f7abbc2e6a1c393c8e02c209b914d against checkpoint hashes. All five engines reproduced all 53 current results on Ubuntu 22.04. Exact result digest reconstruction changed only counts, derived BER, failures and histograms.

Executed: `bash "$L/probe.sh"` — exit 0 — collected all four partitions per engine with [cpu_replay](../../../../tools/testing/fec_benchmark/cpu_replay.py) following the [existing procedure](../cpu-fec/reproduce.md). Each partition returned **1**, reporting 16, 13, 12 and 12 mismatches respectively. This fails historical acceptance.
Executed: `$P -B "$L/inventory.py"` — exit 0 — verified equal 2,852-key maps and the exact 53-key difference set. Canonical map digest 1a8f0316bfaf0a61fa47e4ef379fe46255ff4ebc8d5b6f7da3382da7ebbfd760. L denotes ignored docs/development/local/upstream-audit, P the project QA interpreter.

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
