# OFDMA implementation commits

These local master revisions follow the approved M2 contract at `0378f4ea`. Each entry preserves the complete Git message, including its recorded tests. The [validation matrix](validation.md#requirement-to-evidence-matrix) links each milestone to its architecture, acceptance criteria and detailed results. The M9 acceptance commit can be identified with `git log -1 --format=%H -- docs/development/features/simplified-ofdma/execution-history.md` at the delivered revision.

## d32b3d8f · OFCFG-M3

`d32b3d8f112ba1eccc6584d5472bb4b6d6b193b8` · [OFCFG-M3](../../checklist.md#task-ofcfg-m3) · [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Documentation: Record continuous OFCFG authorization

- Preserve graphical review and scientific gates
- Link the M3 through M9 delivery authorization
- Tests: integration traceability passed
```

## 3856bd2c · OFCFG-M3

`3856bd2c324f3fab28fcf3899e195c7f9c929d08` · [OFCFG-M3](../../checklist.md#task-ofcfg-m3) · [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04)

```text
Feature: Share canonical upstream slot and pilot rules

- Reuse native geometry for Basic OFDMA admission
- Associate partial slots with their physical boundary
- Tests: configuration, UCD, pilot vectors and Clippy
```

## 4a6fa5fb · OFCFG-M3

`4a6fa5fb8b7d7b2cb9adf4735e67c54d50b08ef1` · [OFCFG-M3](../../checklist.md#task-ofcfg-m3) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../../../requirements.md#req-ofcfg-05), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-10](../../../requirements.md#req-ofcfg-10)

```text
Feature: Build native Basic OFDMA configurations
- Admit bounded RF intervals and advertised data profiles
- Project template choices through the canonical engine
- Preserve exact input, profile origins and run policies
- Tests: 27 upstream cases, fmt and all-target Clippy
```

## 1a5db6b0 · OFCFG-M3

`1a5db6b076816a53d3523453ba984af4e7cbf69c` · [OFCFG-M3](../../checklist.md#task-ofcfg-m3) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06)

```text
Feature: Preserve Basic sources across upstream projects
- Restore validated recipe, base and effective settings
- Retain Advanced edits through Qt Save and Open
- Tests: 16 project cases, 3 Qt, Clippy, fmt and trace
```

## 2d4aad66 · OFCFG-M3

`2d4aad66386ee3a38d47fe1b3da96a7fe8de4513` · [OFCFG-M3](../../checklist.md#task-ofcfg-m3) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../../../requirements.md#req-ofcfg-05), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-10](../../../requirements.md#req-ofcfg-10)

```text
Feature: Expose Basic OFDMA in native Python and CLI

- Inspect advertised profiles and export canonical input
- Preserve Basic sources and structured admission errors
- Save and reopen native schema-4 projects after edits
- Tests: 15 CLI and 4 wheel cases, fmt and Clippy
```

## 897e6e83 · OFCFG-M3

`897e6e83b12840fdd8aa23e4475780e3a733e99a` · [OFCFG-M3](../../checklist.md#task-ofcfg-m3) · [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../../../requirements.md#req-ofcfg-05), [REQ-OFCFG-10](../../../requirements.md#req-ofcfg-10)

```text
Feature: Verify Basic OFDMA physical boundaries
- Cover FFT ends, RF limits and frame width transitions
- Check hole-spanning groups and underfilled grants
- Tests: 10 RF, pilot, FEC and interleaving cases
```

## 5d91a68c · OFCFG-M3

`5d91a68ca1a78658d8412b4cb352b2b75596f5cd` · [OFCFG-M3](../../checklist.md#task-ofcfg-m3) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../../../requirements.md#req-ofcfg-05), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-10](../../../requirements.md#req-ofcfg-10)

```text
Documentation: Accept the Basic OFDMA backend milestone
- Trace M3 to native vectors and paired consumer runs
- Record schema-4 and legacy project results
- Tests: OFDMA crate, CLI, wheel, Qt project and trace
```

## a81b9fe1 · OFCFG-M4

`a81b9fe11aee9fc581a7d7cb0a58bf4fa7ca08e5` · [OFCFG-M4](../../checklist.md#task-ofcfg-m4) · [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-07](../../../requirements.md#req-ofcfg-07)

```text
Feature: Ship validated Basic OFDMA workbench examples

- Add uniform and mixed recipes at both spacings
- Preserve the native schema-4 desktop starter
- Check public file routing, packages and Qt Save As
- Tests: 51 CLI inputs, native parity, Qt and packaging
```

## f54d464d · OFCFG-M4

`f54d464de411e7be1c764a2c79951a6567889a35` · [OFCFG-M4](../../checklist.md#task-ofcfg-m4) · [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-07](../../../requirements.md#req-ofcfg-07)

```text
Documentation: Accept the OFDMA example workflows
- Link five Qt project and paired API round trips
- Record CLI inputs and staged bundle checks
- Tests: example catalog, native Qt and integration trace
```

## dd2a9934 · OFCFG-M5

`dd2a9934bc8e65f57a70e68893e93e878af6456c` · [OFCFG-M5](../../checklist.md#task-ofcfg-m5) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08)

```text
Feature: Stage a Basic OFDMA selected IUC edit
- Preserve exact bytes outside the selected IUC token
- Keep explicit CM assignments binding on replacement
- Tests: Basic vectors, selection edits, fmt and Clippy
```

## a0da750c · OFCFG-M5

`a0da750c1490d4abef536f28919e0ea6ee89b1ad` · [OFCFG-M5](../../checklist.md#task-ofcfg-m5) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08)

```text
Feature: Inspect effective upstream profile geometry
- Retain the accepted UCD origin for physical RF labels
- Reuse native profile groups across Basic and Advanced
- Keep unknown alignment and source provenance explicit
- Tests: 22 profile, grid, budget and Basic cases
```

## 72d32ffa · OFCFG-M5

`72d32ffaabfcb5620be295d7118783ae874726de` · [OFCFG-M5](../../checklist.md#task-ofcfg-m5) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08)

```text
Feature: Inspect and select upstream IUCs in Python

- Read effective profile geometry from native sessions
- Stage an admitted IUC while retaining original bytes
- Tests: 6 installed wheel cases, fmt and Clippy
```

## eeced6c8 · OFCFG-M5

`eeced6c8a4db4510a6eae7c0050159b27f23d10f` · [OFCFG-M5](../../checklist.md#task-ofcfg-m5) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Documentation: Trace Basic OFDMA public API operations
- Reconcile compiler and installed native exports
- Link schema-4 and effective-profile acceptance cases
- Tests: 658 Rust rows and 622 native rows verified
```

## 03bf60b7 · OFCFG-M9

`03bf60b792f4a65a22f65017dd95229ec6a67df6` · [OFCFG-M9](../../checklist.md#task-ofcfg-m9) · [REQ-OFCFG-07](../../../requirements.md#req-ofcfg-07), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
BugFix: Exclude development bytecode from native wheels

- Ignore checkout bytecode during Maturin assembly
- Preserve native extension, stubs and dependency notices
- Tests: 8 wheel checks and installed release smoke
```

## 2a6507d8 · OFCFG-M6

`2a6507d8b716f75a3f95047f8fbebf2e0a87e830` · [OFCFG-M6](../../checklist.md#task-ofcfg-m6), [OFCFG-M7](../../checklist.md#task-ofcfg-m7), [OFCFG-M8](../../checklist.md#task-ofcfg-m8) · [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04), [REQ-OFCFG-05](../../../requirements.md#req-ofcfg-05), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Documentation: Add OFDMA graphical acceptance oracles
- Link UCD, IUC and grant views to native fixture results
- Record unknown alignment, zero load and base-grant scope
- Tests: 9 examples, 2 Rust cases and 3 skill checks
```

## ff41e11f · OFCFG-M9

`ff41e11f784bc9258d7c9d67ab49bc239eea9a72` · [OFCFG-M9](../../checklist.md#task-ofcfg-m9) · [REQ-OFCFG-07](../../../requirements.md#req-ofcfg-07), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
BugFix: Keep upstream desktop guide links usable offline

- Link packaged guides to shipped OFDMA inputs
- Check first-run navigation in the delivered payload
- Describe both PHY directions in the Debian package
- Tests: 68 staged guide links and 26 packaging tests
```

## f816fc1b · OFCFG-M5

`f816fc1bdfab850fc2749c4b7b234b9af9b40ca1` · [OFCFG-M5](../../checklist.md#task-ofcfg-m5) · [REQ-OFCFG-02](../../../requirements.md#req-ofcfg-02), [REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Feature: Deliver the Basic and Advanced OFDMA workspace

- Route configuration blocks through native session views
- Preserve draft identity, admission and canonical pages
- Tests: Qt model, QML, Clippy, trace and six real renders
```

## c8d8f5ac · OFCFG-M6

`c8d8f5ace05737f591c750d555879c45ce6773bf` · [OFCFG-M6](../../checklist.md#task-ofcfg-m6) · [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Feature: Show the upstream UCD frequency plan
- Draw native guards, holes and eligible physical bins
- Keep source labels and selections through viewport changes
- Tests: Qt gestures, typed RF and both palette renders
```

## 59234e4c · OFCFG-M6

`59234e4cd31210ea21a708240c4202479ae69c3a` · [OFCFG-M6](../../checklist.md#task-ofcfg-m6) · [REQ-OFCFG-03](../../../requirements.md#req-ofcfg-03), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Feature: Integrate UCD navigation in the OFDMA workspace

- Preserve the viewport across unchanged session polls
- Link real aligned and typed-only RF evidence
- Tests: 33 Qt records, trace and four inspected renders
```

## 0aaae100 · OFCFG-M7

`0aaae10006d4b9504906b3b0478099ec7dba16a9` · [OFCFG-M7](../../checklist.md#task-ofcfg-m7) · [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Feature: Show upstream IUC modulation groups
- Draw native loading spans and preserve physical holes
- Inspect advertised IUCs separately from scheduled cells
- Tests: native profile fixtures and Qt interactions
```

## 2f34a345 · OFCFG-M7

`2f34a3459b6bc2bc73b9b45ed8185663c2d11fdf` · [OFCFG-M7](../../checklist.md#task-ofcfg-m7) · [REQ-OFCFG-04](../../../requirements.md#req-ofcfg-04), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Feature: Integrate upstream burst profile inspection

- Connect independent IUC and scheduled-cell views
- Record mixed, split, zero and pilot evidence
- Tests: profile, workspace, grid, startup and trace
```

## ed61efab · OFCFG-M8

`ed61efab617e91adcf83edde9cdc79cbdef6a184` · [OFCFG-M8](../../checklist.md#task-ofcfg-m8) · [REQ-OFCFG-05](../../../requirements.md#req-ofcfg-05), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Feature: Show UCD context in upstream grant maps
- Keep configured cell roles separate from UCD occupancy
- Label cell bits, frame capacity and base grant scope
- Tests: 34 grid checks with native fixtures and palettes
```

## 0498e008 · OFCFG-M8

`0498e0080980edf4212eef9652fda0f89643e62a` · [OFCFG-M8](../../checklist.md#task-ofcfg-m8) · [REQ-OFCFG-05](../../../requirements.md#req-ofcfg-05), [REQ-OFCFG-08](../../../requirements.md#req-ofcfg-08), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
Feature: Integrate the synthetic MAP allocation view

- Route scheduled grants through the public grid
- Record one-cell timing and base-grant repetition scope
- Tests: 15 Qt model, 58 QML records and three renders
```

## e072799a · OFCFG-M9

`e072799af746350f4e82860ef493d940d10b17be` · [OFCFG-M9](../../checklist.md#task-ofcfg-m9) · [REQ-OFCFG-07](../../../requirements.md#req-ofcfg-07), [REQ-OFCFG-09](../../../requirements.md#req-ofcfg-09)

```text
BugFix: Honor the worker fixture's scientific runtime
- Derive the first profile wait from the admitted request.
- Keep the control and terminal disposal checks bounded.
- Tests: Qt worker completion, Qt fmt and all-target Clippy.
```
