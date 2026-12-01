# MERLIN — Master Development Prompt
## Simplified DOCSIS OFDMA Configuration, Graphical UI, Specification Compliance, and Multi-Agent Development

**Repository:** https://github.com/mgarcia01752/merlin

**Project:** MERLIN — Modulation, Encoding, Reception, Link Impairments & Noise

**Objective:** Simplify the DOCSIS upstream OFDMA configuration workflow while preserving the scientific fidelity of MERLIN's waveform-level PHY simulation.

**Execution model:** Coordinated multi-agent development with mandatory architecture, requirements, checklist, implementation, and validation traceability.

---

# 1. Executive Direction

MERLIN is a Rust-based DOCSIS 3.1/4.0 PHY simulator with a native Qt/QML workbench, Rust API, and Python bindings.

Its upstream OFDMA capabilities simulate a cable modem transmitter, an impaired upstream channel, and a CMTS receiver.

The current configuration process exposes too many internal DOCSIS parameters directly to the user.

We want to simplify the normal engineering workflow.

**An engineer should be able to load a small, CMTS-style OFDMA configuration, select an IUC, view the resulting frequency/resource allocation, and run a real OFDMA PHY simulation.**

MERLIN must generate the detailed internal configuration automatically using its authoritative Rust implementation.

The simplification applies to the user interface and configuration input, **not the underlying PHY simulation**.

The simulator must continue to perform:

- Actual upstream LDPC encoding and decoding.
- QAM symbol mapping/demapping.
- DOCSIS OFDMA pilot generation.
- Time/frequency interleaving.
- OFDMA waveform generation.
- Pre-equalization.
- Channel impairment processing.
- CMTS receiver channel estimation and equalization.
- Actual BER, RxMER and FEC measurements.

This remains a **single-CM, single-OFDMA-channel PHY simulator**.

It is not a full CMTS, service-group simulator, or network scheduler.

---

# 2. This Prompt Supersedes Previous UI Work

Earlier Codex work focused on a complex graphical IUC/Burst Profile Designer.

That work was halted because we decided a simpler CMTS-style configuration model would provide a better user experience.

Before making changes:

1. Inspect the current Git branch and status.
2. Identify unfinished or uncommitted work.
3. Review the latest committed `master`.
4. Identify useful code from the halted effort.
5. Preserve valid changes and unrelated work.
6. Do not blindly discard or continue the previous implementation.
7. Do not overwrite work owned by another agent.

**The new direction is a simplified configuration builder with graphical inspection, not a complicated manual PHY configuration editor.**

---

# 3. Mandatory Development Process

All work must follow:

**Architecture → Requirements → Checklist → Implementation → Tests → Validation Evidence**

This is a mandatory engineering workflow.

It must be established before substantial implementation begins.

## 3.1 Architecture

Review the existing architecture:

```text
docs/architecture.md
```

Identify all affected components and document:

- Configuration input ownership.
- Canonical configuration ownership.
- Simplified JSON translation.
- Frequency geometry.
- IUC profile generation.
- Resource planning.
- Synthetic grants.
- Rust/Python API integration.
- Qt presentation architecture.
- Validation boundaries.
- Example compatibility.
- Source provenance.

Preserve existing architecture where possible.

Do not create a second scientific configuration engine.

## 3.2 Requirements

Review:

```text
docs/requirements.md
```

Define testable requirements for the new functionality.

Use existing requirement-ID conventions.

Requirements must define observable behavior rather than simply describe implementation intentions.

Every requirement must reference its architectural basis.

Normative DOCSIS requirements must also reference the applicable specification and section.

## 3.3 Implementation Checklist

Review the existing repository checklist and its naming conventions.

Create detailed checklist items corresponding to every new or modified requirement.

Each item must identify:

- Stable checklist ID.
- Parent requirement ID.
- Component ownership.
- Implementation scope.
- Dependencies.
- Acceptance criteria.
- Required tests.
- Validation evidence.
- Current status.

The checklist must represent the actual development plan.

Do not mark items complete because code was written.

## 3.4 Traceability

Maintain bidirectional traceability:

