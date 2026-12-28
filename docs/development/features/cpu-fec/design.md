# CPU FEC engineering study

[Architecture](../../../architecture.md#cpu-fec-performance) · [REQ-CPU-FEC-01](../../../requirements.md#req-cpu-fec-01) · [Official tasks](../../checklist.md#cpu-fec-performance)

## Production owners and method

| Path and symbol | Current contract and evidence | Requirement gap | Decision / destination |
| --- | --- | --- | --- |
| [US TX encode_prefix](../../../../crates/ofdma/src/transmitter/framing.rs) and [RX decode_frame](../../../../crates/ofdma/src/receiver/framing.rs) | Each word constructs a full codec at **both** endpoints. TX never decodes. RX clones the receiver transactionally. | Each construction expands the QC shifts, peels a sparse plan and clones H for HLPhif64. | ADAPT [job loop](../../../../crates/ofdma/src/simulation/run.rs) for bounded reusable state, preserving ordered grants. |
| [US LdpcCodec](../../../../crates/fec-codec/src/upstream_ldpc/codec.rs) | PHY 3.1 I20 §7.4.3.2. Three distinct matrices. Padded input, mother output and truncated wire copy. Each RX restores a new FP64 vector and checks the full syndrome. | Redundant full-word copies and initialization. | ADAPT only verified buffer paths. Keep ±50 saturation and trailing known zeros. |
| [DS transmitter](../../../../crates/ofdm/src/simulation/payload/transmitter.rs) and [variable receiver](../../../../crates/ofdm/src/signal_processing/receiver/payload/variable.rs) | Full codec per owner. Both construct another per shortened word. | Same DVB R8_9short matrix, independent geometry per short word. | SHARE existing owner where feasible. Preserve I20 §7.5.4.2.3 BCH leading zeros and LDPC trailing zeros. |
| [DS LDPC](../../../../crates/fec-codec/src/ldpc.rs) and [sparse planner](../../../../crates/fec-codec/src/sparse_encoder.rs) | DS converts bits to GF2 and back. US uses a peeled plan. Toolbox 0.10.1 holds variable LLR and edge scratch, checks initial signs first and resets both arrays before iteration. | Equal dimensions do not establish matrix equivalence. | SEPARATE families. Keep dependency and early exit. |
| [BCH kernel](../../../../crates/fec-codec/src/bch.rs) | OnceLock builds factors and field tables once. 168 serial shifts per input bit, 24 full syndrome scans, locator clones and field-wide root search, then verification. | Quantify stage cost by error count. | ADAPT remainder and syndrome kernels with independent reference tests. Preserve MIT provenance. |
| [Point runner](../../../../tools/testing/fec_benchmark/native_points.py), [facade](../../../../crates/merlin/src/lib.rs), [policy](../../../../crates/phy-api/src/execution.rs), [native binding](../../../../bindings/python/src/lib.rs) and [Qt](../../../../apps/qt/src/upstream/transmit_iuc.rs) | Serial payload order within a stream. Control and outer jobs can already run concurrently. Existing counters and scientific reports omit codec timings. | Separate wall, process CPU and memory from wire duration. | REUSE production native controls and reports. Add development-only tools under `tools/testing/cpu_fec/` and Rust measurements in `crates/fec-codec/`. |

Measure one simulation at a time. Freeze source and binaries under ignored `docs/development/local/cpu-fec/`. Keep warmed repeated controls separate from exploratory single runs. Match PRBS15 seed 1, noise seed 41, flat targets, profile 0 or IUC 5, spacing, loading, payload, budgets and observer policy. Test failures and cancellation remain visible. No physics changes, dependency changes, UI actions or release operations. Review each experiment against its predecessor and original. Require evidence beyond noise or a demonstrable resource saving. Keep decoder state private per worker and bound job memory independently of payload length. The same scientific limits apply on native hardware.


## CPU-FEC-01

[Freeze reference and verify repeated controls](../../checklist.md#task-cpu-fec-01).

Original master `d61ce9ce21c782e0c42ab25c2ceba4488b2f20c3`, MERLIN 1.0.5, archived via `git archive HEAD | gzip -1` (SHA-256 `acfa4540e333d200d611e4c1e397df5094a48ae4eb989c332d9899bd67b2e083`). Workspace lock `227ec2779f2c13b94f378062e5772098c884d02f8e935a2cd622375b9e00482c`, native lock `56c7012d62bbf03fbefd4c0f93c73d258d6796845eb68c5de8fa992d2486a0a1`. rustc 1.100.1 (20ddd0171), LLVM 23.1.5, Cargo release opt-level 3, default target flags. Ubuntu 22.04.5 x86-64 VMware guest, GenuineIntel Core Ultra 9 290HX Plus, 16 visible cores and logical CPUs, affinity 0–15. Host physical topology unknown. No visible session memory limit or CPU quota. 15.2 GiB RAM, about 12.7 GiB available. One native job, Python 3.12.16.

Executed: `scripts/cargo-local.sh build --release --locked --manifest-path bindings/python/Cargo.toml` — exit 0 — build wall 46.81 s, extension SHA-256 `188cbb01ba6e5584d178fa6bf3abf6044872ba16e9183f23a1945a35c3aae08e0`.

The installed-wheel CLI rejected the unpackaged extension for missing distribution metadata. The pilot called the same runner function directly. For each row use `run.execute(Point(direction, 50, 256, db, 41, 14232), Path("examples/cli/upstream"))` once to warm and ten times with perf_counter_ns around execute. Verify identical complete dictionaries. Both configured full-loop defaults are 50. RSS is cumulative in this one process. Pilot includes setup, adapter and reporting. Broad VM variability calls for interleaved comparisons.

Executed: `PYTHONPATH="$D/base:tools/testing/fec_benchmark" $P "$D/pilot.py"` — exit 0 — 44 complete controls with exact repeats, 14,232 meaningful bits each. D denotes the ignored study directory and P the QA interpreter.

| Direction | dB | Median ms | Peak KiB | CCW | uFEC | Errors | Result SHA-256 prefix |
| --- | --- | --- | --- | --- | --- | --- | --- |
| downstream | 45 | 102.196 | 57552 | 0 | 0 | 0 | cd8ff57b4ef81f9d |
| downstream | 24 | 139.824 | 57552 | 1 | 0 | 0 | 791c60b0c0d134b6 |
| upstream | 45 | 121.461 | 62316 | 0 | 0 | 0 | f417e0a4f2645fe0 |
| upstream | 24 | 589.553 | 62316 | 1 | 4 | 300 | c7a4825de57a56f4 |

Executed: `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — 55 tests passed on the planning tree. The first audit caught missing disposition links and a trailing record boundary. Recheck after correction passed with 16,884 links.

## CPU-FEC-02

[Measure codec stages and PHY execution](../../checklist.md#task-cpu-fec-02).

The [builder](../../../../tools/testing/fec_benchmark/cpu_build.py) copies only project inputs to an ignored snapshot and adds [private probes](../../../../tools/testing/cpu_fec/probe.rs) to the copy. [One process per point](../../../../tools/testing/fec_benchmark/cpu_point.py) includes request setup, observation and reporting but excludes imports, compilation and result analysis. Nested matrix and toolbox times are subsets of init and decode. Observer FIFO is capped at 4,096 words. TX evidence is used only after a decision. Trace fingerprints cover transmitted bits, exact received binary64 inputs, decisions and correction flags. Use uninstrumented binaries separately for absolute time. RSS includes Python. Allocation counts need an external allocator observer and remain unavailable. Buffer microbenchmarks include materializing LLRs.

Executed: `scripts/cargo-local.sh test --release --locked -p fec-codec --lib cpu_performance -- --ignored --nocapture` — exit 0 — [operation tests](../../../../tools/testing/cpu_fec/codec.rs) passed for DS and all three US families, each full and shortened. Cold DS construction 33.31 ms including matrix, isolated matrix 10.13 ms. One long sparse plan 0.732 ms. These are exploratory observations.

Executed: `PYTHONPATH=$D/reference:tools/testing/fec_benchmark $P "$T/point.py" $dir 50 256 $db 41 14232 50` — exit 0 — matched all four uninstrumented pilot digests. Initial T was tools/testing/cpu_fec. Moved the driver beside its existing scientific imports after isolated lint rejected cross-directory imports. The prototype needed a Rust collection type annotation. At 24 dB US probe recorded 301 initial errors, 300 after decoding and 542.48 ms decoding, including 541.22 ms inside the toolbox. No optimization yet.

## CPU-FEC-03

[Characterize correction and iteration limits](../../checklist.md#task-cpu-fec-03).

## CPU-FEC-04

[Evaluate bounded LDPC reuse](../../checklist.md#task-cpu-fec-04).

## CPU-FEC-05

[Evaluate buffer ownership](../../checklist.md#task-cpu-fec-05).

## CPU-FEC-06

[Evaluate BCH encoding](../../checklist.md#task-cpu-fec-06).

## CPU-FEC-07

[Evaluate BCH decoding](../../checklist.md#task-cpu-fec-07).

## CPU-FEC-08

[Evaluate independent CPU workers](../../checklist.md#task-cpu-fec-08).

## CPU-FEC-09

[Compare paired release timings](../../checklist.md#task-cpu-fec-09).

## CPU-FEC-10

[Qualify scientific equivalence and consumers](../../checklist.md#task-cpu-fec-10).

## CPU-FEC-11

[Publish measured figures and reproduction commands](../../checklist.md#task-cpu-fec-11).

## CPU-FEC-12

[Audit scope, commits and outstanding acceptance](../../checklist.md#task-cpu-fec-12).
