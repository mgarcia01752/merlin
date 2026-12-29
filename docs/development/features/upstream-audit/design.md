# Upstream scientific replay

[Architecture](../../../architecture.md#upstream-scientific-replay) · [REQ-US-AUDIT](../../../requirements.md#req-us-audit) · [Official tasks](../../checklist.md#upstream-scientific-replay) · [Open CPU-FEC-10](../cpu-fec/design.md#cpu-fec-10)

[Engineering report](report.md) · [Reproduction](reproduce.md)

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

[Population](data/population.csv) joins all 1,432 upstream records to authenticated checkpoint configurations. First success is the lowest sampled dB with any zero-uFEC run in that spacing/order, a descriptive waterfall marker pooled over seeds and budgets. Offsets span −6 to 0 dB among discrepancies. [Controls](data/controls.csv) select the nearest unaffected level at identical configuration, payload and seed (12 unique trials). Coding padding is information fill summed over grants. Word lists are per grant.

Only the 14,232-bit coarse campaign differs (28/308 seed 41, 25/308 seed 73). The 816 longer fine runs changed both seeds and levels. All affected runs used IUC 5, PRBS15 seed 1, 56 minislots, pilot 8 at 25 kHz (26/716) or 1 at 50 kHz (27/716). They sent 12 or 24 symbols and 2–6 words. All had a 50-iteration failure. Another 758 upstream trials also exhausted the cap, including 546 above 32-QAM. Exhaustion alone cannot explain the pattern.

[map_symbol](../../../../crates/ofdma/src/signal_processing/qam.rs) uses PHY Table 54 energy 2/10/10/20 for the four orders. [Annex labels](../../../../crates/ofdma/tests/qam_mapping.rs) index literal coordinates including rectangular and cross constellations. No generic Gray relabeling. [max_log](../../../../crates/ofdma/src/signal_processing/demapping.rs) reduces squared distances per class, MSB first. Equal class minima yield zero. Missing cells yield erasures. The [receiver](../../../../crates/ofdma/src/receiver/framing.rs) uses variance 0.02, clips at ±50 and reverses randomization by sign. Toolbox initial hard decision uses ≤0 for either signed zero. MERLIN excludes erasures from change counts. No low-order-specific decoder or nearest-label branch. Test the impact of confidence and decision margins separately.

Executed: `$P -B "$L/stats.py"` — exit 0 — verified 25/136, 24/136, 3/136 and 1/136 at orders 4 through 32 and 0/888 higher.
Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdma --test qam_mapping --test randomization --test rxmer_channel --test api_soft_observations` — exit 0 — verified 11 tests.

## US-AUDIT-03

[Task](../../checklist.md#task-us-audit-03)

[Snapshot hooks](../../../../tools/testing/fec_benchmark/upstream_trace.py) install an [ordered byte writer](../../../../tools/testing/upstream_audit/trace.rs) in local exports only. [Compare](../../../../tools/testing/upstream_audit/compare.py) reads binary64 or bytes. [Component statistics](data/floating.csv), [discrete streams](data/discrete.csv) and [soft decisions](data/soft.csv) cover both userspaces for 53 cases, 12 matched controls and exploratory 12, 260 and 1000. Columns archive/old mean reconstructed 24.04, host/new 22.04, never an original historical waveform. Offsets start at zero. Relative error excludes zero reference, reported separately. Signed zeros are adjacent ULP keys. The minimum squared-distance gap uses actual cell loading including complementary positions. Demapper channels use nominal-loading cells only. Payload positions are modulo nominal width, not a claim of constant loading.

Executed: `$P -B tools/testing/fec_benchmark/upstream_trace.py observed2` — exit 0 — built 29427372 snapshot 7e577fd9d44d8353de7228fdd6d862a3e6b99815255cafa6f71ebc199014affa.
Executed: `local/doc-plots/bin/python -B "$L/compare.py"` — exit 0 — verified 136 full digests against plain builds, independent bit counts and exact stage comparisons. At 25 kHz root 1955 differs by one ULP and affects 26 transmitted waveforms, 25 wire vectors, no initial decisions. At 50 kHz every captured decoder input agrees. Syndromes differ in all 53. No NaN or infinity.
Executed: `local/doc-plots/bin/python tools/testing/upstream_audit/compare.py "$L/complete/24/0" "$L/complete/22/0"` — exit 0 — verified the first unequal root independently.

## US-AUDIT-04

[Task](../../checklist.md#task-us-audit-04)

[Runtime matrix and noise reconstruction](runtime.md) compare Linux userspaces on the same VM. The retained wheel and archived driver match 53/53 archived outcomes on 24 and 26, 0/53 on 22. Masking FMA dispatch produced one shared third result set, 1 archive match, 10 host matches and 42 neither. Do not apply this mask as a fix. All three masked audit digests 78cb0231b87ade883425bd2e1a2d948938430bf852d72e959aab4d1e79efb20b.

Executed: `bash "$L/experiments"` — exit 0 — verified 159 GLIBC_TUNABLES=glibc.cpu.hwcaps=-FMA cases, same wheel and driver.
Executed: `cmp "$L/noise.log" "$L/noise2.log"` — exit 0 — verified identical independent [noise replay](../../../../tools/testing/upstream_audit/noise.py) on both trace sets using opposite userspaces.
Executed: `$P tools/validation/sw_qa.py focused --lint-checker` — exit 0 — verified seven checks after correcting the comparison tool annotations.

## US-AUDIT-05

[Task](../../checklist.md#task-us-audit-05)

[Standalone example](../../../../tools/testing/upstream_audit/isolated.rs) reads [word descriptors](data/words.txt) and two sets of captured wire LLRs. Each line gives index then ordered family/retained/payload counts (0 long, 1 medium, 2 short). Compute each grant's transport as floor(sum retained / 8) × 8 before assigning meaningful bits. A first diagnostic omitted this rounding. The independent payload check rejected it at row 716. The [validated results](data/decoder.csv) include the corrected four fill bits and preserve production counts.

For each cap compare decisions under the two input vectors and two library implementations. The last four columns count changed mother decisions when swapping just math or just input from each endpoint. Of 137 affected words no decisions differed at caps 1, 5 or 10. Differences first appeared in 21 at 20, reached 74 at 30 and 122 at 50. These are sampled caps. Among 186 total words per side, 33 failed shortened-zero verification at 50, all nonconvergent. Restored known-zero inputs are finite +50. No converged word failed that check.

At index 10 the second word (shortened medium, 3,696 retained, zero meaningful bits) converges to identical decisions at 31 vs 42. The first word fails on both sides and accounts for 370 vs 350 source errors. At 920 the fourth word (short, K/N 840/1120, 420 shortened, 700 transmitted) fails at 50 vs passes at 47 with 70 different mother decisions. Syndrome and convergence agree. This word contains no source payload. The first word contributes all 1,442 errors. Word five also changes decisions but still fails. The same LLRs reproduce these outcomes with fresh and reused codecs.

Executed: `bash "$L/validate.sh"` — exit 0 — verified 4,632 isolated cap outputs, repeated and fresh at 50, across 68 jobs per input/runtime pair.
Executed: `$P -B "$L/decode.py"` — exit 0 — verified all full-cap mother decisions against their paired traces and independently reconciled source error counts, CCW and uFEC on all 53.

## US-AUDIT-06

[Task](../../checklist.md#task-us-audit-06)

[Per-trial substitutions](data/substitutions.csv) and the [updated disposition](data/inventory.csv) use the unchanged 0.8.4 wheel under 24.04. Route either [sincos or tanh](../../../../tools/testing/upstream_audit/substitute.c) or both to the host math library. Compare result digests with neither, each alone and both. A function contributes if changing it alters the result at either setting of the other. Interactions matter. Joint replacement and whole-libm replacement independently reproduce all 53 host digests. Of 26 trials at 25 kHz, 25 depend on both functions. At index 152 the root difference disappears before the wire. Only tanh changes that result and all 27 at 50 kHz.

The [shared transform](../../../../crates/dsp/src/transform.rs) creates the first unequal imaginary root (1955 of 2048 at length 4096). The locked ldpc-toolbox arithmetic.rs Phif64::phi takes −ln(tanh(max(x, 1e−30)/2)). A diagnostic paired call using the same argument in the isolated 920 run first differed at tanh call 6071, input 0x1.dfd14d22e776p−3, returning 0x1.d73a23423ab0cp−3 vs 0x1.d73a23423ab0ep−3. This is a call in the job, not a trace of node state inside word four. Row messages are subtracted from current variables, transformed, reduced in row order and updated in place. No schedule or check ordering changed.

[Additional cases](data/additional.csv) retain every failure specific to 24.04. Swapping the same pair restored all 126 fine upstream reports and the downstream echo check on 24.04. No per-function claim for that separate group.

Executed: `cmp "$L/joint" "$L/wheel22"` — exit 0 — verified all 53 host reports with the two-symbol substitution.
Executed: `$P -B "$L/sub.py"` — exit 0 — verified 28 tanh-only and 25 interacting endpoint changes. Both binary builds and original checkpoints preserved.
Executed: `$P -B "$L/extramap.py"` — exit 0 — verified all 127 opposite-direction cases with production source 29427372.

## US-AUDIT-07

[Task](../../checklist.md#task-us-audit-07)

**Corrective decision and proposed reproducibility policy**

There is no demonstrated production defect. Exact results change under two external math implementations with byte-identical executables. Both yield internally consistent parity, classifications and source comparisons. Do not patch production, pin a feature mask, replace golden values or relax acceptance. The historical evidence gap is runtime attribution per input. No archived count was shown to be transcribed incorrectly.

Proposed for separate review under [REQ-CPU-FEC-01](../../../requirements.md#req-cpu-fec-01) and [REQ-FEC-BENCH-01](../../../requirements.md#req-fec-bench-01)

1. Require exact replay in a declared environment. Store signed-off build and per-campaign receipts with each input set including CPU dispatch, loader, math hashes, rounding mode, compiler, target features, FP contraction rules, seed and draw order. Retain images and exact smoke vectors.
2. Check PRBS, raw words, Gaussian pairs, transform coefficients, LLRs and decoder status independently. Preserve full-cap failure outputs and payload normalization. Never mix environment results per failing key to manufacture a pass.
3. Qualify each native platform against the unchanged archive. A future portable reference might fix transcendental implementations and reduction order, but first requires validated accuracy, speed measurements and explicit approval. Report statistics separately from discrete acceptance.
4. Before GPU equivalence work, freeze the CPU runtime and boundary fixtures. Require matched precision, convergence, parity, payload and workload definition. Escalate platform differences individually.

Executed: `bash "$L/scope"` — exit 0 — verified no production, baseline, dependency, workflow, version or original measurement changes against 29427372.

## US-AUDIT-08


[Task](../../checklist.md#task-us-audit-08)

[Matrix and timings](qualification.md) distinguish the official comparisons from the reconstructed pair of campaigns. Both full audits returned failures in each userspace. The 24.04 helper also used incorrect tail syntax after collecting its complete partitions. Verified the raw files independently. Two initial local gate runs saw newly created CSV evidence before links were in place. The shared checkout also moved temporarily to master and the phase 5 write stopped until the investigation checkout was restored. No master commit was made. Reran the full gate after linking all existing tables.

Executed: `bash scripts/check-before-push.sh` — exit 0 — verified formatting, Clippy, 1,089 workspace tests (7 skipped), examples, 4 test cases, 143 analysis tests, PNM, CLI, documentation and Python checks with production 29427372.
Executed: `bash "$L/qtcheck"` — exit 0 — verified warnings-denied Rustdoc, 736 Qt Rust tests (two ignored) and 663 QML tests.
Executed: `bash "$L/nativecheck"` — exit 0 — verified 295 installed API tests including Rust parity, scientific fast and three smoke checks.
Executed: `$P -B "$L/matrix.py"` — exit 0 — verified four complete maps of 2,852 distinct keys, exact paired agreement and campaign reconstruction. The 24.04 canonical map digest is 9c496155fe19ff31b000ac8ce7cdc620d6a046bc5107ed89d1dd85fb57b5144f.
Executed: `bash "$L/perf.sh"` — exit 0 — verified 132 release points including warm-ups and 22 kernel batches with matched decisions.

## US-AUDIT-09

[Task](../../checklist.md#task-us-audit-09)

[Report and figures](report.md) answer the 20 engineering questions. The [procedure](reproduce.md) separates the strict historical comparison from explicitly named runtime diagnostics. [Two discovery tests](../../../../tools/testing/test_upstream_audit.py) check the original cohort, controls and fixture at routine cost. The first plotting lint run reported excess local variables. Split panels by purpose and verified byte-identical renderings.

Executed: `bash "$L/regfinal"` — exit 0 — verified both 65-point fingerprints and captured noise, wire, mother, syndrome and decision hashes for 920 and 12. Strict seven-point installed check returned 1 with five original failures as expected.
Executed: `bash "$L/codegen"` — exit 0 — verified the isolated 700-value test under both decoder builds and both math runtimes.
Executed: `bash "$L/variant"` — exit 0 — verified identical per-cap decision bytes for cases 0, 10 and 920 with fixed 24.04 vectors and only host tanh substituted, compared to host decoder replay.
Executed: `$P -m unittest discover -s tools/testing -p 'test_*.py'` — exit 0 — verified all 29 tests including the original IDs and short-word fixture.
Executed: `local/doc-plots/bin/python -B tools/testing/fec_benchmark/upstream_figures.py` — exit 0 — verified both themed panels against the recorded source tables.

## US-AUDIT-10

[Task](../../checklist.md#task-us-audit-10)

[Pre-closure commits](data/commits.csv) map planning (0) and investigation phases to full messages. The closing commit is the first child of 3f2d4e86 on this branch. Its own identity is available in Git and the ignored local receipt. [Evidence ledger](data/ledger.csv) covers comparison tables, raw partitions for the additional runtime, installed wheel input, tools and plots. Human-readable reports are versioned with the evidence. The [historical qualification](../../checklist.md#task-cpu-fec-10) stays open. No change to the [CPU study](../cpu-fec/design.md#cpu-fec-10) or the [scientific archive](../fec-benchmark/data/v1/manifest.json).

Executed: `bash "$L/chain"` — exit 0 — verified ten saved messages and SHAs against Git, original master and origin/master pointers, no merges, protected paths, open gate and version.
Executed: `$P -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — verified 55 traceability tests.
Executed: `$P tools/validation/sw_qa.py focused --lint-checker` — exit 0 — verified 11 checks including integration, documentation, format, lint and Clippy after panel separation.
