# CPU FEC engineering study

[Performance report](report.md) · [Iteration costs](iterations.md) · [Reproduction](reproduce.md)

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

[Trials](../../../../tools/testing/fec_benchmark/cpu_trials.py) use the archived v1 regions and additional 0.5 dB steps. Both production full-loop defaults equal 50. No equivalent bypass exists. Subtract the measured disjoint payload calls from wall time for a residual including control FEC, framing, wrappers, probes and all other PHY work. No inference of FEC-disabled waveform behavior follows.

Executed: `$P "$B/cpu_trials.py" "$D/coarse.jsonl" reference --level extended --limits 50` — exit 0 — verified 490 points at both spacings (200 complete downstream, six PLC failures, 284 complete upstream), peak 65,212 KiB. SHA-256 `12ad42ac37a560a9f62a8ce4d1302323aba43a09f7235e9b9e186a73883475e1`. Exploratory only, concurrent QA load. For zero iterations median DS/US setup was 32.38/39.33 ms versus decoding 0.115/1.182 ms. With uFEC the decoder used 84.08/377.40 ms, including 84.03/376.49 in the locked library. Prioritize repeated US construction, buffer copies, DS polynomial and syndrome loops, then test worker overhead on independent data. Keep the locked decoder.

Executed: `bash "$D/iterations.sh"` — exit 0 — verified 50 matched budget points. DS 256 at 23.5 dB took 11 iterations. US 64 at 18.5 dB recovered the remaining five errors above the five-iteration cap. Extra stress repeats matched exactly. DS 25 kHz 64-QAM seed 197 at 18 dB (28,464 bits) yielded 35 and 50 iterations, one corrected, one failed. At 30 both failed with 126 residual errors versus 123 at 50. DS 50 kHz 256 at 24 dB recovered four consecutive words in 20 total iterations. US 256 at 24 dB used 202 iterations with four failures. B denotes tools/testing/fec_benchmark.

