# Getting started with MERLIN

[Documentation index](../README.md) · [Toolkit overview](../../README.md)

## Desktop and CLI

**Desktop:** follow the [Ubuntu DEB](install/ubuntu-desktop.md) or
[Windows MSI](install/windows.md) guide. Check the exact version's
[release assets](https://github.com/mgarcia01752/merlin/releases) and checksums
before installing. A Git tag alone does not establish published packages or
successful native validation. macOS delivery remains deferred.

**First run.** Open **File → Open → upstream → ideal-25khz → workbench.merlin.json**.
Press **Start**, then open **PRBS-RX**. Check that the run finished, that all
meaningful bits were compared and that the error count is zero. The grey
RxMER input is expected on this [ideal channel](../../examples/workbench/upstream/ideal-25khz/README.md).
Next, load [synthetic RxMER](../../examples/workbench/upstream/synthetic-rxmer-25khz/README.md)
and compare the decoder counters. [Continue with worked examples](workbench-examples.md#experiments-in-learning-order).

**Installed CLI.** Use the [Ubuntu installation and verification guide](install/linux.md)
and [directional requests](../../examples/cli/README.md). Desktop packages
include workbench and measurement examples. For API clients, CLI examples
outside the desktop package and benchmark data, use the corresponding release
source tree. Keep the directory layout so relative fixture paths resolve.

**Design a downstream channel.** On the Downstream tab, open **Configure WorkBench → Create New → CMTS Wizard**. Configure one shared channel, add modulation profiles and export them together as one PNM. [Wizard walkthrough with screenshots](workbench-configuration.md#build-a-downstream-profile-without-a-capture)

**CLI from source:** configure the pinned toolchain using the
[development setup guide](../development/setup.md), then run these commands
from the repository root:

```bash
scripts/cargo-local.sh build -p ofdm-fec-cli --release --locked
mkdir -p local

# Run the downstream waveform/AWGN example.
target/release/ofdm-fec channel \
  --input examples/cli/channel-awgn.json \
  --output local/downstream-report.json

# Validate the upstream plan without running the engine, then execute it.
target/release/ofdm-fec upstream preview \
  --input examples/cli/upstream/us-50khz.json \
  --output local/upstream-preview.json
target/release/ofdm-fec upstream run \
  --input examples/cli/upstream/us-50khz.json \
  --output local/upstream-report.json
```

Choose new output paths on subsequent runs; existing files are never replaced.
Inspect recovery and FEC outcomes as well as run status. See the
[downstream CLI](channel-runner/cli.md),
[upstream CLI](upstream/cli.md) and
[CLI example inventory](../../examples/cli/README.md) for measured runs, probes and limits.

## Rust and Python APIs

The thin `merlin` facade exposes both independent engines and shared contracts:

```rust
use merlin::downstream::Simulation as DownstreamSimulation;
use merlin::upstream::Simulation as UpstreamSimulation;
use merlin::common;
```

The native `merlin-ofdm` Python distribution mirrors those namespaces:

```python
from merlin.downstream import Simulation as DownstreamSimulation
from merlin.upstream import Simulation as UpstreamSimulation
import merlin.common
```

Existing `docsis_ofdm_fec::api::{Simulation, Merlin}` Rust imports and Python
`merlin.Simulation` retain downstream behavior. Loading and configuration remain
idle until an explicit run. Python calls the Rust engine directly.

Start with the [Rust API guide](../reference/public-api.md),
[Python installation guide](python/integration.md),
[upstream Python guide](python/upstream.md) and
[paired Rust/Python examples](../../examples/api/README.md).
