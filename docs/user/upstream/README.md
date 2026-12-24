# Upstream OFDMA

**Payload verification ← FEC recovery ← CMTS receiver ← Channel ← CM transmitter ← Source**

Read from right to left in the [upstream workbench](../upstream-workbench.md#cmts-receiver-signal-path).
Start with the [ideal 25 kHz burst](../../../examples/workbench/upstream/ideal-25khz/README.md).
This experiment models one PHY channel and an explicit grant. It does not
schedule network traffic or emulate a complete modem or CMTS.

1. **Allocate the burst.** Check the [channel and UCD](configuration.md), select the interval usage code (IUC) and inspect the synthetic MAP grant. Match its minislots and [pilot pattern](pilot-patterns.md) to the [resource grid](resource-grid.md).
2. **Transmit from the CM.** Follow continuous PRBS15 through grant packing, LDPC shortening, randomization, QAM and joint time-frequency placement. The [transmitter](transmitter.md) applies CM pre-equalization (C) before IFFT and burst assembly.
3. **Choose a channel.** Inspect [physical response H and C×H](response.md). The [CMTS RxMER model](channel.md) uses unity C and H without extra sample noise. Study physical echoes and correction in a separate run.
4. **Receive at the CMTS.** After configured timing and FFT, [received pilots](receiver-estimates.md) estimate the effective channel. Follow equalization, inverse resource visits, [soft QAM metrics](soft-observations.md), derandomization and LDPC recovery.
5. **Verify the payload.** Check meaningful bits against the independent source. Compare [IUC performance](recovery.md#read-iuc-performance) across separate runs, keeping payload size, duration, coverage and decoder iterations visible.

## Upstream reference

The independent Rust engine has been validated locally with synthetic inputs.
Use these guides to inspect individual stages.

- [Native workbench scientific instruments](instruments.md).
- [Configuration and continuous source](configuration.md).
- [Edit an existing channel, IUC, QAM range, pilot pattern or grant](configuration.md#edit-an-existing-upstream-configuration).
- [Lock bandwidth and enter either carrier bound](configuration.md#lock-bandwidth-and-enter-either-bound).
- [Automatic FM band exclusion and adjustable edge guard](configuration.md#exclude-the-fm-broadcast-band).
- [Symbol timing, usable guard and reflector distance](configuration.md#symbol-timing-and-echo-protection).
- [Transmitter](transmitter.md).
- [Configured resource grid](resource-grid.md).
- [Pilot pattern diagrams for 25 and 50 kHz, with a worked IUC 5 profile](pilot-patterns.md).
- [Channel and reference planes](channel.md).
- [Configured response and periodic impulse](response.md).
- [Received-only receiver](receiver.md).
- [Actual received-pilot estimate retention](receiver-estimates.md).
- [Actual receiver soft observations](soft-observations.md).
- [QAM references and actual stage pairs](qam-views.md).
- [Bounded sessions and reports](session.md).
- [Retained resource metadata](../api/retained-resources.md).
- [Recovery and decoder views](recovery.md).
- [CMTS Receiver IUC Performance](recovery.md#read-iuc-performance).
- [Measurement admission](measurements.md).
- [Synthetic CMTS RxMER generator and Designer](synthetic-rxmer.md).
- [Directional CLI](cli.md).

Native PNM capture-backed runs, the public Rust facade,
[native Python namespaces](../python/upstream.md) and directional CLI have local
acceptance, including complete unified Rust regressions and existing downstream Qt
compatibility. To open a configuration and inspect its accepted IUCs, follow the
[upstream Workbench guide](../upstream-workbench.md). The source checkout records
acceptance in `docs/development/checklist.md`.