```text
Architecture
     |
     v
Requirements
     |
     v
Checklist
     |
     v
Implementation
     |
     v
Tests
     |
     v
Validation Evidence
```

Every implementation task must have a corresponding requirement.

Every completed requirement must have evidence.

Every scientific requirement derived from DOCSIS must cite its source.

Maintain a traceability matrix containing:

| Architecture | Requirement | Checklist | Code | Test | Evidence | Status |
|---|---|---|---|---|---|---|

Reuse existing traceability tools and documents where possible.

Do not invent parallel tracking systems if the repository already has suitable conventions.

## 3.5 Completion Rules

A checklist item is complete only when:

1. Implementation is finished.
2. Relevant tests pass.
3. Scientific requirements are verified.
4. Required documentation is updated.
5. Traceability links are valid.
6. Evidence exists.
7. Lead-agent review accepts the work.

UI milestones additionally require actual rendered PNG screenshots and visual review.

A test that only confirms MERLIN can decode its own generated waveform does not independently establish DOCSIS compliance.

---

# 4. Multi-Agent Execution

Use Codex's available multi-agent capabilities wherever supported.

Development resources are available, so maximize useful parallel work without introducing source conflicts.

The lead agent must coordinate specialized agents.

Do not claim to have launched agents that were not actually started.

## Lead Agent — Architecture and Integration

Responsible for:

- Overall planning.
- Existing-code assessment.
- Architecture and requirements.
- Checklist ownership.
- Agent task assignments.
- Shared API contracts.
- Cross-agent integration.
- Integration testing.
- Scientific acceptance.
- Final documentation/status updates.

The lead owns canonical project-level architecture and checklist updates.

## Agent A — DOCSIS Specification Specialist

Responsible for:

- DOCSIS 3.1 PHY verification.
- DOCSIS 4.0 PHY verification.
- Applicable MULPI requirements.
- UCD/IUC/MAP interpretation.
- Modulation-group rules.
- Pilot-pattern validation.
- Minislot and frequency mapping.
- LDPC resource planning.
- Specification traceability.
- Independent normative test expectations.

Use existing repository DOCSIS Agent Skills and pinned reference material.

Do not rely on general model knowledge when normative source evidence is required.

## Agent B — Rust Configuration Builder

Responsible for:

- High-level JSON input schema.
- Typed Rust configuration structures.
- Frequency geometry conversion.
- IUC modulation translation.
- Mixed-modulation profiles.
- Exclusion/unused-band conversion.
- Canonical configuration generation.
- Synthetic grant creation.
- Validation errors.
- Rust API and CLI integration.

Coordinate with Agent A before accepting scientific behavior.

## Agent C — User Examples and Compatibility

Responsible for:

- Inventory of shipped examples.
- Example-format classification.
- Loadability verification.
- Configuration compatibility.
- Saved-workbench compatibility.
- Measured-input compatibility.
- Negative-fixture preservation.
- Regression manifest.
- Example-loading documentation.

This agent may begin independently of the new builder.

## Agent D — Qt/QML User Experience

Responsible for:

- Streamlined OFDMA configuration window.
- Basic and Advanced modes.
- Channel overview.
- Read-only UCD frequency visualization.
- Read-only IUC loading visualization.
- Read-only MAP/grant visualization.
- Theme consistency.
- Actual PNG screenshots.
- GUI interaction tests.

Use Rust-generated scientific data.

Do not implement pilot, minislot, modulation, or carrier calculations in QML.

## Agent E — Independent Test and Validation

Responsible for:

- Specification-based test design.
- Configuration conversion tests.
- Frequency-boundary tests.
- Mixed-modulation tests.
- Pilot/resource-map verification.
- LDPC/FEC regression.
- Rust/Python/CLI equivalence.
- Example-loading regression.
- Qt interaction testing.
- Downstream regression protection.

Avoid modifying implementation code solely to force a test to pass.

## Agent F — Documentation and Agent Skills

Responsible for:

- User guides.
- Simplified JSON documentation.
- Canonical conversion documentation.
- Input examples.
- Development instructions.
- Agent Skills.
- Contribution guidance.
- Architecture and requirement cross-references.

The lead must coordinate any edits to shared canonical documents.

## Agent Ownership Rules

