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
