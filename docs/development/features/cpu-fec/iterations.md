# Iteration limits and payload recovery

[Performance report](report.md) · [All budgets](data/budgets.csv) · [Adjacent limits](data/marginal.csv) · [Repeated transitions](data/transitions.csv)

The production cap is 50. Its difference from the 50 control is zero by identity. Early termination stays active. All controls below use 50 kHz, 14,232 meaningful bits, PRBS15 seed 1 and noise seed 41. Downstream profile 0 uses 256-QAM. Upstream IUC 5 uses 64-QAM. Before and after are instrumented wall milliseconds per run, one survey observation each. Timings include non-FEC work and VM scheduling variation. Counts and BER match exactly between builds at each cap.

## When more work helps

Ten measured observations per engine and cap, following warm-up, give the following changes on the optimized build. Each row recovered one additional LDPC word. Times are milliseconds per additional recovered word. Intervals describe the difference in mean decoder time between budget blocks. The mixed test uses a separate 25 kHz downstream 64-QAM profile, seed 197 and 28,464 meaningful bits.

| Case | Caps | Extra iterations | uFEC | Final errors | Increase in converged share | Decode cost (95% interval) | Wall cost |
| --- | --- | ---: | --- | --- | ---: | --- | ---: |
| DS 23.5 dB | 10 → 20 | 1 | 1 → 0 | 0 → 0 | 100 pp | 1.28 (1.07 to 1.49) | 0.30 |
| US 18.5 dB | 5 → 10 | 1 | 1 → 0 | 5 → 0 | 50 pp | 1.82 (1.59 to 2.05) | 3.04 |
| DS mixed 18 dB | 30 → 50 | 25 | 2 → 1 | 126 → 123 | 50 pp | 32.31 (31.60 to 33.02) | 32.81 |

The US case doubled its convergence count. Relative gains from zero successes are undefined. In the first row BCH had already corrected the five residual information errors at cap ten. The additional iteration resolved the LDPC failure. In the mixed case the first word converged on iteration 35 and the second exhausted 50. Raising the cap allowed five extra iterations on the first word and twenty on the second. The wall interval for DS 23.5 dB crosses zero. The [full adjacent-limit table](data/marginal.csv) retains unfavorable single-sample timing differences and undefined costs when no word was recovered.

Returns diminished beyond ten for this US waterfall and beyond twenty for the single DS waterfall word. More budget at 22 dB DS or 17 dB US left errors and uFEC unchanged. The 35-iteration recovery argues for preserving the production limit. No 100-iteration characterization or forced iterations were used.


## Clean channel

### Downstream clean channel

| RxMER dB | Limit | Mean iterations | CCW | uFEC | BER | Before ms | After ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 45 | 5 | 0 | 0 | 0 | 0 | 261.24 | 326.05 |
| 45 | 10 | 0 | 0 | 0 | 0 | 230.33 | 291.13 |
| 45 | 20 | 0 | 0 | 0 | 0 | 224.85 | 213.35 |
| 45 | 30 | 0 | 0 | 0 | 0 | 233.90 | 326.34 |
| 45 | 50 | 0 | 0 | 0 | 0 | 194.65 | 252.51 |

### Upstream clean channel

| RxMER dB | Limit | Mean iterations | CCW | uFEC | BER | Before ms | After ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 45 | 5 | 0 | 0 | 0 | 0 | 243.28 | 94.35 |
| 45 | 10 | 0 | 0 | 0 | 0 | 200.74 | 93.15 |
| 45 | 20 | 0 | 0 | 0 | 0 | 216.81 | 92.51 |
| 45 | 30 | 0 | 0 | 0 | 0 | 175.57 | 92.45 |
| 45 | 50 | 0 | 0 | 0 | 0 | 216.57 | 94.20 |

## Correction and waterfall

### Downstream correction and waterfall

