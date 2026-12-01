# MERLIN — Upstream OFDMA Configuration UI Redesign
## Comprehensive Codex Development Prompt
### Phase 1: Graphical IUC / Burst Profile Designer

**Repository:** https://github.com/mgarcia01752/merlin

**Primary objective:** Replace the existing generic IUC / Burst Profiles configuration dialog with a professional, frequency-oriented graphical editor that represents the actual DOCSIS upstream OFDMA configuration.

**Development approach:** Review first, design second, implement incrementally, validate continuously.

---

# 1. Project Context

MERLIN is a Rust-based DOCSIS 3.1/4.0 physical-layer simulation toolkit with a native Qt Quick/QML desktop workbench.

It supports downstream OFDM and upstream OFDMA simulation. The upstream configuration includes UCD parameters, IUC burst profiles, MAP/grant information, pilot patterns, modulation assignments, OFDMA resource planning, and receiver processing.

The current upstream UI exposes much of this information through generic numeric forms.

Although functional, these dialogs do not adequately convey the physical meaning of OFDMA configurations.

We want to move toward a graphical engineering workflow in which a user can visualize and edit the configuration without manually understanding every JSON property.

The design should remain scientifically accurate, not merely visually attractive.

## Development order

We will redesign the three configuration blocks separately:

1. **IUC / Burst Profiles — Phase 1**
2. **UCD / OFDMA Configuration — Phase 2**
3. **MAP / Grants — Phase 3**

These components are related, but must not be redesigned together.

**Implement only Phase 1 in this task.**

The UCD and MAP windows must continue working as they do today.

Do not redesign the main upstream Workbench diagram.

---

# 2. Required Repository Review

Before implementing anything, inspect the current `master` branch.

Review:

```text
apps/qt/qml/upstream/BurstProfilesDialog.qml
apps/qt/qml/upstream/UcdConfigurationDialog.qml
apps/qt/qml/upstream/GrantsDialog.qml
apps/qt/qml/upstream/UpstreamConfigurationDraftDialog.qml
apps/qt/qml/upstream/ResourceGridDialog.qml
apps/qt/qml/upstream/ResourceGridView.qml

apps/qt/src/upstream/workbench/drafts/
apps/qt/src/upstream/workbench/configuration_view.rs
apps/qt/src/upstream/workbench/grid.rs
apps/qt/src/upstream/workbench/grid_view.rs

crates/ofdma/src/configuration/
schemas/upstream-configuration-v1.schema.json

docs/user/upstream/configuration.md
docs/user/upstream/resource-grid.md
docs/user/upstream-workbench.md
```

Also review:

```text
examples/workbench/upstream/ideal-25khz/configuration.json
examples/workbench/upstream/ideal-50khz/configuration.json

examples/cli/upstream/us-25khz.json
examples/cli/upstream/us-50khz.json
```

Inspect the existing tests and documentation before changing the architecture.

Determine:

- What data the Rust backend already exposes.
- Which configuration fields are editable.
- Which fields are inspection-only.
- How IUC profile groups are represented.
- How modulation and pilot patterns are validated.
- How physical minislot and carrier positions are determined.
- How resource-grid previews are generated.
- How draft changes are validated and committed.
- Whether candidate configurations can be previewed before Apply.
- How the application preserves original configuration JSON.

Do not duplicate existing functionality.

---

# 3. Current Configuration Model

The existing public JSON document uses:

```json
{
  "format": "merlin.upstream.configuration",
  "schema_version": 1
}
```

A configuration contains:

```text
ConfigurationDocument
 ├── presets[]
 │    ├── id
 │    ├── channel
 │    │    ├── subcarrier_spacing_khz
 │    │    ├── subcarrier_zero_hz
 │    │    ├── encompassed_bandwidth_hz
 │    │    ├── excluded_bands[]
 │    │    ├── unused_bands[]
 │    │    └── bursts[]
 │    │         ├── iuc
 │    │         └── data_profile[]
 │    │              ├── modulation_index
 │    │              ├── pilot_pattern
 │    │              └── additional_minislots
 │    ├── assignment
 │    ├── map
 │    └── probe_map
 ├── selected_preset
 └── simulation
      ├── selected_iuc
      ├── minislots[]
      ├── frames
      └── other simulation parameters
```

