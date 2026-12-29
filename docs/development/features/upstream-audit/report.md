# Why 53 upstream FEC results changed

[Scope and evidence](design.md) · [Reproduction](reproduce.md) · [Environment](runtime.md) · [Qualification matrix](qualification.md) · [Individual dispositions](data/inventory.csv)

**CONDITIONAL GO for limited research. Keep CPU-FEC-10 open.** An unchanged Linux wheel selects different implementations of two mathematical functions across userspaces. Switching just those functions recreates every original discrepancy. In 28 trials the reported difference depends on tanh alone. In the other 25 both sincos and tanh affect the outcome. The optimized engine introduces zero new differences. A common CPU reference still requires formal runtime qualification.

## Evidence and boundaries

The [original comparison](../cpu-fec/data/differences.csv) reported 52 different bit-error counts, two different iteration histograms and one different CCW/uFEC classification in 53 distinct upstream trials. The [immutable campaign](../fec-benchmark/data/v1/manifest.json) used both Ubuntu 24.04 and 22.04.5. The [full replay](data/matrix.csv) shows exactly the coarse group has differences under 22.04 and exactly the fine and shaped groups under 24.04. The original binary and drivers survive. The original intermediate arrays and a per-point machine description do not. Throughout this report **archived** refers to persisted outcomes. Stage comparisons are controlled reconstructions.

The [host substitution experiment](data/substitutions.csv) changes neither the wheel nor the Python driver. For each row the four conditions are original 24.04 math, host sincos only, host tanh only and both host functions. In 21 rows each single substitution produces a third outcome. In two, sincos alone leaves the archive outcome intact but tanh alone is insufficient. In one each, a single substitution reaches the host outcome or retains the archived one while the other gives a third result. In 28 rows the two outcomes depend only on tanh. This factorial comparison establishes contributions even where one endpoint masks the other factor. Joint replacement independently repeats all 53 host results. The [additional 127](data/additional.csv) are separate full-archive observations in the reverse direction.

### First divergence

The 25 kHz [plan](../../../../crates/dsp/src/transform.rs) calls sin_cos while building 4,096-point transform roots. The imaginary component at zero-based index 1955 changes from 0x3fc232d978aed415 to 0x3fc232d978aed414. There is no change to the data or pilot grid. The one-ULP coefficient difference propagates to transmitted and received time samples in all 26 cases, and to wire LLRs in 25. In row 152 it vanishes before the wire. At 50 kHz the 2,048-point roots and all 27 sets of samples and LLRs agree. The earliest isolated change there is the math used by the decoder.

The [FP64 comparison](data/floating.csv) reports real and imaginary streams independently. A very large ordered-bit distance at FFT outputs reflects opposite signs around zero. In row 2 that component has peak absolute change 2.22 × 10⁻¹⁶ despite a distance of 8.74 × 10¹⁸ representable steps. The largest wire difference is 4.27 × 10⁻¹⁴ or less. The maximum ordered wire distance is 2,000 ULP, not necessarily at the same sample. None of the affected inputs changes LLR sign, stable sorting order or initial mother decisions. The [margins](data/soft.csv) exclude exact ties. The [discrete comparison](data/discrete.csv) preserves source states, labels, coding, pilot indices, draws, parity and decisions. No separate bit-interleaver stage occurs in this grant path.

### Why low orders dominate