Before work begins:

1. Assign each agent a bounded task.
2. Assign file or directory ownership.
3. Identify dependencies.
4. Define expected outputs.
5. Define acceptance tests.

Use isolated branches/worktrees where supported.

Do not concurrently modify the same file.

Do not allow agents to independently redesign shared APIs.

Integrate completed components in dependency order.

Preserve the project's established Git practices.

Do not create pull requests unless required by repository policy or explicitly requested.

---

# 5. Repository and Source Review

Inspect:

```text
AGENTS.md

docs/architecture.md
docs/requirements.md
docs/development/

crates/ofdma/src/
crates/ofdma/src/configuration/

schemas/upstream-configuration-v1.schema.json

apps/qt/qml/upstream/
apps/qt/src/upstream/workbench/

docs/user/upstream/
docs/user/upstream-workbench.md

examples/cli/upstream/
examples/workbench/upstream/
examples/measurements/upstream/
examples/api/
```

Review existing:

- Public Rust API.
- Python bindings.
- Upstream UCD models.
- IUC burst descriptors.
- MAP representations.
- Configuration admission.
- Modulation-index tables.
- Pilot-pattern definitions.
- Minislot/resource planner.
- ResourceGridSnapshot.
- Qt draft lifecycle.
- Saved project lifecycle.
- Native file loading.
- Existing validation fixtures.

Determine what already works and what must change.

Do not introduce unnecessary parallel implementations.

---

# 6. Configuration Architecture

The existing canonical upstream configuration is:

```json
{
  "format": "merlin.upstream.configuration",
  "schema_version": 1
}
```

This format remains authoritative.

Introduce a smaller user-facing format:

```json
{
  "format": "merlin.ofdma",
  "schema_version": 1
}
```

The new format is a builder input, not a competing scientific representation.

**All simulation execution must continue through the existing canonical Rust engine.**

---

# 7. Proposed Simplified OFDMA JSON

Review this schema proposal and verify its physical and semantic correctness before implementation.

This is an illustrative input, not an already validated executable configuration.

```json
{
  "format": "merlin.ofdma",
  "schema_version": 1,

  "channel": {
    "lower_frequency_hz": 58000000,
    "upper_frequency_hz": 85000000,
    "subcarrier_spacing_khz": 50,
    "symbols_per_frame": 16,
    "cyclic_prefix_samples": 256,
    "rolloff_samples": 128,

    "excluded_bands": [
      {
        "lower_frequency_hz": 64000000,
        "upper_frequency_hz": 65000000
      }
    ],

    "unused_bands": [
      {
        "lower_frequency_hz": 75000000,
        "upper_frequency_hz": 76000000
      }
    ]
  },

  "iuc_profiles": [
    {
      "iuc": 10,
      "default_modulation": "1024qam",
      "default_pilot_pattern": 2,
      "frequency_overrides": []
    },

    {
      "iuc": 11,
      "default_modulation": "1024qam",
      "default_pilot_pattern": 2,
      "frequency_overrides": []
    },

    {
      "iuc": 13,
      "default_modulation": "1024qam",
      "default_pilot_pattern": 2,

      "frequency_overrides": [
        {
          "lower_frequency_hz": 66000000,
          "upper_frequency_hz": 70000000,
          "modulation": "64qam",
          "pilot_pattern": 2
        },
        {
          "lower_frequency_hz": 70000000,
          "upper_frequency_hz": 74000000,
          "modulation": "256qam",
          "pilot_pattern": 2
        }
      ]
    }
  ],

  "simulation": {
    "selected_iuc": 13,
    "frames": 2,
    "grants": 1,
    "minislot_allocation": "all_available",

    "source": {
      "type": "prbs15",
      "seed": 1
    },

    "random_seed": 42
  },

  "pre_equalization": {
    "mode": "unity",
    "capture": null
  },

  "channel_model": {
    "type": "ideal",
    "awgn_snr_db": null,
    "frequency_offset_hz": 0.0,
    "phase_offset_radians": 0.0,
    "delay_samples": 0
  },

  "receiver": {
    "channel_estimation": "pilot_linear",
    "ldpc_max_iterations": 50
  },

  "output": {
    "fec_report": true,
    "rxmer": true,
    "qam_constellation": true,
    "spectrum": true,
    "resource_grid": true
  }
}
```

