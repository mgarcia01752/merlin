# Upstream native Python API

[Python guide](README.md) · [Upstream models](../upstream/README.md) ·
[Operation matrix](../../development/features/high-level-api/compatibility-matrix.md)

The unified source build provides real `merlin.downstream`, `merlin.upstream` and
`merlin.common` modules in one `merlin-ofdm` distribution. Every model, decoder,
channel, receiver and run executes in the same Rust owners used by the Basic Rust
API. Python converts inputs and returns owned results. The existing
`merlin.Simulation` and `merlin.Merlin` retain downstream behavior and identity.

```python
from merlin.downstream import Simulation as DownstreamSimulation
from merlin.upstream import Simulation as UpstreamSimulation
from merlin.common import ErrorCode, RunControl
```

Use an upstream Simulation with explicit typed configuration or the independently
versioned upstream configuration JSON. Loading validates and remains idle;
`preview()` discovers the actual Rust inventory and bounded plan. Only `run()` or
`run_with_control()` starts processing. Complete and partial reports retain actual
source comparison, FEC decisions, settings and provenance. Report status and zero
observed bit errors alone do not establish complete recovery.

The [paired Python example](../../../examples/api/python/run_upstream.py) uses the
same fixture as [the unified Rust example](../../../crates/merlin/examples/upstream_session.rs).
Run Python with the wheel installed in an isolated environment; Rust uses
`scripts/cargo-local.sh run -p merlin --example upstream_session --locked`.
A matching version/tag alone does not establish a published unified wheel.

