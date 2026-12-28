<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo/merlin-logo-dark-rounded.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo/merlin-logo-light-rounded.svg">
    <img src="docs/images/logo/merlin-logo-light-rounded.svg" alt="MERLIN — DOCSIS OFDM/OFDMA Simulation Toolkit" width="520">
  </picture>
</p>

# MERLIN — OFDM/OFDMA Simulation DOCSIS Toolkit

[![Published release](https://img.shields.io/github/v/release/mgarcia01752/merlin?label=Published%20release)](https://github.com/mgarcia01752/merlin/releases/latest)
[![Release](https://github.com/mgarcia01752/merlin/actions/workflows/release.yml/badge.svg)](https://github.com/mgarcia01752/merlin/actions/workflows/release.yml)
[![Latest tag](https://img.shields.io/github/v/tag/mgarcia01752/merlin?sort=semver&label=Latest%20tag)](https://github.com/mgarcia01752/merlin/tags)
[![CI status on master](https://img.shields.io/github/actions/workflow/status/mgarcia01752/merlin/ci.yml?branch=master&label=CI&logo=githubactions&logoColor=white)](https://github.com/mgarcia01752/merlin/actions/workflows/ci.yml?query=branch%3Amaster)
[![Rust 1.100.1](https://img.shields.io/badge/Rust-1.100.1-000000?logo=rust&logoColor=white)](rust-toolchain.toml)
[![Python 3.12, 3.13 and 3.14](https://img.shields.io/badge/Python-3.12%20%7C%203.13%20%7C%203.14-3776AB?logo=python&logoColor=white)](docs/user/python/integration.md)
[![Ubuntu 24.04 and 26.04 targets: 24.04, 26.04 x64](https://img.shields.io/badge/Ubuntu_LTS-24.04%20%7C%2026.04-E95420?logo=ubuntu&logoColor=white)](docs/development/native-delivery.md)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

**Measure it. Model it. Validate it.**

[First simulation](docs/user/getting-started.md) · [Engineering guides](docs/README.md) · [Scientific validation](docs/user/validation/README.md) · [Worked examples](docs/user/workbench-examples.md#experiments-in-learning-order)

MERLIN lets DOCSIS engineers test a deployed modulation profile against measured channel conditions and compare it with a candidate from a profile management application (PMA) before changing a live network.

Two independent Rust engines simulate the physical layer. **Downstream OFDM** sends a waveform from the CMTS through the channel to the cable modem (CM). **Upstream OFDMA** sends a burst from the CM through the channel to the CMTS. Each receiver decodes forward error correction (FEC). An independent comparison with the original payload gives the post-FEC bit error rate (BER) over the bits actually compared.

## Supported scope

| Single-channel PHY | [Downstream OFDM](docs/user/channel-runner/README.md) | [Upstream OFDMA](docs/user/upstream/README.md) |
| --- | --- | --- |
| Configuration and control | Per-subcarrier modulation profile. The CM decodes Physical Link Channel (PLC) messages to acquire configuration and Next Codeword Pointers (NCP) to locate payload words. | The upstream channel descriptor (UCD) defines the channel. A MAP grant selects a burst profile by interval usage code (IUC) and allocates minislots. The channel planner can [exclude the FM band with an adjustable guard](docs/user/upstream/configuration.md#exclude-the-fm-broadcast-band). |
| Payload coding | BCH and LDPC. Continuous file/PRBS jobs use full words. An [explicit shortened-word waveform experiment](docs/user/qam-processing/waveform.md) exercises shortening at both ends. | Scheduled data uses LDPC with long, medium and short code families. Grant capacity determines full and shortened words. |
| Interleaving and pilots | Separate time and frequency cell interleavers. Pilot-based receiver modes use received pilots to estimate the channel for equalization. | Joint time-frequency interleaving across allocated resources. The CMTS uses received pilots to estimate and equalize the effective channel. |
| Verification | Post-decode source comparison, BER, clean/corrected/uncorrectable codewords and LDPC iterations by tested profile. | Independent source comparison, BER over compared meaningful bits, codeword outcomes and LDPC iterations for the transmitted IUC. |

**Downstream measurement inputs.** Profile evaluation needs just two compatible CM Proactive Network Maintenance (PNM) files, **Modulation Profile** and **RxMER** (receive modulation error ratio). An optional **CM Channel Estimation** file supplies the complex response that introduces linear distortion into the waveform. With a flat channel, RxMER still sets the noise. The default receiver equalizes using the supplied response or unity. A second mode estimates the channel from received pilots with simulator-calibrated decoder noise. A third, MERLIN Channel Estimation (MCE), estimates both channel and noise from pilots. [Receiver modes](docs/user/receiver-estimation/modes.md) · [Applied profile transport](docs/user/payload-transport/applied-profiles.md)

**Upstream measurement inputs.** Associate the UCD and **CMTS RxMER** with the scheduled modem, carrier grid and capture interval. The measured-RxMER noise model requires unity transmit correction (*C*) and physical channel response (*H*) throughout the run. To study transmit correction, replay **CM Pre-Eq** coefficients at the CM before propagation through *H*. Incremental updates require a known starting bank and a record of when the CM applied them. [Measurement combinations](docs/user/upstream/measurements.md) · [CMTS receiver](docs/user/upstream/receiver.md)

**What a result represents.** Each run models one transmitter and one receiver on one channel, a 1:1 PHY experiment. Compare field observations at the channel and FEC decoder level. Complete CM/CMTS state machines, concurrent channels, bonding, partial service and vendor-specific behavior are outside scope. Quantitative agreement with commercial hardware remains unverified. [Backend validation](docs/development/features/unified-backend/validation.md#int-accept-01-final-backend-acceptance)

<a id="rust-and-python-apis"></a>

## Get started

Choose a distribution from the [release downloads](https://github.com/mgarcia01752/merlin/releases/latest). Each works independently.

| Installation option | Use it for | Installation and examples |
| --- | --- | --- |
| **Desktop Application** | Interactive simulation and visualization with bundled Qt | [Ubuntu DEB](docs/user/install/ubuntu-desktop.md) · [Windows MSI](docs/user/install/windows.md) |
| **Standalone CLI** | Command-line automation and batch processing | [Ubuntu DEB or portable archive](docs/user/install/linux.md) · [CLI examples](examples/cli/README.md) |
| **API-Only / Headless** | Lightweight integration into your own application without Qt or the CLI | [Python wheel for Ubuntu or Windows](docs/user/python/integration.md) · [Python examples](examples/api/python) · [Rust source integration](docs/user/api/third-party-upstream.md) · [Rust examples](examples/api/rust) |

### Open a demo

The Windows and Ubuntu installers include ready-to-open demos. In MERLIN choose **File → Open → combined → ds-us-full-workbench.merlin.json**. Select a direction and press **Start**. Use **Save As** to keep a personal copy.

To download a single demo, right-click a link and choose **Save link as**. Keep the `.merlin.json` extension and open the saved file in MERLIN.

[Downstream single capture](https://github.com/mgarcia01752/merlin/raw/master/examples/workbench/downstream/single/workbench.merlin.json) · [Upstream ideal 25 kHz](https://github.com/mgarcia01752/merlin/raw/master/examples/workbench/upstream/ideal-25khz/workbench.merlin.json) · [Combined downstream and upstream](https://github.com/mgarcia01752/merlin/raw/master/examples/workbench/combined/ds-us-full-workbench.merlin.json)

[All workbench examples](examples/workbench/README.md) · [Getting started](docs/user/getting-started.md)

Download the matching `SHA256SUMS` with your package and [verify it before installation](docs/user/install/README.md). The wheel supports standard x64 CPython 3.12–3.14 on Windows and Ubuntu 24.04 or 26.04. The standalone CLI targets Ubuntu. [Run the ideal channel](examples/workbench/upstream/ideal-25khz/README.md) first, then compare it with a measured or synthetic [PNM input](docs/user/measurement-inputs/README.md).

<a id="workbench-overview"></a>
<a id="downstream-workbench"></a>

## Workspaces

**[Downstream OFDM](docs/user/simulation/README.md)** · Source → CMTS transmitter → Channel → CM receiver → FEC recovery → Payload verification

**[Upstream OFDMA](docs/user/upstream/README.md)** · Payload verification ← FEC recovery ← CMTS receiver ← Channel ← CM transmitter ← Source

| Downstream | Upstream |
| :---: | :---: |
| [<img src="docs/images/workbench/unified-downstream-dark.png" alt="Downstream ready on the single-capture example, with CMTS Transmitter, CM Receiver and Simulation Setup" width="430">](docs/images/workbench/unified-downstream-dark.png) | [<img src="docs/images/workbench/unified-upstream-dark.png" alt="Upstream ready on the 50 kHz example, with CM Transmitter, CMTS Receiver, burst profiles and grants" width="430">](docs/images/workbench/unified-upstream-dark.png) |

The native screenshots show the downstream single-capture project and the upstream 50 kHz full-width project, both ready to start. Choose **File → Open** on either tab, or **Configure WorkBench → Open Existing…** on an empty tab. These self-contained projects are ready to run.

| Downstream example | Upstream examples |
| --- | --- |
| [Single capture](examples/workbench/downstream/single/workbench.merlin.json) includes the modulation profile, RxMER and channel estimate. | [25 kHz](examples/workbench/upstream/full-width-iuc-performance/25khz/master.merlin.json) and [50 kHz](examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json) full-width projects open on IUC 9. Select another transmit IUC in **Simulation Setup**. |

Each direction keeps its own settings and results. One simulation runs at a time. Use **Simulation Setup** to select the allocation or payload, then **Start**. **PRBS-RX** shows the independent bit comparison. After running several upstream profiles, open **CMTS Receiver → IUC Performance → Compare IUCs**. [Workbench guide](docs/user/workbench.md) · [All saved examples](examples/workbench/README.md)

### Design a downstream OFDM channel

Open **Downstream → Configure WorkBench → Create New → CMTS Wizard** to design a channel at 25 or 50 kHz spacing. Step 6 supports up to eight modulation profiles on the same RF channel. Each profile has its own base modulation and optional frequency spans. The wizard shows how much spectrum remains available to data after pilot allocation and can export every profile in one binary PNM file. [CMTS wizard walkthrough](docs/user/workbench-configuration.md#build-a-downstream-profile-without-a-capture)

| Modulation profiles and bandwidth | Channel review before Apply |
| :---: | :---: |
| [<img src="docs/images/workbench/cmts-wizard-profile-bandwidth.png" alt="Profile 0 of an eight-profile OFDM channel, with a 1024-QAM override and pilot-adjusted bandwidth" width="430">](docs/user/workbench-configuration.md#create-and-switch-between-profiles) | [<img src="docs/images/workbench/cmts-wizard-review-dark.png" alt="Review of the shared 192 MHz channel, PLC placement, symbol timing and selected profile" width="430">](docs/user/workbench-configuration.md#review-save-and-export) |

Choose **Check** on any wizard page. Final review validates every profile against the downstream transmitter. Save the accepted configuration to keep its generated MAC, channel settings and editable profile assignments. [Workbench JSON fields and example](docs/user/api/projects.md#downstream-cmts-wizard-fields)

| CMTS Transmitter · downstream | CM Transmitter · upstream |
| :---: | :---: |
| [<img src="docs/images/workbench/transmitter-workbench-dark.png" alt="Downstream OFDM transmitter stages and instruments" width="430">](docs/user/transmitter-workbench.md) | [<img src="docs/images/workbench/upstream-cm-transmitter-dark.png" alt="Upstream CM Transmitter stages and retained resource-grid observations" width="430">](docs/user/upstream-workbench.md#cm-transmitter-signal-path) |

| CM Receiver · downstream | CMTS Receiver · upstream |
| :---: | :---: |
| [<img src="docs/images/workbench/receiver-workbench-dark.png" alt="Downstream CM Receiver signal path" width="430">](docs/user/receiver-workbench.md) | [<img src="docs/images/workbench/upstream-cmts-receiver-dark.png" alt="Upstream CMTS Receiver with nine stages and retained observations for IUC 13" width="430">](docs/user/upstream-workbench.md#cmts-receiver-signal-path) |

## Signal analyzers and RxMER Designer

[Choose an instrument](docs/user/workbench.md#choose-an-instrument) by the question you want to answer. Compare the configured noise or channel response with the receiver observation at the same frequency and stage.

Both Spectrum analyzers open in **dBmV/Hz**. Select **Linear** to inspect the same bins in **mV²/Hz**. Select a screenshot to open its instrument guide.

| Spectrum Analyzer | QAM Analyzer | Channel Response / Echo |
| :---: | :---: | :---: |
| [<img src="docs/images/workbench/sa-tx-baseband-dark.png" alt="Downstream transmit spectrum with PLC shading" width="300">](docs/user/spectrum-analyzer.md) | [<img src="docs/images/workbench/receiver-qam-mer-dark.png" alt="Raw and equalized receiver constellations" width="300">](docs/user/receiver-workbench.md#qam-analyzer-and-retained-selectors) | [<img src="docs/images/workbench/receiver-response-dark.png" alt="Pilot-estimated channel impulse response" width="300">](docs/user/receiver-workbench.md#channel-response-and-echo) |

<a id="rxmer-designers"></a>

### RxMER inputs and Designers

Start with a measured capture or choose a flat RxMER level. Vary the average level and seeded per-carrier spread on a new flat baseline. Upstream also allows seeded variation on loaded readings. Apply tilt, an LTE-style ingress notch or echo-spaced ripple to shape the per-carrier noise target. To simulate a physical echo, change the complex channel response. Run the edited case to inspect PLC, NCP and data-profile decoding downstream, or IUC performance upstream.

Both Designers plot each selected profile’s ideal Shannon minimum on the RxMER dB axis. The upstream example shows how close the loaded capture comes to each IUC’s reference across the channel.

| Downstream RxMER input | Upstream RxMER input |
| :---: | :---: |
| [<img src="docs/images/workbench/downstream-rxmer-input-dark.png" alt="Downstream saved capture and effective RxMER curve with the PLC marked" width="430">](docs/user/channel-measurements.md#rxmer-captures) | [<img src="docs/images/workbench/upstream-rxmer-input-dark.png" alt="Embedded CMTS RxMER across the upstream channel before Start" width="430">](docs/user/upstream-workbench.md#view-the-projects-rxmer) |
| **Downstream RxMER Designer** | **Upstream RxMER Designer** |
| [<img src="docs/images/workbench/rxmer-designer-dark.png" alt="Imported downstream RxMER and the 24.07 dB Shannon minimum for the selected 256-QAM profile" width="430">](docs/user/measurement-inputs/rxmer-designer.md) | [<img src="docs/images/workbench/upstream-rxmer-designer-loaded-dark.png" alt="Loaded 25 kHz CMTS RxMER and the Shannon minima for five IUCs on the same dB axis" width="430">](docs/user/upstream/synthetic-rxmer.md#upstream-rxmer-designer) |

## Scientific Validation & FEC Performance

[CPU FEC performance](docs/development/features/cpu-fec/report.md) · [Iteration costs](docs/development/features/cpu-fec/iterations.md) · [Run the benchmarks](docs/development/features/cpu-fec/reproduce.md)

On a 16-vCPU Linux VM, clean 64 KiB simulation time fell 12.8% downstream and 25.0% upstream. The study separates those measurements from high-correction runs and documents 53 historical replay differences shared by both builds.

How much noise can a profile tolerate before decoded bits change? MERLIN’s [benchmark](docs/development/features/fec-benchmark/design.md) runs real downstream BCH/LDPC and upstream LDPC encoding and decoding. The curves show post-FEC bit errors, corrected and failed words, and decoder iterations at 25 and 50 kHz.

| [Downstream OFDM · Profile noise vs BER](docs/development/features/fec-benchmark/design.md#downstream-flat-characterization) | [Upstream OFDMA · IUC noise vs BER](docs/development/features/fec-benchmark/design.md#upstream-flat-characterization) |
| :---: | :---: |
| <picture><source media="(prefers-color-scheme: dark)" srcset="docs/development/features/fec-benchmark/data/v1/dark/downstream.png"><img src="docs/development/features/fec-benchmark/data/v1/downstream.png" width="410" alt="Measured downstream profile performance at ten QAM orders"></picture><br>[Dark](docs/development/features/fec-benchmark/data/v1/dark/downstream.png) · [Light](docs/development/features/fec-benchmark/data/v1/downstream.png) | <picture><source media="(prefers-color-scheme: dark)" srcset="docs/development/features/fec-benchmark/data/v1/dark/upstream.png"><img src="docs/development/features/fec-benchmark/data/v1/upstream.png" width="410" alt="Measured IUC 5 performance with eleven different loadings"></picture><br>[Dark](docs/development/features/fec-benchmark/data/v1/dark/upstream.png) · [Light](docs/development/features/fec-benchmark/data/v1/upstream.png) |

[Test system](docs/development/features/fec-benchmark/design.md#report-display-and-test-system) · MERLIN 0.8.4 on a Linux x86-64 VM with eight logical CPUs.

The [2,852 recorded trials](docs/user/validation/README.md) include 60 impairment cases. The 2,792 flat-noise trials establish a [versioned baseline](docs/development/features/fec-benchmark/design.md#versioned-baseline). [Fast regression](docs/development/features/fec-benchmark/design.md#fast-scientific-regression) replays selected cases to catch changes in receiver behavior. The [frequency-selective experiments](docs/development/features/fec-benchmark/design.md#frequency-selective-impairments) show how changing modulation across a notch affects errors and capacity. [Physical echo tests](docs/development/features/fec-benchmark/design.md#physical-echoes-and-compensation) measure the effect of compensation separately.

[Methodology](docs/development/features/fec-benchmark/design.md#experiment-matrix) · [Statistical confidence](docs/development/features/fec-benchmark/design.md#confidence-and-reading-the-plots) · [Reproduce the results](docs/development/features/fec-benchmark/design.md#flat-sweep-reproduction) · [Limitations and hardware correlation](docs/development/features/fec-benchmark/design.md#scientific-limitations)

## Measurements and demos

| Reproducible experiment | Recorded receiver outcome |
| --- | --- |
| [Downstream 4096-QAM notch](examples/workbench/downstream/cl-192mhz-8mhz-notch/README.md) | Adding an 8 MHz notch raised corrected codewords from 1,057 to 1,273 out of 1,273 in 10 ms. Both runs had zero post-FEC bit errors. [Recorded comparison](docs/development/features/cl-notch-workbench/design.md) |
| [Downstream 256-QAM stress sweep](docs/user/impairments/experiments.md#finding-the-post-fec-error-boundary) | Lowering RxMER in a 27 MHz band from 12 to 11 dB changed the outcome from zero errors to 483 errors in 3,614,928 compared bits. At 9 dB all 254 words failed BCH. |
| [Upstream IUC comparison](docs/development/features/profile-performance/full-width-validation.md#sequential-native-runs) | On the same 50 kHz grid and synthetic RxMER input (about 32 dB mean), IUC 13 (16-QAM) had 916 clean words. IUC 9 (2048-QAM) had 648 uncorrectable words. Each run compared 1 MiB of payload. |

These are finite runs with specific loading, impairment and decoder settings. The linked experiments include the inputs and conditions for reproducing them. [Downstream measurements](examples/measurements/downstream/README.md) · [Upstream measurements](examples/measurements/upstream/README.md) · [Binary RxMER stress fixtures](examples/measurements/downstream/rxmer/fec-stress/README.md)

## Rust and Python integration

For source builds, the checkout includes the licensed PNM decoder and its tests. Builds use locked dependencies and run independently of other project checkouts. The canonical version is in [VERSION](VERSION).

Embed the same engines in PMA, PNM or engineering tools through the Rust facade or native Python distribution. Both expose separate downstream and upstream namespaces. [Rust API](docs/reference/public-api.md) · [Python API](docs/user/python/README.md) · [Paired examples](examples/api/README.md) · [Standalone upstream client](docs/user/api/third-party-upstream.md)

The native Python wheel includes the Rust engine. It needs no Qt, QML, desktop application, standalone CLI or separate RAVEN installation. The [RAVEN Rust codec](docs/user/measurement-inputs/README.md) handles binary measurements inside MERLIN. The independent RAVEN application also uses MERLIN for engineering studies.

RAVEN’s **OFDM Profile Performance** workspace takes downstream modulation-profile and RxMER captures plus optional channel estimation. It runs each selected profile through MERLIN’s Rust engine and reports FEC outcomes, BER and LDPC iterations. [RAVEN](https://github.com/PyPNMApps/raven) · [Profile Performance guide](https://github.com/PyPNMApps/raven/blob/master/docs/ui/measurements/ofdm-profile-performance/README.md)

For upstream OFDMA, RAVEN’s **Upstream IUC Performance** workspace runs selected burst profiles through MERLIN using an upstream setup file, a CMTS RxMER capture and optional CM pre-equalization. Use the configured grants or send the same payload size per IUC to compare BER, corrected and uncorrectable codewords, and LDPC iterations. [Upstream IUC Performance guide](https://github.com/PyPNMApps/raven/blob/master/docs/ui/measurements/upstream-iuc-performance/README.md)

## Documentation

For the complete guides, plots, source examples and historical evidence, use the [repository](https://github.com/mgarcia01752/merlin) at the matching release tag. Installed resource sets vary by package.

| Resource | What you’ll find |
| --- | --- |
| [Documentation index](docs/README.md) | User guides, scientific references and development records |
| [Examples](examples/README.md) | Runnable downstream and upstream experiments, workbench projects and measurement inputs |
| [Rust API](docs/reference/public-api.md) and [Python API](docs/user/python/README.md) | Simulation interfaces and [paired examples](examples/api/README.md) |
| [DOCSIS 3.1 PHY topic map](skills/docsis-phy-3-1-i20/references/topic-map.md) | Physical-layer topics mapped to specification sections |
| [Architecture](docs/architecture.md) | Processing stages and the modules that own them |
| [Requirements](docs/requirements.md) | Engineering requirements for each supported feature |
| [Development checklist](docs/development/checklist.md) | Implementation status and acceptance evidence |

## AI-Assisted Engineering

Contributors and integrators can use [MERLIN’s Agent Skills](skills/README.md) to adapt paired API examples, design reproducible PHY experiments and trace BER to the compared-bit count and its tests. See [developer resources](docs/README.md#development) for build, review and release guidance.

## Scientific Acknowledgments

| Project | Contribution to MERLIN |
| --- | --- |
| [ldpc-toolbox](https://github.com/daniestevez/ldpc-toolbox) by Daniel Estévez | Rust LDPC encoding and decoding used directly by the FEC library. |
| [AFF3CT](https://github.com/aff3ct/aff3ct) | BCH algorithms adapted into safe Rust. MERLIN runs the BCH codec independently of the AFF3CT C++ runtime. |
| [RAVEN](https://github.com/PyPNMApps/raven) | PNM decoding and supported binary exports, scientific profile models, constellation MER calculations and Qt workbench infrastructure. |
| [PyPNM - Proactive Network Maintenance Toolkit](https://github.com/PyPNMApps/PyPNM) | QAM reference tables preserved through RAVEN. See the [original acknowledgment](crates/ofdm/resources/qam-table/NOTICE). |

## Licensing and Third-Party Notices

| Component | License or notice |
| --- | --- |
| MERLIN signal-processing libraries and tooling | [Apache-2.0](LICENSE) |
| FEC codec, including the adapted BCH implementation | `Apache-2.0 AND MIT` · [AFF3CT BCH notice](crates/fec-codec/LICENSE-MIT) |
| Qt desktop application | [GPL-3.0-only](apps/qt/LICENSE) |
| Third-party components | [Consolidated inventory and full license texts](THIRD_PARTY_NOTICES.md) · [Original attributions](NOTICE). Each component retains its own license. |