The full original document contains additional fields and optional structures.

All of them must be preserved.

## Existing example

The repository's 25 kHz example includes this IUC 5 profile:

```json
{
  "iuc": 5,
  "data_profile": [
    {
      "modulation_index": 4,
      "pilot_pattern": 8,
      "additional_minislots": 3
    },
    {
      "modulation_index": 0,
      "pilot_pattern": 0,
      "additional_minislots": 1
    },
    {
      "modulation_index": 6,
      "pilot_pattern": 8,
      "additional_minislots": 1
    }
  ]
}
```

These three entries define ordered groups of minislots.

For this example:

| Group | Modulation index | Pilot pattern | Additional minislots | Group length |
|---|---:|---:|---:|---:|
| 0 | 4 | 8 | 3 | 4 |
| 1 | 0 | 0 | 1 | 2 |
| 2 | 6 | 8 | 1 | 2 |

The resulting logical sequence covers eight minislots.

However, **logical minislot positions are not equivalent to arbitrary contiguous physical carrier positions**.

Physical mapping must come from the authoritative Rust configuration and resource planner.

### Important

`additional_minislots` must be interpreted according to the existing source model and specification.

Do not replace it with a different meaning or silently change its serialized representation.

Do not assume every group contains one minislot.

Do not assign modulation per arbitrary physical carrier unless the underlying DOCSIS model supports that operation.

---

# 4. The Desired UI

Create an **IUC / Burst Profile Designer**.

This is not intended to be another small configuration popup containing a vertical stack of text fields.

It should be a dedicated engineering workspace with:

1. Configuration header.
2. Full-channel graphical frequency/minislot editor.
3. Selected-group configuration panel.
4. Actual OFDMA resource-grid preview.
5. Configuration summary and frequency overview.
6. Validation and Apply/Cancel controls.

The dialog may be large and resizable.

It should remain usable on a normal desktop display without requiring excessively small fonts.

## Visual design

Use MERLIN's existing:

- Dark navy background.
- Cyan and teal highlights.
- Blue accent colors.
- Rounded panel styling.
- Qt Quick/QML controls.
- Shared theme tokens.
- Existing font and accessibility conventions.

Light and dark themes must both work.

Do not introduce a separate design system.

Use the existing shared Qt components wherever suitable.

---

# 5. Important: The Mockup Is Abbreviated

We have an initial visual concept showing:

- Preset selection.
- IUC selection.
- Eight example minislots.
- Three colored modulation groups.
- Selected-group configuration.
- Resource-grid preview.
- Profile summary.
- Frequency overview.
- Validation and Apply controls.

**This is a UI concept, not a complete OFDMA resource representation.**

The mockup deliberately abbreviates the channel to demonstrate the desired interaction.

The production implementation must display the actual configured channel.

Do not hardcode:

- Eight minislots.
- A 6.4 MHz channel width.
- Example frequency labels.
- Example QAM labels.
- Pilot positions.
- Group boundaries.
- Pilot counts.
- Resource capacity.
- A predetermined number of groups.

These values must come from the accepted configuration, the source profile model, or authoritative Rust-calculated data.

Do not treat generated visual examples as normative DOCSIS evidence.

The graphical editor must scale to the actual configured OFDMA channel.

---

# 6. Full OFDMA Frequency Representation

MERLIN currently supports upstream numerologies including:

- 25 kHz subcarrier spacing with a 4K FFT.
- 50 kHz subcarrier spacing with a 2K FFT.

Both use the existing upstream sample-clock model.

The designer must handle both configurations without creating separate implementations.

## Frequency-axis requirements

The frequency view should represent the full channel, including:

