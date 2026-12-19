# MERLIN documentation

**Measure it. Model it. Validate it.**

[Choose a distribution](user/install/README.md) · [Run an ideal channel](user/getting-started.md) · [Scientific validation](user/validation/README.md) · [Worked examples](user/workbench-examples.md#experiments-in-learning-order)

## Guides

| Guide | Start here |
| --- | --- |
| [Getting Started](user/getting-started.md) | [Ubuntu desktop](user/install/ubuntu-desktop.md), [Windows desktop MSI](user/install/windows.md), CLI quick start and paired Rust/Python namespace imports |
| [UI Guide](user/workbench.md) | Downstream workbench configuration, [multi-profile CMTS wizard](user/workbench-configuration.md#build-a-downstream-profile-without-a-capture), instruments, runs and saved projects |
| [Upstream OFDMA](user/upstream/README.md) | Rust engine, configuration, stages, measurements and directional CLI |
| [Rust API Guide](reference/public-api.md) | Simulation entry points, typed inputs, results and stage APIs |
| [Python Guide](user/python/README.md) | Native Rust bindings, wheel setup and [downstream installation](user/python/integration.md) |

[FAQ](user/faq.md): contextual run messages and suggested fixes, also available offline under About → FAQ.

[Terminology](user/terminology.md): definitions used by the workbench and analyzers.

## Command line

- [Channel CLI](user/channel-runner/cli.md)
- [Upstream CLI](user/upstream/cli.md)
- [Other CLI experiments](cli.md)
- [Native CLI installation](user/install/linux.md)

## Follow the signal

| Engineering question | Start here | Check the result |
| --- | --- | --- |
| Can the modem recover this downstream profile? | [OFDM signal path](user/simulation/README.md) · [CMTS transmitter](user/transmitter-workbench.md) | [CM receiver](user/receiver-workbench.md) · [Profile Performance](user/receiver-profile-performance.md) |
| How does the burst profile affect the upstream link? | [OFDMA signal path](user/upstream/README.md) · [Upstream workbench](user/upstream-workbench.md) | [CMTS estimates](user/upstream/receiver-estimates.md) · [IUC Performance](user/upstream/recovery.md#read-iuc-performance) |
| Can I replay these captures? | [PNM formats and provenance](user/measurement-inputs/README.md) · [Upstream association](user/upstream/measurements.md) | [Choose an instrument](user/workbench.md#choose-an-instrument) · [Verify the payload](user/validation/README.md) |

## Scientific validation

[Read the benchmark](user/validation/README.md#scientific-fec-benchmark) for the trial matrix, plots, confidence limits and reproduction commands.
[Compare physical echoes with frequency-selective noise](development/features/fec-benchmark/design.md#frequency-selective-impairments) before applying results to a measured plant.

## Worked examples and application integration

[Ten experiments in learning order](user/workbench-examples.md#experiments-in-learning-order) lead from an ideal burst to independent applications and benchmark reproduction.
[Choose a Rust or Python operation](user/api/README.md#choose-an-operation) or [run a standalone client](user/api/third-party-upstream.md).

- [Example folder guide](../examples/README.md) · [CLI purposes and use cases](../examples/cli/README.md)

- [Python wheel releases and native validation](user/python/releases.md)
- [Generated Rust/Python API reference](reference/api-reference.md)
- [Basic Rust API and Basic Python API](user/api/README.md)
- [Matching Rust/Python examples](../examples/api/README.md), including the
  [custom designed RxMER collection](../examples/measurements/downstream/rxmer/designer/README.md)

## Simulation and reference

- [Simulation flow and duration-based channel](user/channel-runner/README.md)
- [Component design guides](user/simulation/README.md)
- [Transmission settings](user/transmission.md)
- [FEC codec and equations](user/fec-codec.md)
- [Codeword shortening](user/fec-shortening/README.md)
- [Receiver modes: supplied CM estimate, pilot estimation and MCE](user/receiver-estimation/modes.md)
- [QAM processing and decisions](user/qam-processing/README.md)
- [Modulation support](reference/ofdm-support.md)
- [PNM inputs](user/measurement-inputs/README.md)
- [RxMER Designer](user/measurement-inputs/rxmer-designer.md)
- [Impairment models](user/impairments/README.md)
- [JSON contracts](reference/documents.md)

## Development

- [Common commands](development/commands.md) for VM launch, UI builds, disk cleanup and Git inspection
- [Contribution guidance](../AGENTS.md) · [Feature records and engineering history](development/features/README.md)
- [Native packaging and distribution](development/native-delivery.md) · [Third-party dependencies](../third-party/README.md) · [Scientific regression](development/features/fec-benchmark/design.md#fast-scientific-regression)

- [Canonical requirements baseline](requirements.md)
- [Unified backend integration design](architecture.md#unified-backend-integration)
- [Source documentation review and preservation](development/features/unified-backend/source-review.md)

- [Engineering skill catalog](../skills/README.md)
- [Planning, semantic reuse and traceable acceptance](../skills/development-workflow/SKILL.md)
- [Review changes from other sessions](../skills/external-change-review/SKILL.md)

- [Development workspace](development/README.md)
- [Current status and validation limits](development/status.md)
- [Architecture](architecture.md)
- [Implementation checklist](development/checklist.md)
- [Development setup](development/setup.md)
- [Reusable guarded disk cleanup](user/disk-cleanup.md)
- [Build and test](development/build.md)
- [Qt setup and VM validation](development/qt.md)
- [Logging](development/logging.md)
- [Desktop debug controls](development/debugging.md)
- [Git and releases](development/git.md)
