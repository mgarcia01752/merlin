# Upstream measurement admission

Select **Upstream** and drop a **UCD**, **CMTS RxMER** or **CM Pre-Equalization / Update** file onto the canvas. The capture viewer can inspect an admitted original before any run. A raw full-bank snapshot supplies neither a physical-channel estimate nor an activation time. LastUpdate and ranging SET/ADJUST depend on explicit lineage. [Workbench import and recovery](../workbench.md#drop-measurement-files).

The [upstream OFDMA measurement index](../../../examples/measurements/upstream/README.md) links the UCD, CMTS RxMER, CM Pre-Eq and association examples. For CM RxMER or a downstream channel estimate, use the [downstream OFDM measurement index](../../../examples/measurements/downstream/README.md).

[Upstream guide](README.md) · [Synthetic fixtures](../../../examples/measurements/upstream/README.md)

The native `pnm-input::upstream` adapter owns raw upstream observations. It retains
original bytes and SHA-256 fingerprints, exact source identities, grids, timestamps
and missing readings. Decoding does not start a simulation or choose associations.

```mermaid
flowchart LR
    Bytes[Original bytes] --> Decode[Bounded format admission]
    Decode --> Observation[Immutable observation and provenance]
    Observation --> Context[Explicit association and model context]
    Context --> PHY[Typed upstream configuration]
```

Each typed capture also supports `from_source_json` and `to_source_json` for a
lossless source envelope. This transport includes the original binary bytes, their
exact byte count and SHA-256. It is separate from the existing inspection-only
`to_json`, which cannot be imported as an original capture. The source format is
`merlin.upstream.capture-source`, schema 1, with an exact `capture_kind` of `ucd`,
`rxmer` or `pre_eq`. The typed importer checks the envelope before invoking the
same binary decoder. Text is bounded to 1 MiB; the binary family limits remain
unchanged. Duplicate/unknown fields, wrong identities and inconsistent counts or
hashes fail explicitly. Loading still supplies no association or executable plan.

The returned snapshot owns decoded original **binary** bytes. Applications keep
an imported JSON file's delivery bytes and delivery hash separately when source
formatting is evidence. Neither representation replaces the other.

UCD inspection accepts management envelopes starting at DA and excluding CRC.
Multipart reassembly requires a complete ordered set with consistent identity;
its canonical assembled view is derived data. Callers retain each physical
fragment. Semantic projection additionally requires explicit PHY bandwidth.

CCAP RxMER admission supports the documented major2 profile, quarter-dB readings
and `0xff` missing positions. Opaque flags, vendor revisions and identifier padding
remain inspectable. Inspection alone does not establish a CM/channel/time cohort
or a residual-noise model.

Pre-Eq admission distinguishes applied s2.13 banks from last-update s1.14 values.
For minor zero it delegates to the exact pinned PNM decoder; the approved opaque
minor profile uses that decoder's fixed-point kernel after bounded envelope
checks. No header bytes are rewritten. Update files still require external
operation, application status, corresponding probe and base-bank context.

### Configure and run a measured plan

Rust accepts bounded plan JSON through `MeasuredExperiment::from_json`. Call
`admit` and pass the prepared input to `Simulation::configure_measured`.
Admission leaves the session idle. A rejected replacement preserves the accepted
session.

With MERLIN's native Python wheel installed, run this example from the project
root. The explicit `run()` executes the admitted 50 kHz plan.

```python
from pathlib import Path
from merlin import upstream

plan = Path("examples/measurements/upstream/measured/capture-driven.json")
simulation = upstream.Simulation()
simulation.configure_measured_json(plan.read_bytes())
report = simulation.run()
print(report.reference_recovered, report.bit_errors)
```

The CLI's `upstream measured` command admits **and runs** the same plan, then
writes its report to a new file. Build the executable once with
`scripts/cargo-local.sh build -p ofdm-fec-cli --locked`.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
target/debug/ofdm-fec upstream measured \
  --input examples/measurements/upstream/measured/capture-driven.json \
  --output upstream-measured-report.json
```

For 25 kHz, select `capture-driven-25khz.json` in the same directory and choose
a fresh CLI output path. The report includes compared source bits, bit errors,
recovery status and the admitted measurement provenance.

### Association and impairment model

Plans require explicit CM/CMTS identity, CCAP-interface mapping when RxMER is used,
source-time bounds, exact UCD/grid compatibility and source interpretation evidence.
RxMER selection, equal-weight power average, hold or interpolation is explicit;
source epochs are retained separately from replay offsets. No frequency resampling
or missing-bin invention occurs. Updates require application status and their
corresponding probe/base; an older base can remain valid when that exact probe
observed it. Entire schedules are checked before a run begins.

Measured RxMER supplies the admitted impairment. This mode requires unity
physical channel H and unity effective transmit correction C throughout the run.
Additional timing offsets and sample-noise injection must be disabled. Pre-Eq-only input
requires no CCAP or RxMER metadata. Original files, raw plan JSON and hashes survive
completed/cancelled reports; normalized effective banks remain derived values.

### Inspect CM Pre-Eq before Start

Open **CM Pre-Eq**, select the activation symbol, then choose **Group delay (ns)** under **Metric**. The default magnitude view uses the same chart navigation as downstream Channel Estimate. **Applied correction** shows the full bank used at the transmitter. For an ADJUST event, **Source input** shows the complex factor supplied for that update. Both views retain the physical gaps. The delay describes the selected correction at the modem.

The [workbench examples](../workbench-examples.md) include packed snapshots and multipart ranging updates. In native Python, inspect the same selected curve with `session.pre_eq_response(symbol=2, plane="applied", metric="group_delay")` after loading the multipart example.

![Group delay in nanoseconds for the selected upstream CM correction bank](../../images/workbench/upstream-pre-eq-group-delay-dark.png)

### Inspect configured RxMER before Start

On an admitted upstream session, Rust `Simulation::configured_rxmer(None, 0)` and native Python `simulation.configured_rxmer(symbol=0)` return the effective RxMER at base-grant symbol zero. To inspect an individual associated source, pass its zero-based `source_index`. The source ID is retained separately. The full physical FFT-indexed array uses dB and preserves unavailable readings. Frequencies are in Hz when the source configuration supplies the RF origin. An admitted ideal configuration without RxMER returns `None`. The operation is read-only and can be repeated without advancing playback or starting a run.

[Qt input viewer](../upstream-workbench.md#view-the-projects-rxmer) · [Public API and validation](../../development/features/upstream-synthetic-rxmer/viewer.md).