- Original physical carrier indices.
- Logical minislot indices.
- Subcarrier spacing.
- Physical frequency where a valid frequency reference exists.
- Channel bandwidth.
- Excluded bands.
- Unused bands.
- Zero-loaded regions.
- Configured profile groups.
- Selected grant resources.

Prefer physical frequency labels in MHz when an absolute frequency reference is established.

Otherwise, display original carrier indices and clearly identify the frequency reference as unavailable.

Never invent an absolute RF channel origin.

## Two-scale navigation

A full 2K/4K FFT cannot be represented effectively with every carrier visible at desktop scale.

Use two levels:

**Overview**

A horizontally scaled full-channel view showing:

- Entire frequency span.
- Excluded/unused regions.
- Relative location of profile groups.
- Selected viewport.

**Detail**

A zoomable region showing:

- Individual minislots.
- Group boundaries.
- Modulation loading.
- Pilot patterns.
- Physical carrier mapping.

Changing the overview viewport should update the detail region.

Support:

- Zoom in/out.
- Pan.
- Fit channel.
- Fit selected group.
- Reset view.
- Mouse-wheel zoom where appropriate.
- Keyboard navigation.

No fixed eight-minislot assumptions.

---

# 7. IUC Selection

At the top of the designer, display:

- Selected preset.
- Upstream channel identifier.
- Selected IUC.
- Subcarrier spacing.
- FFT size.
- Encompassed bandwidth.
- Profile validity.

The IUC selector should show configured, applicable burst descriptors.

The engineer should be able to switch among available IUCs and inspect their corresponding group structures.

For example:

```text
IUC 5  — Configured profile
IUC 13 — Configured profile
```

Use actual configuration metadata.

Do not assume IUC 5 or 13 is always available.

Do not hardcode a particular modulation order for an IUC.

The current `simulation.selected_iuc` and the burst descriptors in `channel.bursts[]` are distinct source concepts.

Preserve that distinction.

Changing the selected IUC must not silently rewrite unrelated burst descriptors.

---

# 8. Main IUC Profile Designer

This should be the centerpiece.

## Group visualization

Display each configured data-profile group as a contiguous section of the logical minislot sequence.

Each visual group should contain:

- Group index.
- Modulation label.
- Pilot-pattern identifier.
- Group length.
- Visual selection state.

Use distinguishable colors to communicate different modulation configurations.

For example:

```text
GROUP 0       GROUP 1       GROUP 2

[  64-QAM  ][   QPSK   ][ 256-QAM ]
[ 0 1 2 3 ][  4 5    ][  6 7    ]
```

This is only a conceptual representation.

The actual QAM names must come from the existing modulation-index definitions.

The actual group lengths must be calculated from the configuration.

### Relationship to physical frequency

The group sequence should be linked to a second physical-frequency view.

When a group is selected, highlight its mapped physical region using Rust-provided coordinates.

Do not assume a simple linear correspondence where exclusions, unused carriers, or mapping rules create discontinuities.

Preserve the original physical holes.

## Editing a group

Selecting a group should populate a property editor.

Fields:

- Modulation index.
- Human-readable modulation.
- Pilot pattern.
- Additional minislots.
- Calculated group length.

Use dropdowns or constrained numerical controls.

Where possible, supply descriptions such as:

```text
Modulation: 64-QAM
Bits per QAM symbol: 6
Pilot pattern: 8
Group length: 4 minislots
```

The selected values must be derived from accepted backend metadata.

Do not calculate DOCSIS-specific constraints independently in QML.

### Group-length editing

The serialized model uses `additional_minislots`.

The interface may display the more intuitive total group length.

However:

- The conversion must be exact.
- The value must remain representable by the source schema.
- The resulting profile must pass backend admission.
- Changes must not silently truncate or alter neighboring groups.

If changing the total group length requires unsupported structural changes, reject the edit and explain the limitation.

Do not automatically invent additional groups.

---

# 9. Add, Split, Merge and Delete

These actions were shown in the initial UI concept to illustrate future capabilities.

They should not automatically be implemented in Phase 1.