Executed: `scripts/cargo-local.sh test --release --locked -p fec-codec --lib cpu_ -- --ignored --nocapture --test-threads=1` — exit 0 — [BCH](../../../../tools/testing/cpu_fec/bch.rs) verified 54 guaranteed cases and observed 27 failures above capability with original decisions and no miscorrections. Seeds 41, 97, 203. Syndrome, locator, search, flip and recheck time measured separately where reached.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused --lint-checker` — exit 0 — nine checks passed after splitting iteration statistics. [Pair tests](../../../../tools/testing/test_cpu_fec.py) passed including deliberate decision divergence.

## CPU-FEC-04

[Evaluate bounded LDPC reuse](../../checklist.md#task-cpu-fec-04).

[GrantCodecs](../../../../crates/ofdma/src/grant/codecs.rs) lives outside cloned RX state. The job lends it exclusively to TX and RX in order. A key includes family, length and iteration cap. No sharing across jobs. Standalone calls retain ephemeral scratch. The first three-slot prototype thrashed on alternating full/short words and regressed 64-QAM 18 dB by 22.16% (95% saved time −119.8 to −14.5 ms). Rejected. Two slots per family avoid that replacement. A separate TX-only plan would duplicate work in the coupled job. Defer separate standalone planning and DS opt-in shortening, which the full-loop control does not exercise.

Executed: `scripts/cargo-local.sh test --locked --release -p docsis-ofdma --lib --test closed_loop --test tx_framing --test rx_framing --test execution_policy` — exit 0 — 79 passed including fresh versus reused scratch, three families, multiple lengths, erasures and errors. Clippy passed. Pre-change QA finished with 13 passing checks including 1,086 workspace, four example and 143 analysis tests.

Executed: `$P "$B/cpu_trials.py" "$D/slots4.jsonl" reference slots --warm --repeat 10 --case upstream 50 256 45 41 524288 50 --case upstream 50 64 19 41 14232 50 --case upstream 50 256 24 41 14232 50 --case upstream 50 64 18 41 14232 50` — exit 0 — matched 40 pairs plus warm-ups including every decision fingerprint. At 64 KiB clean, 150 constructions fell to four, 178.61 to 36.26 ms, wall 1025.59 to 880.58 ms (14.14%, 95% savings 58.23–231.80 ms). Mean peak RSS 74,999 to 75,954 KiB, up to 4,003 KiB higher in the two-long-word control. Encoding and decoding alone took 1.66 and 2.46 ms longer on this clean case. Single-grant wall changes at 19, 24 and 18 dB (+1.78%, −9.87%, −0.43% reduction) cross zero. Retain for sustained setup savings.

## CPU-FEC-05

[Evaluate buffer ownership](../../checklist.md#task-cpu-fec-05).

The [sparse plan](../../../../crates/fec-codec/src/sparse_encoder.rs) initializes omitted coordinates directly in the output. Only parity moves on shortening. For 75 measured words, removing two vectors per encode eliminates 150 logical allocations and 1,135,440 bytes of requested payload storage, with 1,131,240 fewer copied bytes (calculated from K + wire minus parity moved). Heap allocator overhead unmeasured. Retain the caller-owned mother capacity for short outputs. Leave restored FP64 input and failed decisions independent for diagnostics.

Executed: `scripts/cargo-local.sh test --locked --release -p fec-codec` — exit 0 — 74 passed, plus Clippy and the two explicit benchmark tests. Ten isolated pairs matched every BCH fingerprint. Long full encode averaged 350.1 to 174.8 µs, 50.1% reduction with 95% savings 93.6–257.1 µs. Half-length long 216.1 to 126.8 µs. Other families inconclusive.

Executed: `$P "$B/cpu_trials.py" "$D/pairs5.jsonl" reference slots buffers --warm --repeat 10 --case upstream 50 256 45 41 524288 50 --case upstream 50 64 19 41 14232 50 --case upstream 50 256 24 41 14232 50 --case upstream 50 64 18 41 14232 50` — exit 0 — 40 matched triples. Clean wall 1154.3 / 862.3 / 1005.7 ms (rounded), incremental saving interval −287.0 to +0.14 ms. Mean peak 75,988 to 76,042 KiB. No end-to-end claim. Stress 256-QAM 24 dB 575.3 to 552.2 ms versus slots, inconclusive. Retained for deterministic copy savings and isolated encode improvement.

## CPU-FEC-06

[Evaluate BCH encoding](../../checklist.md#task-cpu-fec-06).

The [BCH encoder](../../../../crates/fec-codec/src/bch.rs) packs the original generator into three little-endian limbs. Only degrees 0–167 enter feedback or output. The [serial oracle](../../../../tools/testing/cpu_fec/bch.rs) retains boundary patterns and checks exact systematic and parity bits. No byte table, new polynomial or SIMD dependency.

Executed: `scripts/cargo-local.sh test --locked --release -p fec-codec` — exit 0 — 75 tests passed on the packed encoder including golden, impulse and shortening checks. Clippy and 81 exact BCH stress fingerprints passed.

Executed: `$P "$B/cpu_trials.py" "$D/pairs6.jsonl" reference buffers packed --warm --repeat 10 --case downstream 50 256 45 41 524288 50 --case downstream 50 256 24 41 56928 50 --case downstream 25 64 18 197 28464 50` — exit 0 — 30 matched triples. Isolated encode 740.95 / 742.28 / 78.00 µs (89.5% reduction, incremental 95% savings 507–821 µs). Clean 64 KiB wall 701.80 / 724.08 / 551.30 ms, incremental 23.86%, mean peak 56,512 to 56,358 KiB. The wall swing exceeds encoder savings, so attribution to encoding alone is unwarranted. No significant wall change for 24 dB (+6.61% reduction) or the 35/50 case (−3.95%).

## CPU-FEC-07

[Evaluate BCH decoding](../../checklist.md#task-cpu-fec-07).

Binary coefficients allow even syndromes to use the square of the half-index root. The direct 24-root test covers constants, endpoints and pseudorandom words. Locator, Chien, clean exit and verification are unchanged. Root search dominates heavily damaged cases after this improvement. Defer further locator allocation work because its cost is small.

Executed: `scripts/cargo-local.sh test --locked --release -p fec-codec` — exit 0 — 76 tests passed on single-scan syndrome code. All 81 observed outcomes, syndrome, locator, position and returned decision fingerprints matched the reference across ten pairs. Complete isolated decode (µs) from the predecessor fell 1025→138 clean, 2073→303 at one, 2335→618 at six, 2975→1250 at twelve, 1917→1103 at thirteen, 1845→1102 at 24 errors. All paired intervals positive.

Executed: `$P "$B/cpu_trials.py" "$D/pairs7.jsonl" reference packed syndrome --warm --repeat 10 --case downstream 50 256 45 41 524288 50 --case downstream 50 256 24 41 56928 50 --case downstream 25 64 18 197 28464 50` — exit 0 — 30 matched triples. Clean mean 483.89 / 447.95 / 396.03 ms (11.59% incremental, 8.9–95.0 ms saved), peak 56,270 to 56,405 KiB. At 24 dB inconclusive. Mixed 35/50 wall regressed 22.8% versus packed including slower unchanged setup and toolbox calls, despite 43% faster BCH. Preserve this adverse observation.

Executed: `taskset -c 2 $P "$B/cpu_trials.py" "$D/confirm7.jsonl" packed syndrome --warm --repeat 16 --case downstream 25 64 18 197 28464 50` — exit 0 — matched 16 further pairs. Wall 909→1002 ms (saved interval −231 to +45 ms), BCH 3.91→1.97 ms (1.35–2.52 ms saved). Retain for replicated isolated value and clean throughput. Mixed wall remains a risk for native retest.

## CPU-FEC-08

[Evaluate independent CPU workers](../../checklist.md#task-cpu-fec-08).

[Test-only workers](../../../../tools/testing/cpu_fec/workers.rs) repeat one actual full first word at 50 kHz, 256-QAM, seed 41, budget 50, 14,232 requested bits. Scope includes spawn, re-encode, verification, decode, hashing and join. Private codecs constructed beforehand. One exploratory sample per cell. Process RSS and CPU cover initialization and all batch sizes. US 32 dB, like 45, required zero iterations. DS 24 dB required four, both 22 dB fixtures exhausted 50.

Executed: `bash "$D/scale.sh"` — exit 0 — verified all 240 cells across six captures, five worker budgets and eight sizes against serial. At 256 words clean DS/US 110.68/78.05 ms fell to 12.17/14.13 with eight. DS 24 dB 2141→191 ms with sixteen. Cutoff DS/US 32.34/29.67 s fell to 1.96/2.52 s with sixteen (103/74% apparent efficiency, VM variation evident). Peak 9728/9856 to 93056/100224 KiB, CPU 99% to 1288/1264%. First faster batch for the cutoff winners was four. Clean winners first beat one worker at four and sixteen words respectively.

Executed: `scripts/cargo-local.sh clippy -p fec-codec --all-targets --locked -- -D warnings` — exit 0 — verified the final fixture reader after adopting array chunks. Rustfmt and ten additional clean runs passed with dispatch controls. Empty spawn/fill/join for 256 results cost 0.28–0.31 ms with one, 1.27–1.34 with sixteen.

Do not enable production threads. Individual PRBS streams, grant commits, interleaving, partial reporting and pause boundaries would require a bounded ordered queue with cancellation, coordinated with existing outer profile/IUC scheduling. A stream may have only one ready word. Extra parallelism inside each job risks oversubscribing the Qt session. No change to production CPU or memory budgets.

## CPU-FEC-09

[Compare paired release timings](../../checklist.md#task-cpu-fec-09).

Follow-up to [reuse](#cpu-fec-04) under the paired gate. The 19 dB repeat showed a real two-length regression. Test a single decoder per mother family with validated shortening and budget updated before each operation. Reject on changed decisions, regression or loss of independent scratch. This changes no simulation API, input, result or persistence contract.

[Comparison driver](../../../../tools/testing/fec_benchmark/cpu_compare.py) separates single surveys from paired inference. [Build snapshots](../../../../tools/testing/fec_benchmark/cpu_build.py) accept a local revision. Execution ceiling for ≥1 MiB probes is 300 s for both participants, within existing admission. All primary timings exclude builds, include one fresh-process warm-up per engine outside statistics, alternate order and retain all measured trials.

Executed: `$P tools/validation/sw_qa.py focused` — exit 0 — eight checks passed including 27 tests. Original archive export and probe anchors verified on d61ce9ce.

Executed: `$P "$B/cpu_compare.py" "$D/finalpairs.jsonl" "$D/finalpairs.jsonl" base final_plain "$D/finalstats.json"` — exit 0 — matched 70 uninstrumented pairs plus warm-ups for the six-slot candidate. 64 KiB clean DS/US 657.76/1186.50→622.28/1047.83 ms, both inconclusive. US 19 dB regressed 16.17%, reproduced at CPU 2 over 30 further pairs (122.20→129.93 ms, 4.77–10.71 ms penalty). Reject the six-slot design pending follow-up. Preserve unfavorable timings and peak costs.

Executed: `$P "$B/cpu_compare.py" "$D/coarse.jsonl" "$D/finalcoarse.jsonl" reference syndrome "$D/survey-matched.json" --survey` — exit 0 — matched 490 survey controls. Same gate matched 50 budget controls. All four 1/10 MiB exploratory pairs completed with identical decisions in the public report.

The [codec](../../../../crates/fec-codec/src/upstream_ldpc/codec.rs) now applies validated settings to exclusive scratch. This additive low-level Rust method is outside the simulation facade. Every decode restores the full vector. Switching families constructs anew, switching shortening or cap within a family preserves the mother matrix and plan. [GrantCodecs](../../../../crates/ofdma/src/grant/codecs.rs) holds at most three instances. The earlier three-slot prototype rebuilt each time the length changed.

Executed: `scripts/cargo-local.sh test --locked --release -p docsis-ofdma --lib --test closed_loop --test tx_framing --test rx_framing --test execution_policy` — exit 0 — 79 passed including encoded bits and complete fresh/reused decode equality. 76 additional codec tests, Clippy and formatting passed.

Executed: `$P "$B/cpu_compare.py" "$D/traces.jsonl" "$D/traces.jsonl" reference family "$D/trio-probe.json"` — exit 0 — verified 40 CPU 2 matched triples with the six-slot predecessor and original. At 19 dB init 44.93 / 50.70 / 26.86 ms. Clean construction 150 / 4 / 3 calls, 218.33 / 31.85 / 30.67 ms.

Executed: `$P "$B/cpu_compare.py" "$D/triad.jsonl" "$D/triad.jsonl" base family_plain "$D/trio-plain.json"` — exit 0 — verified 40 uninstrumented triples. Clean wall 1319.62 / 1061.78 / 990.21 ms (24.96% cumulative reduction, 84–575 ms saved), mean peak 75,292 / 76,450 / 76,171 KiB. At 19 dB 200.31 / 201.33 / 191.38 ms, inconclusive, peak down 5904 KiB from the predecessor. Incremental wall savings 8.9% for 24 dB and 12.9% for 18 dB. Neither is conclusive against original.

[Compact results](data/README.md) preserve isolated, paired, budget and scaling series. Compile wall 46.81 s original and 29.14 s final plain (different target caches). Native extension 13,958,120→13,983,384 bytes. SHA-256 `f16a75653743e19bdc5cbc48ef47c5b087ddac099476ac1ce2caeda316edb632`. Verified source match against 48c4f30d.

Executed: `bash "$D/measurements"` — exit 0 — verified 490 sweep and 50 budget comparisons with final US kernels. Ten pinned DS pairs per point gave clean 419.57→365.91 ms (12.79%, 47.97–59.36 ms saved), 24 dB 467.06→462.56 ms, mixed 663.44→662.84 ms (inconclusive). Mean clean peak 55,647→55,629 KiB. Fixed CPU 2 trials shared the VM with survey and CPU 5 exploratory payload trials. Measured 1/10 MiB clean DS 1.88/15.24→1.06/7.28 s, US 10.24/102.53→8.11/128.29 s. Reverse order US 10 MiB 162.05→120.52 s. Opposing results prevent a sustained US claim.

Executed: `PYTHONPATH=$B $P "$D/finalfreeze.py"` — exit 0 — verified 542 distinct native requests across the local series including the reverse repeat. All matched result and available decision fingerprints. Checked row shapes, speedup arithmetic and histogram totals in twelve tables.

## CPU-FEC-10

[Qualify scientific equivalence and consumers](../../checklist.md#task-cpu-fec-10).

Executed: `bash scripts/check-before-push.sh` — exit 0 — local gate passed. Workspace 1,089 passed (seven skipped), four example and 143 analysis tests passed. CLI, examples, vendored PNM tests, metadata, formatting, Clippy, shell and Python checks passed. Test-local wall 11m40s.

Executed: `scripts/qt-desktop.sh check` — exit 0 — 736 Rust tests passed, two ignored export fixtures. 663 QML tests passed including Profile and IUC Performance. Rustdoc passed with warnings denied. Documentation audit, integration traceability and 55 traceability tests passed.

Executed: `$P tools/testing/native_api.py --wheel-dir "$D/wheel" --output "$D/native"` — exit 0 — 295 installed Linux abi3 cases passed including native/direct Rust parity, workbench projects and scientific fast. Separate smoke passed all three checks. Focused QA passed eight checks after simplifying the [full replay](../../../../tools/testing/fec_benchmark/cpu_replay.py).

**Open historical discrepancy.** Each of four partitions returned exit 1 for both engines. The [53 upstream differences](data/differences.csv) span low-order 4/8/16/32-QAM. 52 bit-error counts, two iteration histories and one CCW/uFEC pair differ from v1, with overlap. Configurations and measured MER agree. The initial fail-fast replay stopped at the first upstream cases. A diagnostic logger needed dataclass serialization, then the full comparison ran to completion.

Executed: `$P "$D/proof.py"` — exit 0 — verified identical audit records across all 2,852 keys (2,792 flat report hashes plus 60 shaped checks). 1,360 downstream flat, 1,379 upstream flat and 60 shaped passed v1, total 2,799. Combined sorted JSON digest `dc714b1d57353802ec4070aa98981a4ecf1ea22774f30062c6c962bc334c7fbe`. Rerunning the archived v0.8.4 Linux wheel and 77701850 driver on the 53 rows reproduced today's results exactly. Verified historical extension, adapter, checks and driver hashes against retained input records. Root cause of the historical drift is unresolved. No fixture or tolerance changed. Repeat on original host/runtime before historical sign-off.

## CPU-FEC-11

[Publish measured figures and reproduction commands](../../checklist.md#task-cpu-fec-11).

The [performance report](report.md), [iteration report](iterations.md) and [reproduction guide](reproduce.md) separate native report identity, archive expectations and timing uncertainty. The scientific gate above remains open. This reporting milestone uses the completed audit, including failed checks.

Executed: `$P "$B/cpu_trials.py" "$D/fast12.jsonl" reference family --level fast --warm --repeat 10` — exit 0 — 70 matched pairs plus warm-ups. Clean smoke matched. Fast includes both active correction directions, exhaustion and mixed 35/50 decisions.

Executed: `$P "$B/cpu_operations.py" "$D/new-paired-kernels.jsonl" "$old" "$exe"` — exit 0 — 89 matched timing summaries on the recreated 57197aaa release test and candidate. The local revision builder independently matched the first historical discrepancy and 35/50 mixed case. Separate observer checks had all four timing intervals crossing zero.

Executed: `local/doc-plots/bin/python "$B/cpu_figures.py" "$F/data" "$D/gallery2" --host "$host"` — exit 0 — verified twelve sheets including both themes. Initial visual inspection found empty worker axes from decimal formatting. The renderer now rejects missing rows. Added direct links for documentation discovery.

Executed: `$P tools/validation/sw_qa.py focused` — exit 0 — ten checks passed including 27 tool tests, style, lint, type checks, documentation and integration traceability. No production changes.

## CPU-FEC-12

[Audit scope, commits and outstanding acceptance](../../checklist.md#task-cpu-fec-12).

The local branch `optimization/cpu-fec-performance` preserves master at d61ce9ce. The production source stops at 48c4f30d. The [report](report.md) covers measured VM results, uncertainty, CPU and memory costs, discarded variants and the native retest. No changes to application version, manifests, dependency versions, imported code, golden evidence, saved models or CI. No remote publication. No new application worker threads. Native hardware scaling, sustained throughput and historical drift remain open. The audit task records disposition, leaving [CPU-FEC-10](../../checklist.md#task-cpu-fec-10) unchecked.

Executed: `$P "$D/audit_scope.py"` — exit 0 — verified the first thirteen local commits as a linear chain of single-parent changes with no tags or remote branches containing them. Both dependency locks matched the original. No deleted files or unexpected paths. Original branch and working branch confirmed.

Executed: `$P "$B/baseline.py"` — exit 0 — verified MERLIN-FEC-flat-v1 identities and twelve regression anchors. The independent record audit reconfirmed all 2,852 comparison keys and the 53 historical exceptions.
