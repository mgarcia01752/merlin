# CPU FEC measurement tables

[Study and controls](../design.md) · [Acceptance](../../../checklist.md#task-cpu-fec-09)

All rates are software execution rates. Empty fields mean unavailable or inapplicable. Decimal summaries round to eight significant digits after testing exact observations. Do not use rounded survey columns as a replacement scientific reference. [Source manifest](sources.json) gives row counts and SHA-256 of local JSONL samples including warm-ups and binary identities for native runs. Raw runs stay local.

## Series key

| Run | Original or preceding engine | Candidate | Scope |
| --- | --- | --- | --- |
| pairs4 | reference | reuse | rejected three-slot replacement |
| slots4 | reference | slots | six-slot cache |
| pairs5 | reference, slots | buffers | in-place parity |
| pairs6 | reference, buffers | packed | packed BCH |
| pairs7 | reference, packed | syndrome | even-root derivation |
| confirm7 | packed | syndrome | mixed repeat on CPU 2 |
| finalpairs, confirm9 | base | final_plain | six-slot uninstrumented, then 19 dB repeat on CPU 2 |
| probe9 | reference | syndrome | six-slot diagnostic |
| triad | base, final_plain | family_plain | final upstream, CPU 2 |
| traces | reference, syndrome | family | final upstream with probes, CPU 2 |
| ds9 | base | family_plain | final downstream, CPU 2 |

The original release is base or reference (probed). Final builds use the one-per-family policy. Probed DS stages are from pairs7, before the last US-only adjustment. Trials with different affinity or background load are distinct studies. Within each repeated series, compare only matching points and trial ordinals. One warm-up per engine and point precedes at least ten alternating measured trials. Each starts a new process, so the warm-up exercises filesystem and machine state. Codec construction remains inside the native timing boundary.

## Units and columns

- [Timings](timings.csv) uses milliseconds except process high-water RSS in KiB and CPU as percent of one core. The table includes adverse experiments. Nested matrix and toolbox measures must never be added to init and decode. [Isolated](isolated.csv) uses microseconds per call, averaging repetitions within each Rust invocation first. ops5, ops6 and ops7 correspond to buffers, packed and syndrome. DS 14400 kernel timings average full and shortened-path mother calls. Paired rows give minimum, maximum, arithmetic mean, median, sample standard deviation and nearest-rank P95. Saved means original minus candidate. Low/high bound a two-sided paired 95% interval using 2.263 sample standard errors, conservative above ten. Reduction is 100 × saved / original mean. Speedup is original / candidate mean, gain is 100 × (speedup − 1) for equal work. Interpret only time rows as throughput.
- [Rates](rates.csv) uses totals divided by mean wall seconds for word, meaningful bit and encoded bit rates. Iteration rates use decoder seconds. Timing per word or iteration is in microseconds. Toolbox percentage is nested decoder time divided by total wall. Identity is the SHA-256 of the native result. [Extended](extended.csv) and [reverse order](reverse.csv) plus [earlier size controls](sizes.csv) use milliseconds for CPU and wall. Peak is KiB, bits count meaningful source bits and padding is coding padding.
- [Sweep](coarse.csv) and [budgets](budgets.csv) provide configured dB and receiver MER, counts, histogram (iteration=count), distribution (mother/retained information=count), pre-LDPC and post-LDPC source errors and BER. Final BER follows BCH on DS. The limit column is the configured cap, last_success excludes failures. The original and candidate times are milliseconds. The survey combines unchanged DS paths from finalcoarse/finalbudgets with familycoarse/familybudgets on US. Historical pilots and survey passes may have concurrent QA or other trial load. Use for observations, not timing inference.
- [Marginal changes](marginal.csv) compare adjacent candidate caps, one sample each. Savings in errors and uFEC use lower minus higher cap. Recovery is additional converged words divided by all words in percentage points, or by previously converged words in relative percent. Negative marginal times can arise from noise. [Transitions](transitions.csv) repeats three selected cap changes including the 35-iteration recovery. [Earlier transitions](recovery.csv) preserve the six-slot experiment. Times are milliseconds, a/b identify lower/higher cap, extra is after minus before. Separate blocks by cap use an approximate independent-means interval with 2.263 times the root summed squared standard errors. Every selected transition recovered one additional LDPC word.
- [Workers](workers.csv) reports elapsed ns per batch, one sample. Each worker has private state. A checksum fingerprints decisions within one Rust build. CPU and peak RSS cover the whole process, repeated for each batch size. Divide batch size by seconds for throughput, compare one-worker time with N-worker time for speedup and divide that ratio by N for efficiency.
- [Historical discrepancies](differences.csv) uses zero-based row indices into the v1 upstream CSV, excluding its header. Archived and current bits count errors within requested_bits. The last two columns are SHA-256 of the complete current reports from the frozen checkout and the optimized wheel. All listed hashes also matched fresh runs of the original v0.8.4 wheel and archived driver on this VM. The archived counts remain authoritative for the historical gate.
- [Final operation pairs](operations.csv) use the isolated schema and microseconds. [Probe overhead](observer.csv) reports ten paired measurements per control. Extra milliseconds equal instrumented minus plain wall time.

## Figure downloads

| Sheet | Light | Dark |
| --- | --- | --- |
| Downstream reception | [Light](light/downstream-1.png) | [Dark](dark/downstream-1.png) |
| Downstream correction and scaling | [Light](light/downstream-2.png) | [Dark](dark/downstream-2.png) |
| Downstream runtime composition | [Light](light/downstream-3.png) | [Dark](dark/downstream-3.png) |
| Upstream reception | [Light](light/upstream-1.png) | [Dark](dark/upstream-1.png) |
| Upstream correction and scaling | [Light](light/upstream-2.png) | [Dark](dark/upstream-2.png) |
| Upstream runtime composition | [Light](light/upstream-3.png) | [Dark](dark/upstream-3.png) |
