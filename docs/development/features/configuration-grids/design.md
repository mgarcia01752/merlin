# Numerical configuration grids

## Development plan and inventory

[Architecture](../../../architecture.md#numerical-configuration-editors) · [Requirement](../../../requirements.md#req-uigrid-01) · [Checklist](../../checklist.md#task-uigrid-01).

1. Add shared QML column geometry, wrapping labels, header and editable rows. Keep the original widgets, accessibility, validators, native metadata, presentation budgets and transactional owners.
2. Use UCD as the reference. Place the execution preset above the scalar grid. Apply the same draft delegate to the other upstream block dialogs. Preserve original record identities in the burst profile table.
3. Migrate the downstream forms and both RxMER designers. Keep existing choices, errors, record actions and original units. Present a unit only when defined. Use record columns for repeated editable properties.
4. Verify both directions with real workbenches, native screenshots in both themes, a constrained viewport, keyboard and transactional tests. Build the optimized executable.

| Direction | Dialogs and existing owners | Planned treatment |
| --- | --- | --- |
| Upstream | UCD, IUC / Burst Profiles, MAP / Grants, PRBS-TX, Channel Simulator, CM Pre-Eq and CMTS Receiver all use UpstreamConfigurationDraftDialog and the Rust draft descriptors | Single preset above UCD, scalar rows, per-IUC source-group rows, existing opaque keys and edit controls. |
| Upstream | Basic overview and Advanced in OfdmaWorkspace | Align the numerical choices. Advanced opens the same UCD, IUC and MAP dialogs. Retain generated-document inspection. Frequency bands in the frequency viewer are read-only. |
| Downstream | Workbench Configuration, OCD / OFDM Settings, PRBS-TX Source Input, Receiver Configuration | Reuse the current native options, tree/group disclosures, fixed-choice models and numeric widgets. |
| Downstream | Channel Filter, Amplifier, Attenuator, Loss | Convert each native channel form including conditional settings and units. Channel Configuration and Channel Workbench provide navigation. |
| Downstream | Measurement Input (RxMER and channel estimates), RxMER Designer, its scope controls and PNM export | Align policy/recipe settings and repeated range edits, retain existing capture list actions. |
| Upstream | CMTS RxMER Designer including metadata and exact edits | Align basis, impairment and metadata inputs and record controls. |
| Both | Instrument-only pan, zoom, frame selection, playback and read-only inspections | Preserve independent navigation. Include numerical instrument parameters that configure a calculation. |

The existing project readers and writers, scientific validation, resource geometry and direction-specific lifecycle remain the behavior owners. Verification covers accepted and rejected values, Apply, Cancel, ordered records, keyboard focus, narrow windows, native rendering and Save/Open.

## Dialog coverage

| Editor | Grid and interaction |
| --- | --- |
| Upstream Basic configuration | Overview rows show the accepted units and expose the advertised IUC selector. Frequency, profile and grant graphics keep their existing read-only inspection tools. |
| Upstream Advanced configuration | Opens the UCD, Burst Profiles and MAP grids on the same draft owners. The canonical JSON viewer retains its read-only document. |
| UCD / OFDMA Configuration | Execution preset above the grid. Prefix, rolloff and spacing use native choice catalogs. Carrier-zero frequency, frame symbols, randomization seed and bandwidth retain exact text entry. |
| IUC / Burst Profiles | Scheduled IUC selector followed by one record per source group. Modulation, pilot pattern and additional minislots share the row. Visible group ordinals start at 1, matching the graphical profile viewer. |
| MAP / Grants | Grant ID, epoch, first frame, frames and physical minislot selection use the same draft and opaque keys. |
| Upstream PRBS-TX | Source seed. CM Transmitter links to this editor. |
| Upstream Channel Simulator | Delay, noise variance, phase, frequency offset and seed fields when the loaded configuration supplies them. |
| CM Pre-Eq | Native initial bank identity for an explicit plan. Unity-only inputs remain observational. |
| CMTS Receiver | Received-pilot, reference variance and iteration controls. |
| Downstream Workbench Configuration | Run duration, budget and noise seed. The Profiles tab retains the capture-ID selection controls. |
| OFDM Channel Descriptor | The OCD tree retains disclosure, selectable row labels, help and fixed-choice value cells. |
| Downstream Profile Descriptor | Applied profile selector. The imported DPD tree remains read-only. |
| Downstream PRBS-TX | Source, seed, file metadata and finite-fill controls. |
| Downstream CM Receiver | Receiver mode, MCE averaging and decoder iterations. |
| Channel Filter, Amplifier, Attenuator and Loss | Each dialog uses its original options and conditional fields. The Loss grid preserves switchable cable units. |
| Receiver Response and Spectrum Symbol Timing | The velocity-factor and cable calculation settings use the same columns. Plot navigation and test-point selection remain available. |
| Downstream RxMER and Channel Estimate inputs | Measurement policy, timing and tolerance share one delegate. Policy rows scroll separately from playback on a compact desktop. |
| Downstream RxMER Designer | Recipe, impairment, scope and export fields use scalar rows. Ordered exact-value records have first frequency, last frequency, level, capture scope and actions. |
| Upstream CMTS RxMER Designer | Basis, impairments, CMTS acquisition metadata and exact-value records use the existing upstream draft. Supplied reading vectors and missing-index vectors retain their bounded input format in Value cells. |

Basic frequency exclusions and recipe overrides originate in the loaded source file. Frequency plots, mouse coordinates, playback and observation selectors inspect the resulting data. The editable advanced burst groups and Designer frequency adjustments use record rows. Apply, Cancel and Save/Open continue through each direction’s native session.

## Validation evidence

Real application screenshots live under `docs/development/local/ui-review/` in the development checkout. The offscreen Qt 6.8.3 Fusion renderer captured the complete application window. The narrower images use the desktop minimum of 960×640 logical pixels at 125% scale (1200×800 PNG). Full-size images are 1600×900.

| Surface | Dark | Light |
| --- | --- | --- |
| UCD, shipped ideal 25 and 50 kHz workbenches | `grid-ucd-25-dark.png` | `grid-ucd-50-light-narrow.png` |
| Burst profiles, shipped Basic mixed 50 kHz workbench | `grid-profiles-50-dark.png` | `grid-profiles-50-light-narrow.png` |
| Downstream Run, shipped single-capture workbench | `grid-downstream-dark.png` | `grid-downstream-light-narrow.png` |
| Additional views | `grid-basic-50-dark.png`, `grid-downstream-designer-dark.png` | `grid-upstream-designer-light.png` |

The upstream Designer screenshot shows the newly opened draft before Preview. No synthetic plot is displayed until the user requests backend generation.

- The native seven-section configuration probe exercised actual field changes, canceled edits, valid Apply, rejected Apply, original diagnostics and downstream isolation. The profile case selected a modulation index in the real dropdown and submitted an out-of-range additional minislot count. Receipt: `docs/development/local/configuration-grids/transactions-release/results.json`.
- The native project-file probe exercised 28 checkpoints, including downstream noise-seed edits, upstream edits, actual pickers, Save/Open, dirty decisions, protected input preservation and reopening both directions. Receipt: `docs/development/local/configuration-grids/release-files-final/results.json`.
- Independent Rust cases for waveform configuration, configuration JSON, pilots, UCD decoding and UCD projection passed (18 tests). Clippy passed for all targets of the OFDMA and PNM crates. The Qt draft transport regression compares the two pilot catalogs, field units and frozen group coordinates against the shipped 25/50 kHz documents.
- The Qt tests exercise keyboard editing and choice activation, range record order and capture scopes, exact fractional values, retained storage rejection, theme geometry and compact playback. Evidence and build logs reside under `docs/development/local/configuration-grids/`.
- Python wheel builds, unrelated PHY sweeps, hosted operating-system jobs and installer lifecycles fall outside this Qt presentation change. The persisted project format and Python contracts have no changes.

### Integrated results

- The complete Qt Quick Test directory passed **502** checks including setup and cleanup, with zero failures or skips. The narrow playback control, unchanged spin-box defaults, locale formatting, keyboard focus, and edit and validation tests ran in this suite.
- The Qt Rust binary contains **660** tests. The concurrent execution passed 656, hit three existing 20-second downstream worker watchdogs and skipped the fixture-dependent project-consumer test. All three watchdog cases passed serially using the same binary and unchanged limits. The project-consumer case then passed using the three actual projects produced by the optimized app’s final Save/Open probe. All 660 cases have individual passing evidence. See `qt-check.log`, `qt-retries.log` and `saved-project-consumers.log` under the local evidence directory.
- Workspace and Qt rustfmt, Qt all-target Clippy, OFDMA/PNM all-target Clippy, the Qt API dependency boundary, integration traceability and seven OFCFG traceability regressions passed. The optimized executable built, and all nine PNGs were recaptured from its embedded QML. The image receipt records dimensions, palette, scenario, image hashes and executable hash in `release-screenshots.json`.
- Inspected images showed all requested UCD unit and choice cells, one preset name, readable group ordinals and aligned record headers. The downstream primary example visibly shows its 300,000 ms budget and noise seed 41. Long forms scroll within the dialog while their footer stays reachable. The inventoried numerical configuration editors have no remaining stacked label/value forms.

## Changed files

| Owner directory | Files |
| --- | --- |
| `apps/qt` | [build.rs](../../../../apps/qt/build.rs) |
| `apps/qt/qml` | [Main.qml](../../../../apps/qt/qml/Main.qml) |
| `apps/qt/qml/downstream/channel` | [ChannelAmplifierDialog.qml](../../../../apps/qt/qml/downstream/channel/ChannelAmplifierDialog.qml), [ChannelAttenuatorDialog.qml](../../../../apps/qt/qml/downstream/channel/ChannelAttenuatorDialog.qml), [ChannelFilterDialog.qml](../../../../apps/qt/qml/downstream/channel/ChannelFilterDialog.qml), [ChannelLossDialog.qml](../../../../apps/qt/qml/downstream/channel/ChannelLossDialog.qml) |
| `apps/qt/qml/downstream/configuration` | [WorkbenchConfigurationDialog.qml](../../../../apps/qt/qml/downstream/configuration/WorkbenchConfigurationDialog.qml) |
| `apps/qt/qml/downstream/configuration/ofdm_settings` | [OfdmSettingsDialog.qml](../../../../apps/qt/qml/downstream/configuration/ofdm_settings/OfdmSettingsDialog.qml) |
| `apps/qt/qml/downstream/configuration/profile_input` | [ProfileInputDialog.qml](../../../../apps/qt/qml/downstream/configuration/profile_input/ProfileInputDialog.qml) |
| `apps/qt/qml/downstream/configuration/source_input` | [SourceInputDialog.qml](../../../../apps/qt/qml/downstream/configuration/source_input/SourceInputDialog.qml) |
| `apps/qt/qml/downstream/instruments/qam` | [ReceiverCellControls.qml](../../../../apps/qt/qml/downstream/instruments/qam/ReceiverCellControls.qml), [ReceiverSelectionLimits.js](../../../../apps/qt/qml/downstream/instruments/qam/ReceiverSelectionLimits.js), [TapQamDialog.qml](../../../../apps/qt/qml/downstream/instruments/qam/TapQamDialog.qml) |
| `apps/qt/qml/downstream/instruments/response` | [ReceiverResponseDialog.qml](../../../../apps/qt/qml/downstream/instruments/response/ReceiverResponseDialog.qml) |
| `apps/qt/qml/downstream/instruments/spectrum` | [SymbolTimingPanel.qml](../../../../apps/qt/qml/downstream/instruments/spectrum/SymbolTimingPanel.qml) |
| `apps/qt/qml/downstream/measurements` | [MeasurementInputDialog.qml](../../../../apps/qt/qml/downstream/measurements/MeasurementInputDialog.qml), [RxmerDesignScope.qml](../../../../apps/qt/qml/downstream/measurements/RxmerDesignScope.qml), [RxmerDesignerDialog.qml](../../../../apps/qt/qml/downstream/measurements/RxmerDesignerDialog.qml), [RxmerPnmExportDialog.qml](../../../../apps/qt/qml/downstream/measurements/RxmerPnmExportDialog.qml) |
| `apps/qt/qml/downstream/receiver` | [ReceiverConfigurationDialog.qml](../../../../apps/qt/qml/downstream/receiver/ReceiverConfigurationDialog.qml) |
| `apps/qt/qml/shared/components` | [AdmittedSpinBox.qml](../../../../apps/qt/qml/shared/components/AdmittedSpinBox.qml), [ConfigurationHeader.qml](../../../../apps/qt/qml/shared/components/ConfigurationHeader.qml), [ConfigurationRow.qml](../../../../apps/qt/qml/shared/components/ConfigurationRow.qml), [RxmerValueEditTable.qml](../../../../apps/qt/qml/shared/components/RxmerValueEditTable.qml) |
| `apps/qt/qml/upstream` | [OfdmaWorkspace.qml](../../../../apps/qt/qml/upstream/OfdmaWorkspace.qml), [UpstreamConfigurationDraftDialog.qml](../../../../apps/qt/qml/upstream/UpstreamConfigurationDraftDialog.qml), [UpstreamRxmerDesignerDialog.qml](../../../../apps/qt/qml/upstream/UpstreamRxmerDesignerDialog.qml) |
| `apps/qt/qml/validation` | [ConfigurationGridProbe.qml](../../../../apps/qt/qml/validation/ConfigurationGridProbe.qml), [UpstreamConfigurationProbe.qml](../../../../apps/qt/qml/validation/UpstreamConfigurationProbe.qml) |
| `apps/qt/src/upstream/workbench/drafts/fields` | [tests.rs](../../../../apps/qt/src/upstream/workbench/drafts/fields/tests.rs) |
| `apps/qt/src/upstream/workbench/drafts` | [fields.rs](../../../../apps/qt/src/upstream/workbench/drafts/fields.rs) |
| `apps/qt/tests` | [tst_rxmer_designer.qml](../../../../apps/qt/tests/tst_rxmer_designer.qml), [tst_workbench.qml](../../../../apps/qt/tests/tst_workbench.qml) |
| `apps/qt/tests/upstream` | [tst_upstream_drafts.qml](../../../../apps/qt/tests/upstream/tst_upstream_drafts.qml), [tst_upstream_rxmer_designer.qml](../../../../apps/qt/tests/upstream/tst_upstream_rxmer_designer.qml) |
| `crates/ofdma/src/configuration/ucd` | [profiles.rs](../../../../crates/ofdma/src/configuration/ucd/profiles.rs) |
| `crates/ofdma/src/configuration` | [waveform.rs](../../../../crates/ofdma/src/configuration/waveform.rs) |
| `crates/pnm-input/src/upstream` | [ucd_projection.rs](../../../../crates/pnm-input/src/upstream/ucd_projection.rs) |
| `docs` | [architecture.md](../../../architecture.md), [requirements.md](../../../requirements.md) |
| `docs/development` | [README.md](../../README.md), [checklist.md](../../checklist.md) |
| `docs/development/features/configuration-grids` | [design.md](design.md) |
| `docs/user` | [upstream-workbench.md](../../../user/upstream-workbench.md), [workbench-configuration.md](../../../user/workbench-configuration.md) |
| `skills/ui-design` | [SKILL.md](../../../../skills/ui-design/SKILL.md) |

## Frequency allocation units

[REQ-UI-FREQ-UNITS-01](../../../requirements.md#req-ui-freq-units-01) applies to
every editable frequency allocation in both directions. The downstream CMTS
channel, PLC, exclusions and modulation pages adopt the shared picker first.
The upstream UCD and Basic frequency plan, existing standalone downstream
editors and applicable Designer allocation controls still require verification
under [UI-FREQ-UNITS-01](../../checklist.md#task-ui-freq-units-01).
