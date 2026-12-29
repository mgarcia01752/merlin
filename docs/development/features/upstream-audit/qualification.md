# Archive and performance qualification

[Investigation](design.md#us-audit-08) · [All keys](data/matrix.csv) · [Nonidentical flat reports outside the 53](data/detail.csv) · [Additional failures](data/additional.csv)

Each column counts matches to the original scientific rules. Original is d61ce9ce. Optimized uses the production code at 48c4f30d, identical through 29427372. No corrective engine exists. The last column reconstructs the mixed campaign using **all** coarse trials on 24.04, **all** fine and frequency-selective trials on 22.04 for each build. This is a diagnostic join of two complete replays. It does not change the qualification criteria.

| Comparison | Archived | Original 22 | Optimized 22 | Original 24 | Optimized 24 | Campaign reconstruction |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Downstream flat | 1,360 | 1,360 | 1,360 | 1,360 | 1,360 | 1,360 |
| Upstream flat | 1,432 | 1,379 | 1,379 | 1,306 | 1,306 | 1,432 |
| Frequency-selective | 60 | 60 | 60 | 59 | 59 | 60 |
| Bit-error counts | 2,852 | 2,800 | 2,800 | 2,727 | 2,727 | 2,852 |
| Iteration histograms | 2,852 | 2,850 | 2,850 | 2,839 | 2,839 | 2,852 |
| CCW | 2,852 | 2,851 | 2,851 | 2,844 | 2,844 | 2,852 |
| uFEC | 2,852 | 2,851 | 2,851 | 2,844 | 2,844 | 2,852 |
| All required comparisons | 2,852 | 2,799 | 2,799 | 2,725 | 2,725 | 2,852 |
| Failures | 0 | 53 | 53 | 127 | 127 | 0 |

All 2,852 keys agree between implementations in each runtime. For shaped trials the comparison is the existing check outcome. For flat trials we also compare the result digest. Aside from the discrete failures, 17 (22.04) and 27 (24.04) flat digests differed with MER changes of at most 1.4211 × 10⁻¹⁴ and 7.1055 × 10⁻¹⁵ dB respectively within the existing 10⁻⁸ dB rule. No such MER difference occurred among the original 53. The 24.04 echo case counted 7,715 vs 7,787 errors in 56,928 bits with unchanged iterations and four uFEC. Missing payload comparisons on failed acquisitions remain missing. Equality of status and recorded counters does not imply successful acquisition.

## CPU results

[Paired measurements](data/performance.csv) include 89 kernel metrics plus wall time and high-water RSS for six full loops. Each release pair alternated order, one warm-up and ten measured repetitions with the [existing runner](../../../../tools/testing/fec_benchmark/cpu_trials.py) and [kernel tests](../../../../tools/testing/fec_benchmark/cpu_operations.py). Input labels give direction, kHz, order, dB, seed, bits and cap. Positive reduction means faster or smaller. Low and high bound the paired mean saving at 95% using the [existing method](../../../../tools/testing/fec_benchmark/cpu_compare.py). No causal claim about host scheduling.

| Workload | Original mean ms | Optimized mean ms | Runtime change |
| --- | ---: | ---: | ---: |
| Clean downstream, 32 KiB | 387.6 | 363.8 | −6.1% |
| Clean upstream, 32 KiB | 664.2 | 561.4 | −15.5% |
| Downstream corrected and exhausted, 85 iterations | 789.4 | 746.2 | −5.5% |
| Upstream 5.75 dB, 92 iterations | 410.5 | 377.9 | −8.0% |
| Upstream 11 dB, 247 iterations | 424.9 | 365.4 | −14.0% |
| Upstream 0.75 dB, two exhausted | 399.9 | 473.2 | +18.3% |

All six full-loop time intervals cross zero, including the slower cutoff result. Mean peak RSS grew 0.7–2.6% upstream with job-owned codec storage. Downstream varied by about 0.1%. BCH encode measured 14.81×, clean BCH decode 6.20× and 12-error decode 2.35×. Long LDPC encode measured 2.08×. Long initialization and clean decode intervals crossed zero. The audit added no code to either application path. The original [CPU study](../cpu-fec/report.md) retains its own sample sizes and evidence.

## Modulation experiment

[Eleven-order comparison](data/low.csv) pairs exact inputs between userspaces at 50 kHz, seed 41, 14,232 bits and the lowest coarse level for each order. Every pair has identical wire values. The fraction at ±50 falls from 76.3% for 4-QAM to 11.7% for 64-QAM and 3.3% for 4096-QAM. Median magnitudes are 50, 47.27, 27.54, 14.46 and 8.37 through 64-QAM. With unchanged inputs and differing library math, 1,049, 975, 257 and 137 final mother decisions changed at the first four orders and zero at the remaining seven. Index 852 even has different final mother bits with the same reported counters. These are stress examples, not an invariant property of high-order QAM. Different levels, grant plans and matrices prevent attributing causality to saturation alone.
