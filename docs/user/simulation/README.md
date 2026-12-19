# Simulation design guide

## Downstream OFDM signal path

**Source → CMTS transmitter → Channel → CM receiver → FEC recovery → Payload verification**

Open the [single-capture project](../../../examples/workbench/downstream/single/README.md)
and press **Start**. Follow one profile through the [transmitter](../transmitter-workbench.md)
and [receiver](../receiver-workbench.md). The original payload reaches the
independent verifier separately from the decoder.

| Stage | What to follow |
| --- | --- |
| Source and coding | Choose [PRBS15 or a file](../source-input.md). Trace [BCH then LDPC](../fec-codec.md), optional [shortening](../fec-shortening/README.md) and [bit ordering](../qam256-coding-loop.md#bit-processing-equations). |
| CMTS allocation | The [packer](../symbol-packing.md) assigns data, NCP and filler. Follow [randomization and QAM mapping](../payload-transport/assembly.md), [time then frequency interleaving](../cell-interleaving.md), physical [pilots](../pilot-signals.md) and [PLC](../plc-channel.md). |
| Waveform and channel | Inspect [IFFT, prefix, window and overlap](../waveform/transmitter.md) in the [spectrum analyzer](../spectrum-analyzer.md). In [per-carrier RxMER mode](../impairments/rxmer.md) the residual enters before IFFT. [Continuous echo filtering](../impairments/waveform-filter.md) acts on samples. |
| CM reception | Follow [acquisition](../waveform/rx-acquisition.md), framing, FFT and [equalization](../waveform/rx-equalization.md). Compare a supplied response with [pilot estimation and MCE](../receiver-estimation/modes.md). MCE estimates decoder noise as well. |
| Recovery | Received PLC configures the [payload path](../payload-transport/README.md). Reverse frequency then time interleaving. Recover NCP pointers, soft data metrics, inverse randomization and bit order before [LDPC then BCH](../payload-transport/decoder.md). |
| Verification | Read [Profile Performance](../receiver-profile-performance.md) alongside [compared bits and error counts](../validation/README.md). A missing comparison after acquisition failure gives no BER. |

## Component guides

The component folders under `crates/ofdm/src/simulation/` organize distinct parts of
an experiment. They are modules with different responsibilities, rather than
copies of the simulator. Root files coordinate the existing CLI experiment.

Start with the component you want to understand:

| Source location | Design guide | Purpose |
| --- | --- | --- |
| `source/` | [Payload source](source.md), [PRBS15](prbs.md), [file source](file-source/README.md) | Separate seeded/PRBS input, continuous state and independent comparison truth |
| `coding_loop/` | [Coding loop](coding-loop.md) | Check noiseless 256-QAM encoding and recovery, one codeword at a time |
| `pilots/` | [Pilot signals](pilots.md) | Compose continuous/scattered reference signals for a physical symbol |
| `plc/` | [PLC transmission and reception](plc.md) | Recover actual PLC messages and build receiver-owned configuration |
| `waveform/` | [Waveform TX/channel/RX](../waveform/README.md) | Separate sample-domain stages, known-reference receive and bounded actual PLC verification |
| `channel/` | [Duration-based channel](../channel-runner/README.md) | Duration plan, source-window metrics, bounded cancellable jobs and CLI results |
| `payload/` | [Actual payload/NCP transport](../payload-transport/README.md) | Continuous TX/RX, received configuration, bounded recovery and waveform proof |
| `test_points/` | [Stage observations](test-points.md) | Inspect/export bounded selected intermediates without changing simulation state |
| `config.rs`, `runner.rs`, `results.rs` | [Experiment runner](runner.md) | Validate limits, run the existing 16-QAM trials and collect outcomes |

These are design guides. Method signatures and binding details belong in the
separate [public API reference](../../reference/public-api.md).

```mermaid
flowchart TB
    INPUT["Experiment settings"] --> RUN["Root runner: existing16-QAM trials"]
    SOURCE["source: reproducible input"] --> RUN
    SOURCE --> LOOP["coding_loop: independent256-QAM verification"]
    RUN --> RESULTS["Truth comparisons and results"]
    LOOP --> RESULTS
    PILOTS["pilots: continuous/scattered signals"] --> GRID["Physical frequency grid"]
    PLC["plc: configuration packets and PLC signals"] --> GRID
    CELLS["payload: actual encoded data/NCP transport"] --> GRID
    GRID --> WAVE["Waveform TX → unity channel → matched RX"]
    WAVE --> CHANNEL["channel: duration-based stepping and PRBS recovery"]
    PILOTS -.-> POINTS["test_points: available producers only"]
    PLC -.-> POINTS
    GRID -.-> POINTS
```

The solid arrows describe implemented paths. The root runner does not yet use
the pilot/PLC physical grid; these paths currently meet in dedicated examples
and tests. Its progress notifications are separate from common stage observations;
common producers cover pilots, PLC, physical bins, waveform TX/RX and actual
payload/NCP boundaries.
The bounded waveform reference experiment and separate configurable-duration
payload stepper, job cancellation and [channel CLI](../channel-runner/cli.md) are implemented. The separate payload verifier additionally
recovers actual encoded data/NCP using PLC-derived settings. The root experiment's source
and the independent coding loop are not one continuous OFDM transmission.

For the complete planned system, use the [architecture](../../architecture.md)
and [checklist](../../development/checklist.md). Stage guides below explain what
exists now without treating a successful component test as a complete receiver.

- [FEC codeword counters](fec-counters.md): reusable decoder outcomes, scopes and snapshots.
