# OFDMA implementation and validation

## Basic builder and projects

[OFCFG-M3](../../checklist.md#task-ofcfg-m3) implements
[the M2 contract](m2-contract.md) for ordinary DOCSIS 3.1 scheduled upstream data.

| Local master revision | Component | Requirements and executed validation |
| --- | --- | --- |
| `d32b3d8f` | Continuous execution authorization | OFCFG-M2 approval, REQ-OFCFG-09. Reciprocal milestone/requirement/evidence audit passed. |
| `3856bd2c` | Shared slot geometry and pilot family | REQ-OFCFG-03/04. Twelve canonical configuration and pilot tests, formatting and crate Clippy passed. |
| `4a6fa5fb` | Basic parser, template and physical profile inspection | REQ-OFCFG-02/03/04/05/06/10. Twenty-seven native grid, configuration, pilot, waveform and builder tests passed, including both spacings, Table 31 and the negative vectors. Crate formatting and all-target Clippy passed. |
| `1a5db6b0` | Atomic Apply, Advanced edits, original reconstruction and native Qt project I/O | REQ-OFCFG-02/06. Five schema-4 Rust tests passed. The legacy project and configuration-edit suites passed all ten cases. Three Qt model tests passed, including Basic Load, Advanced edit, Save and reopen, canonical options preservation through a run, and atomic rejection. The original-storage budget test passed. OFDMA and PNM all-target Clippy, workspace formatting and the Qt dependency boundary passed. |

The independent vector sources and CableLabs clause links remain in the
[compliance record](compliance.md). The [milestone matrix](validation.md#requirement-to-evidence-matrix)
owns integrated status. Separate consumer and graphical gates use the repository’s
[testing strategy](../unified-qt-workbench/testing-strategy.md).


The native Python and CLI changes are in `2d4aad66`. The installed CPython
3.10 Linux wheel (SHA-256 `a593cc247b1aeddabda893662db1a4ff7b82f2ba47113a5b2c91457d0339fa72`)
passed all four Basic consumer tests. The CLI passed 15 Basic, dispatch and
existing upstream cases. The two numerical vectors recovered 46,728 and 21,840
source bits at 25 and 50 kHz with zero errors. Tests compared canonical output,
profile inspection, structured rejection, installed API behavior, and native
waveform/verification results. The independent [physical-boundary cases](../../../../crates/ofdma/tests/basic_geometry.rs)
in `897e6e83` cover FFT ends, width thresholds, masks across holes and
underfilled grants. The full OFDMA crate run exercised 173 tests successfully.
Its explicitly ignored host transform benchmark measures performance separately.
See [builder vectors](../../../../crates/ofdma/tests/basic_configuration.rs),
[CLI tests](../../../../crates/cli/tests/basic_ofdma.rs),
[installed Python tests](../../../../bindings/python/tests/test_upstream_basic.py),
[project round trips](../../../../crates/pnm-input/tests/basic_project.rs) and
[Qt project tests](../../../../apps/qt/src/upstream/workbench/saved_draft_policy_tests.rs).
