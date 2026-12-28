# CPU FEC performance on a 16-vCPU Linux VM

[Method and decision record](design.md) · [Iteration costs](iterations.md) · [Reproduce](reproduce.md) · [Measurement tables](data/README.md) · [Acceptance](../../checklist.md#cpu-fec-performance)

**The clearest end-to-end gain was clean upstream at 64 KiB.** A job reused three codecs instead of constructing 150. Mean runtime fell by 329 ms. Downstream saved 54 ms on the equivalent payload, primarily through cheaper BCH operations. Severe correction still spends most payload FEC time in the existing FP64 sum-product decoder. No multicore execution was enabled in the application.

**Historical acceptance remains open.** The two builds produced identical audit records for all 2,852 archived cases. Both passed 2,799 original expectations and missed 53 upstream expectations. Even the preserved 0.8.4 Linux binary with its original driver reproduced today's results on those 53 inputs. [Detailed discrepancies](data/differences.csv) include one changed word classification versus the archive. Keep the original records and exact acceptance rules. Investigate runtime and host math differences on the original platform before sign-off. No cause is established.

## Whole simulation

Original master `d61ce9ce21c782e0c42ab25c2ceba4488b2f20c3` versus production source at `48c4f30d00fd799bac3ef95328aba03bff103e97`, MERLIN 1.0.5 release, rustc 1.100.1, Python 3.12.16, Ubuntu 22.04.5 on VMware, Intel Core Ultra 9 290HX Plus, 15.2 GiB RAM. The primary series uses one worker on virtual CPU 2, alternating ten paired trials after a warm-up per engine. Original and optimized share seeds, payload, modulation, cap, observation policy and build flags. Time includes native setup, waveform and reporting, excluding build and interpreter startup. Throughput is software processing speed. The guest's host scheduling and thermal conditions are unknown.

| Case | Before ms | After ms | Saved ms, paired 95% CI | Reduction | Speedup | Throughput gain |
| --- | ---: | ---: | --- | ---: | ---: | ---: |
| DS clean 45 dB | 419.57 | 365.91 | 47.97 to 59.36 | 12.79% | 1.147× | 14.67% |
| DS four corrected 24 dB | 467.06 | 462.56 | 1.75 to 7.25 | 0.96% | 1.010× | 0.97% |
| DS mixed 18 dB | 663.44 | 662.84 | −6.27 to 7.46 | 0.09% | 1.001× | 0.09% |
| US clean 45 dB | 1319.62 | 990.21 | 84.16 to 574.67 | 24.96% | 1.333× | 33.27% |
| US two corrected 19 dB | 200.31 | 191.38 | −33.01 to 50.85 | 4.45% | 1.047× | 4.66% |
| US four failures 24 dB | 545.11 | 510.76 | −76.40 to 145.11 | 6.30% | 1.067× | 6.73% |
| US mixed 18 dB | 320.81 | 316.17 | −53.06 to 62.34 | 1.45% | 1.015× | 1.47% |

Only the clean cases and small DS 24 dB change have intervals above zero. The mixed DS and three impaired US estimates are inconclusive. [Full statistics](data/timings.csv) include minima, maxima, mean, median, standard deviation, P95, CPU time, peak RSS, confidence intervals and all predecessor comparisons. Do not add percentages from different experiments. The primary rows are ds9 and triad versus base. Exploratory survey and large-payload processes also ran in the VM during some trials.

Clean uses 524,288 meaningful bits and 256-QAM. The DS 24 dB case uses 56,928 bits and 256-QAM with 20 iterations over four consecutive words. DS mixed uses 28,464 bits, 25 kHz, 64-QAM and seed 197 with 35 and 50 iterations, leaving 123 errors. US impaired uses 14,232 bits, 64-QAM at 19 and 18 dB, 256-QAM at 24 dB. The last uses 202 iterations and leaves 300 errors. Unless specified, spacing is 50 kHz, noise seed 41, PRBS15 seed 1, profile 0 or IUC 5, cap 50. [Rates and workload details](data/rates.csv) give actual shortening, padding, words, initializations, information and wire rates, iteration rates and cost per iteration.

### Payload scaling

Single observations at 1 and 10 MiB, pinned to CPU 5 at 45 dB. The second US 10 MiB run reversed execution order. These figures are descriptive only. The reverse order changed the sign of the result. Repeat sustained measurements on isolated native hardware before making a capacity claim.

| Payload | Original s | Optimized s | Reduction | Speedup |
| --- | ---: | ---: | ---: | ---: |
| DS 1 MiB | 1.876 | 1.060 | 43.5% | 1.77× |
| DS 10 MiB | 15.245 | 7.280 | 52.2% | 2.09× |
| US 1 MiB | 10.237 | 8.112 | 20.8% | 1.26× |
| US 10 MiB | 102.527 | 128.288 | −25.1% | 0.80× |
| US 10 MiB reverse | 162.051 | 120.520 | 25.6% | 1.34× |

## Individual operations

Ten paired release processes after warm-up, microseconds per call. [Operation statistics](data/operations.csv) include shortened words and all three US mother codes. Clean LDPC calls use reliable signs and converge before iteration one. Each DS LDPC sample averages mother calls for full and shortened input. The 12-error BCH measurements average nine seed/location patterns per trial.

| Operation | Original µs | Optimized µs | Reduction | Speedup |
| --- | ---: | ---: | ---: | ---: |
| DS LDPC construction | 26119 | 23168 | 11.3% | 1.13× |
| DS matrix | 7827 | 7251 | 7.4% | 1.08× |
| US long construction | 15925 | 14199 | 10.8% | 1.12× |
| US long matrix | 1175 | 1097 | 6.6% | 1.07× |
| US long sparse plan | 553 | 457 | 17.3% | 1.21× |
| DS LDPC encode | 184.24 | 153.13 | 16.9% | 1.20× |
| DS LDPC decode | 91.89 | 82.29 | 10.4% | 1.12× |
| US long LDPC encode | 268.02 | 144.14 | 46.2% | 1.86× |
| US half-long encode | 167.51 | 96.40 | 42.5% | 1.74× |
| US long LDPC decode | 523.22 | 542.68 | −3.7% | 0.96× |
| BCH encode | 909.98 | 65.92 | 92.8% | 13.81× |
| BCH decode clean | 1452.20 | 259.47 | 82.1% | 5.60× |
| BCH decode 12 errors | 4218.88 | 2036.96 | 51.7% | 2.07× |

Per-construction, matrix, plan and both LDPC decode intervals cross zero. DS LDPC encoding was unchanged in source. Its observed difference cannot be attributed to a new algorithm. US long encode saved 71–177 µs per call, with a 42–100 µs saving at half length. Cleaning up the repeated US setup produced the largest job-level setup saving. For 75 words setup took 218.33 ms originally and 30.67 ms finally. The earlier six-slot cache alone saved 14.14% clean wall versus original, then regressed 19 dB on repeat. One per family reduced setup from 50.70 to 26.86 ms in that case and removed 5.77 MiB mean peak versus six slots. These are distinct matched experiments.

[Incremental measurements](data/isolated.csv) isolate buffer ownership, BCH packing and syndrome changes. The in-place upstream encoder saved 50.1% for the full long word in its own trial. Packing the BCH feedback register cut encode time by 89.5% versus its predecessor. Evaluating odd roots in one pass and squaring for even roots cut clean decode by 86.5% versus the packed version. All 54 patterns at or below twelve errors recovered. The 27 patterns above twelve reported failure, with no observed miscorrection. This sample provides no guarantee beyond the correction radius.

### Resources and rejected experiments

| Clean 64 KiB metric | Original | Optimized | Change |
| --- | ---: | ---: | ---: |
| DS process peak, mean KiB | 55647 | 55629 | −18 |
| US process peak, mean KiB | 75292 | 76171 | +879 |
| DS CPU, one core | 99.63% | 99.67% | +0.04 pp |
| US CPU, one core | 99.45% | 99.61% | +0.16 pp |
| US intermediate vectors per word | 2 | 0 | −150 per 75 words |
| Native extension bytes | 13958120 | 13983384 | +25264 |

Total allocator counts and actual allocated bytes were unavailable. The US vector count is a code-path calculation. For 75 words it saves 1,135,440 requested bytes and 1,131,240 copied bytes. Subtract the parity moved in shortened outputs. Retaining decoder state trades some RSS for setup savings. The initial three-slot replacement policy thrashed on changing lengths. The interim six-slot cache raised single-grant memory. Both are superseded. The final three slots keep each mother and update validated length and cap. Preserve the earlier adverse mixed DS result and the inconclusive fixed-CPU repeat in the [decision record](design.md#cpu-fec-07).

## Correction, iteration limits and attribution

The table gives the highest sampled configured RxMER in dB at which any word needed work, needed at least three iterations, or reported uFEC. Each cell shows **25 / 50 kHz**. Three is a descriptive marker of substantial activity. This is a single-seed scan, so these are observations specific to the selected loading and payload. Failure can occur at the first observed activity. The [sweep](data/coarse.csv) includes measured MER and explicitly retains six downstream PLC failures without assigning them zero BER.

| Loading | First iteration | ≥3 iterations | uFEC |
| --- | --- | --- | --- |
| DS 256 | 31 / 30 | 25 / 24.5 | 23 / 23 |
| DS 1024 | 37 / 36 | 31 / 30.5 | 28.5 / 28.5 |
| DS 4096 | 42 / 40 | 36 / 36 | 34 / 34 |
| US 64 | 25 / 24 | 20 / 19.5 | 18 / 18 |
| US 256 | 31 / 30.5 | 31 / 30.5 | 31 / 30.5 |
| US 1024 | 37.5 / 36 | 37.5 / 36 | 37.5 / 36 |
| US 4096 | 43.5 / 42 | 43.5 / 42 | 43.5 / 42 |

[Cap-by-cap results](iterations.md) show why 50 can matter. Most measured recovery in the transition cases had occurred by ten to twenty iterations. The mixed downstream case needed 35 for one word. Allowing 50 instead of 30 cost 32.31 ms additional decoding and removed three errors. Other words spent the budget without further recovery. The production default remains 50.

### Where time goes

Measured instrumented means in ms. The last column is measured time inside the ldpc-toolbox decoder divided by simulation time. Construction also uses library code, so this is a lower bound on all library work. Matrix is nested inside setup. No equivalent FEC-disabled mode exists. Residual equals wall minus disjoint measured payload FEC calls and includes control FEC, observation, setup outside the codec and all other PHY work. Probe overhead is included in the residual. Compare rows with matching payloads when isolating correction cost.

| Workload | Residual | Payload FEC | LDPC decode | Toolbox share |
| --- | ---: | ---: | ---: | ---: |
| DS clean | 349.43 | 46.60 | 2.51 | 0.35% |
| DS corrected | 328.29 | 69.17 | 29.42 | 7.34% |
| DS mixed | 894.67 | 246.03 | 186.87 | 16.37% |
| US clean | 791.70 | 48.75 | 14.49 | 0.41% |
| US corrected | 120.11 | 43.61 | 16.54 | 9.86% |
| US four failures | 118.33 | 415.44 | 377.49 | 70.60% |
| US mixed | 117.57 | 186.95 | 160.44 | 52.59% |

The repeated upstream 64-QAM pair at 19 and 18 dB goes from 6 to 54 iterations and from 16.54 to 160.44 ms decoding. Clean runs are largely limited by work outside payload FEC. Instrumented and plain timings are separate series. A [separate paired overhead check](data/observer.csv) used ten trials per engine, 14,232 bits, 50 kHz 256-QAM and seed 41. Both directions at 45 and 24 dB had intervals spanning zero. The overhead is unresolved.

## Multicore and future work

For 256 copies of a captured full word, eight workers gave the highest observed clean throughput (DS 9.10×, US 5.53× versus one). Sixteen won at exhaustion (16.46× and 11.79×). The apparent superlinear DS result reflects the limits of unreplicated VM measurements. At cutoff, CPU rose from 99% to 1,288% DS and 1,264% US. The extra fifteen codecs cost about 5.4 and 5.9 MiB each. The first faster cutoff batch was four words. Empty dispatch cost about 1.3 ms for sixteen workers. [Worker evidence](data/workers.csv) includes all batch sizes and the [decision](design.md#cpu-fec-08) explains why production scheduling is unchanged.

GPU research is worth a controlled feasibility study for **batched high-correction FP64 LDPC decoding**, especially upstream. Start with the recorded 202-iteration and mixed workloads. Include transfer, launch, queueing, private scratch, early exits, failed decisions and complete latency. The small clean decoder share makes clean throughput a poor first target. Before that study, repeat on native hardware with known physical topology and sustained thermal controls. Recheck the original archive on its original runtime. No GPU code, new dependency, algorithm substitution or native hardware qualification is included.

## Engineering figures

Figures 1–6 use shared scientific outcomes and separate time series. Figures 7–12 show budget tradeoffs, independent BCH damage, clean sizes and first-word scaling. Figure 10 is downstream only. Figures 13–18 show process peaks, plain timing, paired stage changes and optimized execution shares. Incremental savings compare each operation with its predecessor. Cumulative savings compare against the original within each experiment. Lines connect samples only. The size panel marks reverse-order US measurements separately.

### Downstream figures

<picture><source media="(prefers-color-scheme: dark)" srcset="data/dark/downstream-1.png"><img alt="Downstream RxMER and decoder activity" src="data/light/downstream-1.png"></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="data/dark/downstream-2.png"><img alt="Downstream Iteration recovery, size and scaling" src="data/light/downstream-2.png"></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="data/dark/downstream-3.png"><img alt="Downstream CPU memory and execution breakdown" src="data/light/downstream-3.png"></picture>

### Upstream figures

<picture><source media="(prefers-color-scheme: dark)" srcset="data/dark/upstream-1.png"><img alt="Upstream RxMER and decoder activity" src="data/light/upstream-1.png"></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="data/dark/upstream-2.png"><img alt="Upstream Iteration recovery, size and scaling" src="data/light/upstream-2.png"></picture>

<picture><source media="(prefers-color-scheme: dark)" srcset="data/dark/upstream-3.png"><img alt="Upstream CPU memory and execution breakdown" src="data/light/upstream-3.png"></picture>
