# Bounded upstream simulation session

The Basic Rust API is available through `docsis_ofdma::api::Simulation`.
Construction takes explicit `ExperimentOptions` and remains idle. A session accepts
a typed `ExperimentConfig` or strict schema-1 configuration bytes. Inventory,
validation and preview do not start source generation or consume random state.

```mermaid
stateDiagram-v2
  [*] --> Idle
  Idle --> Configured: configure / configure_json
  Configured --> Configured: validate / preview
  Configured --> Running: run / run_with_control
  Running --> Paused: acknowledged pause
  Paused --> Running: resume
  Running --> Completed: finite work finished
  Running --> Partial: cancel / timeout / failure
  Paused --> Partial: cancel wakes worker
  Completed --> Configured: reusable accepted settings
  Partial --> Configured: retained settings and owned report
```

Use the public Rust `Simulation::preview()` to inspect physical capacity before
Start. Three optional rates reuse that admission. `estimated_payload_bps()`
counts meaningful source bits over emitted time. `estimated_coded_bps()`
includes the scheduled coded positions and grant padding over the same time.
`estimated_schedule_bps()` includes inter-grant gaps up to the last emitted
sample. Each returns no rate for an empty interval. The
[Python session](../python/upstream.md) exposes the same read-only values.

`simulation.options()` borrows the actual accepted `ExperimentOptions` in the
Basic Rust API. It includes explicit `set_options` overrides, which need not
match the unchanged source document. This passive getter allocates nothing and
does not advance the source. Clone it to retain an independent snapshot.

The Basic Python API exposes `simulation.options() -> ExperimentOptions` through
`merlin.upstream`. It returns an owned immutable options wrapper that can be
passed to `Simulation(options)` or `set_options(options)` after the original
session changes or is disposed. The existing native guard raises a structured
`Busy` error during execution. Typed `configure(config)` preserves constructor
options; `configure_json(bytes)` accepts the source document's options.

Rejected settings preserve the accepted configuration and options. Rust's exclusive
mutable session borrow serializes configuration/run calls. A separate cloneable
control remains reachable from another thread for cancellation, pause/resume and
small owned progress snapshots. Controls carry run/generation identities; sharing
a busy control across workers rejects. Paused time is excluded from the active
runtime budget after the worker acknowledges its safe boundary.

Each run returns an owned complete or partial report. Generated, emitted, compared
and unverified source coverage remain distinct. Reports keep actual failed decoder
decisions, convergence/parity/known-zero/fill results, iterations, bit errors,
pending tails and not-started grants. Zero compared bits have no BER value.
Successfully finishing a run does not assert successful source recovery.

QAM and spectrum queries inspect retained real stage observations with bounded
coverage. They never rerun science or reconstruct absent history. Configuration
loads retain exact original bytes and hashes separately from resolved JSON.

[Configuration inputs](../../../examples/cli/upstream/README.md) cover both
numerologies, mixed/zero loading and inspection-only controls. See
[local acceptance](../../development/features/ofdma/design.md#session-and-core-acceptance).
The `merlin::upstream` facade and Basic Python API namespaces follow the selected
[namespace design](../../development/features/high-level-api/namespace-design.md)
and its acceptance records. The native [unified workbench](../upstream-workbench.md)
uses the same direction-specific Rust APIs.

## Basic OFDMA projects

Supply a Basic recipe when you want to configure a channel in carrier-center
frequencies, advertise IUC profiles and select one CM grant. The example reads
the accepted 50 kHz recipe from the repository. Run it with the installed native
`merlin` package from the checkout root.

```python
from pathlib import Path
import json

from merlin import upstream
from merlin.common import Project

source = Path("examples/cli/upstream/basic-mixed-50khz.json").read_bytes()
basic = upstream.BasicOfdmaConfiguration.from_json(source)
simulation = upstream.Simulation()
simulation.configure_basic(basic)
inspection = json.loads(basic.inspect_profile(13).to_json())
print(inspection["selected_iuc"], inspection["iuc"], inspection["groups"])

saved = Project.from_upstream_basic(simulation).to_json().encode("utf-8")
restored = Project.from_bytes(saved).upstream_simulation()
assert restored.basic_source().original_bytes() == source
report = restored.run()
print(report.reference_recovered, report.compared_source_bits, report.bit_errors)
```

A profile inspection is read-only. Applying the Basic configuration sets its
canonical document, options and receiver observations as one idle session.
`basic.document()` returns the generated canonical base. After an Advanced
edit, `simulation.document()` returns the effective canonical document.
`simulation.configure_basic_edit(document, options, observations)` validates the
three proposed settings together and keeps the original Basic source. A rejected
edit preserves all previously accepted settings. To replace the configuration
entirely, use `configure_document` or `configure_basic`.

`BasicOfdmaError` derives from `upstream.ApiError`. Read its `category`, `field`
and RFC 6901 `pointer` to locate a rejected value. Its optional `interval`,
`iuc` and `cause` give additional context when applicable. The same diagnostics
are available from the [CLI](cli.md#build-and-inspect-a-basic-ofdma-configuration).