The builder must map friendly strings to actual supported Rust types and identifiers.

Do not assume `pilot_linear`, modulation strings, or other proposed values match current canonical identifiers directly.

Reject unsupported combinations rather than silently substituting alternate configurations.

---

# 8. Frequency Geometry and Exclusions

MERLIN must handle the complete OFDMA frequency span.

The high-level input uses frequency values in Hz.

Support:

- Lower frequency.
- Upper frequency.
- Subcarrier spacing.
- User-defined excluded bands.
- User-defined unused bands.

Define precise interval semantics for the simplified format.

Prefer half-open intervals:

`[lower_frequency_hz, upper_frequency_hz)`

The canonical configuration currently uses inclusive physical carrier-index ranges.

The Rust builder must perform the conversion accurately.

## Required processing

1. Determine the correct FFT numerology.
2. Resolve physical carrier-zero frequency.
3. Validate channel frequency placement.
4. Generate mandatory DOCSIS guard exclusions.
5. Apply user-defined exclusions.
6. Apply intentionally unused bands.
7. Resolve physical carrier indices.
8. Preserve physical holes.
9. Generate valid minislots.
10. Validate against DOCSIS requirements.
11. Reject unrepresentable or ambiguous ranges.

Do not assume that the requested lower frequency is physical carrier zero.

Do not silently round frequencies.

Do not assume excluded and unused bands have identical PHY semantics.

## Visualization categories

Keep these distinct:

- Active data region.
- Mandatory guard.
- User exclusion.
- Unused region.
- Zero-loaded region.
- Unallocated region.

These categories must remain visible in both the canonical configuration inspection and Qt graphics.

---

# 9. Frequency-Dependent Modulation Within Each IUC

**Mixed modulation within one IUC is mandatory.**

Do not assume all subcarriers use the same modulation order.

Each IUC may define:

- Default modulation.
- Default pilot pattern.
- Multiple frequency-dependent overrides.

Example:

```json
{
  "iuc": 13,
  "default_modulation": "1024qam",
  "default_pilot_pattern": 2,

  "frequency_overrides": [
    {
      "lower_frequency_hz": 60000000,
      "upper_frequency_hz": 65000000,
      "modulation": "64qam",
      "pilot_pattern": 2
    },
    {
      "lower_frequency_hz": 70000000,
      "upper_frequency_hz": 75000000,
      "modulation": "256qam",
      "pilot_pattern": 2
    }
  ]
}
```

## Required behavior

- Multiple configured IUCs.
- Independent modulation assignments per IUC.
- Multiple modulation regions within one IUC.
- Independent pilot pattern per valid region where supported.
- Exact conversion into DOCSIS modulation groups.
- Correct `additional_minislots` semantics.
- Valid physical minislot boundaries.
- Correct treatment of exclusions and holes.
- No unsupported pilot patterns.
- No fabricated modulation indices.
- No silent adjustment of invalid intervals.

Use the existing Rust modulation and resource-planning infrastructure.

The default modulation applies only to eligible resource positions not covered by an override.

Preserve the distinction between configured modulation and actually allocated transmission resources.

---

# 10. Mandatory DOCSIS Specification Verification

**Specification compliance is a release gate.**

Agent A must review authoritative DOCSIS specifications using the repository's pinned references and installed DOCSIS Agent Skills.

Required sources include applicable sections of:

- DOCSIS 3.1 PHY.
- DOCSIS 3.1 MULPI.
- DOCSIS 4.0 PHY.
- DOCSIS 4.0 MULPI.

Where DOCSIS 4.0 delegates requirements to DOCSIS 3.1, preserve that relationship.

Do not invent additional DOCSIS 4.0 behavior.

## Validate

- Channel numerology.
- Frequency placement.
- FFT size.
- Cyclic prefix.
- Rolloff.
- Mandatory guards.
- Excluded bands.
- Unused bands.
- UCD configuration.
- IUC burst descriptors.
- Modulation indices.
- Modulation-group encoding.
- Pilot pattern validity.
- Pilot placement.
- Complementary cells.
- Minislot grouping.
- Resource allocation.
- Interleaving.
- LDPC codeword selection.
- Shortening and padding.
- Synthetic grant timing compatibility.