Before enabling them, determine:

- Whether the canonical Rust configuration model supports group-count changes.
- Whether the profile can be safely reconstructed.
- How neighboring groups are affected.
- How profile capacity changes.
- How pilot patterns and interleaving are affected.
- Whether selected grants remain valid.
- How JSON round-tripping is preserved.

For Phase 1:

**Keep these actions unavailable or omit them.**

Focus on editing existing groups correctly.

If adding structural editing later is straightforward, document the proposed implementation separately.

Do not expand the task without approval.

---

# 10. Resource-Grid Preview

MERLIN already exposes an authoritative Rust-backed upstream resource-grid API.

Review:

```text
Simulation::resource_grid(ResourceGridRequest)
ResourceGridSnapshot
ResourceGridView.qml
ResourceGridDialog.qml
```

Reuse this infrastructure.

Do not build another resource planner.

The existing resource roles include:

- Data.
- Complementary.
- Known pilot.
- Zero loaded.
- Excluded.
- Unallocated.

The preview should use these exact semantics.

## Display

Provide a two-dimensional OFDMA resource grid.

Recommended axes:

- Horizontal: OFDMA symbol/time.
- Vertical: physical subcarrier/frequency.

Use the actual orientation and coordinate model from the backend.

The UI must preserve original physical carrier coordinates rather than compressing away excluded regions.

Show distinct colors or patterns for:

- Payload data cells.
- Complementary cells.
- Known pilots.
- Zero-loaded cells.
- Excluded cells.
- Unallocated resources.

### Cell inspection

When a user clicks a resource-grid cell, display its actual metadata.

Where available:

- Physical carrier.
- OFDMA symbol index.
- Minislot index.
- IUC/profile association.
- Modulation/loading.
- Pilot pattern.
- Resource role.
- Grant-selection status.
- Bit/cell mapping references.

Do not invent metadata for unallocated or excluded cells.

## Backend authority

The preview must be supplied by Rust.

QML must not:

- Generate pilot locations.
- Recreate the joint interleaver.
- Calculate LDPC capacity.
- Derive authoritative resource roles.
- Reconstruct carrier mapping.
- Infer modulation from display colors.

The UI is responsible for presentation and user interaction only.

---

# 11. Candidate Configuration Preview

This is an important architectural issue.

The existing resource-grid interface inspects accepted configuration.

A user editing an IUC profile needs to see the effects of proposed changes **before pressing Apply**.

Determine whether the current Rust API already supports a validated candidate preview.

If it does, reuse it.

If not, design the smallest safe extension.

The expected lifecycle is:

```text
Accepted Configuration
         |
         v
Open IUC Designer
         |
         v
Create Candidate Draft
         |
         v
Modify Existing Profile Group
         |
         v
Validate Candidate in Rust
         |
         v
Generate Candidate Resource Plan
         |
         v
Display Candidate Preview
         |
         v
Apply or Cancel
```

The preview must not mutate the accepted configuration.

The accepted simulation should remain runnable using its previous configuration until a candidate is successfully applied.

### Preview isolation

Candidate preview must not:

- Start a simulation.
- Advance PRBS state.
- Consume random-number state.
- Modify channel conditions.
- Change active session identity.
- Overwrite accepted results.
- Retarget edits to another preset or burst group.

Use the current project draft identity and generation guards.

### Stale candidates

If the accepted configuration changes while the designer is open:

- Mark the draft stale.
- Disable Apply.
- Preserve a meaningful diagnostic.
- Require reopening or an explicitly supported refresh.

Do not merge stale edits into a different configuration.

---

# 12. Scientific Validation

The new designer must preserve all existing validation.

This includes:

- Valid modulation indices.
- Valid pilot-pattern values.
- Pilot-family compatibility.
- IUC identity and assignment.
- Minislot counts.
- Valid resource mapping.
- Excluded and unused carrier constraints.
- Grant compatibility.
- Bit loading.
- Resource capacity.
- FEC/codeword planning.
- Simulation execution limits.

