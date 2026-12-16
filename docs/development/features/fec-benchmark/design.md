# Scientific FEC impairment benchmark

[Architecture](../../../architecture.md#scientific-fec-impairment-benchmark) · [Requirement](../../../requirements.md#req-fec-bench-01) · [Delivery checklist](../../checklist.md#scientific-fec-impairment-benchmark)

## Experiment matrix

First establish a clean receiver control, then hold the source, loading, physical resource allocation, receiver mode, iteration limit and channel response fixed while sweeping configured flat RxMER. Use unity physical response and unity CM pre-equalization. Report the receiver's measured MER separately. Evaluate each executable uniform loading at 25 and 50 kHz in each direction. Discover loading from the actual profile or burst descriptor. Record unsupported mode/spacing/code combinations explicitly. Use a fixed meaningful payload budget for comparisons and report actual capacity, overhead and duration.

Bracket the waterfall with coarse points, refine between the last reliable and first failed regions, then spend independent noise seeds at the transition. Compare frequency-selective impairments using signed tilt, ripple, notch and reproducible random variation, with flat controls. Test multi-region loading and a robust center band, downstream MainModulation/SkipModulation and upstream minislot overrides. Run physical echo and compensation separately with the channel model's admitted input combinations.

## Reuse and measurement ownership

| Quantity | Production owner and independent check |
| --- | --- |
| Downstream profile, waveform and post-FEC comparison | [Full-loop sweep](../../../../crates/ofdm/src/api/full_loop/sweep.rs), [channel report](../../../../crates/ofdm/src/simulation/channel/results.rs) and [recorded stress experiment](../../../user/impairments/experiments.md#finding-the-post-fec-error-boundary). Retain LDPC iterations and BCH outcomes separately. |
| Upstream scheduled bursts, actual loading and LDPC outcomes | [Session](../../../../crates/ofdma/src/api/session.rs), [receiver instruments](../../../../crates/ofdma/src/instruments/mod.rs) and [validated 25/50 kHz grids](../profile-performance/full-width-validation.md). Keep IUC, loading groups, grant geometry, shortening and code family separately identifiable. |
| Controlled impairments | [Downstream RxMER Designer](../../../../crates/ofdm/src/signal_processing/rxmer_designer.rs), [upstream design tests](../../../../crates/pnm-input/tests/upstream_rxmer_design.rs) and [upstream measurement admission](../../../user/upstream/measurements.md). Record the configured reference plane and receiver tap for each measurement. |
| Codec and modulation controls | [Codec](../../../../crates/fec-codec/src/lib.rs), [coding references](../../../reference/coding-mode.md), [upstream label tests](../../../../crates/ofdma/tests/qam_mapping.rs) and [native Shannon bound](../../../../crates/dsp/src/shannon.rs). The gross-loading bound is an ideal reference, never an empirical decoder threshold. |
| Independent consumer and routine QA | [Native Python](../../../../bindings/python/python/merlin/__init__.py) and [SW-QA](../../../../tools/validation/sw_qa.py). Extended characterization runs explicitly outside routine QA. |

## Sampling and evidence

Measure wall time and completed words on pilot runs before fixing the extended sampling budget. Record seed inventory, receiver, source and noise settings, configured and observed MER, erroneous and independently compared meaningful bits, codeword categories and iteration counts. Preserve unavailable observations as missing. Separate acquisition failure, decoder failure, cancellation and exhaustion of a resource budget. A trial with zero comparisons has undefined BER. Compute combined BER from sums of counts.

Use independently seeded runs as statistical replicates. Report the number of replicates and the distribution of per-run outcomes as well as pooled counts. For independent replicates with zero failing runs the one-sided 95% upper bound on run failure probability is $1-0.05^{1/n}$ for $n$ replicates. A bit-level BER plot labels zero observed errors and its denominator separately. It cannot use the independent-run bound as a BER value. Interleaved words and bits in a shared realization can have correlated errors.

Use optimized native execution. Store compact reports, configuration and result digests, build revision, explicit limits and a resumable checkpoint per operating point. Separate immutable accepted baselines from candidate outputs. Select fast regression cases from the observed failure, transition and reliable regions. Target under 30 seconds for smoke and 2–5 minutes for warm fast regression. Validate seed/configuration mismatch rejection and deliberate counter, normalization and denominator regressions before accepting the fast suite.

The existing stress and full-width IUC experiments document specific finite operating points. New performance curves require measured sweeps, reproducible commands, sample counts, confidence limits and figures derived from the recorded data. Hardware correlation requires independent measurements.


## Methodology review

[FEC-BENCH-A](../../checklist.md#task-fec-bench-a) governs this design. The initial matrix uses both spacings and the orders admitted by the native channel builders. Downstream's [CMTS choices](../../../../crates/ofdm/src/api/cmts.rs) expose 16, 64, 128, 256, 512, 1024, 2048, 4096, 8192 and 16384-QAM. Upstream's [configuration API](../../../../crates/ofdma/src/api/mod.rs) validates the combination of IUC, pilot, loading, minislot and code family. Record the actual admitted orders and rejected combinations when executing the matrix.

Pilot runs using the existing optimized CLI on the development VM checked the report fields before selecting them for collection. A flat synthetic 35 dB input on the 25 kHz downstream profile 0 produced 34.997 dB observed MER, 254 clean words and zero errors in 3,614,928 compared bits. A 50 kHz upstream IUC 5 run with a flat 35 dB input produced 34.929 dB matched-data MER, three decoded words and zero errors in 1,976 compared bits. These single realizations establish report availability only. The native report and source inputs are preserved in the ignored development workspace. Accepted baselines require a pinned executable and the independent-seed experiment matrix.

Executed: `python3 -m unittest discover -s tools/validation -p 'test_*traceability.py'` — exit 0 — 55 traceability tests passed.

Executed: `python3 tools/validation/feature_documentation.py --arc-base c0d35ce0` — exit 0 — verified the functional range with zero errors and 15,239 documentation links.

## Native execution and resume

[FEC-BENCH-B](../../checklist.md#task-fec-bench-b) uses the [point runner](../../../../tools/testing/fec_benchmark/run.py) with the installed native Python wheel. From the repository root, use the Python interpreter that owns the wheel:

```bash
python tools/testing/fec_benchmark/run.py run --direction downstream upstream \
  --spacing 25 50 --order 256 --db 35 --seed 41 --bits 14232 \
  --output docs/development/local/fec-benchmark/current-smoke
```

Each invocation admits the exact payload separately for every selected point. The receiver runs one point at a time with a 60-second native active-time budget and at most 50 LDPC iterations. Ctrl+C requests cooperative cancellation. Repeating the same command verifies the input and result digests and skips completed points. A cancelled, timed-out, rejected or corrupted point stops resume. Preserve that directory and use another output directory to retry it. Decoder nonconvergence within a completed run is a scientific outcome. Record it alongside the actual independently compared bits.

The report records the native extension digest, distribution version, runner sources, upstream input template, noise seed, payload length, iteration histogram, terminal status, measured MER and counts. Source PRBS15 uses seed 1 in both directions. Upstream MER pools the reference and error energies from actual matched, equalized data and complementary cells. Downstream uses the native full-loop report. Coarse survey selection is available through [sweep.py](../../../../tools/testing/fec_benchmark/sweep.py). Its offsets from the Shannon reference select input levels for measurement.

Prototype verification used the previously installed 0.8.3 distribution. At 35 dB and 256-QAM all four direction/spacing combinations compared 14,232 bits with zero errors. Rerunning the same command verified four checkpoints. Both native controls cancelled before first comparison. These measurements are runner-development evidence. The current-build checks below supersede that prototype for runner acceptance.


## Native runner validation

[FEC-BENCH-B](../../checklist.md#task-fec-bench-b) used the optimized 0.8.4 Linux x86-64 wheel built at scientific source revision `322203dc`, SHA-256 `8ac51dc4b9c78227aa34145740651203952682d0d3c703a165acccd6c167227f`. The [native adapters](../../../../tools/testing/fec_benchmark/native_points.py) use the public Rust engines through the Python extension. Single-grant upstream results use the Rust matched-data MER directly. For multi-grant reports the driver pools the Rust instrument's whole-run reference and error energies before taking their ratio. A failed PLC or NCP decode remains a measured acquisition failure with its own diagnostic and empty denominators when no payload was compared. Invalid requests, cancellation and timeouts interrupt a sweep.

Executed: `python tools/testing/fec_benchmark/controls.py` — exit 0 — verified eight 42 dB high-quality controls at 16 and 1024-QAM, both spacings and directions, independent constellation labels and energy, gross QPSK reference, noise-power normalization, exact recovered payloads and cancellation. The 12% power tolerance checks a single finite realization against the input target and detects a factor-of-two quadrature error.

Executed: `python tools/testing/fec_benchmark/run.py run --direction downstream upstream --spacing 25 50 --order 256 --db 35 --seed 41 --bits 14232 --output docs/development/local/fec-benchmark/current-smoke` — exit 0 — verified four acquisitions and four subsequent resume hits. Observed MER was 35.049 and 35.043 dB downstream and 34.929 and 34.913 dB upstream in spacing order. All four compared 14,232 bits without errors. The downstream run used one full payload word at each spacing. The scheduled upstream grants contained seven and five decisions respectively.

Executed: `scripts/cargo-local.sh test --release --locked -j 2 -p fec-codec -p docsis-ofdm-fec -p docsis-ofdma --test normative --test statistics --test shortening_correction --test qam_mapping --test prbs_source --test channel_power` — exit 0 — 25 tests passed in the Ubuntu 24.04 build environment, including independent parity, correction, PRBS, channel power and both native modulation test sets.

Executed: `local/qa/bin/python -m unittest discover -s tools/testing -p test_fec_benchmark.py` — exit 0 — three [checkpoint tests](../../../../tools/testing/test_fec_benchmark.py) passed for altered inputs and results, failed or partial observations, exclusive publication and independent BER denominators.

## Flat sweep reproduction

Use the installed native 0.8.4 wheel from the [runner validation](#native-runner-validation) or build that revision using the [wheel workflow](../../build.md). Run from the checkout with Python 3.12 and Matplotlib 3.10.8. Use a fresh ignored output path. Repeat the two simulation commands to resume. The [exporter](../../../../tools/testing/fec_benchmark/summarize.py), [statistics](../../../../tools/testing/fec_benchmark/statistics_report.py) and [plotter](../../../../tools/testing/fec_benchmark/plot.py) refuse existing destinations.

```bash
set -e
p=tools/testing/fec_benchmark
out=docs/development/local/fec-benchmark/reproduction
for direction in downstream upstream
do
  python "$p/sweep.py" --direction "$direction" --bits 14232 --seed 41 73 --output "$out/coarse-$direction"
  python "$p/refine.py" --direction "$direction" --coarse "$out/coarse-$direction" --output "$out/fine-$direction"
  python "$p/summarize.py" --direction "$direction" --inputs "$out/coarse-$direction" "$out/fine-$direction" --output "$out/data"
  python "$p/statistics_report.py" "$out/data/$direction.csv" "$out/data/$direction-summary.csv"
  MPLBACKEND=Agg python "$p/plot.py" "$out/data/$direction.csv" "$out/data/$direction.png"
done
```

### Confidence and reading the plots

The survey uses 14 configured levels per loading and spacing. Round the gross Shannon reference plus offsets from −4 through +8 and +12 dB to quarter dB. Two independent noise seeds probe each level with 14,232 meaningful bits. For every grid, [refinement](../../../../tools/testing/fec_benchmark/refine.py) uses the highest observed level with an uncorrectable word and offsets of −0.5, 0, +0.5 and +1 dB. Add half a dB above the last correction when available and distinct. Run eight fresh seeds with 28,464 bits at each refinement level.

Each acquired coarse run must exercise at least one word and each refinement at least two. A missed acquisition counts as a recovery failure with no BER measurement. The target is to bracket a failure and a successful decode on every grid. Stop after these fixed budgets even when zero errors occur. At roughly a second per trial, this resolves large changes near the transition while keeping the inventory reproducible. It cannot certify rare-event rates. For zero failed runs the one-sided 95% upper bound is 77.64% for two runs and 31.23% for eight. Use the summary CSV for per-budget run counts, Wilson intervals, one-sided limits, actual BER denominators and nearest-rank iteration quantiles. Reused seeds across levels support paired comparisons, never additional replicates at one level.

At each configured level the upper panels pool measured counts across both budgets, weight iterations by completed decisions and show the arithmetic mean of per-run observed MER in dB. Colored ticks beneath the log scale show zero observed errors. The bottom panels isolate coarse payload recovery, counting incomplete comparisons or any erroneous bit as failure. The vertical marks identify the [fixed regression inputs](../../../../tools/testing/fec_benchmark/selection.py). The reports expose no independent full-run pre-FEC source-bit comparison. The graphs therefore show post-FEC BER only.

## Report display and test system

The plots follow the reader’s light or dark preference in compatible viewers. Open either full-size version below each figure. Both use the same recorded trials, carrier grids, axes and confidence intervals. The original light PNGs remain in the [versioned manifest](data/v1/manifest.json). The [plot theme](../../../../tools/testing/fec_benchmark/plot_theme.py) changes colors only.

| Benchmark environment | Recorded configuration |
| --- | --- |
| System | Linux x86-64 VM · 8 logical CPUs · Intel Core i7-13700HX |
| Engine | MERLIN 0.8.4 · Rust 1.100.1 · optimized release build |
| Build and execution | Built on Ubuntu 24.04 · ran on Ubuntu 24.04 and the Ubuntu 22.04.5 development host |
| Native Python | CPython 3.12.16 · one simulation worker per invocation |

To reproduce the dark plots from the published inputs, use Matplotlib 3.10.8 and a fresh output directory. Omit `--theme dark` for the original light plots.

```bash
p=tools/testing/fec_benchmark
data=docs/development/features/fec-benchmark/data/v1
out=$(mktemp -d docs/development/local/ber-XXXXXX)
export MPLBACKEND=Agg
for direction in downstream upstream
do
  python "$p/plot.py" "$data/$direction.csv" "$out/$direction.png" --theme dark
done
python "$p/plot_impairments.py" "$data/impairments" "$out/impairments" --theme dark
```

[FEC-BENCH-THEME](../../checklist.md#task-fec-bench-theme) · [REQ-FEC-BENCH-01](../../../requirements.md#req-fec-bench-01).

Executed: `local/qa/bin/python tools/testing/fec_benchmark/baseline.py` — exit 0 — verified all 2,792 archived identities and 12 selected cases. Reproducing all four figures in light mode matched the original PNGs byte for byte. A second dark rendering from the same files matched each dark PNG. No new simulation or baseline update was needed.

Executed: `local/qa/bin/python docs/development/local/fec-benchmark/test-display.py` — exit 0 — verified both README plots and all four report figures in Chrome with light and dark preferences. The local review used rendered GitHub-Flavored Markdown, checked each selected image URL and natural width, then captured the charts for visual inspection. Repeat by opening the README and report in both color modes and checking the full-size links, legend colors, log-scale zero markers and confidence bars. Hosted rendering was not tested.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — 10 checks passed including 21 tooling tests, Ruff, Pylint, both type checks and documentation traceability.

## Downstream flat characterization

[FEC-BENCH-C](../../checklist.md#task-fec-bench-c) · [Trials](data/v1/downstream.csv) · [Statistics](data/v1/downstream-summary.csv) · [Native configurations](data/v1/downstream.json)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="data/v1/dark/downstream.png">
  <img src="data/v1/downstream.png" alt="Profile 0 BER, corrected and failed word rates, LDPC iterations, observed MER and recovery intervals at both spacings">
</picture>

Full size · [Dark](data/v1/dark/downstream.png) · [Light](data/v1/downstream.png)

At 25 kHz, 256-QAM and noise seed 41, moving from 22 to 24 dB reduced errors from 554 to zero in 14,232 compared bits. The failed word reached 50 iterations. The corrected word took six. At 36 dB the clean word needed no iterations. These three observed MERs were 22.049, 24.049 and 36.049 dB with supplied-channel compensation.

The 1,360 trials cover ten orders from 16 through 16384-QAM and both spacings. The receiver compared 30,342,624 bits across 1,339 acquired runs. **21 PLC acquisition failures** had no comparison. Of 2,132 words, 389 were clean, 822 corrected and 921 uncorrectable. All 921 failed both LDPC and BCH. Each grid showed correction and failure. Measured MER minus input ranged from −0.133 to +0.069 dB. Total recorded trial time was 796.43 seconds, excluding setup and repeats.

Executed: `python tools/testing/fec_benchmark/sweep.py --direction downstream --bits 14232 --seed 41 73 --output docs/development/local/fec-benchmark/verified-downstream` — exit 0 — verified 560 coarse points. Repeated 224 early trials to keep one driver identity. All discrete fields agreed. Six measured MER values differed by less than 1e-10 dB across runtimes.

Executed: `python tools/testing/fec_benchmark/refine.py --direction downstream --coarse docs/development/local/fec-benchmark/current-downstream --output docs/development/local/fec-benchmark/fine-downstream` — exit 0 — verified 800 refined points, 40 native plans, per-point counts and inspected the generated figure. The original coarse inventory and confirmed repeats selected identical regions.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — eight checks passed including 21 tooling tests, counter, uncertainty and quantile controls, Ruff, mypy and Pylint.

## Upstream flat characterization

[FEC-BENCH-D](../../checklist.md#task-fec-bench-d) · [Trials](data/v1/upstream.csv) · [Statistics](data/v1/upstream-summary.csv) · [Native configurations](data/v1/upstream.json) · [Reproduction and confidence](#flat-sweep-reproduction)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="data/v1/dark/upstream.png">
  <img src="data/v1/upstream.png" alt="Upstream IUC 5 BER, word outcomes, iterations, matched MER and recovery intervals at 25 and 50 kHz">
</picture>

Full size · [Dark](data/v1/dark/upstream.png) · [Light](data/v1/upstream.png)

IUC 5 identifies the scheduled profile. Each trial changes its actual loading on the [25 kHz](../../../../examples/cli/upstream/basic-uniform-25khz.json) or [50 kHz](../../../../examples/cli/upstream/basic-uniform-50khz.json) grid. The 44 plans cover QPSK through 4096-QAM including odd bit loads, 56 minislots, 6 symbols per frame, the admitted pilots, two payload budgets and short, medium and long LDPC words. The native word inventory records transmitted and information lengths for shortened as well as full words. The frame-flat least-squares receiver uses a fixed variance of 0.02 and a 50-iteration limit.

At 25 kHz and 64-QAM, seed 41 gave 498 errors in 14,232 bits at 17 dB. All four words reached 50 iterations. At 19 dB all four corrected in three or four iterations with no errors. At 30 dB all four were clean. The corresponding measured MERs were 16.873, 18.878 and 29.891 dB.

All 1,432 trials completed, comparing 31,993,536 meaningful bits. Of 7,620 decisions, 2,773 were clean, 1,970 corrected and 2,877 uncorrectable. In 86 runs at least one word failed while the compared payload showed no errors. Scheduled words include capacity beyond the requested payload. Neither count alone establishes complete recovery. No corrected words appeared for 512, 2048 or 4096-QAM in this sample. These are finite receiver observations. The sweep does not establish an absence of coding gain. Observed minus configured MER ranged from −0.376 to +0.531 dB. Total recorded time was 1,146.51 seconds.

Executed: `python tools/testing/fec_benchmark/sweep.py --direction upstream --bits 14232 --seed 41 73 --output docs/development/local/fec-benchmark/current-upstream` — exit 0 — verified 616 coarse points and each actual native loading.

Executed: `python tools/testing/fec_benchmark/refine.py --direction upstream --coarse docs/development/local/fec-benchmark/current-upstream --output docs/development/local/fec-benchmark/fine-upstream` — exit 0 — verified 816 refined trials in disjoint order batches, 44 grant plans and their denominators. Inspected the generated figure and matched its selected regions to actual trials.

## Versioned baseline

[FEC-BENCH-E](../../checklist.md#task-fec-bench-e) · [MERLIN-FEC-flat-v1 manifest](data/v1/manifest.json) · [Verifier](../../../../tools/testing/fec_benchmark/baseline.py) · [Installed-wheel replay](../../../../tools/testing/fec_benchmark/replay.py)

The archive SHA identifies the source of the measured tables. Each CSV record contains a hash of the compiled engine and driver inputs via its input digest, a native configuration key and a result digest. Verification reconstructs every trial key and full native report from the compact tables, including the omitted zero iteration bins. Byte-level checks include both statistical tables and both figures. Preserve LF and exact binary content on checkout. Runtime is informational.

The fixed-seed replay compares the full native plan, decoder histogram, lifecycle, source counts and all category counts exactly. An absolute MER tolerance of 1e-8 dB allows floating-point reduction order and math-library rounding. This is far below the quarter-dB input step and covers the observed host differences. Independent-seed confidence intervals apply to the extended series only. A fresh seed cannot substitute for a fixed-seed replay.

To propose a change, keep v1 intact. Run the [reproduction commands](#flat-sweep-reproduction) into a new candidate, document the scientific reason, set the new revision and hashes and review the selected anchors. Compare the archives with `python tools/testing/fec_benchmark/baseline.py --compare PATH_TO_CANDIDATE`. Review each changed point and any new envelope in ARC before accepting a separately committed version. Neither verification nor regression writes baseline files.

Executed: `python tools/testing/fec_benchmark/baseline.py` — exit 0 — verified eight files, 2,792 input and result identities and 12 regression anchors. Comparing the archive to itself reported zero changed points.

Executed: `python tools/testing/fec_benchmark/replay.py` — exit 0 — verified all 12 measured cases on the installed optimized wheel in 3.424 seconds. Downstream 256-QAM uses 22, 24 and 36 dB. Upstream 64-QAM uses 17, 19 and 30 dB. Each uses both 25 and 50 kHz, seed 41 and 14,232 meaningful bits.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — all eight checks passed, including 21 tooling tests and no new lint findings.

## Frequency-selective impairments

[FEC-BENCH-G](../../checklist.md#task-fec-bench-g) · [Scenario inventory](../../../../tools/testing/fec_benchmark/scenarios.py) · [Native adapters](../../../../tools/testing/fec_benchmark/impairments.py) · [All 60 reports](data/v1/impairments/cases.json)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="data/v1/dark/impairments/inputs.png">
  <img src="data/v1/impairments/inputs.png" alt="Native RxMER Designer grids, resource gaps and analytical gross loading references">
</picture>

Full size · [Dark](data/v1/dark/impairments/inputs.png) · [Light](data/v1/impairments/inputs.png)

**Downstream grids** · [alternate](data/v1/impairments/downstream-alternate.json.gz) · [flat](data/v1/impairments/downstream-flat.json.gz) · [notch15](data/v1/impairments/downstream-notch15.json.gz) · [protected](data/v1/impairments/downstream-protected.json.gz) · [random5-41](data/v1/impairments/downstream-random5-41.json.gz) · [regions-notch](data/v1/impairments/downstream-regions-notch.json.gz) · [ripple16](data/v1/impairments/downstream-ripple16.json.gz) · [tilt+12](data/v1/impairments/downstream-tilt+12.json.gz) · [tilt-12](data/v1/impairments/downstream-tilt-12.json.gz)

**Upstream grids** · [flat](data/v1/impairments/upstream-flat.json.gz) · [notch15](data/v1/impairments/upstream-notch15.json.gz) · [protected](data/v1/impairments/upstream-protected.json.gz) · [random5-41](data/v1/impairments/upstream-random5-41.json.gz) · [regions-notch](data/v1/impairments/upstream-regions-notch.json.gz) · [ripple16](data/v1/impairments/upstream-ripple16.json.gz) · [tilt+12](data/v1/impairments/upstream-tilt+12.json.gz) · [tilt-12](data/v1/impairments/upstream-tilt-12.json.gz) · [zero-slot](data/v1/impairments/upstream-zero-slot.json.gz)

Each trial compares 56,928 meaningful PRBS15 bits using noise seed 41. The blue trace is the actual Designer input. Orange points are the Rust gross-loading Shannon reference. Gray ticks indicate non-payload resources. The last row shows alternate physical assignments downstream and one zero-loaded minislot upstream. The upstream tilt is defined across the full FFT. The displayed occupied subset spans only part of the slope. For example, the −12 dB setting runs from 40.566 to 37.758 dB on the active upstream envelope. A positive setting starts from the lower baseline to reverse the full-grid endpoints.

The inventory varies signed tilt (6 and 12 dB), ripple (6 and 16 dB peak-to-peak with different spacings), random deviation (2 and 5 dB with seeds 41 and 73) and notch depth (8 and 15 dB), width, edge and location. It includes a central notch, a band boundary and a high-frequency edge. The three-region cases use 4096, 1024 and 256-QAM in the named regions. A synthetic notch represents reduced RxMER without modeling an interfering waveform.

| 15 dB center notch | Bit errors | Failed / total words | Planned capacity (bits) | Planned duration (µs) |
| --- | ---: | ---: | ---: | ---: |
| DS uniform 1024-QAM | 0 | 0 / 4 | 56,928 | 42.5 |
| DS 256-QAM center | 0 | 0 / 4 | 56,928 | 42.5 |
| US uniform 1024-QAM | 440 | 6 / 10 | 88,992 | 526.25 |
| US 256-QAM center | 53 | 4 / 6 | 86,400 | 526.25 |
| US center and zero-loaded minislot | 48 | 4 / 6 | 84,512 | 526.25 |

These are fixed-payload comparisons. Requested bits divided by planned time gives 1,339.48 Mbit/s downstream and 108.18 Mbit/s upstream, excluding startup and drain. These rates describe scheduled payload, not verified goodput. Downstream's four-word plan fits one symbol in both cases, while the native profile's uncoded useful-symbol rate falls from 1,882.00 to 1,818.45 Mbit/s. Upstream grant capacity decreases even when duration stays constant. One seed per paired case demonstrates sensitivity and cannot establish a population error probability.

### Decoder results for the plotted grids

Each row uses 56,928 compared bits. The mean includes zero-iteration decisions and words that reached the iteration limit. The complete histograms are in the [receiver reports](data/v1/impairments/cases.json).

| Grid | Post-FEC BER | Corrected | Failed / total | Mean LDPC iterations |
| --- | ---: | ---: | ---: | ---: |
| downstream-alternate | 0 | 4 | 0 / 4 | 2.50 |
| downstream-flat | 0 | 4 | 0 / 4 | 1.00 |
| downstream-notch15 | 0 | 4 | 0 / 4 | 3.00 |
| downstream-protected | 0 | 4 | 0 / 4 | 1.75 |
| downstream-random5-41 | 0 | 4 | 0 / 4 | 2.00 |
| downstream-regions-notch | 0.009872 | 1 | 3 / 4 | 44.00 |
| downstream-ripple16 | 0 | 4 | 0 / 4 | 2.50 |
| downstream-tilt+12 | 0.02568 | 0 | 4 / 4 | 50.00 |
| downstream-tilt-12 | 0.02503 | 0 | 4 / 4 | 50.00 |
| upstream-flat | 0 | 0 | 0 / 10 | 0.00 |
| upstream-notch15 | 0.007729 | 0 | 6 / 10 | 30.00 |
| upstream-protected | 0.000931 | 0 | 4 / 6 | 33.33 |
| upstream-random5-41 | 0.0006148 | 0 | 8 / 10 | 40.00 |
| upstream-regions-notch | 0.008028 | 0 | 6 / 6 | 50.00 |
| upstream-ripple16 | 0.000527 | 1 | 7 / 10 | 35.10 |
| upstream-tilt+12 | 0.01293 | 0 | 10 / 10 | 50.00 |
| upstream-tilt-12 | 0 | 0 | 0 / 10 | 0.00 |
| upstream-zero-slot | 0.0008432 | 0 | 4 / 6 | 33.33 |

### Physical echoes and compensation

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="data/v1/dark/impairments/outcomes.png">
  <img src="data/v1/impairments/outcomes.png" alt="Measured receiver bit errors and uncorrectable words for each of the 60 experiments">
</picture>

Full size · [Dark](data/v1/dark/impairments/outcomes.png) · [Light](data/v1/impairments/outcomes.png)

For downstream, R uses supplied-channel compensation and C uses MERLIN channel estimation (MCE). Both retain the flat 35 dB target. The 512-sample prefix minus 128 samples of roll-off gives an ideal 384-sample guard. With a −20 dBc echo at 128 samples the MCE residual ranged from −0.214 to +0.217 dB and all four words corrected. At 512 samples all four failed with either receiver. The 512-sample echo extends beyond the usable guard.

For upstream, the physical experiments remove synthetic RxMER entirely. R uses unity pre-equalization. C supplies a first-reflection correction from the native transfer of an opposite-sign echo, normalized by Rust over non-excluded carriers. This is a controlled fixture with known propagation, independent of the receiver's pilot estimate. At 128 samples and −20 dBc, the physical response ranged from −0.915 to +0.828 dB. The composite response narrowed to −0.131 through +0.043 dB. Measured MER improved from 20.012 to 36.883 dB and errors fell from 7,813 to zero. At −12 dBc the same correction left 6,762 errors. The maximum tested upstream delay was 192 samples, within the channel's 256-tap limit and beyond the 128-sample usable guard. A zero-delay row denotes unity with no echo. Near-perfect noiseless MER is limited by numerical precision.

**Reproduce impairment evidence**

Run the [collector](../../../../tools/testing/fec_benchmark/characterize.py) with the installed wheel and the [figure generator](../../../../tools/testing/fec_benchmark/plot_impairments.py) with Matplotlib. Use `list` to inspect cases and `--direction upstream --case protected` for a single case. Resume by repeating `run` in the same directory. Export only a complete collection to a new destination.

```bash
p=tools/testing/fec_benchmark
out=docs/development/local/fec-benchmark/impairment-reproduction
python "$p/characterize.py" run --output "$out/raw"
python "$p/characterize.py" archive --source "$out/raw" --output "$out/data"
MPLBACKEND=Agg python "$p/plot_impairments.py" "$out/data" "$out/plots"
```

Executed: `python tools/testing/fec_benchmark/characterize.py run --output docs/development/local/fec-benchmark/candidates` — exit 0 — verified all 60 cases on resume after two directional batches, 39.10 seconds summed trial time. Initial probes rejected pilot pattern 1 on a zero-loaded slot and an over-limit upstream echo. The final fixtures use pattern 0 and admitted delays. String keys preserve mixed-loading identity through JSON. Verified all 1,271 alternating downstream data assignments in the span, eight zero-loaded upstream carriers, 18 compressed carrier inventories, all comparison denominators and both rendered figures.

Executed: `python tools/testing/fec_benchmark/replay.py` — exit 0 — all 12 flat regression anchors passed after extracting shared setup and counting. The original flat checkpoint hashes remain tied to their recorded runner revision. Use fresh paths for a different driver revision.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — all eight checks passed.

## Fast scientific regression

[FEC-BENCH-F](../../checklist.md#task-fec-bench-f) · [SW-QA](../../../../tools/validation/sw_qa.py) · [Installed-wheel gate](../../../../tools/testing/native_api.py) · [Impairment replay](../../../../tools/testing/fec_benchmark/shaped_replay.py) · [Defect controls](../../../../tools/testing/fec_benchmark/sensitivity.py)

Run from the checkout root with the interpreter containing the optimized MERLIN wheel. Both modes accept `--native-python PATH` if the wheel lives in a separate environment.

```bash
python tools/validation/sw_qa.py scientific-smoke
python tools/validation/sw_qa.py scientific-fast
```

Smoke runs the independent controls, all 12 [flat reference cases](#versioned-baseline) and six defect probes. Fast also verifies the pinned impairment report and 18 grid files, then replays eight 50 kHz cases per direction. These cover both tilt signs, ripple, a central notch with and without a more robust allocation, seeded variation, mixed regions and a compensated echo. The [inventory](../../../../tools/testing/fec_benchmark/characterize.py) selects cases explicitly. Inputs and counters must match exactly. Observed MER uses the same tolerance as the flat cases. A trial mismatch prints its identity and reproduction command. Use a new output directory for each investigation.

The installed-wheel job runs fast checks automatically. Neither ordinary development nor CI runs the extended characterization. Timings below cover one worker on the eight-vCPU development VM with a warm installed Linux x86-64 wheel. The separate optimized wheel build took about 157 seconds.

Executed: `local/qa/bin/python tools/validation/sw_qa.py scientific-smoke --native-python docs/development/local/fec-benchmark/native-env/bin/python` — exit 0 — three checks passed in 5.17 seconds. All six perturbations of private report copies were detected, covering doubled noise power, a wrong comparison denominator, a changed word category, incorrect loading, failed lifecycle and false recovery. These exercises test the acceptance logic without modifying the engine.

Executed: `local/qa/bin/python tools/validation/sw_qa.py scientific-fast --native-python docs/development/local/fec-benchmark/native-env/bin/python` — exit 0 — four checks passed in 19.41 seconds with 75,224 KiB maximum resident size, including 16 impairment cases in 13.37 seconds.

Executed: `docs/development/local/fec-benchmark/native-env/bin/python -B tools/validation/sw_qa.py scientific-fast` — exit 0 — all four checks passed via the same invocation used in the installed-wheel job. Master and Release share that job. This local run establishes the Linux consumer path only.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — all 17 checks passed, covering 369 tests across eight groups, Ruff, Pylint with no new diagnostics, both mypy gates and coverage reporting.

## Scientific limitations

The experiment tests whether increasing noise changes decoder convergence and independently verified recovery under fixed resource assignments. More robust loading can improve recovery at a capacity cost. Physical echoes test whether compensation can reduce residual channel error. Neither noise shaping nor the gross Shannon reference models a measured plant. The curves characterize MERLIN's receivers at the stated iteration budgets, acquisition settings and finite PRBS15 samples. They cannot establish field thresholds, CM or CMTS compliance, a universal IUC ranking or rare-event BER. Correlation with hardware requires an independent dataset, matched test points and calibration. Multiple-reflection tunnels and exhaustive hardware comparisons remain separate work.

The [coding reference](../../../reference/coding-mode.md) identifies the applicable CableLabs sources. The [attributions](../../../../NOTICE) cover Daniel Estévez’s ldpc-toolbox and the AFF3CT-derived BCH algorithms. Neither project independently certified these results.

## Publication and integrated validation

[FEC-BENCH-H](../../checklist.md#task-fec-bench-h) · [README](../../../../README.md#scientific-validation--fec-performance) · [Flat reproduction](#flat-sweep-reproduction) · [Shaped inputs and physical echoes](#frequency-selective-impairments) · [Fast regression](#fast-scientific-regression)

Version 1 contains 2,792 flat trials and 60 impairment cases. Summed trial time was 1,982.04 seconds excluding setup, retries, plotting and repeatability checks. The original evidence occupies about 3.1 MiB before the additional dark figures. See the [test system](#report-display-and-test-system) for the build and runtime environments. This adds no platform support commitment. One warm fast run plus the measured wheel build would take about 176 seconds excluding setup.

**Resource controls.** Each invocation uses one active native worker. To vary parallelism, schedule disjoint direction or order batches in separate processes and use independent destinations. For example, limit a batch with `(ulimit -v 2097152 && ulimit -f 16384 && timeout 2h python tools/testing/fec_benchmark/characterize.py run --direction downstream --output docs/development/local/fec-ds-bounded)` in Bash on Linux. This sets a 2 GiB address-space limit and a 16 MiB per-file ceiling. Size these for the local runtime. A forced stop requires checking partial files and resuming only verified checkpoints. Flat selection accepts at most 4,096 points per invocation. Use `--bits` and `--seed` for payload and repetition budgets. The published policy disables downstream word retention and requests only the upstream equalized tap. Each report retains bounded summaries and optional grid files. A change in observation policy requires a distinct driver identity and fresh checkpoints.

Executed: `scripts/cargo-local.sh fmt --all -- --check` — exit 0 — formatting passed.

Executed: `scripts/cargo-local.sh clippy --release --locked --offline -j 2 -p fec-codec -p docsis-ofdm-fec -p docsis-ofdma --lib -- -D warnings` — exit 0 — all three scientific libraries passed.

Executed: `scripts/cargo-local.sh test --release --locked --offline -j 2 -p docsis-ofdm-fec -p docsis-ofdma --test qam_slicing --test qam_soft_index --test qam256_coding_loop --test api_full_loop --test closed_loop --test waveform_loop --test api_soft_observations --test matched_metrics -- --test-threads=2` — exit 0 — 56 tests passed. The full-loop API target selected no cases without its feature.

Executed: `scripts/cargo-local.sh test --release --locked --offline -j 2 -p docsis-ofdm-fec --features high-level-api --test api_full_loop -- --test-threads=2` — exit 0 — 15 full-loop tests passed. An earlier attempt with only `simulation,pnm-input` could not compile the feature-dependent constants. That partial feature combination remains unverified. Together with the [25 independent controls](#native-runner-validation), 96 Rust tests passed.

Executed: `local/doc-plots/bin/python tools/testing/fec_benchmark/plot_impairments.py docs/development/features/fec-benchmark/data/v1/impairments OUTPUT` — exit 0 — verified byte-identical input and outcome figures in a fresh directory. Repeated the flat plot command for each published CSV and verified both images byte-for-byte with `cmp`. Inspected all four images. The plots use measured values with analytical references identified separately. No Qt changes or additional platform builds were required.