## Distinguish three categories

### Normative DOCSIS behavior

Required by the specification and implemented accurately.

### CMTS/vendor configuration policy

Configurable behavior chosen by operators or CMTS implementations.

Use explicit user settings or documented simulation templates.

Do not misrepresent vendor policy as a universal DOCSIS requirement.

### MERLIN simulation abstractions

Examples include:

- One CM.
- One upstream channel.
- Synthetic grants.
- No full MAC scheduler.
- No service-group contention.
- No network QoS simulation.

Document these limitations clearly.

## Compliance Matrix

Maintain:

| Behavior | Specification | Rust owner | Test | Evidence |
|---|---|---|---|---|

Every generated PHY setting must have traceable provenance.

A successful MERLIN-to-MERLIN closed loop is necessary but does not independently prove DOCSIS compliance.

Use normative tables, independently calculated expectations, and external reference vectors where available.

If specification evidence is missing, report the limitation.

Do not claim unverified compatibility.

---

# 11. Automatic UCD Generation

The user should not manually configure all UCD fields in Basic mode.

MERLIN must generate a valid UCD-equivalent canonical configuration from:

- Channel frequency span.
- Numerology.
- Prefix/rolloff.
- Frame symbols.
- Exclusion/unused regions.
- Configured IUC profiles.
- Verified template defaults.

The output must pass existing canonical validation.

Keep values not derivable from the input explicitly documented as simulator-selected defaults or required additional inputs.

Do not fabricate real CMTS management-message history or state.

---

# 12. IUC Generation

Generate canonical burst descriptors from simplified IUC definitions.

Support uniform and frequency-dependent modulation.

Translate friendly modulation names into validated DOCSIS indices.

Preserve the authoritative mapping of physical minislots.

Reuse existing code under:

```text
crates/ofdma/src/configuration/
```

Do not independently generate pilot patterns or interleaving in Qt.

The user must be able to inspect the generated IUC profile and resource plan.

---

# 13. Synthetic MAP / Grant Generation

MERLIN does not need a CMTS scheduling engine.

Generate a deterministic, valid synthetic allocation sufficient to transmit one CM's OFDMA burst.

The grant must:

- Reference the selected IUC.
- Use valid available minislots.
- Respect excluded and unused regions.
- Preserve time/frame relationships.
- Support actual FEC/resource planning.
- Be reproducible.

Clearly distinguish a synthetic grant from an actual serialized MAP message.

No multi-CM contention, scheduling-policy engine, or dynamic profile-management state machine is required.

---

# 14. Channel and Pre-Equalization

Preserve the physical model:

- C = CM transmit pre-equalization.
- H = physical upstream channel.
- C×H = effective upstream response.
- Receiver estimate = independently estimated effective response.

Do not infer measured pre-equalization coefficients simply because the CMTS configuration enables pre-equalization.

Support existing admitted modes:

- Unity correction.
- Synthetic correction.
- Measured correction where supported.

Retain existing constraints on measured RxMER, Pre-Eq, and channel-response combinations.

Do not introduce unsupported impairment combinations through the configuration builder.

---

# 15. Streamlined Qt Configuration UI

Replace the normal workflow of editing several independent UCD/IUC/MAP forms with one primary **OFDMA Configuration** workspace.

Proposed layout:

```text
OFDMA Configuration
  |
  +-- Overview
  +-- UCD / Frequency Plan
  +-- IUC / Modulation
  +-- MAP / Resource Allocation
  +-- Advanced / Generated JSON
```

Preserve the main upstream Workbench diagram.

Do not redesign unrelated application areas.

Use the existing MERLIN Qt components, theme palette, and presentation infrastructure.

## Basic Mode

The default mode should expose:

- Channel frequency span.
- Subcarrier spacing.
- Cyclic prefix.
- Rolloff.
- Symbols per frame.
- Available IUCs.
- Selected IUC.
- Simulation frame count.
- Optional channel and Pre-Eq inputs.
- Validation state.
- Run readiness.

