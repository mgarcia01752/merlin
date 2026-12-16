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