| RxMER dB | Limit | Mean iterations | CCW | uFEC | BER | Before ms | After ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 24 | 5 | 4 | 1 | 0 | 0 | 197.32 | 263.59 |
| 24 | 10 | 4 | 1 | 0 | 0 | 215.70 | 341.94 |
| 24 | 20 | 4 | 1 | 0 | 0 | 241.27 | 377.48 |
| 24 | 30 | 4 | 1 | 0 | 0 | 312.75 | 388.22 |
| 24 | 50 | 4 | 1 | 0 | 0 | 311.82 | 386.92 |
| 23.5 | 5 | 5 | 0 | 1 | 0.0080804 | 276.81 | 389.32 |
| 23.5 | 10 | 10 | 0 | 1 | 0 | 219.77 | 405.74 |
| 23.5 | 20 | 11 | 1 | 0 | 0 | 243.74 | 360.81 |
| 23.5 | 30 | 11 | 1 | 0 | 0 | 360.56 | 397.65 |
| 23.5 | 50 | 11 | 1 | 0 | 0 | 327.90 | 406.09 |

### Upstream correction and waterfall

| RxMER dB | Limit | Mean iterations | CCW | uFEC | BER | Before ms | After ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 19 | 5 | 3 | 2 | 0 | 0 | 170.75 | 103.35 |
| 19 | 10 | 3 | 2 | 0 | 0 | 239.28 | 103.15 |
| 19 | 20 | 3 | 2 | 0 | 0 | 232.96 | 104.11 |
| 19 | 30 | 3 | 2 | 0 | 0 | 150.28 | 103.26 |
| 19 | 50 | 3 | 2 | 0 | 0 | 196.28 | 103.43 |
| 18.5 | 5 | 4 | 1 | 1 | 0.00035132 | 187.59 | 107.57 |
| 18.5 | 10 | 4.5 | 2 | 0 | 0 | 169.80 | 109.51 |
| 18.5 | 20 | 4.5 | 2 | 0 | 0 | 161.45 | 109.91 |
| 18.5 | 30 | 4.5 | 2 | 0 | 0 | 216.12 | 109.06 |
| 18.5 | 50 | 4.5 | 2 | 0 | 0 | 158.75 | 110.47 |

## High correction and exhaustion

### Downstream high correction and exhaustion

| RxMER dB | Limit | Mean iterations | CCW | uFEC | BER | Before ms | After ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 23.25 | 5 | 5 | 0 | 1 | 0.017285 | 267.08 | 366.50 |
| 23.25 | 10 | 10 | 0 | 1 | 0.016653 | 274.26 | 209.23 |
| 23.25 | 20 | 20 | 0 | 1 | 0.016653 | 305.66 | 426.11 |
| 23.25 | 30 | 30 | 0 | 1 | 0.016653 | 359.14 | 466.32 |
| 23.25 | 50 | 50 | 0 | 1 | 0.016653 | 325.30 | 398.81 |
| 22 | 5 | 5 | 0 | 1 | 0.038294 | 279.73 | 275.02 |
| 22 | 10 | 10 | 0 | 1 | 0.038294 | 382.75 | 409.97 |
| 22 | 20 | 20 | 0 | 1 | 0.038294 | 321.80 | 304.46 |
| 22 | 30 | 30 | 0 | 1 | 0.038294 | 327.37 | 470.95 |
| 22 | 50 | 50 | 0 | 1 | 0.038294 | 396.86 | 452.54 |

### Upstream high correction and exhaustion

| RxMER dB | Limit | Mean iterations | CCW | uFEC | BER | Before ms | After ms |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 18 | 5 | 4.5 | 1 | 1 | 0.01595 | 124.97 | 109.28 |
| 18 | 10 | 7 | 1 | 1 | 0.01595 | 156.87 | 119.68 |
| 18 | 20 | 12 | 1 | 1 | 0.01595 | 163.29 | 137.55 |
| 18 | 30 | 17 | 1 | 1 | 0.01595 | 188.84 | 155.67 |
| 18 | 50 | 27 | 1 | 1 | 0.01595 | 227.06 | 193.46 |
| 17 | 5 | 5 | 0 | 2 | 0.035273 | 134.84 | 112.18 |
| 17 | 10 | 10 | 0 | 2 | 0.035273 | 152.25 | 129.88 |
| 17 | 20 | 20 | 0 | 2 | 0.035273 | 205.35 | 166.22 |
| 17 | 30 | 30 | 0 | 2 | 0.035273 | 257.27 | 209.63 |
| 17 | 50 | 50 | 0 | 2 | 0.035273 | 331.76 | 278.37 |