The user should not need to manually configure internal DOCSIS parameters.

## Advanced Mode

Retain:

- Canonical JSON loading.
- UCD inspection.
- IUC group inspection.
- Explicit grant configuration where supported.
- Capture inspection.
- Original source metadata.
- Generated canonical JSON.
- Existing supported draft editing.

Preserve accepted-state validation and Apply/Cancel behavior.

---

# 16. Read-Only UCD Frequency Graphic

In Basic mode, UCD should primarily be a read-only scientific visualization.

Display:

- Complete frequency span.
- Actual physical carrier positions.
- Active regions.
- Mandatory guards.
- User exclusions.
- Unused bands.
- FFT numerology.
- Cyclic prefix.
- Rolloff.
- Frame symbols.

Use distinguishable colors and a legend.

Support:

- Zoom.
- Pan.
- Fit channel.
- Selection.
- Frequency inspection.
- Carrier-index inspection.
- Tooltips.

Every scientific coordinate must come from Rust.

Do not invent MHz labels when absolute frequency alignment is unavailable.

---

# 17. Read-Only IUC Modulation Graphic

Display the actual configured loading for a selected IUC.

Required:

- IUC selector.
- Default modulation.
- Frequency overrides.
- Actual modulation regions.
- Modulation-group boundaries.
- Pilot patterns.
- Excluded and unused regions.
- Data, complementary and known-pilot resources.

The graph must represent the full channel, not just an abbreviated eight-minislot example.

Do not hardcode colors as scientific meaning.

Use legends and authoritative backend metadata.

The selected IUC must be distinguishable from other configured IUCs.

No per-carrier drawing editor is required in Basic mode.

Advanced graphical editing can be considered later.

---

# 18. Read-Only MAP / Resource Allocation Graphic

Use the existing ResourceGridSnapshot infrastructure.

Show the synthetic grant in time/frequency coordinates.

Recommended axes:

- Horizontal: OFDMA symbol/frame time.
- Vertical: physical carrier frequency or minislot index.

Display:

- Selected IUC.
- Grant identity.
- Frame count.
- Allocated resources.
- Pilot/resource roles.
- Unallocated resources.
- Excluded/unused areas.

The purpose is to show **what MERLIN will transmit, when, and where**.

Do not implement a second resource planner.

Do not make the user manually construct DOCSIS MAP messages.

---

# 19. Configuration Loading and Compatibility

Support both:

1. New simplified `merlin.ofdma` input.
2. Existing canonical `merlin.upstream.configuration` input.

Also preserve existing:

- Saved upstream workbench projects.
- Measured upstream experiments.
- Synthetic RxMER experiments.
- Capture inspection workflows.
- Rust/Python/CLI input support.

Detect the input type accurately.

Do not pass every JSON file through one inappropriate parser.

On successful load:

- Validate input.
- Generate canonical configuration where required.
- Populate graphical views.
- Restore selected IUC.
- Show input readiness.
- Preserve source provenance.
- Enable execution only when scientifically ready.

On failure:

- Preserve the prior accepted state.
- Report the actual error.
- Do not partially apply configuration.

---

# 20. Mandatory User Example Audit

**Every maintained user-facing upstream example must be loadable and inspectable through its documented workflow.**

Audit:

```text
examples/workbench/upstream/
examples/cli/upstream/
examples/measurements/upstream/
examples/api/
```

Also inspect all upstream examples referenced elsewhere in the documentation.

At minimum:

```text
ideal-25khz
ideal-50khz
synthetic-rxmer-25khz
synthetic-rxmer-50khz

us-25khz.json
us-50khz.json
us-synthetic-playback.json
us-controls-inspection.json
```

Include measured upstream experiments and API examples.

## Classification

Classify every example:

- Runnable configuration.
- Saved workbench project.
- Measured experiment.
- Capture fixture.
- Inspection-only example.
- Expected-rejection/negative fixture.
- API-specific example.

Do not rewrite an intentionally unsupported example into a runnable one.

Preserve scientific meaning.

## Required Acceptance

For each runnable example:

