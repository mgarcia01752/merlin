# Downstream channel estimation designer

[Architecture](../../../architecture.md#downstream-channel-estimation-designer) · [Requirement](../../../requirements.md#req-ds-ced-01) · [Delivery](../../checklist.md#task-ds-ced-a)

## Owners and contract

| Existing owner | Reuse | Addition |
| --- | --- | --- |
| [ChannelConfiguration](../../../../crates/ofdm/src/api/channel.rs) | Profile, H, epoch and grid admission | Immutable design recipe, preset inventory and construction of executable settings |
| [Continuous filter](../../../../crates/ofdm/src/signal_processing/channel/filter.rs) | Centered FFT, sparse delays, causal FIR fitting, continuous history and tail | Convert physical echo and cavity inputs to taps. Apply one fitted composite to imported H. Report intended and realized responses independently |
| [Propagation composition](../../../../crates/ofdm/src/signal_processing/channel/composition.rs) | Existing pre-filter and post-filter planes, conditioning and decoder noise policy | Resolve baseline identity before filtering. Preserve existing Echoes and CapturedFir semantics |
| [Native binding](../../../../bindings/python/src/channel.rs) | Frozen objects, structured errors and Rust-owned preview | Downstream design admission, preset discovery, preview, serialization and executable channel settings |
| [Channel Filter dialog](../../../../apps/qt/qml/downstream/channel/ChannelFilterDialog.qml) | Existing channel settings and atomic application | DS Channel Estimation entry, individual echoes, cavity and synchronized response plots |
| [Workbench](../../../../crates/pnm-input/src/workbench.rs) | Existing downstream receiver/filter settings, original named bytes and provenance | Versioned recipe with origin and realization policy. Restore through the same validator |
| [MCE](../../../user/receiver-estimation/mce.md) | Received-pilot estimation and independent decoder reliability | Optional explicit selection and post-reception compensation metrics |

The Rust entry point belongs to the downstream channel API. The accepted unit is an immutable typed recipe plus its grid and baseline. Build/preview shall reject a mismatched capture identity, unsupported hole or invalid draft before replacing accepted state. A Python consumer shall use the same admission, preset registry, design preview and executable filter settings. The existing CMTS profile builder owns the name `DesignedChannel`. The new API uses distinct channel-response terminology.

## Scientific model

The direct path of an independent-echo design is one at zero delay. A relative voltage gain is 10 raised to (dBc/20), with phase specified at complex baseband DC (the middle physical FFT bin). Each delayed copy contributes its complex gain times the negative-exponent propagation phasor. The existing clock is 204.8 MHz. Report requested and realized delays for nearest-sample realization, and reject indistinguishable delays, invalid gains, excessive path count or memory. There are at most 32 paths including direct, and 2,048 delay samples. These are application limits.

Use inward-facing voltage reflection coefficients at both ends of a uniform cavity, explicitly defining propagation direction. For a reciprocal impedance step the entering and exiting voltage transmissions are (1 − ΓA) and (1 + ΓB), respectively. Direct transmission includes one-way loss. Repeated voltage gains form a geometric series with ratio ΓA ΓB times round-trip attenuation. Relative delay is twice separation divided by velocity factor and the speed of light. Remove common one-way propagation delay at the direct-path reference plane. Document power normalization and input/output impedances for energy comparisons. A positive return loss alone does not set the reflection phase. Limit recursion by requested order, amplitude threshold and engine bounds. Report truncation independently from sample quantization. Echo superposition supplies physically derived notches and phase distortion. Independent resonator/all-pass families remain deferred pending validated transfer and realization contracts.

Preview uses exact original physical coordinates. Unwrap contiguous valid samples only, and derive group delay from negative phase slope versus angular frequency. Retain unavailable bins and mark undefined phase or delay around nulls. Report the causal impulse, RMS and maximum complex fit errors, shift, discarded energy and applied versus intended responses. With an imported baseline, fit the composite once inside the existing continuous path, preserving original measurement bytes and holes. The finite-band fit requires an explicit extension policy for excluded FFT bins. Never substitute diagonal execution on fit rejection.

## Downstream preset evidence

CableLabs CM-SP-PHYv3.1-I20-230419 §5.2.2.1 Table 3 spans printed pages 36–37. It describes typical downstream RF conditions. A selectable representative delay and zero reference phase are simulator choices. The table provides no downstream multi-echo vector or explicit band between 1.5 and 2.0 µs. Preserve its inequality directions. Table 4 applies upstream. [Pinned section](../../../../skills/docsis-phy-3-1-i20/references/sections/05-overview-and-functional-assumptions.md)

| Single-echo bound in Table 3 | Relative level | Representative integer delay at 204.8 MHz |
| --- | ---: | ---: |
| ≤0.5 µs | −20 dBc | 102 samples |
| ≤1.0 µs | −25 dBc | 204 samples |
| ≤1.5 µs | −30 dBc | 307 samples |
| >2.0 µs | −35 dBc | 410 samples |
| >3.0 µs | −40 dBc | 615 samples |
| >4.5 µs | −45 dBc | 922 samples |
| >5.0 µs | −50 dBc | 1025 samples |

Preserve preset identity and compare the current recipe against the registered paths when presenting “Modified from preset”. The blank and custom choices have simulator provenance.

## Acceptance and deferrals

A. Reconcile contracts, owners and normative evidence. B. Independently verify individual taps, signed cavity transmissions, quantization, grid, gaps, nulls, phase, delay, capture identity and fit. Execute a Rust consumer and generate public docs. C. Verify the installed native Python wheel against Rust, including rejected and restored recipes. D. Verify dark/light native Qt, editable presets, synchronized preview, explicit MCE consent, Apply/Cancel, stale results and Save/Open. E. Verify actual received samples, FEC/BER and unchanged receiver decisions with fixed samples and varied diagnostic truth, including guard overrun. F. Run applicable regressions, audit public docs and deliver verified evidence. The applied/estimated ratio is a diagonal diagnostic only and omits inter-symbol interference.

Binary synthetic PNM export is deferred until a compatible encoder and independent wire vectors are verified. JSON recipe interchange is required. A future **upstream diplexer** backlog item covers transition-band placement, CM Pre-Eq, CMTS RxMER, minislot overlap and actual IUC/LDPC outcomes. Existing Tilt / Cable Loss, RxMER and global receiver defaults retain their current owners.

## Planning evidence

[DS-CED-A](../../checklist.md#task-ds-ced-a) inventories the existing source owners and the supplied pinned PHY. Native, numerical and visual acceptance belong to the subsequent tasks.

Executed: `pdftotext -f 37 -l 37 -layout CM-SP-PHYv3.1-I20-230419.pdf` — exit 0 — verified all seven downstream bounds before the upstream section. Sample choices, phase, and fit policy are engineering decisions.

Executed: `python3 tools/validation/integration_traceability.py` — exit 0 — canonical integration routes passed. This receipt covers planning only.

## Rust response design evidence

[DS-CED-B](../../checklist.md#task-ds-ced-b) implements [immutable downstream API snapshots](../../../../crates/ofdm/src/api/channel/design.rs) over the [physical path model](../../../../crates/ofdm/src/signal_processing/channel/designer/mod.rs). The original decoded capture digest and frequency grid bind the request. The receiver's active-bin inverse floor rejects a realized null. On the available grid the delay readout is the adjacent-bin phase slope at its right endpoint. Capture fit limits govern fitting the quantized discrete target. The preview also reports the total voltage error relative to the original fractional delays after accounting for explicit causal shift.

Executed: `scripts/cargo-local.sh test -p docsis-ofdm-fec --locked --features high-level-api --test channel_design --test channel_filter --test channel_composition` — exit 0 — 11 tests passed. Independent checks cover a 5 µs cavity round trip, signed voltage taps 1.44, −0.0576 and 0.002304, the 7 source categories, sample rounding, an analytical two-path group delay, exact-null rejection, measured gaps, continuous convolution and recovered payloads.

Executed: `scripts/cargo-local.sh run --locked -p merlin --example channel_estimation_design --features downstream` — exit 0 — the downstream facade example produced 103 taps, unit direct voltage and maximum complex error 6.516e−15.

Executed: `scripts/cargo-local.sh doc --locked -p docsis-ofdm-fec --features high-level-api --no-deps` — exit 0 — generated public Rust API documentation.

## Native Python evidence

[DS-CED-C](../../checklist.md#task-ds-ced-c) exposes the [native adapter](../../../../bindings/python/src/channel_design.rs) as `merlin.downstream.ChannelEstimateDesign`. An admitted recipe is immutable. Python receives independent copies of the versioned recipe, preset list and projected results. Previewing a captured design requires the original measurement. Building a filter can retain the existing channel loss and power settings.

Executed: `python -I -m unittest discover -s bindings/python/tests -p test_channel_design.py -v` — exit 0 — all three tests passed against a freshly installed Linux cp312-abi3 wheel. Checks include capture identity, rejected edits, a two-echo recipe, analytical group delay and signed cavity tap voltages.

Executed: `python -I examples/api/python/design_channel_estimate.py` — exit 0 — 103 taps and maximum complex error 6.516356605792057e−15 matched the Rust example.

Executed: `python tools/python/build_api_reference.py --python-only` — exit 0 — built HTML including the new class. Strict mypy checked the public module and example. The package Pylint gate reported zero new diagnostics.

## Qt designer and project evidence

[DS-CED-D](../../checklist.md#task-ds-ced-d) connects the [measurement dialog](../../../../apps/qt/qml/downstream/measurements/ChannelEstimationDesigner.qml) to the [Rust adapter](../../../../apps/qt/src/downstream/inputs/channel_design.rs). The adapter borrows the accepted input snapshot. The editable recipe and plots have independent presentation reservations. A debounced preview runs synchronously on bounded input and cannot publish a late result over a newer request. Selecting MCE is explicit. All frequency projections use one linked carrier viewport. Impulse zoom uses its own sample coordinates.

Executed: `qmltestrunner -input apps/qt/tests/tst_channel_estimation_designer.qml` — exit 0 — checked preset editing, Cancel, Apply without MCE, re-open and invalid-draft rejection. Native Qt rendered the 103-tap short echo from the shipped downstream single workbench in both themes at 1600×900. Inspected the basic magnitude and group-delay panels and their shared causal impulse. Local PNG paths are `docs/development/local/ui-review/ds-channel-designer/final/designer-dark.png` and `designer-light.png` in the same directory.

Executed: `python3 tools/validation/qt_api_boundary.py` — exit 0 — zero direct scientific dependencies. The pre-planning ARC range also passed.

Executed: Native Qt opened the shipped single-channel downstream project, applied a short echo on unity, saved a separate copy, exited and reopened it in a new process. The designer reported 103 taps. The original and saved measurement sections compared equal. The two workbench persistence suites passed, including a captured baseline with independently admitted provenance. The complete QML suite passed 627 cases.

## Receiver compensation and scientific evidence

[DS-CED-E](../../checklist.md#task-ds-ced-e) adds a passive [response query](../../../../crates/ofdm/src/api/full_loop/instruments/response.rs) and [compensation metrics](../../../../crates/ofdm/src/api/full_loop/instruments/compensation.rs) to the existing receiver instrument. The source masks excluded or unsupported bins before calculating the diagonal ratio. The inverse requires squared estimate magnitude of at least 10⁻¹². RMS errors cover valid bins only. Fractional fit errors use the separate designer preview. The instrument exposes the applied FIR fit and preserves the receiver's actual pilot snapshot and symbol index. Time-dependent input playback requires a symbol-specific applied transfer and rejects the residual query for now.

The receiver estimates channel coefficients from received FFT bins and known pilots. Only the supplied-reference receiver accepts externally supplied coefficients. The timing test replays identical time samples after attempting to inject different coefficients into the pilot receiver at 25 and 50 kHz and checks both the estimate and the equalized I/Q.


### Actual waveform and decoder observations

The test uses the 50 kHz acquisition fixture, a 24 MHz channel, 1 ms source
observation, depth 32 and a 512-sample prefix. Input complex sample noise
power is 0.00001 with seed 41. The receiver compares meaningful decoded
source bits against the original. The retained QAM selection requests
512 data cells. Rates below describe these deterministic runs.

| Designed response | Correction | Measured MER (dB) | Clean / corrected / uncorrectable | Erroneous / compared bits |
| --- | --- | ---: | ---: | ---: |
| Unity | MCE | 48.932 | 16 / 0 / 0 | 0 / 227712 |
| Short echo | MCE | 48.914 | 16 / 0 / 0 | 0 / 227712 |
| Short echo | Supplied H | 49.932 | 16 / 0 / 0 | 0 / 227712 |
| Short echo | Legacy pilot | 48.914 | 16 / 0 / 0 | 0 / 227712 |
| Two echoes | MCE | 48.891 | 16 / 0 / 0 | 0 / 227712 |
| Recursive tunnel | MCE | 52.083 | 16 / 0 / 0 | 0 / 227712 |
| 10 µs, −22 dBc | Supplied H | 22.364 | 0 / 0 / 16 | 12994 / 227712 |
| 10 µs, −12 dBc | Supplied H | None | 0 / 0 / 0 | 0 / 0 |

The last case lost PLC acquisition before a data word could be compared. BER and MER are unavailable for that run. The −22 dBc case retained 512 received QAM points, decoded one PLC frame and accepted 81 NCP fields. Its measured BER was 12994 / 227712. The [waveform regression](../../../../crates/ofdm/tests/channel_design_waveform.rs) uses the existing Rust transmitter, receiver and FEC. The [CLI input](../../../../examples/cli/channel-mce.json) supplies the reproducible acquisition geometry.

Executed: Downstream Rust integration tests passed 20 full-loop observation cases, seven simulated transfers in one waveform test, ten MCE regressions and both timing cases. The standalone compensation unit test checked analytical complex division, a gap and inverse-floor rejection. At both spacings, a different externally supplied transfer was rejected before replaying the same samples. The post-run residual never enters the demapper.

Executed: Five installed Linux wheel instrument tests passed with independent Rust process references for full-loop and profile-performance results. The Qt response-view test passed for residual selection, group delay, valid/null bins and existing impulse controls. Strict public mypy and downstream all-targets Clippy passed.

Executed: `cargo test --locked -p docsis-ofdm-fec --features high-level-api --test channel_design_waveform --test api_full_loop_observations --test mce` — exit 0 — 31 tests passed, covering seven actual waveform scenarios, independent pilots and the residual query. The residual unit test and two timing tests ran separately and passed.

## Final validation and delivery

[DS-CED-F](../../checklist.md#task-ds-ced-f) uses the receiver observations and native project evidence above. Linux cp312-abi3 installation was also exercised with CPython 3.13 and 3.14. Each installed interpreter ran all three designer tests and the public example. The example returned 103 taps and maximum complex error 6.516356605792057e−15 on both interpreters. The development VM supplied Qt 6.8.3.

Executed: `local/qa/bin/python tools/validation/sw_qa.py ci` — exit 0 — 23 checks executed; 0 failed. All enabled local preflight checks passed. The receiver milestone's separate native Qt gate passed 627 QML cases. Rustdoc, installed Python API documentation, Qt dependency boundaries, Rust type documentation, canonical integration traceability and the ARC comparison against pre-planning revision `961d8d0f` passed. Validation here covers local Linux builds. Native Windows packaging and hosted CI were outside this local-only task.

### Export disposition

Typed versioned JSON is the supported way to exchange synthetic recipes. The [vendored coefficient parser](../../../../third-party/raven/pnm/crates/core/src/pnm/parser/cm_ds_ofdm_chan_estimate_coef.rs) decodes complex s2.13 values and serializes decoded data as JSON. The [binary export owner](../../../../crates/pnm-input/src/rxmer_export/mod.rs) encodes RxMER. Binary synthetic downstream channel-estimate export is deferred until a compatible coefficient encoder can be validated against independent wire evidence. Original capture bytes remain available from their workbench. The designer supports independent delayed paths, two-reflector interactions and an admitted measured baseline. Additional independent resonator families and upstream diplexer filtering remain outside this release-independent delivery.

### Verified local milestone commits

**DS-CED-A** `320894f9b50638de533dfed6cfe920154d4fe96a`

```text
Documentation: Plan downstream channel response design

- Trace six delivery gates to the channel and receiver.
- Verify PHY Table 3 echo bounds and sample limits.
- Tests: ARC range, traceability and pinned PDF lookup.
```

**DS-CED-B** `54362fe2fe2e35053ee9437d9f088290fd3f5792`

```text
Feature: Design physical downstream channel responses

- Model causal echoes and passive reflection tunnels.
- Bind original capture identity and report fit errors.
- Tests: channel design, filter, composition and Rust API.
```

**DS-CED-C** `b1570fa36faf71b8968714d1a7a345a79a80c280`

```text
Feature: Expose downstream echo design to Python

- Bind native recipes, preset discovery and fit previews.
- Document measured and synthetic channel construction.
- Tests: Installed wheel, parity, typing and API docs.
```

**DS-CED-D** `39e93e5b0f55469d70b24b659e8d272578b4f0ed`

```text
Feature: Edit downstream channel transfers in Qt

- Preview original-grid echo and reflection drafts.
- Keep measured sources through Apply and project Open.
- Tests: Qt transactions, native plots and project restore.
```

**DS-CED-E** `1fab44ddcbed5f0514ffc4a0b0b4ef543a8851b7`

```text
Feature: Compare downstream receiver compensation

- Project diagonal residuals from retained pilot estimates.
- Report coverage, nulls, phase and amplitude errors.
- Tests: Receiver isolation, waveform FEC and API parity.
```
