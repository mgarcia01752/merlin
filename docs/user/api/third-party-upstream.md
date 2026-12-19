# Run an upstream simulation from another application

Use `merlin::upstream` in Rust or `merlin.upstream` in Python. Both return an owned scientific report. The desktop can be closed throughout. To repeat an engineer’s accepted experiment, open the saved project. To construct a new experiment, use the public Basic builder, measured-input admission and execution options.

## Capture compatibility

MERLIN includes the RAVEN Rust codec. Both clients can read CMTS RxMER
(PNN105 major 2) and current or last-update CM Pre-Eq (PNN6 and PNN7).
RxMER preserves unavailable carrier positions and all CCAP identity bytes.
Text before the terminating NUL must be valid UTF-8 without controls.
A capture can be inspected even when its carrier range falls outside the
simulation FFT. Measured configuration checks the full extent at 25 or 50 kHz.
The RxMER Designer exports PNM. Pre-Eq source envelopes preserve existing
measurements. They do not synthesize new coefficient files.

## Run the supplied clients

Both clients accept the same arguments. Run the following from a MERLIN source distribution with the supported Rust toolchain and a Python virtual environment containing the corresponding native wheel. The shell variables below point to inputs in that distribution. The clients themselves accept ordinary caller-provided paths and run from any directory.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
recipe=examples/api/upstream-full-width/50khz/basic.json &&
measurement=examples/measurements/upstream/rxmer/full-width-iuc-performance/50khz &&
project=examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json &&
manifest=examples/api/third-party-upstream-rust/Cargo.toml
```

```bash
scripts/cargo-local.sh run --manifest-path "$manifest" --release --locked -- programmatic "$recipe" "$measurement" 13
scripts/cargo-local.sh run --manifest-path "$manifest" --release --locked -- saved "$project"
python -I examples/api/python/run_third_party_upstream.py programmatic "$recipe" "$measurement" 13
python -I examples/api/python/run_third_party_upstream.py saved "$project"
```

Each command prints a JSON report to standard output. The example above selects IUC 13 programmatically. The saved master opens with IUC 9. To compare identical experiments, pass 9 on the programmatic command or open the matching individual IUC 13 project. Use the corresponding 25 kHz directories for the other numerology. [Rust client](../../../examples/api/third-party-upstream-rust/src/main.rs) · [Python client](../../../examples/api/python/run_third_party_upstream.py) · [Workbench inputs](../../../examples/workbench/upstream/full-width-iuc-performance/README.md)

**Rust installation.** The facade is a source dependency at `crates/merlin`. An external Cargo package can set its `path` to that directory in its chosen MERLIN source distribution. Use `default-features = false, features = ["native-input"]` for measured inputs and saved projects. This feature also enables the two directional dependencies used by the project loader. The example and facade require Rust 1.100.1. The example has its own manifest and lockfile. [Standalone manifest](../../../examples/api/third-party-upstream-rust/Cargo.toml)

**Python installation.** Install the matching platform/CPython wheel for `merlin-ofdm` into your application's virtual environment with `python -m pip install /path/to/wheel.whl`. Import `merlin.common` and `merlin.upstream`. This milestone exercised an Ubuntu x86-64 CPython 3.10 wheel in a fresh environment. See the installation guide for source builds, supported targets and wheel compatibility. [Python installation](../python/integration.md)

## Construct the configuration

Both clients build the full-width experiment from a Basic recipe, its companion example settings and a synthetic measurement request. The companion file contains the example’s arguments for existing Rust operations. Feed the Basic recipe to `BasicOfdmaConfiguration::from_json` / `BasicOfdmaConfiguration.from_json`, select the transmitting IUC with `with_selected_iuc`, and get the expanded configuration using `document()`. The Basic builder admits carrier geometry, profile groups and the CM assignment. The examples set the preset description and per-grant timeout on this configuration before binding the measurement. [Rust construction](../../../examples/api/third-party-upstream-rust/src/programmatic.rs) · [50 kHz recipe](../../../examples/api/upstream-full-width/50khz/basic.json) · [50 kHz settings](../../../examples/api/upstream-full-width/50khz/experiment.json)

| Setting | Authoritative input and units |
|---|---|
| RF and UCD | Basic `channel.lower_frequency_hz` is inclusive, `upper_frequency_hz` exclusive, both carrier-center bounds. `subcarrier_zero_hz`, `subcarrier_spacing_khz` and `symbols_per_frame` establish the grid. Expanded `presets[].channel` includes prefix/rolloff samples, exclusions, UCD IDs and burst descriptors. 25 kHz resolves to 4096 FFT bins and 50 kHz to 2048. |
| Advertised and selected IUC | Basic `iuc_profiles[]` supplies modulation and pilot pattern per profile. The examples advertise IUCs 9–13 with 2048-, 1024-, 512-, 256- and 16-QAM respectively. The selected IUC is carried in `simulation.selected_iuc`, the CM assignment and the actual report. |
| Source and schedule | Expanded `simulation.source_seed` selects the nonzero PRBS15 seed (1 here); `first_frame`, `frames`, `grant_id`, `minislots` and the admitted assignment define the synthetic MAP grant. `options.execution_policy` selects allocation or an exact positive meaningful bit count. Here the 1 MiB target is 8,388,608 bits. The engine repeats admitted synthetic grants. |
| Measurement and provenance | The examples call `SyntheticRxmerCapture.from_json` (Rust `::from_json`) with the retained generator request, check byte identity, and admit one capture ID with the explicit association, capture time bounds and PNM bytes. The association preserves measurement provenance. These synthetic inputs target 32 dB mean, 0.5 dB detrended standard deviation and −4 dB tilt. |
| Pre-Eq and physical channel | `pre_eq_initial`, `pre_eq_events` and their probe/association fields belong to the measured plan. Configuration-only sources use the admitted `simulation.synthetic_pre_eq`. The physical channel is in `simulation.channel`, including taps, delay, phase, frequency offset and noise parameters. These examples use measured RxMER, an identity propagation path and no applied Pre-Eq. The engine rejects incompatible impairment combinations. |
| Receiver and FEC | The expanded `simulation` owns `estimator`, `maximum_pilot_gap`, `equalizer_power_floor`, `reference_variance`, and `ldpc_iterations`. Here the estimator is `frame_flat_ls` and the iteration limit is 50. The backend plans the FEC family and word packing. |
| Execution and retention | `ExperimentOptions` owns `maximum_samples`, `chunk_samples`, `timeout_ms`, `retained_points`, `retained_taps` and exact payload policy. `ReceiverObservationPolicy` owns frame/scalar limits and optional soft-cell/word/LLR limits. This fixture uses 997-sample chunks, a 300,000 ms timeout, one retained receiver frame and 24,576 or 12,288 retained tap points for 25 or 50 kHz. These are example settings. Inspect `options()` and `receiver_observation_policy()` to read the effective values. |

For a new selection in either language, call the Basic recipe’s `with_selected_iuc` before admitting the measured session. Rust also has `with_synthetic_transmit_iuc` helpers on the expanded configuration document and measured experiment; these two convenience methods have no direct Python binding. A Python client executing a saved project uses the transmitting IUC already embedded in that project.

The nominal allocation spans 85–181 MHz. The Basic recipe selects centers from 85.6 MHz to below 180.4 MHz and resolves to 237 complete minislots. The admitted capture supplies 3,792 or 1,896 quarter-dB readings. One experiment uses one selected IUC and a continuous source across its grants. [Channel and source model](../upstream/configuration.md) · [Measurement association](../upstream/measurements.md) · [Finite payloads and session behavior](../upstream/session.md)

## Restore, execute and interpret a report

```rust,ignore
use merlin::common::Project;