1. Load using its documented workflow.
2. Verify scientific admission.
3. Confirm workbench state.
4. Inspect UCD frequency plan.
5. Inspect IUC modulation.
6. Inspect MAP/resource plan.
7. Confirm required input status.
8. Confirm execution readiness.
9. Run a bounded simulation.
10. Inspect receiver RxMER, FEC and verification.

For saved projects, validate Save/Open round-trip behavior.

For negative fixtures, verify their expected rejection.

Create a maintained machine-readable example inventory.

Include expected loader, admission result, and inspection/execution status.

Add automated regression tests so examples cannot silently become unusable.

---

# 21. API Requirements

The simplified builder must not be implemented only in Qt.

Expose the capability through existing public API conventions.

Target:

- Rust.
- Python.
- CLI.
- Qt.
- Compatible AI agents.

Preserve existing public APIs wherever practical.

Do not duplicate scientific logic in Python.

Use Rust as the authoritative configuration and simulation engine.

If a new API contract is required, design it once and expose consistent behavior through all supported interfaces.

---

# 22. Automated Scientific Tests

Test:

- 25 kHz numerology.
- 50 kHz numerology.
- FFT/carrier mapping.
- Frequency alignment.
- Mandatory guards.
- User exclusions.
- Unused bands.
- Invalid intervals.
- Overlapping intervals.
- Uniform IUC modulation.
- Mixed IUC modulation.
- Multiple configured IUCs.
- Pilot-pattern validation.
- Physical minislot grouping.
- Interleaving.
- LDPC resource capacity.
- Shortening and padding.
- Synthetic grant generation.
- Canonical JSON round-trip.
- Actual waveform-level recovery.
- Rust/Python/CLI equivalence.
- Saved project compatibility.
- Existing downstream regression.

Use independent DOCSIS-derived expectations where available.

Do not weaken existing tests to obtain passing results.

---

# 23. Graphical Testing and PNG Review

At each major Qt milestone:

1. Build the actual application or appropriate native test harness.
2. Load a real configuration.
3. Render the implemented UI.
4. Capture PNG screenshots.
5. Inspect for layout and readability.
6. Correct visible issues.
7. Record known limitations.
8. Present the screenshots for review.

Save screenshots inside the repository under:

```text
docs/development/local/ui-review/
```

Suggested names:

```text
ofdma-overview-dark.png
ofdma-overview-light.png
ofdma-ucd-frequency-plan.png
ofdma-iuc-mixed-modulation.png
ofdma-map-allocation.png
ofdma-validation-errors.png
```

Screenshots must use actual application output and real test configuration data.

Do not substitute fabricated mockups for integration evidence.

Use consistent desktop dimensions, preferably 1600×900 or greater.

Stop at major visual-design checkpoints for review before continuing substantial dependent UI work.

---

# 24. Implementation Milestones

Each milestone must have:

- Architecture references.
- Requirement IDs.
- Checklist tasks.
- Assigned agents.
- Acceptance criteria.
- Tests.
- Evidence.
- Lead-agent acceptance.

## M0 — Baseline Review

Inspect:

- Latest repository state.
- Halted work.
- Existing architecture.
- Current requirements/checklist.
- Available components.
- Existing tests.

Produce an ownership and dependency plan.

## M1 — Architecture, Requirements and Traceability

Create or update:

- Approved architecture.
- Requirements.
- Implementation checklist.
- DOCSIS compliance matrix.
- Test strategy.
- Multi-agent ownership.

No substantial implementation before this foundation exists.

## M2 — Simplified JSON Contract

Define:

- High-level input schema.
- Interval semantics.
- Frequency mapping.
- IUC profile rules.
- Generated defaults.
- Canonical conversion.
- Error handling.

Validate against specifications.

## M3 — Rust Configuration Builder

Implement:

- Parsing.
- Frequency geometry.
- Exclusion mapping.
- Mixed-modulation profiles.
- UCD generation.
- Synthetic grant generation.
- Canonical configuration output.
- Native validation.

Run scientific tests.

## M4 — Example Compatibility

Audit all maintained upstream examples.

Fix actual compatibility defects.

Preserve negative fixture semantics.

Add automated example-inventory tests.

## M5 — Simplified Qt Overview

Implement:

