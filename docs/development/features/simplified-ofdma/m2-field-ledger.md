# Basic v1 field origins

The [M2 contract](m2-contract.md) defines the input and ordering rules for `ordinary-coax-3.1-v1`. The [25 kHz](vectors/canonical-25khz.json) and [50 kHz](vectors/canonical-50khz.json) control documents instantiate *all* canonical fields, including nulls. The [canonical field map](../ofdma/configuration-field-mapping.json) records wider MAC applicability, including fields available only to Advanced or capture inspection. The [compliance matrix](compliance.md) identifies the normative sources. No synthetic identity, operator choice, retention budget or simulation default in this ledger describes an observed CMTS.

## Envelope and UCD

Paths below are relative to the selected preset unless marked as root. Template values are immutable for this ID. Explicit Basic values override only the documented defaults. A null for a required or defaulted Basic field is invalid. Optional branches admitted by a referenced canonical subschema retain their existing null semantics.

| Canonical destination | Source or exact derivation |
| --- | --- |
| root `format`, `schema_version` | Canonical identity `merlin.upstream.configuration`, integer 1. Basic has its own identity. |
| root `presets`, `selected_preset`, preset `id` | Exactly one entry. Both IDs use the immutable Basic template ID. |
| `description`, `vendor_template_id` | Template string `Synthetic ordinary DOCSIS 3.1 scheduled data.` and null. |
| `channel.message_type`, `management_version` | Ordinary OFDMA UCD type 51, management version 5, validated by the native UCD owner (M31 §6.4.3). |
| `channel.upstream_channel_id`, `downstream_channel_id` | Each is 1, independent synthetic association IDs inherited from the canonical simulation examples. |
| `channel.configuration_change_count`, `change_indicator_bitmask` | Initial synthetic state 0 for each. Applying edits does not emulate CMTS change history. |
| `channel.minislot_size_ticks` | 0, the existing Type 51 simulation template value. The native OFDMA waveform defines minislot geometry. |
| `channel.preamble_pattern`, `ranging_required`, `ranging_holdoff_priority`, `channel_class_id` | Null. Basic supplies no ranging or optional channel controls. |
| `channel.timestamp_snapshot.{reserved,docsis_timestamp,divide_by_20_msb,minislot_count}` | Each 0. Reserved value follows native admission, other fields are a synthetic initial snapshot. Frame/sample epochs are separate settings. |
| `channel.subcarrier_spacing_khz` | Required Basic channel spacing. `N=4096,q=16` at 25 kHz or `N=2048,q=8` at 50 kHz. Sample rate 102.4 MHz in either mode (P31 §7.3.2 Table 7). |
| `channel.subcarrier_zero_hz` | Explicit Basic field, or derived first-permitted-bin origin. Preserve the source of this choice in inspection. |
| `channel.cyclic_prefix_samples`, `rolloff_samples`, `frame_symbols` | Basic prefix, rolloff and `symbols_per_frame`, with independent template defaults 192, 64 and 6 from the shipped configurations. P31 waveform rules additionally restrict legal combinations. |
| `channel.excluded_bands[].{first,last}` | Sorted maximal inclusive runs of fixed guards, out-of-span bins and explicitly excluded centers. Keep each original reason in the separate inspection result. |
| `channel.unused_bands[].{first,last}` | Sorted maximal inclusive user-unused runs. These carriers are active for encompassed bandwidth and ineligible for allocation. |
| `channel.encompassed_bandwidth_hz` | Exact physical bandwidth from first through last nonexcluded center including internal holes, lower/upper half-bin edges. |
| `channel.randomization_seed` | 8,388,607, the 23-bit all-ones PHY seed from both canonical reference examples. Independent of PRBS15 and sample noise. |
| `channel.bursts[].iuc` | One entry per Basic profile in input order, distinct data IUCs (M31 Table 29 type 23). |
| `bursts[].{preamble_length_bits,preamble_offset_bits,initial_ranging_subcarriers,fine_ranging_subcarriers,ir_power_control}` | Each null. These conditional ranging fields do not apply to ordinary scheduled data. |
| `bursts[].data_profile[].{modulation_index,pilot_pattern,additional_minislots}` | Exact native loading and pattern of each maximal equal run in logical slot order, with length minus one. See the [group and grant rules](m2-contract.md#profiles-and-grants). |
| `assignment.{cm_mac,registered,ranging_sid,testing_sid,sid_cluster}` | Registered synthetic single-CM identity [2,0,0,0,0,1], true, ordinary unicast SID 7, null, [7]. These distinct fields retain the existing ideal-control identity. |
| `assignment.assigned_iucs` | Explicit `simulation.assigned_iucs` in supplied order, else singleton selected IUC. Every assigned IUC must be advertised. Ranging/registration signaling is outside Basic. |
| `map`, `probe_map` | Both null. The generated allocation is synthetic and single-CM. |

## Execution, optional scientific inputs and observation controls

All destinations below are under canonical `simulation` unless otherwise stated. The template is based on the existing [50 kHz control](../../../../examples/cli/upstream/us-50khz.json) and [directional example policies](../../../../examples/workbench/upstream/ideal-50khz/workbench.merlin.json). Treat an unavailable measurement or an incomplete decoding result as such even when the caller requested that output.

| Destination | Source or exact derivation |
| --- | --- |
| `mode`, `selected_iuc` | Fixed `scheduled_data` and required `simulation.selected_iuc`. |
| `source_seed` | `simulation.source.seed` for type `prbs15` or 1 when source omitted. Continuous nonzero payload PRBS15 across grants. |
| `grant_id`, `epoch_sample`, `first_frame` | Synthetic grant 1, first CP at sample tick 0, first physical frame ID 0. |
| `frames`, `grants` | `simulation.frames` per grant, default 2, and `simulation.grants`, default 1. Native single-job limits apply to their product and each value. |
| `minislots` | For `all_available` (the sole admitted policy), all logical indices from zero through the last complete eligible slot in physical order, including explicit zero loads. |
| `maximum_samples`, `chunk_samples`, `timeout_ms` | 16,777,216 received sample budget, 997 transport samples/chunk, 30,000 ms active time. These separate simulation policies match the shipped control. |
| `retained_taps`, `retained_points` | Concatenate the enabled tap sets in this order. Spectrum selects [TxOutput, RxInput]. QAM selects [TxGrid, TxPreEq, RxFft, RxEqualized]. Use `N × number_of_selected_taps` aggregate points, zero for no taps. Existing observer decides actual available samples or symbols. |
| `estimator`, `maximum_pilot_gap` | `receiver.channel_estimation` defaults to `frame_flat_ls`. The alternative is `frame_pilot_linear`. Gap defaults to 64 physical carriers (canonical field retained for either estimator). An explicit gap requires explicit linear mode. |
| `reference_variance`, `equalizer_power_floor` | 0.02 (complex-domain demapper reference variance), 1e−12 (equalizer response-power floor) from the canonical template. Neither supplies measured RxMER. |
| `ldpc_iterations` | `receiver.ldpc_max_iterations`, default 50. Validate within the native decoder budget. |
| `channel` | Omitted model or `{"type":"ideal"}` yields null. Native default H is one complex tap 1+j0, zero sample-noise variance, delay, phase and CFO, with fixed 32-byte noise seed of ones. For `synthetic`, copy `parameters` directly through canonical `channel_model`: taps, noise variance, full 32-byte seed, signed frequency/phase and delay settings as admitted. |
| `guards`, `synthetic_rxmer` | Both null. Native default leading/trailing guard silence is zero. Measured RxMER uses measured-plan admission, and explicit synthetic residual playback remains available in Advanced. |
| `synthetic_pre_eq` | Omitted correction or `{"mode":"unity"}` yields null, which selects native unity C. For `synthetic`, copy `parameters` through the existing canonical `pre_eq` subschema including its initial bank, based updates, provenance and policies. Preserve every nested value and validate it with the same canonical owner. No coefficients are inferred. |
| Effective options, separate from canonical | On fresh Basic Apply, take all six `ExperimentOptions` fields from the generated run settings. A later settings edit is independently validated and persisted. |
| Receiver observations, separate from canonical | With `output.rxmer` true, retain at most one received estimate and 8,192 scalar slots, using the shipped ideal-project capacity. False sets both budgets to zero. With `output.fec_report` true enable soft maxima of 4 cells, 1 word and 16,200 LLRs. False disables soft retention. The decisions are independent. |
| Report and preview requests | Each of `output.{fec_report,rxmer,qam_constellation,spectrum,resource_grid}` defaults to true, even if the whole object is omitted. Request FEC summary/page and existing post-run matched-data MER where available, bounded tap constellation/spectrum, or passive native grid respectively. Core recovery/verification and planning always compute their mandatory values. A disabled view skips the requested diagnostic, and no flag creates a CMTS capture or promises a complete trace. |

Synthetic H and C are explicit physical and transmit-correction models, in that order of ownership. Native TX applies C before propagation through H. The independent receiver estimates the effective response from received pilots. A measured plan owns external RxMER/pre-Eq association and forbids incompatible additional sample impairments. Basic accepts no filename, inline measurement, `capture`, scalar `random_seed`, `awgn_snr_db`, or shorthand `pilot_linear`. The schema lists the precise admitted field names and the canonical subschemas for optional synthetic parameters. [Basic schema](../../../../schemas/ofdma-v1.schema.json) · [Canonical schema](../../../../schemas/upstream-configuration-v1.schema.json) · [Measured plan owner](../../../../crates/pnm-input/src/upstream)