The [population](data/population.csv) has 49 of the 53 differences at QPSK and 8-QAM. The [matched-level controls](data/controls.csv) and [eleven-order experiment](qualification.md#modulation-experiment) distinguish initial detection from iterative sensitivity. The fixed reference variance and normalized constellations yield markedly different distributions of confidence at the sampled levels. Strong clipped messages coexist with erroneous decisions in heavily impaired low orders. The [demapper](../../../../crates/ofdma/src/signal_processing/demapping.rs) follows the same binary-label reduction for every order. Changes occur in multiple bit channels. No changed nearest-bit decision is required.

The decoder forms a sum of transformed magnitudes, subtracts each term and updates messages in row order. Strong messages may have tanh rounded to unity. Small changes in a different term can then survive cancellation and feed back through the next layer. The cap experiments demonstrate amplification after many iterations. The stress series demonstrates greater sensitivity to identical-input decoder math at the sampled low orders. It does **not** identify saturation as an independent necessary cause or establish a universal modulation threshold. The precise contribution of each internal node remains unobserved. This is a probable explanation of the distribution, distinct from the confirmed endpoint causes.

### Priority case

Input b717466b00160c80b0997943b815016cf8c7eb769b41f7125643b8f20b9c76a4 is index 920, IUC 5, 32-QAM, 50 kHz, 11 dB, noise seed 41 and PRBS15 seed 1. The first long word carries the entire 14,232-bit payload. Both runs count 1,442 errors. The fourth word is short with 420 retained information bits, 420 shortened coordinates and 280 parity bits. The [exact input](data/short.csv) independently produces 50 iterations with nonzero syndrome on 24.04 and 47 with valid parity on 22.04. Shortened zeros remain valid. The resulting five uFEC vs one CCW and four uFEC is a true convergence change on a word carrying no meaningful payload. For index 10 the second word also carries no meaningful payload and converges at 31 vs 42. [All caps](data/decoder.csv) separate early stopping, final decisions and independent BER.

## Engineering disposition

| Measure | Result |
| --- | --- |
| Historical differences independently reproduced | 53 of 53 |
| Confirmed runtime effects | 53, including 25 interactions |
| Probable-only or unresolved endpoint causes | 0 |
| Confirmed or corrected production defects | 0 |
| Confirmed erroneous historical counts | 0 |
| Environmental differences | 53 on 22.04, 127 different cases on 24.04 |
| New optimization regressions | 0 scientific differences |
| Matching and outstanding | 2,799 and 53 on host, 2,725 and 127 on alternate, 2,852 and zero by campaign reconstruction |
| CPU-FEC-10 | Open |
| GPU readiness | Conditional, reference approval pending |

## Acceptance answers

1. The preserved Linux engine calls runtime math with differing FP64 results. Controlled substitutions reproduce the 53 differences.
2. One runtime dependency has two pathways, transform roots and decoder arithmetic. Their effects interact.
3. The sampled low-order impaired words show stronger confidence and iterative sensitivity. Exhaustion, coding family, bit position and constellation shape alone are insufficient explanations.
4. The first measured difference is root 1955 at 25 kHz and inside decoder math at 50 kHz.
5. Reconstructed source, randomizer and raw ChaCha8 streams match exactly. Historical raw traces were unavailable.
6. All measured Gaussian values and scaled frequency grids agree. The time-domain residual can differ.
7. The 26 affected 25 kHz waveforms differ. All 27 affected 50 kHz waveforms match.
8. There are 25 unequal demapper and wire vectors, with identical initial hard decisions.
9. Identical input reproduces identical decoder results within each tested runtime. Cross-runtime equality fails even with identical restored inputs.
10. Fresh, warmed and reused decoders agree. No contamination was detected.
11. Rows 10 and 920 take different iterative paths to parity on non-payload words.
12. Row 920 changes classification because word four actually meets parity at 47 under host math.
13. No incorrect historical count was established. The archive lacks sufficient runtime provenance for a portable exact reference.
14. No MERLIN production defect was demonstrated. No corrective implementation was justified.
15. Function selection in libm is sufficient on one CPU, kernel and executable. Dispatch matters. Physical CPU replacement, a compiler error or virtualization is unnecessary to reproduce the changes.
16. The recorded outcomes can be reconstructed by campaign. Exact historical hardware and image recovery remain unverified.
17. Both implementations completed every one of 2,852 keys in each runtime. See the [matrix](qualification.md).
18. The optimization code remains intact. BCH gains repeat. Full-loop timing intervals include zero and upstream peak memory increases slightly.
19. Keep [CPU-FEC-10](../../checklist.md#task-cpu-fec-10) open. Neither single runtime qualifies and reference policy is unapproved.
20. **CONDITIONAL GO** for independent exploratory research only. Freeze reference execution and qualify native targets before accepting GPU equivalence. No GPU work began.

## Engineering figures

The [renderer](../../../../tools/testing/fec_benchmark/upstream_figures.py) uses existing FEC themes. Scatter points can overlap. BER uses the original independent denominator. LLR histograms summarize per-trial maxima. ULP distance uses a logarithmic scale. The eleven-order stress comparison uses one level and seed per order.

<picture><source media="(prefers-color-scheme: dark)" srcset="upstream-dark.png"><img alt="Observed discrepancies, confidence, raw numerical differences and decoder sensitivity" src="upstream-light.png"></picture>

[Light figure](upstream-light.png) · [Dark figure](upstream-dark.png) · [Corrective recommendation](design.md#us-audit-07)