- Basic configuration loading.
- Channel overview.
- IUC selection.
- Validation presentation.
- Generated configuration inspection.

Produce dark/light PNGs.

## M6 — UCD Frequency Graphic

Implement read-only frequency visualization.

Verify actual Rust-derived geometry.

## M7 — IUC Modulation Graphic

Implement frequency-dependent modulation visualization.

Validate mixed-QAM and pilot mapping.

## M8 — MAP Allocation Graphic

Implement read-only synthetic grant visualization.

Reuse ResourceGridSnapshot.

## M9 — Integration and Regression

Verify:

- Scientific requirements.
- DOCSIS traceability.
- All user examples.
- Rust/Python/CLI compatibility.
- Qt behavior.
- Saved projects.
- Downstream regression.
- Packaging impact.
- Documentation.
- Agent Skills.
- Actual UI screenshots.

Only then mark the overall effort complete.

---

# 25. Development Status and Checklist Reporting

At every milestone, report:

1. Architecture changes.
2. Requirements addressed.
3. Checklist tasks completed.
4. Tests executed.
5. Tests passed/failed.
6. DOCSIS specification references.
7. Source files modified.
8. Evidence artifacts.
9. UI screenshots where applicable.
10. Remaining limitations.
11. Blocked tasks.
12. Next milestone.

Checklist status must distinguish:

- Not Started.
- In Progress.
- Blocked.
- Implemented — Pending Validation.
- Validated.
- Complete.

Use existing project conventions if they provide equivalent states.

Only the lead agent may approve integrated completion.

Do not reconstruct traceability after implementation; maintain it continuously.

---

# 26. Engineering Constraints

- Preserve existing MERLIN functionality.
- No full CMTS implementation.
- No multi-CM scheduling.
- No service-group simulator.
- No network QoS or AQM.
- No duplicate PHY engine.
- No duplicate resource planner.
- No fabricated pilot patterns.
- No invented LDPC coding behavior.
- No silent frequency adjustments.
- No arbitrary per-carrier loading unsupported by DOCSIS.
- No unrelated large refactors.
- No monolithic source files.
- No unnecessary dependencies.
- No development resources outside approved project-local locations.
- No unauthorized changes to other repositories.
- Preserve Apache-2.0 scientific code boundaries.
- Preserve GPL-3.0-only Qt application boundaries.
- Preserve existing contribution and Git processes.

Scientific calculations belong in Rust.

QML presents validated information.

Python provides access to the same Rust engine.

All configuration, simulation and report APIs should preserve reproducibility.

---

# 27. Immediate Execution Instructions

Begin with **M0 and M1**.

The lead agent should launch independent specialist reviews where supported.

Parallelize:

- DOCSIS specification assessment.
- Existing Rust architecture assessment.
- Example inventory.
- Qt UI assessment.
- Independent test planning.

Before implementing the builder:

1. Reconcile specialist findings.
2. Freeze the initial architecture.
3. Establish testable requirements.
4. Establish checklist tasks.
5. Confirm the shared JSON contract.
6. Define file ownership.
7. Confirm scientific assumptions.
8. Resolve material specification ambiguities.

Then implement incrementally.

Use parallel agents only where file and interface ownership permit safe concurrency.

Do not immediately rewrite all upstream dialogs.

Do not proceed through every milestone without intermediate acceptance.

For Qt changes, stop at the agreed graphical review checkpoints.

---

# Final Acceptance Objective

MERLIN should provide the following user experience:

**Load simple OFDMA JSON → Validate against DOCSIS → Generate canonical PHY configuration → Display full frequency/UCD/IUC/grant maps → Select IUC → Run simulation → Inspect RxMER, LDPC and FEC performance.**

The configuration should be easy for an engineer to understand.

The underlying signal simulation must remain technically faithful to DOCSIS.

All existing user examples must remain usable through their intended workflows.

The project must maintain complete:

**Architecture → Requirements → Checklist → Code → Tests → Evidence**

traceability.

Use multi-agent development to accelerate independent work while keeping one authoritative implementation and one coherent architecture.

**Configuration simplicity is the user-facing objective. PHY correctness, reproducibility, example compatibility, and traceability are mandatory acceptance conditions.**