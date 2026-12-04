# Standalone upstream API acceptance

[Architecture](../../../architecture.md#full-width-upstream-workbench-experiment) · [Requirement](../../../requirements.md#req-api-us-thirdparty-01) · [Official task](../../checklist.md#task-api-us-thirdparty-01) · [Earlier desktop evidence](full-width-validation.md)

**Revision 2026-12-02.** The earlier full-width milestone deferred independent consumer acceptance. Reuse the public upstream configuration, measured association, execution policy, Project and immutable receiver report. The external Rust example depends on the public facade; the Python example imports the installed native module. The examples build a session from independent configuration inputs or open a self-contained saved file without changing it. Compare receiver evidence with the retained native Qt runs. Report actual executions, units, scope and unsupported outcomes here.

## Independent consumption and evidence

Validation ran on Ubuntu 22.04.5 x86-64 using Rust/Cargo 1.85.1 and CPython 3.10. The scientific revision was `aed0e3f671e55c597f0f3f8300d6140ce7bbea91`. The only runtime package change during acceptance was adding the already registered `MeasuredExperiment` to Python’s public export list. [Consumer guide and field ownership](../../../user/api/third-party-upstream.md) · [Result and artifact checksums](third-party-results.json)

The [standalone Cargo package](../../../../examples/api/third-party-upstream-rust/Cargo.toml) and [installed Python client](../../../../examples/api/python/run_third_party_upstream.py) each executed the programmatic and saved paths for IUCs 9–13 at 25 and 50 kHz. Four results per case give 40 full simulations, each at 8,388,608 meaningful bits. Saved runs opened each master with IUC 9 and the individual projects for IUCs 10–13, without any override. Both masters match their individual IUC 9 projects byte-for-byte. The final wheel also executed both individual IUC 9 files and independently constructed the two IUC 13 simulations. All four final-wheel runs reproduced their matching Rust result.

The independent Basic recipes feed half-open physical center bounds, five loading/pilot groups and a selected synthetic CM assignment to the native builder. The measurement request goes through the real Rust CCAP-OSSI encoder and must reproduce the published PNM file. Firmware, network access, a running Qt process and a separately imported measurement are unnecessary to execute the saved path. The Rust and Python clients both consumed the accepted input using their own public interfaces. Neither client read the desktop evidence. The separate [reconciler](../../../../tools/validation/third_party_upstream_evidence.py) subsequently compared their results with the retained native desktop raw per-carrier reports. These are earlier executed Qt runs, keyed by master and executable SHA-256; they were not rerun for this headless milestone.

| Spacing (kHz) | IUC | Grants | Compared bits | Bit errors | UFEC | Maximum difference from Qt receiver MER (dB) |
|---:|---:|---:|---:|---:|---:|---:|
| 25 | 9 | 39 | 8,388,608 | 186,637 | 585 | 0.0 |
| 25 | 10 | 43 | 8,388,608 | 58,777 | 645 | 0.0 |
| 25 | 11 | 48 | 8,388,608 | 6,702 | 621 | 0.0 |
| 25 | 12 | 54 | 8,388,608 | 295 | 209 | 0.0 |
| 25 | 13 | 109 | 8,388,608 | 0 | 0 | 0.0 |
| 50 | 9 | 81 | 8,388,608 | 185,777 | 648 | 0.0 |
| 50 | 10 | 89 | 8,388,608 | 56,962 | 712 | 0.0 |
| 50 | 11 | 99 | 8,388,608 | 5,614 | 495 | 0.0 |
| 50 | 12 | 112 | 8,388,608 | 210 | 214 | 0.0 |
| 50 | 13 | 229 | 8,388,608 | 0 | 0 | 0.0 |

Each comparison checked configuration and measurement identity (including original plan bytes and embedded PNM), requested and actual schedule, physical timing, retained-observation budgets, source verification and BER, FEC partition and the complete LDPC iteration histogram. All 4,096/2,048 projection rows matched between headless consumers, including missing states and configured reference. Native Qt independently exposed the 3,792/1,896 represented carrier centers. Every allocated-row modulation, pilot identity, pair count, configured reading and receiver MER matched. The allowed absolute Qt MER serialization difference was 1e−12 dB; observed maximum was zero. Native energy and MER serialization comparisons admit 1e−14 relative or absolute error; physical identity, counts, provenance, input values and categorical outcomes require equality. Per-process identifiers and active elapsed milliseconds were excluded. High-order errors are measured receiver outcomes.

Both consumers additionally opened a Qt-saved Designer edit at 50 kHz/IUC 13 and executed its saved 512 KiB policy. All 1,896 configured carrier readings agreed with the previously exported edited measurement (SHA-256 `e4446c0e6f8d35fe1c65b97ee8f019e5cca6dde291e8f75e663a79e046dbcca8`), both preserved the original PNM provenance and compared 4,194,304 bits with zero errors. [Original and edited capture evidence](../upstream-synthetic-rxmer/design.md#configured-export-validation)

## Reproduction

Use the documented [installation and standalone example commands](../../../user/api/third-party-upstream.md). Build the optimized external consumer with its own lockfile. For a fresh wheel from source, activate the supported project Rust toolchain and a Maturin 1.8.3 build environment, then use a new output directory and isolated CPython environment. A separate Cargo consumer build used a fresh target and a prepopulated, locked registry cache.

```bash
maturin build --manifest-path bindings/python/Cargo.toml --release --locked \
  --interpreter /usr/bin/python3 --out local/third-party-upstream/final-wheels
python3 -m venv local/third-party-upstream/final-venv
local/third-party-upstream/final-venv/bin/python -I -m pip --isolated install \
  --no-deps --no-index local/third-party-upstream/final-wheels/*.whl
```

For a new matrix, replace the two output paths below with new paths. Set the Rust executable path to the actual build output. The collector requires ten complete native Qt receiver reports from the existing [master selector validation](full-width-validation.md); its input argument is the directory containing `verified-25khz` and `verified-50khz`.

```bash
python3 tools/validation/third_party_upstream_runs.py \
  docs/development/local/third-party-upstream-repeat \
  --rust examples/api/third-party-upstream-rust/target/release/merlin-upstream-consumer \
  --python local/third-party-upstream/final-venv/bin/python --workers 4
python3 tools/validation/third_party_upstream_evidence.py \
  docs/development/local/third-party-upstream-repeat \
  docs/development/local/ui-review/iuc-selection \
  docs/development/local/third-party-upstream-repeat/results.json
```

The release Rust consumer used for the matrix had SHA-256 `023c73cbb64e47eb6f9413c7aec159f3316d1d8d88917cbe71baf555cab9f75a`. The isolated consumer build copied its source and lockfile outside the MERLIN workspace, set its explicit facade path, ran `cargo metadata --offline --locked --format-version 1` and `cargo build --release --offline --locked`, then ran both modes outside the source tree. Its three direct dependencies were `merlin`, `serde` and `serde_json`; its dependency graph contained no Qt or Python libraries. This validates a source dependency, not a crates.io publication.

The native matrix used wheel SHA-256 `1d28a1b2feca6ee3180d0517fae983bfcd381ad8a38c60d8efb3e844daea1e1f`. An installed-stub regression caught an omitted `__all__` entry for `MeasuredExperiment`. The rebuilt and freshly installed final wheel had SHA-256 `ab295f2c4142606824c32f7d4dd2cc17e03d17263c931d218dba680eb2801e54`. Comparing every uncompressed archive member found changes only in `merlin/upstream.py` and wheel `RECORD`. The native extension had SHA-256 `05dab14dd562a04fb73018da38d84836699bd84a946fd3f9210a357aa8a9f0dc` in both. The corrected wheel’s isolated imports, compiled signatures, type declarations, both workflows and complete scoped Python regressions passed.

## Additional checks

| Executed validation | Outcome |
|---|---|
| `scripts/cargo-local.sh test -p docsis-ofdma -p pnm-input -p merlin --features merlin/native-input --release --locked -- --test-threads=2` | 392 passed, two opt-in checks ignored. Includes waveform, measured admission, Pre-Eq, immutable projections, finite payloads, lifecycle and project tests. |
| `scripts/cargo-local.sh test --release --locked -p pnm-input --example full_width_iuc_inputs` | 3 passed. Both independently generated PNM files and all ten individual project admissions verified. |
| `scripts/cargo-local.sh test --release --locked -p docsis-ofdm-fec --features high-level-api --test public_paths` | 2 passed; legacy downstream imports exercised. |
| Installed-wheel unittest modules (below) | 43 passed in the final environment. Included three [third-party acceptance tests](../../../../bindings/python/tests/test_third_party_upstream.py). The three consumer tests also passed after bounding example file reads. |
| `python3 -m unittest discover -s tools/release -p 'test_*.py'` and `python3 -m unittest discover -s tools/git/tests -p test_release.py` | 5 and 36 tests passed. The release helper updates the standalone consumer lock’s local engine dependency versions on future releases. |
| External Rust fmt, Clippy with warnings denied; workspace fmt and facade Clippy with native inputs | Passed. The branch retains the existing saved schemas, API signatures and simulation behavior. The Python documentation build with Sphinx warnings as errors covered 205 imports. |

For the scoped Python regression run, the existing Rust reference examples and their argument lists are in [the native API test runner](../../../../tools/testing/native_api.py). The run regenerated `PROJECT`, `REFERENCE`, `DOCUMENT`, `SYNTHETIC`, `MEASUREMENTS`, `CAPTURES`, `CAPTURES25`, `IUC_PERFORMANCE`, `RESOURCE_GRID` and `RECOVERY` using release-mode Cargo. The `api_options` and `project_configuration_edits` targets emitted the corresponding Rust reference files. With these environment variables set as in the runner and the installed interpreter on PATH, the executed unittest module list was:

```bash
python -I -c 'import sys, unittest; sys.path.insert(0, sys.argv.pop(1)); unittest.main(module=None)' \
  bindings/python/tests -v test_full_width_workbenches test_third_party_upstream \
  test_upstream_iuc_performance test_upstream_execution_policy test_upstream_options \
  test_project test_project_configuration_edits test_upstream_measured test_loaded_rxmer_design \
  test_configured_rxmer_export test_upstream_experiment test_upstream_operations
```

Invalid IUC, wrong-direction project, mismatched measurement, missing files and resource limits produced errors. Invalid replacement preserved the earlier accepted state. Idle sessions, independent sessions, pause/resume, busy rejection, cancellation, retained partial and zero-comparison results, repeated execution, source edits and retained copies after session disposal were exercised. Integer counters, missing values, BER denominators and encoder/receiver boundaries remain Rust-owned.

Raw client reports, corrected-wheel runs, edited-project comparison and external-build evidence are retained under `docs/development/local/third-party-upstream/`; tool logs, wheel archive and installation receipts are under `local/third-party-upstream/`. The [case checksums](third-party-results.json) are tracked. This acceptance covers standalone Ubuntu x86-64 use. Windows/macOS execution and external modem interoperability were not exercised. Single selected-IUC experiments and separate DS/US projects retain their existing scope.

The compiler and installed-package reconciliation records the pilot-pattern, configured/edited RxMER and IUC Performance operations that were present in the adapters and documented in the earlier feature guides. Its 23 focused Rust and 12 installed Python checks include a new regression for a native model’s edited source, missing carriers, unaffected second source, stale edits and preserved playback. [Machine-readable operation evidence](third-party-operations.json) · [Compatibility matrix](../high-level-api/compatibility-matrix.md#third-party-upstream-acceptance).

The complete checker passed with the fresh Rust compiler inventory, the corrected installed-wheel inventory and all 58 linked execution receipts: 692 Rust operation rows, 651 native Python operation rows, 122 directional/common class and alias exports and two module functions. This inventory explicitly identifies the two Rust-only expanded-document reselection helpers. Both client workflows use the existing language-appropriate public operations. The ARC functional-range audit from `aed0e3f6` and the integration traceability checks passed. Local acceptance evidence is complete. **User implementation review is required.**

## Effective retention options

[API-US-THIRDPARTY-01](../../checklist.md#task-api-us-thirdparty-01) · [REQ-API-US-THIRDPARTY-01](../../../requirements.md#req-api-us-thirdparty-01). In both full-width rasters the five individual saved projects and the corresponding master project use an effective observation budget of 36,864 points. The original measured configuration embeds its original tap budget. The standalone Rust and Python clients already distinguish the source document from the effective experiment options. Their two option fixtures now carry the saved settings. Original measured data, grids and outcome comparisons are preserved.

Executed: `python -I -m unittest discover -s bindings/python/tests -p test_third_party_upstream.py -v` — exit 0 — three installed-wheel tests passed, including complete independent result and provenance equality for the 25 kHz IUC 9 and 50 kHz IUC 13 non-byte-aligned runs.

Executed: `scripts/cargo-local.sh build --release --locked --manifest-path examples/api/third-party-upstream-rust/Cargo.toml --target-dir target` — exit 0 — the independent Rust consumer compiled with its restored mapper build dependencies and shared DSP serialization edge. Existing registry versions and checksums were preserved.