Do not bypass existing admission rules for visual convenience.

## Candidate errors

The UI should explain why a proposed edit is invalid.

Examples of useful diagnostics:

```text
Selected pilot pattern is not supported
for this channel configuration.
```

```text
The revised profile cannot be mapped
to the configured minislot inventory.
```

```text
The selected IUC is not permitted
by the current assignment.
```

These are examples of desired diagnostic clarity, not new validation rules.

Actual errors must come from the Rust validation path.

Do not silently repair invalid scientific settings.

---

# 13. JSON Editing and Preservation

**The existing JSON format remains authoritative.**

Do not introduce a second serialized document representation.

The designer must operate through a temporary candidate of the full configuration.

Valid edits should modify only the intended source paths.

For example:

```text
/presets/{selected}/channel/bursts/{burst}/data_profile/{group}/modulation_index

/presets/{selected}/channel/bursts/{burst}/data_profile/{group}/pilot_pattern

/presets/{selected}/channel/bursts/{burst}/data_profile/{group}/additional_minislots
```

Indices must remain bound to the original selected source objects.

Changing preset or IUC selection must not retarget existing pending edits.

Preserve:

- Unselected presets.
- Unselected burst descriptors.
- Original MAP and probe-map data.
- Assignment metadata.
- UCD settings.
- Unknown-to-the-editor but schema-supported fields.
- Null/optional source values.
- Simulation parameters.
- Measurement provenance.
- Original capture/source associations.

## JSON inspection

Provide a **View JSON Changes** action.

Show the proposed differences relative to the accepted configuration.

Prefer a structured field-level diff that clearly identifies:

- Source path.
- Original value.
- Proposed value.

Avoid using entire-document text comparison as the only method.

The JSON-diff view is informational.

It must not become an independent configuration editor in Phase 1.

Do not reserialize unmodified fields unnecessarily.

Maintain the repository's existing source-retention and serialization guarantees.

---

# 14. Profile Summary

Provide a compact summary table underneath or beside the designer.

Recommended columns:

| Group | Minislots | Modulation | Pilot pattern | Status |
|---|---|---|---|---|

Selecting a table row should select the corresponding graphical group.

Selecting a graphical group should update the table selection.

The summary should reflect the same authoritative candidate state.

No duplicate profile calculations should exist in separate QML components.

### Optional metrics

If the backend can provide them without additional scientific implementation, also display:

- Configured modulation bits/cell.
- Data cell count.
- Pilot count.
- Complementary cell count.
- Selected resource count.
- Planned coded-bit capacity.

Distinguish full-profile capacity from selected-grant capacity.

Do not show fabricated capacity estimates.

---

# 15. Layout and Responsiveness

The initial mockup is a wide desktop layout.

The actual application must support smaller screens and normal window resizing.

Recommended approach:

- Full-width frequency/profile overview.
- Resizable group editor and resource-grid area.
- Collapsible summary panels.
- Scrollable/zoomable plots.
- No excessive horizontal scrolling of the entire dialog.
- Readable labels at ordinary desktop scaling.
- High-DPI support.

Avoid forcing the entire channel into a tiny static viewport.

The designer should scale its representations based on available screen space.

Use bounded rendering and viewport-based resource requests.

Do not request or render an unlimited full-resolution grid.

The current resource-grid API limits the number of cells per query; preserve its bounded-work policies.

---

# 16. Theme and Visual Consistency

Use the existing MERLIN/OSCAR-family color scheme.

Recommended color direction:

- Deep navy for the primary background.
- Blue for major PHY data regions.
- Teal/cyan for active selections.
- Muted gray for unavailable resources.
- Distinct hatch patterns for excluded regions.
- Clearly distinguishable pilot markers.

The colors are presentation conventions, not scientific metadata.

Provide light and dark theme support.

Ensure readability and accessible contrast.

Keep text sizes and line spacing practical for engineering use.

Avoid gratuitous animations.

Do not introduce excessive glow effects that reduce chart clarity.

---

# 17. UI Component Organization

