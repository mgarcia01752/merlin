# MERLIN closed-loop validation

MERLIN generates a signal, passes it through the configured channel, receives it
and compares the recovered data against the original source. Another DOCSIS
implementation, CMTS capture or instrument export is not required.

## Scientific FEC benchmark

The [versioned study](../../development/features/fec-benchmark/design.md#versioned-baseline)
contains **2,852 trials**. The original [test environment](../../development/features/fec-benchmark/design.md#report-display-and-test-system)
used MERLIN 0.8.4. Use the [release source tree](https://github.com/mgarcia01752/merlin/releases)
for the plots, manifests, data and reproduction tools. They are outside the installed guide set.

| Experiment | Trials | How to interpret the result |
| --- | ---: | --- |
| [Downstream OFDM](../../development/features/fec-benchmark/design.md#downstream-flat-characterization) | 1,360 | 1,339 acquired runs compared 30,342,624 bits. The 21 PLC acquisition failures have no BER. |
| [Upstream OFDMA](../../development/features/fec-benchmark/design.md#upstream-flat-characterization) | 1,432 | The receiver compared 31,993,536 meaningful bits. In 86 runs a word failed with no observed payload errors. |
| [Frequency-selective noise](../../development/features/fec-benchmark/design.md#frequency-selective-impairments) and [physical echoes](../../development/features/fec-benchmark/design.md#physical-echoes-and-compensation) | 60 | Compare 30 cases per direction. Distinguish a designed RxMER pattern from a physical reflection and its compensation. |

1. Inspect the [experiment matrix](../../development/features/fec-benchmark/design.md#experiment-matrix) and [confidence limits](../../development/features/fec-benchmark/design.md#confidence-and-reading-the-plots). Use independent runs for run-failure bounds. Report zero observed errors with the actual bit count.
2. Follow [flat sweep reproduction](../../development/features/fec-benchmark/design.md#flat-sweep-reproduction) with the recorded configuration, seeds, budgets and a separate candidate directory. Preserve the [original manifest](../../development/features/fec-benchmark/data/v1/manifest.json) and [impairment cases](../../development/features/fec-benchmark/data/v1/impairments/cases.json).
3. Check [fast regression](../../development/features/fec-benchmark/design.md#fast-scientific-regression) and the [Windows replay investigation](../../development/features/fec-benchmark/design.md#installed-replay-investigation), including the failed run, bounded numerical comparison and [hosted results](../../development/features/fec-benchmark/design.md#hosted-replay-acceptance).

These finite simulations and independent numerical checks do not establish
DOCSIS certification, commercial interoperability or [field correlation](../../development/features/fec-benchmark/design.md#scientific-limitations).

## Independent payload comparison

The diagram shows downstream BCH and LDPC. For [upstream recovery](../upstream/recovery.md),
follow LDPC decisions and the independent comparison of meaningful PRBS15 bits.

```mermaid
flowchart LR
    SOURCE[PRBS15 or text/binary file] --> TX[MERLIN transmitter]
    TX --> CH[Ideal or impaired channel]
    CH --> RX[MERLIN receiver]
    RX --> COMPARE[Compare recovered bits]
    SOURCE --> COMPARE
    RX --> STATS[LDPC/BCH status and iterations]
```

## What the results mean

- **Ideal connection:** transmitted data must be recovered with zero bit errors.
- **Impaired connection:** report actual corrected/failed words, LDPC iterations
  and bit errors. Noise must not be hidden or replaced with expected decisions.
- **Incomplete run:** preserve completed comparisons and identify pending data;
  cancellation is not a successful completed zero-error result.

PRBS15 provides a reproducible source. User files provide exact bytes that can be
compared after recovery; optional PRBS fill and coding padding are counted separately.
RxMER, channel estimation and modulation-profile inputs configure a simulated
experiment. The original source remains the comparison truth.

## QAM and receiver coverage

The PyPNM text resources provide ordered reference points through 16K-QAM. For data
orders, row 0 corresponds to binary label 0, row 1 to label 1, and so on. The tests
check every data label and its scaling, alongside uniform, mixed and shortened
coding/recovery tests. BPSK/QPSK control mappings have their explicit permutations.

Width/profile tests cover 24/90 MHz at 25 kHz with four profile loadings. The acquired
receiver tests separately cover 24/90/192 MHz at 25/50 kHz, frequency offsets, reflected
paths and sample perturbations. These are documented test matrices rather than a
claim that every possible combination has been exercised.

**WAVE-RX-05, QAM-04 and QA-05 are complete for the minimum closed-loop engine.**
Those historical checks covered the engine. For current interfaces and delivery, see the [installation guide](../install/README.md).
See [the design](../../development/features/closed-loop-validation/design.md) and
[test evidence](../../development/features/closed-loop-validation/validation.md).
