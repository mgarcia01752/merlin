# CableLabs-style 192 MHz / 8 MHz notch experiment

Open the [8 MHz notch workbench](workbench.merlin.json) or the
[flat comparison workbench](baseline.merlin.json) and select **Start**.

This synthetic experiment approximates CM-GL-PNM-3.1-V05-230927, Appendix II,
pp.208–210 (especially Figure 192). It is an indirect comparison, not a
reproduction of CableLabs hardware measurements or an LTE waveform generator.
[Source/download and page map](../../../../skills/docsis-pnm-rxmer-fec/references/source-map.md).

## What the receiver saw

Open **CM Receiver → Profile Performance** after running the notch workbench.
The blue receiver MER trace drops from about 42 dB to 10 dB between 371 and
379 MHz. The yellow PLC band near 333 MHz sits outside the notch. Both frames
below show the same 10 ms run of 4096-QAM Profile 3 with noise seed 41.

![Receiver Profile Performance for Profile 3 with the 8 MHz notch and 1,273 corrected codewords](../../../../docs/images/workbench/downstream-profile3-8mhz-notch-performance.png)

Open **CM Receiver → FEC Monitor → Overview** to see how the decoder recovered
the payload. In the observation window, all 1,273 codewords needed correction.
Across the whole run, the receiver compared 18,145,800 bits with zero errors.

![FEC Monitor for the same notch run with the codeword outcomes, LDPC iteration histogram and whole-run payload recovery](../../../../docs/images/workbench/downstream-profile3-8mhz-notch-fec.png)

| RxMER input | Observation-window codewords | Corrected | Uncorrectable | Post-FEC BER |
| --- | ---: | ---: | ---: | ---: |
| [Flat 42 dB](baseline.merlin.json) | 1,273 | 1,057 | 0 | 0 |
| [10 dB notch in a 42 dB background](workbench.merlin.json) | 1,273 | 1,273 | 0 | 0 |

## Configuration

| Setting | Value | Basis |
| --- | --- | --- |
| Occupied / active envelope | 192 / 190 MHz | CableLabs experiment |
| Data modulation | 4096-QAM, captured Profile 3 | CableLabs modulation; ID chosen here |
| PLC nominal center | 333 MHz | CableLabs frequency plan |
| PLC first / last carrier | 332.800 / 333.175 MHz | 16 carriers at 25 kHz; 400 kHz allocation |
| PLC neighborhood | 330–336 MHz | MERLIN physical layout |
| Notch center / width | 375 / 8 MHz | CableLabs experiment |
| Notch frequency interval | 371 MHz inclusive to 379 MHz exclusive | Exact 320-position grid interval |
| Occupied edges | 299–491 MHz | MERLIN choice; source does not specify edges |
| Active grid | 300.000–489.975 MHz, 7,600 positions | 190 MHz envelope, MERLIN edge placement |
| Background RxMER | 42 dB | Chosen near the guide's 41–42 dB operating discussion |
| Notch RxMER | 10 dB | Starting experiment point, not a claimed failure threshold |
| Channel / receiver | Unity; CM channel estimation mode | No supplied estimate; correction is unity |
| Timing | 25 kHz, CP 512, roll-off 128, interleaver depth 16 | Explicit MERLIN choices |
| Continuous pilots | Existing Rust generator, default density 48 / seed 1 | Explicit MERLIN choice |
| Source / noise | PRBS15 seed 32767 / noise seed 41 | Reproducible MERLIN choices |
| Observation / limits | 10 ms / 50 decoder iterations / 300 s runtime | Bounded MERLIN choices |

The notch spans 8/190 = 4.21% of the active envelope, including any pilot
positions in that interval. This is not a count of unusable data carriers.
The PLC is outside the notch. No additional tilt, cable, echo, launch gain or
Common Path Attenuator loss is applied. The synthetic JSON epoch is shared
across inputs; it does not describe a field acquisition.

RxMER drives localized Gaussian error power in the existing engine. It does
not reproduce LTE timing, bursts, RF power calibration, modem acquisition or
vendor decoder behavior. Input RxMER and measured receiver MER are different
quantities. FEC is obtained from the actual simulated decoder, never inferred
from a below-target percentage. The flat WB changes only the RxMER input.

The captured Profile 3 is evaluated through MERLIN's existing Profile A wire
transport; the UI retains the captured identity in its report. A short run with
zero UFEC does not establish a field error-rate guarantee or validate a universal
notch threshold. Longer runs and multiple noise seeds are separate experiments.

## Reproduce the inputs

The Rust generator uses existing carrier-layout and pilot operations and rejects
an existing output directory. Run from the repository root with a new destination:

```bash
scripts/cargo-local.sh run -p pnm-input --example prepare_cl_notch_workbench -- /tmp/merlin-cl-notch-new
```

The eight generated JSON files are deterministic. The checked-in provenance
records their hashes. The JSON captures use the existing decoded-input contract;
the unity inputs are synthetic, while the CMCE companion derives its response
from the existing capture as documented below. No binary PNM export is generated.

To run either saved WB using an installed MERLIN Python API:

```bash
python examples/api/python/run_multi_rxmer_cmce_workbench.py examples/workbench/downstream/cl-192mhz-8mhz-notch/workbench.merlin.json
python examples/api/python/run_multi_rxmer_cmce_workbench.py examples/workbench/downstream/cl-192mhz-8mhz-notch/baseline.merlin.json
```

[Validation record](../../../../docs/development/features/cl-notch-workbench/design.md).

## Companion with adapted CM channel estimation

Open **[cmce.merlin.json](cmce.merlin.json)** for the same notch experiment with
an adapted DS channel estimate. The channel applies this response and the receiver
uses **Supplied CM channel estimation** to correct it. RxMER, PLC, noise seed,
observation duration and decoder settings match the unity notch workbench.

The existing `examples/measurements/downstream/single-channel/channel_estimation.json`
covers 640–826.975 MHz with 7,480 samples. This companion maps its endpoints to
300–489.975 MHz and linearly interpolates complex I and Q onto 7,600 positions:
`u = j * 7479 / 7599`, then interpolate the two samples surrounding `u`.
Exact source knots and endpoint values are retained. Missing endpoints produce
missing output; no extrapolation, zero filling or phase unwrapping is performed.
Frequency stretching also changes the equivalent delay scale. This is an adapted
synthetic channel shape, not a field measurement at these frequencies and not a
CableLabs-specified response.

The original capture stays unchanged. `channel-estimation-provenance.json`
records its hash, original timestamp and frequency mapping. The derived JSON uses
the synthetic workbench timestamp for association. Its values are not quantized
back to binary PNM. The source Apache-2.0 license and attribution are retained.

```bash
local/api-python-test/bin/python examples/api/python/run_multi_rxmer_cmce_workbench.py examples/workbench/downstream/cl-192mhz-8mhz-notch/cmce.merlin.json
```

## Saved Designer comparison

`wb-sim-1.merlin.json` is the preserved UI-saved design with MCE. Both Rust and
Python load its Designer recipe directly. The separate
[CL-positioned 8 MHz variant](comparison-sim-1/user-cl-notch.merlin.json) retains
its other channel/receiver settings. The same folder contains a materialized
original and a flat-background unity sweep, with a provenance manifest.
See the [measured simulation comparison](../../../../docs/development/features/cl-notch-workbench/comparison-sim-1.md)
for actual FEC, timing and limitations against CableLabs Figure 192.