Do not implement the entire designer in one QML file.

Evaluate a structure along these lines:

```text
apps/qt/qml/upstream/profiles/
    BurstProfileDesignerDialog.qml
    ProfileHeader.qml
    ProfileOverview.qml
    ProfileGroupStrip.qml
    ProfileGroupEditor.qml
    ProfileFrequencyView.qml
    ProfileSummary.qml
    ProfileValidationPanel.qml
    ProfileJsonDiffDialog.qml
```

These are suggested component boundaries.

Adapt them to the existing project architecture.

Share common plot and selection components where appropriate.

Keep scientific calculations in Rust.

Keep QML models and presentation ownership bounded according to existing application conventions.

---

# 18. Rust Backend Integration

Review the existing upstream workbench draft implementation.

The current design uses:

- Frozen field bindings.
- Session token.
- Configuration generation.
- Exact string transport for numeric inputs.
- Candidate merging.
- Full backend validation.
- Atomic acceptance.
- Stale-draft rejection.

Retain this lifecycle.

If necessary, introduce a dedicated IUC Designer adapter that provides graphical metadata without weakening the existing draft contract.

Prefer an API that supplies an immutable presentation snapshot containing:

```text
Preset identity
IUC identity
Channel metadata
Profile groups
Logical minislot ranges
Physical resource mapping
Supported edit choices
Candidate validation state
Resource-preview identity
```

This is a conceptual interface, not an instruction to duplicate resource-planning data structures.

All metadata must be generated from existing authoritative Rust owners.

Do not expose raw internal pointers or unstable implementation-specific object identities to QML.

---

# 19. Testing and Acceptance

## Configuration tests

Verify:

- 25 kHz configuration loads.
- 50 kHz configuration loads.
- Multiple existing IUCs are selectable.
- Profile groups retain correct order.
- Changing modulation index updates the candidate correctly.
- Changing pilot pattern updates the candidate correctly.
- Changing additional minislots updates the candidate correctly.
- Invalid values are rejected.
- Unrelated source data remains unchanged.
- Cancel leaves accepted state unchanged.
- Save/reload preserves accepted scientific values.

## Graphical tests

Verify:

- Full-channel overview.
- Group boundaries.
- Group selection.
- Detail zoom and pan.
- Frequency-axis labeling.
- Excluded/unused region rendering.
- Selected group configuration synchronization.
- Resource-grid preview.
- Cell metadata inspection.
- Invalid candidate diagnostics.
- Light/dark themes.
- Window resizing and high-DPI behavior.

## Lifecycle tests

Verify:

- Apply waits for native acceptance.
- Rejected Apply preserves the draft.
- Stale candidates cannot overwrite current state.
- Cancellation is scoped to the correct draft.
- No simulation state advances during inspection.
- No unrelated workbench or direction state changes.

## Regression tests

Run the existing:

- Upstream configuration tests.
- Upstream resource-grid tests.
- Qt draft tests.
- Upstream workbench tests.
- Relevant Rust integration tests.

The existing downstream functionality must remain unaffected.

### Scientific acceptance

UI tests alone do not establish PHY correctness.

Validate candidate resource plans using Rust tests and existing normative DOCSIS fixtures.

---

# 20. Scope Boundaries

Phase 1 must not include:

- Redesigning UCD.
- Redesigning MAP.
- Changing DOCSIS PHY coding rules.
- Changing interleaving algorithms.
- Implementing new pilot patterns.
- Modifying the LDPC engine.
- Adding new IUC definitions.
- Adding arbitrary per-carrier modulation painting.
- Implementing a new CMTS scheduler.
- Replacing the configuration JSON schema.
- Redesigning the entire upstream workbench.
- Adding a new frontend framework.

Do not change the scientific engine merely to make the presentation simpler.

If the desired UI interaction is not supported by the underlying source model, identify the gap explicitly.

---

# 21. Future Phase 2 — UCD Designer

This phase is planning context only.

Eventually, the UCD block should become a channel-frequency designer.

