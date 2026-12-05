<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/logo/merlin-logo-dark-rounded.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo/merlin-logo-light-rounded.svg">
    <img src="docs/images/logo/merlin-logo-light-rounded.svg" alt="MERLIN — DOCSIS OFDM/OFDMA Simulation Toolkit" width="520">
  </picture>
</p>

# MERLIN — DOCSIS OFDM/OFDMA Simulation Toolkit

*Modulation, Encoding, Reception, Link Impairments & Noise*

[![Status: Under development](https://img.shields.io/badge/Status-Under_development-yellow)](docs/development/status.md)
[![Latest tag](https://img.shields.io/github/v/tag/mgarcia01752/merlin?sort=semver&label=Latest%20tag)](https://github.com/mgarcia01752/merlin/tags)
[![Master](https://github.com/mgarcia01752/merlin/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/mgarcia01752/merlin/actions/workflows/ci.yml)
[![Release](https://github.com/mgarcia01752/merlin/actions/workflows/release.yml/badge.svg)](https://github.com/mgarcia01752/merlin/actions/workflows/release.yml)
[![Rust 1.85.1](https://img.shields.io/badge/Rust-1.85.1-000000?logo=rust&logoColor=white)](rust-toolchain.toml)
[![Ubuntu 22.04+ targets: 22.04, 24.04, 26.04 x64](https://img.shields.io/badge/Ubuntu_LTS-22.04%20%7C%2024.04%20%7C%2026.04-E95420?logo=ubuntu&logoColor=white)](docs/development/native-delivery.md)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](LICENSE)

MERLIN is a Rust toolkit for **DOCSIS downstream OFDM and upstream OFDMA PHY
simulation**. Two independent engines share DSP and FEC infrastructure, with one
public Rust facade, one native Python distribution and one command-line executable.
The native Qt workbench opens each direction in its own tab. Each project keeps
its own inputs, execution settings and results. One simulation runs at a time.

Application source, including the licensed PNM decoder and its tests, lives in
this checkout. Builds do not require another project repository or private source
credentials; normal locked registry dependencies and toolchain downloads remain.

Run a synthetic reference or an admitted measurement-driven experiment, then
compare recovered data with the original source. Inspect actual bit errors,
decoder decisions, corrections and iteration counts. All signal processing,
FEC and simulation orchestration run in Rust.

## Supported scope

| Direction | Configuration and observations |
| --- | --- |
| [Downstream OFDM](docs/user/channel-runner/README.md) | BCH/LDPC, profile-based QAM, interleaving, PLC/NCP and pilots; ideal references or captured RxMER/channel estimates with an applied modulation profile. |
| [Upstream OFDMA](docs/user/upstream/README.md) | Typed channel, burst-profile and grant configuration; synthetic runs or explicitly associated UCD, RxMER and CM Pre-Eq captures. Normal receiver processing uses received observations. |

The unified backend has passed its
[local integration acceptance](docs/development/features/unified-backend/validation.md#int-accept-01-final-backend-acceptance).
Direction-specific configurations, limits and reports remain distinct. See the
[downstream support matrix](docs/reference/ofdm-support.md) and
[upstream measurement contracts](docs/user/upstream/measurements.md) before
selecting operating modes or combining captures.

Full CMTS MAC services, channel bonding, multi-channel simulation and wider
upstream acquisition/ranging are outside the accepted scope. Closed-loop results
describe MERLIN's modeled experiment; they do not establish external modem
interoperability.

<a id="rust-and-python-apis"></a>

## Get started

**Desktop:** follow the [Ubuntu DEB](docs/user/install/ubuntu-desktop.md) or
[Windows MSI](docs/user/install/windows.md) guide and choose the matching
[release assets](https://github.com/mgarcia01752/merlin/releases).

**CLI, Rust and Python:** the [getting-started guide](docs/user/getting-started.md)
contains runnable commands, namespace imports and links to the detailed API guides.
Browse the [CLI examples](examples/cli/README.md) and
[paired Rust/Python examples](examples/api/README.md) for complete workflows.

<a id="workbench-overview"></a>
<a id="downstream-workbench"></a>

## Workspaces

| Downstream | Upstream |
| :---: | :---: |
| [<img src="docs/images/workbench/unified-downstream-dark.png" alt="Downstream workspace" width="430">](docs/images/workbench/unified-downstream-dark.png) | [<img src="docs/images/workbench/unified-upstream-dark.png" alt="Upstream workspace" width="430">](docs/images/workbench/unified-upstream-dark.png) |

**Open a saved workbench.** Choose **File → Open** from either tab. On an empty
tab, **Configure WorkBench → Open Existing…** opens the same file chooser.
Select a `.merlin.json` project. MERLIN opens it in the matching direction.

| Try a project | Set the run and inspect the result |
| --- | --- |
| [Downstream, single capture](examples/workbench/downstream/single/workbench.merlin.json) | Open **Simulation Setup** beside **Start** to run the configured allocation or request a payload in bits, bytes, KiB or MiB. |
| Upstream full-width master · [25 kHz](examples/workbench/upstream/full-width-iuc-performance/25khz/master.merlin.json) · [50 kHz](examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json) | Open **Simulation Setup** beside **Start**. The master opens on IUC 9. Select the transmitting IUC and payload together, then **Preview** or **Apply**. |

Select **Start**. Open **Plan / Progress** for execution counters and **PRBS-RX**
for the independent bit comparison. After running several upstream IUCs in the
same project, open **CMTS Receiver → IUC Performance → Compare IUCs** to inspect
their receiver MER, FEC and BER. [Historical comparison guide](docs/user/upstream/recovery.md#compare-independently-transmitted-iucs)
See the [workbench guide](docs/user/workbench.md) and [saved examples](examples/workbench/README.md).

| CMTS Transmitter · downstream | CM Transmitter · upstream |
| :---: | :---: |
| [<img src="docs/images/workbench/transmitter-workbench-dark.png" alt="Downstream OFDM transmitter stages and instruments" width="430">](docs/user/transmitter-workbench.md) | [<img src="docs/images/workbench/upstream-cm-transmitter-dark.png" alt="Upstream CM Transmitter stages and retained resource-grid observations" width="430">](docs/user/upstream-workbench.md#cm-transmitter-signal-path) |

| CM Receiver · downstream | CMTS Receiver · upstream |
| :---: | :---: |
| [<img src="docs/images/workbench/receiver-workbench-dark.png" alt="Downstream CM Receiver signal path" width="430">](docs/user/receiver-workbench.md) | [<img src="docs/images/workbench/upstream-cmts-receiver-dark.png" alt="Upstream CMTS Receiver with nine stages and retained observations for IUC 13" width="430">](docs/user/upstream-workbench.md#cmts-receiver-signal-path) |

## Signal analyzers and RxMER Designer

Both Spectrum analyzers open in **dBmV/Hz**. Select **Linear** to inspect the same bins in **mV²/Hz**. Select a screenshot to open its instrument guide.

| Spectrum Analyzer | QAM Analyzer | Channel Response / Echo |
| :---: | :---: | :---: |
| [<img src="docs/images/workbench/sa-tx-baseband-dark.png" alt="Downstream transmit spectrum with PLC shading" width="300">](docs/user/spectrum-analyzer.md) | [<img src="docs/images/workbench/receiver-qam-mer-dark.png" alt="Raw and equalized receiver constellations" width="300">](docs/user/receiver-workbench.md#qam-analyzer-and-retained-selectors) | [<img src="docs/images/workbench/receiver-response-dark.png" alt="Pilot-estimated channel impulse response" width="300">](docs/user/receiver-workbench.md#channel-response-and-echo) |

<a id="rxmer-designers"></a>

### RxMER inputs and Designers

Open **RxMER** on either workbench to inspect the project’s configured input before Start. The upstream example shows the CMTS reference embedded in the 50 kHz workbench. Select an individual capture or the effective playback curve. The downstream chart also marks the PLC region.

| Downstream RxMER input | Upstream RxMER input |
| :---: | :---: |
| [<img src="docs/images/workbench/downstream-rxmer-input-dark.png" alt="Downstream saved capture and effective RxMER curve with the PLC marked" width="430">](docs/user/channel-measurements.md#rxmer-captures) | [<img src="docs/images/workbench/upstream-rxmer-input-dark.png" alt="Embedded CMTS RxMER across the upstream channel before Start" width="430">](docs/user/upstream-workbench.md#view-the-projects-rxmer) |
| **Downstream RxMER Designer** | **Upstream RxMER Designer** |
| [<img src="docs/images/workbench/rxmer-designer-dark.png" alt="Downstream Designer with effect value fields, step arrows and frequency preview" width="430">](docs/user/measurement-inputs/rxmer-designer.md) | [<img src="docs/images/workbench/upstream-rxmer-designer-loaded-dark.png" alt="Random variation applied to the loaded 25 kHz CMTS RxMER across 3,792 carrier positions" width="430">](docs/user/upstream/synthetic-rxmer.md#upstream-rxmer-designer) |

The upstream Designer shown here uses the loaded 25 kHz capture from 85.600 to 180.375 MHz. **Random variation** applies the chosen deviation and seed to the loaded readings. Typing a value, stepping an arrow or enabling an effect updates the curve live. Choose **Apply** to use the edited curve. A project without RxMER starts with a flat curve across its configured CMTS channel. The upstream viewer can also [export the configured CMTS RxMER as binary PNM](docs/user/upstream/synthetic-rxmer.md#export-the-configured-measurement-from-a-workbench).

## Measurements and demos

- [File payloads](docs/user/simulation/file-source/README.md): send exact text/binary bytes, optionally append finite PRBS15 fill, and export recovered bytes.
- [Measurement examples](examples/measurements/README.md) by direction: [downstream OFDM](examples/measurements/downstream/README.md) and [upstream OFDMA](examples/measurements/upstream/README.md).
- [PNM input guide](docs/user/measurement-inputs/README.md): supported capture types, decoded JSON and file limits.
- [Impairment experiments](docs/user/impairments/experiments.md): reproduce the RxMER sweeps and inspect FEC outcomes.
- [Paired constellations](docs/user/impairments/paired-constellation.md): export matched payload I/Q before and after equalization; includes an actual measured-response plot.
- [Receiver Channel Estimation](docs/user/receiver-estimation/README.md): independent pilot estimation, protected analyzers and bounded timing search.
- [Temporal measurements](docs/user/impairments/measurement-timeline.md) and [mixed profiles](docs/user/payload-transport/applied-profiles.md): explicit playback and variable-width coding.
- [Binary RxMER demos](examples/measurements/downstream/rxmer/fec-stress/README.md): baseline plus 12, 11, 10 and 9 dB stress cases for external viewing.

## Documentation

- [Getting Started](docs/user/getting-started.md): installation, CLI commands and Rust/Python imports.
- [UI Guide](docs/user/workbench.md): configure and run the Qt workbench.
- [Upstream OFDMA Guide](docs/user/upstream/README.md): configuration, stages, captures, sessions and CLI.
- [Rust API Guide](docs/reference/public-api.md): use both simulation engines directly.
- [Python Guide](docs/user/python/README.md): native bindings, local wheel setup and examples.
- [Run upstream from another application](docs/user/api/third-party-upstream.md). Standalone Rust and Python clients run a saved workbench or build the same experiment from inputs.
- [Architecture](docs/architecture.md), [requirements](docs/requirements.md) and [checklist](docs/development/checklist.md): canonical ownership, contracts and acceptance evidence.

See the [documentation index](docs/README.md) for CLI usage, simulation models,
reference material and development guides. The [examples index](examples/README.md)
separates CLI requests, saved workbenches and measurement fixtures. The checkout's
canonical version is [VERSION](VERSION).

Apache-2.0 signal-processing libraries and tooling; the Qt application is
[GPL-3.0-only](apps/qt/LICENSE). With MIT/Apache dependencies and a Rust-adapted MIT BCH
implementation. See [LICENSE](LICENSE), [NOTICE](NOTICE) and the
[AFF3CT notice](crates/fec-codec/LICENSE-MIT).
