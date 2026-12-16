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