let mut session = Project::from_file(project_path)?.upstream_simulation()?;
let plan = session.execution_plan(session.options().execution_policy)?;
let result = session.run()?;
let verification = result.verification()?;
if result.has_iuc_performance() {
    let receiver = result.iuc_performance(0, 0)?;
    println!("IUC {} • {} uncorrectable words", receiver.iuc, receiver.fec.ufec);
}
```

```python
from merlin.common import Project

session = Project.from_file(project_path).upstream_simulation()
plan = session.execution_plan(session.options().execution_policy)
result = session.run()
verification = result.verification()
if result.has_iuc_performance():
    rx = result.iuc_performance()
    print(rx["iuc"], rx["fec"]["ufec"], verification["ber"])
```

Both `Project.from_bytes` and Rust `Project::from_bytes` take complete project bytes. Project admission restores embedded sources, applied edits, PHY settings, options and observation limits. No field override is required to run. Each call to `upstream_simulation()` creates an independent idle session. Save/Open stores configuration; live reports and controls belong to each run. Existing direction-specific schema rules and legacy downstream imports continue to apply. [Saved-project versions and limits](projects.md)

Read whole-run counts from the execution ledger, `verification()` and `iuc_performance`. The FEC fields `total_cw`, `clean_cw`, `ccw` and `ufec` count completed decoder decisions; `iterations_histogram` records iteration counts. BER uses bit errors divided by independently compared meaningful bits. If zero bits were compared, BER is absent. A completed run can contain uncorrectable words and fail source verification. A stopped run may yield only partial counters or no receiver observation.

The receiver projection identifies the IUC, channel, physical bin index and center in Hz. `mer_db` is the receiver’s matched observation, while `configured_rxmer_db` is the impairment input in dB. The per-carrier availability field distinguishes missing pairs, disabled taps and exact zero error. Use window arguments for smaller responses. `observation_duration_ns` measures the received waveform; execution `duration_ns` is the physical plan, and `elapsed_ms` is active wall time. [IUC Performance](../upstream/instruments.md) · [Receiver observations](../upstream/receiver-estimates.md)

Invalid settings fail admission and leave the existing session usable. Rust returns errors; Python raises a native API exception with a code and available field context. Typical categories include `InvalidInput`, `UnsupportedCapability`, `AssociationFailed` (for example, a measured grid with the wrong spacing), `ResourceLimit` and `Busy`. Use `run_with_control` with an independent control for pause/resume/cancel and progress while the calling worker blocks. Python releases the GIL during execution. A cancellation takes effect at a safe processing boundary and preserves actual work. Retain the owned report while needed and drop it or release Python references when finished. Deterministic comparisons require the same accepted sources, seeds, UCD, assignment, receiver settings and budgets. Process-local IDs and wall time vary. [Lifecycle and failure semantics](../upstream/session.md) · [Measured acceptance and tolerances](../../development/features/profile-performance/third-party-api.md)