It should visually represent:

- Channel frequency span.
- FFT numerology.
- Subcarrier spacing.
- Carrier-zero reference.
- Excluded bands.
- Unused bands.
- Active data regions.
- Cyclic prefix.
- Rolloff.
- Frame-symbol configuration.

Changing UCD parameters can invalidate IUC groups and grant allocations.

Therefore, future UCD editing must trigger authoritative downstream dependency validation.

Do not implement this during Phase 1.

---

# 22. Future Phase 3 — MAP / Grant Designer

This is also planning context only.

Eventually, the MAP block should become a graphical time/frequency scheduling editor.

Show:

- Physical frame timing.
- OFDMA symbol intervals.
- Grant identity.
- Selected IUC.
- Assigned minislots.
- Actual scheduled resource extent.
- Relevant SID associations.
- Represented MAP/probe metadata where supported.

A future visualization might use:

- Horizontal axis: time / frames.
- Vertical axis: frequency / minislots.
- Colored regions: grant allocations.

However, MERLIN's current synthetic grant representation must remain distinct from complete serialized DOCSIS MAP messages.

Do not implement a full MAC scheduler.

Do not implement Phase 3 yet.

---

# 23. Development Process

Follow the repository's existing agent instructions, development procedures, and documentation requirements.

All development resources must remain project-local unless explicitly approved.

Use existing approved Qt and Rust tooling.

Avoid downloading or installing unrelated global dependencies.

Preserve applicable license boundaries, including the GPL-3.0-only Qt application and Apache-2.0 scientific libraries.

Do not make unrelated architectural changes.

Do not produce a monolithic QML implementation.

Update architecture, requirements, checklist, user documentation, examples and test records where appropriate.

Do not mark any requirement complete without implementation and verification evidence.

---

# 24. Required Initial Deliverables

Before coding, provide a design review containing:

1. Current implementation assessment.
2. Actual IUC/profile JSON field mapping.
3. Proposed full-channel designer layout.
4. Wireframe showing the complete UI.
5. Proposed interaction model.
6. Logical group-to-physical-frequency mapping approach.
7. Reuse plan for the current Rust resource-grid API.
8. Candidate-preview API assessment.
9. Draft and validation lifecycle.
10. Component/module breakdown.
11. Detailed test plan.
12. Implementation milestones.
13. Risks and explicit unsupported operations.

The initial wireframe must demonstrate the difference between the abbreviated example and a real, full-bandwidth OFDMA channel.

If physical-frequency metadata is unavailable, the design must show how that limitation is represented without inventing RF coordinates.

### Suggested milestones

**IUC-UI-01 — Design and source mapping**

Review source structures and create the approved UI architecture.

**IUC-UI-02 — Read-only graphical profile view**

Render the current accepted IUC groups and full channel using Rust-provided data.

**IUC-UI-03 — Group selection and editing**

Enable supported edits to existing groups.

**IUC-UI-04 — Candidate validation and preview**

Integrate Rust-backed candidate resource planning without mutating accepted state.

**IUC-UI-05 — JSON diff and transaction lifecycle**

Complete Apply, Cancel, stale-draft handling and source-preservation behavior.

**IUC-UI-06 — Validation, testing and documentation**

Run the focused acceptance suite and update the repository documentation.

Each milestone must have its own measurable acceptance criteria.

Do not start the next milestone until the current milestone is verified.

---

# Final Objective

Transform MERLIN's IUC / Burst Profiles configuration from a generic JSON-field editor into a scientifically accurate, visual DOCSIS OFDMA modulation-profile designer.

The engineer should be able to:

**Select an IUC → visualize its modulation groups across the configured frequency resources → edit a group → inspect the resulting resource plan → validate → Apply.**

The editor must remain faithful to the existing source configuration and DOCSIS PHY behavior.

The full OFDMA channel must be represented correctly, even though the initial visual mockup shows only eight minislots.

**Start with a thorough repository inspection and design proposal. Do not begin implementation until the first design review is complete.**