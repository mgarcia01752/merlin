# Example layout validation

All eleven moved JSON inputs and the sample message retain their original SHA-256
hashes. Measurement captures/provenance are untouched. No old references to the
moved `examples/FILENAME.json` or `examples/payloads/` paths remain in tracked
source, commands or documentation. Dynamic CLI fixture roots were updated too.

- All 20 packaging tests pass: desktop examples exclude `cli/`, while the CLI
  package retains `examples/cli/awgn.json` and complete workbench resources.
- All 23 standalone CLI tests and 6 focused Rust document/modulation/public-path
  tests pass against the moved examples.
- Seven SDK/development-tool tests pass. The CLI's native smoke exercises the
  moved AWGN request with output/no-clobber checks.
- The latest Linux Qt executable is rebuilt; the focused native input-file test
  checks the moved sample payload. Previous MSI validation includes 75 adapter
  Rust tests, 68 QML checks and Qt Clippy/formatting.
- Example-index, CLI README and shared-measurement README links resolve. The CLI
  README lists each request/settings file, its use case, command and sample output
  behavior. Rust formatting, workflow checks and release skill validation pass.
- Current MSI authoring against real public data/notices excludes the CLI folder
  and passes local structural WiX validation. Full Windows MSI compilation and
  installed lifecycle remain pending native CI, as recorded in the MSI feature.

See [design](design.md), [CLI README](../../../../examples/cli/README.md) and
[MSI validation](../windows-desktop/validation.md).

## Measurement collections

[EXAMPLES-01](../../checklist.md#task-examples-01) · [Migration map](design.md#measurement-collections).

At baseline `ef19fc5c` the tree held 77 tracked files. All 11 binaries, ten literal hex vectors, eleven standalone channel requests and four license/notice files retained their exact bytes. In total, 68 non-README files matched the original Git blobs. The remaining non-README file changed only its relative `base_source` pointer. The eight original READMEs were migrated. The single-channel decoded hashes, stress and generated binary hashes, width source paths and import-manifest siblings resolved. All 38 saved workbench documents matched their original Git blobs. The relocated example paths do change external scripts that named the old checkout directories. The [path map](design.md#measurement-collections) covers these callers.

The notch example's derived channel-estimation provenance now names the current source path. Its enclosing inventory records the changed sidecar length and SHA-256. Downstream single/multi project provenance now resolves from the actual bundle directory. Source-capture hashes, original timestamps, vectors, and immutable execution receipts were preserved. No private captures or build outputs were added.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test channel_widths --test measurement_imports -p ofdm-fec-cli --test pnm_import -p pnm-input --test directional_workbench_examples --test upstream_synthetic_rxmer --test upstream_rxmer_design --test workbench --example full_width_iuc_inputs` — exit 0 — 40 tests passed, including all eight width/profile CLI combinations and independent regeneration of both full-width PNM binaries. The separately opt-in exhaustive downstream profile sweep was outside this path-only change.

Executed: `python3 tools/testing/ofcfg_cli_examples.py --cli target/debug/ofdm-fec --output local/measurement-layout/ofcfg-cli-current` — exit 0 — the freshly built CLI exercised all 62 classified upstream inputs. The downstream single-channel CLI import and measured run compared 3,614,928 bits with zero errors.

Executed: `PYTHONPATH=tools/packaging python3 -m unittest test_desktop test_packaging` — exit 0 — 14 tests passed. Both staging paths compared every public measurement file byte-for-byte. Only the CLI staging tree included the eleven standalone channel requests. The staged workbench inventory included the combined project. Git checkout with automatic CRLF conversion preserved representative workbench, measurement and moved JSON request bytes.

Executed: `PYTHONPATH=tools/validation python3 -m unittest test_ofcfg_examples` — exit 0 — three independent upstream discovery and association checks passed. The live inventory includes the directional READMEs, selectable full-width masters, Pre-Eq companions and their standalone client consumers.

Executed: `python -m unittest test_measurement_preview test_profile_capture test_upstream_rxmer_design test_upstream_synthetic_rxmer test_full_width_workbenches` — exit 0 — 19 native Python tests passed with four freshly generated Rust reference sets. The Rust and installed-Python Designer examples each loaded the relocated file and completed all four captured profiles.

Executed: `scripts/cargo-local.sh test --locked --manifest-path apps/qt/Cargo.toml upstream::workbench::project::tests` — exit 0 — 11 upstream Qt adapter tests passed, including Open, Save As, reopen and run. The corresponding downstream project-file suite passed four tests. The release-mode Qt application was rebuilt. Workspace all-target compilation, workspace and Qt formatting, and warnings-denied Clippy passed. No native DEB/MSI installation, hosted CI, or full scientific regression was run.

Executed: `python3 tools/validation/feature_documentation.py --arc-base ef19fc5c` — exit 0 — the historical ARC range and 13,878 Markdown links passed. The integration traceability check and all 55 traceability unit tests passed. Old collection spellings remain in the migration map, original design/validation history and immutable receipts. Current consumer paths resolve without aliases.