For frequency-based channel and IUC profiles, pass the recipe bytes to
`upstream.BasicOfdmaConfiguration.from_json` and apply the result with
`Simulation.configure_basic`. Schema-4 projects retain the exact recipe and
subsequent Advanced edits. Use `simulation.inspect_profile(iuc)` for current
loading and physical spans after an edit. `basic.with_selected_iuc(iuc)` admits
a separate recipe that you can pass to `configure_basic` when ready.
For a detached preview, call `candidate = simulation.prepare_basic(recipe)`.
Read `candidate.preview()` and `candidate.inspect_profile(iuc)` before applying
the same recipe with `simulation.configure_basic(recipe)`. Preparation leaves
the active configuration, source bytes and selected IUC intact. The equivalent
Rust calls are `simulation.prepare_basic(recipe.clone())?` and
`simulation.configure_basic(recipe)?`.
[Basic configuration and project example](../upstream/session.md#basic-ofdma-projects)

## Captured input

`UcdCapture`, `RxmerCapture` and `PreEqCapture` inspect bounded original bytes.
Their exported metadata and exact original bytes/hashes remain observations.
For each capture type, `to_source_json()` exports a lossless source envelope and
`from_source_json(bytes)` imports it through the same Rust binary decoder. Keep
`to_json()` for inspection; it intentionally omits original byte payloads and is
not a source importer. Python performs no decoding or hash validation itself.

```python
from pathlib import Path
from merlin.upstream import UcdCapture

original = bytes.fromhex(Path("examples/measurements/upstream/ucd/minimal.hex").read_text())
capture = UcdCapture.from_mac_management(original)
source_json = capture.to_source_json()
restored = UcdCapture.from_source_json(source_json.encode("utf-8"))
assert restored.original_bytes() == original
assert restored.original_sha256() == capture.original_sha256()
```

The example uses an authored synthetic fixture from a source checkout. A loaded
source JSON file's formatting remains caller-owned; `original_bytes()` returns
its decoded binary capture. See the transport limits and evidence distinction in
[measurement admission](../upstream/measurements.md).

`configure_measured_json(bytes)` admits a complete explicit association plan through
Rust's PNM adapter, then atomically accepts the prepared core input. It does not
infer CM/CCAP identity, resample grids or reinterpret corrective C as physical H.
See [measurement admission](../upstream/measurements.md) for supported composition,
source-time and corresponding-probe constraints.

For offline synthetic inputs, use
`SyntheticRxmerCapture.from_json(request_json)` and retain both
`original_bytes()` and `to_json()`. The native generator records synthetic
origin and never starts a simulation or contacts a device. The
[generator guide](../upstream/synthetic-rxmer.md) documents the request, limits,
paired Rust/Python examples and future parser follow-up.

## Control and errors

The common RunControl is the existing downstream stop token. An upstream
RunControl retains its directional pause/progress state and optionally accepts
`cancellation=shared_common_control`. Either handle can request cancellation;
source/FEC outcomes already completed remain in the owned report. A paused worker
also observes the shared stop request. Native long-running work releases the
interpreter lock; competing session mutation raises Busy.

ApiError.code is the shared ErrorCode enum. Upstream errors also retain optional
field/byte-offset and legacy diagnostic code metadata. Handle categories directly;
do not parse messages. A failed decoder remains a scientific report outcome.
Rust borrowed views and generic Serde helpers deliberately have language-specific
mappings recorded in the matrix. Python contains no simulation calculations or
required subprocess sidecar. Native platform acceptance is recorded separately
from source support and packaging configuration.

The [configured resource-grid API](../upstream/resource-grid.md) supplies original
allocation/pilot coordinates through an owned native snapshot without starting a
waveform run. It preserves physical holes and original grant timing; Python
performs no pilot placement or scientific reconstruction.

Reports can also expose [actual received-pilot estimates](../upstream/receiver-estimates.md)
when enabled before execution with `ReceiverObservationPolicy`. The session
setter/getter preserves scientific configuration and default reports remain
unchanged. `report.receiver_observations()` inventories completed retained frames;
`report.receiver_estimate()` returns owned optional coefficients with original
physical coordinates, identities and explicit effective C×H reference plane.

Actual reports also expose [recovery and decoder views](../upstream/recovery.md):
`verification()`, `fec_summary()` and bounded `fec_words(...)` return owned
dictionaries from typed Rust projections. They preserve partial coverage and
independent source/decoder outcomes without exporting a whole report.

Use `report.has_iuc_performance()` before calling `report.iuc_performance(first_carrier=0, carrier_count=0)`. This immutable window carries native per-carrier MER and loading along with whole-run decoder and independent verification totals. See the [measurement and window contract](../upstream/recovery.md#read-iuc-performance).

The [QAM reference/pairing API](../upstream/qam-views.md) supplies compatible
backend-normalized observations, canonical labels and exact original stage
associations through `qam_constellation(...)` and `qam_pairing(...)`.

Soft diagnostics use [actual Rust receiver observations](../upstream/soft-observations.md).
Compose `SoftObservationPolicy` onto `ReceiverObservationPolicy` before running;
`soft_observations()`, bounded `soft_cells(...)` and `soft_word(...)` return
owned original cell/word metrics and actual decoder outcomes. Python performs
no demapping, mask inversion or posterior-metric reconstruction.

The [configured response diagnostic](../upstream/response.md) is available on an
idle Simulation and frozen BatchReport. It distinguishes admitted C, deterministic
H and their composite, with optional complete periodic impulse data. It does not
replace actual received-pilot estimates or calculate science in Python.

[Run the full-width upstream experiment from a standalone Rust or installed Python application](../api/third-party-upstream.md) covers both programmatic configuration and loading a saved workbench.

### Regional Basic channel placement

`BasicOfdmaConfiguration.default_channel("mid_split", 50)` returns the first included and exclusive upper carrier centers in whole Hz, `(5050000, 84650000)`. Rust exposes the same operation as `OperatingRegion::MidSplit.default_channel(Numerology::Khz50)`. A region selected by the engineer is retained in the original Basic JSON at `channel.operating_region`. Legacy sources omit it.

Read `simulation.preview().estimated_payload_bps` after admission to obtain the
planned meaningful bits per second over the emitted sample interval. An empty
interval yields `None`. The matching Rust query is
`ExperimentPreview::estimated_payload_bps()`. Independent receiver measurements
are available in the run report.

Use `estimated_schedule_bps` on the same preview to include inter-grant
receiver drain in elapsed on-air time up to the final emitted sample. With
contiguous grants both rates agree. Final receiver processing and wall-clock
CPU time are outside either rate.

### Plan an FM exclusion

Pass just the Basic channel object to the native planner. The result contains
the first excluded carrier center and exclusive end in Hz, or `None` when the
[guarded FM band](../upstream/configuration.md#exclude-the-fm-broadcast-band)
misses the channel. The planner leaves the input unchanged.

```python
import json
from merlin.types import ChannelBandwidthHz
from merlin.upstream import BasicOfdmaConfiguration

channel: dict[str, object] = {
    "lower_frequency_hz": 5_050_000,
    "upper_frequency_hz": 99_850_000,
    "subcarrier_spacing_khz": 50,
}
band = BasicOfdmaConfiguration.plan_fm_exclusion(
    json.dumps(channel).encode(), guard_hz=ChannelBandwidthHz(100_000)
)
assert band == (87_850_000, 99_850_000)
if band is not None:
    channel["excluded_bands"] = [
        {"lower_frequency_hz": band[0], "upper_frequency_hz": band[1]}
    ]
```

Rust exposes `BasicOfdmaConfiguration::plan_fm_exclusion` with the same inputs.
Its optional `FmExclusionPlan` also reports physical edges, excluded carriers
and remaining minislots. Both interfaces report conflicts via `BasicOfdmaError`.
Use the original channel for each preview and submit the complete recipe with
`from_json` to check timing, IUC profiles and grants.
