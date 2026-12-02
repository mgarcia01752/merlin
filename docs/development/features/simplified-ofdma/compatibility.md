# Example compatibility and independent acceptance

The [machine-readable inventory](examples.json) records the loader, the expected admission, the inspection, execution and round-trip contract, and the extent of baseline evidence for each file. A group shares those expectations across its explicitly named members. The existing [workbench manifest](../../../../examples/workbench/manifest.json) remains authoritative for delivered project bundles. This inventory adds CLI inputs, measured plans, fixtures and public API examples to the regression scope. Official milestone status belongs to the [developer checklist](../../checklist.md).

## Baseline inventory

At master `546f6563a965ddaf5835dbc34108adcb1874fc31` the inventory identifies 64 distinct tracked example, provenance and API files plus 17 documentation and licensing files. An independent enumeration of all 60 tracked files below the three upstream example directories found a classification for each. Inspection of all 21 Rust/Python source files below `examples/api` identified four upstream or cross-direction programs. The inventory also includes the facade example, all ten standalone OFDMA crate examples, the PNM example consumers and the CLI control reference used by the shared API tests. Vendor examples and test-only fixture builders have separate owners. The user workflows and Rust/Python reference registry provide the discovery paths. [Example index](../../../../examples/README.md) · [CLI](../../../user/upstream/cli.md) · [Native Python](../../../user/python/upstream.md) · [Measurement inputs](../../../user/upstream/measurements.md) · [Native parity registry](../../../../tools/testing/native_api.py)

| Input | Intended path and expected result |
| --- | --- |
| Three executable canonical CLI inputs | Preview discovers real IUCs, then a separate Run produces the resolved plan and recovery report. The 25 kHz IUC 5 source has three groups, including zero loading. The generic 50 kHz IUC 5 source is uniform. |
| Optional MAC controls fixture | Native document inspection and canonical reparse succeed. Executable preview and run reject unsupported controls. Keep the original fixture and error category. |
| Two capture-driven plans | Load through measured admission with explicit association and probe context. Preserve the synthetic captures and measured-plan semantics. |
| Four saved projects | File → Open restores accepted settings while idle. Ideal RxMER is optional, and PRBS verification requires execution. The two synthetic RxMER projects have admitted inputs when opened. The saved six-tap budgets exceed the canonical companion defaults and must survive Save As/Open. |
| Raw UCD, RxMER, Pre-Eq | Select the family inspector. Convert textual hex fixtures to original binary octets before that call. A valid standalone capture does not supply the complete association needed for an executable measured project. |
| RxMER generation, design and provenance | Two plain requests and two design requests generate native binary/sidecar pairs. Preserve synthetic origin, recipe, physical grid, missing samples and byte hashes. The provenance sidecar is inspection data. |
| Rust and Python programs | Run each with its registered package/entry point and documented arguments. Some are passive inspection programs, others execute the PHY or generate fixtures. |

Discriminate by envelope and allowed version before admitting a new source. Both CLI configurations and RxMER generator requests ship under the names `us-25khz.json` and `us-50khz.json`. A saved schema-3 project has `application`, `direction` and `contents` without a top-level `format`. An RxMER provenance file also ends in `.merlin.json`. The extension, filename and successful JSON parsing each provide insufficient information. Preserve the individual documented loader for raw inputs, sidecars, reports and unsupported controls. [Qt loading guide](../../../user/upstream-workbench.md) · [Generator guide](../../../user/upstream/synthetic-rxmer.md)

## Executed M0 checks

These checks used existing project-local binaries and a previously installed native wheel on Linux. They establish the baseline for the current example bytes. New-format admission, new graphics, GUI Save As for each bundle and fresh builds were outside this run. Temporary products used newly created directories inside the checkout.

| Executed check | Result |
| --- | --- |
| Release CLI `upstream preview` and `upstream run` on the three executable CLI inputs | Three previews returned IUCs 5 and 13 without generating a report. Three runs completed with verified source recovery. The 25 kHz input compared 4,216 bits. The 50 kHz and synthetic playback inputs each compared 1,976 bits. All had zero bit errors. |
| `upstream measured` on each complete measured plan | Both passed with zero bit errors and verified source recovery. The 25/50 kHz plans compared 4,216/1,976 bits respectively. |
| Installed native Python `ConfigurationDocument.from_json` on all four CLI documents, followed by canonical reparse | All four preserved original bytes and their typed canonical export was stable on reparse. The controls-only preset remained inspectable. An initial diagnostic comparing original and exported JSON objects exposed canonical materialization of omitted defaults. Exact source bytes and semantic export are distinct assertions. |
| Controls fixture through CLI preview and run | Both exited 1 with `UnsupportedCapability` on `configuration.execution_mode` and created no output. |
| Qt release `--check-workbench` over all four delivered projects | Four exit-zero native admissions. The current M0 check did not render dialogs. |
| Installed native `common.Project.from_file`, `to_json`, write/reopen then `upstream_simulation().run()` on each saved project | Four original documents matched file bytes. All four exports were stable on reparse. Both 25 kHz projects compared 4,216 bits, both 50 kHz projects compared 1,976 bits, with zero errors. |
| CLI `upstream ucd`, `rxmer`, `pre-eq` on standalone fixture binaries, decoded literal hex and workbench companions | 20/20 successful native inspections. Family counts were 5 UCD, 7 RxMER and 8 Pre-Eq. |
| `generate_upstream_rxmer` and installed Python `generate_upstream_rxmer.py` on both plain requests and both designs | Eight successful invocations. Per request, binary bytes and parsed provenance agreed across languages and the provenance digest matched. Both plain outputs also matched the shipped binary and JSON. |
| Installed Python `run_upstream.py` | Completed from the 50 kHz example, comparing 1,976 bits with zero errors. |
| Bundle verification | Each saved project's embedded source matched its source companion and the upstream source file byte for byte. Of 28 per-file provenance records, 26 matched byte counts and SHA-256. The two exceptions were the ideal project README files. |

The cached product identities for reproducing these results were:

| Product | Identifying value |
| --- | --- |
| `target/release/ofdm-fec` | 0.5.1, SHA-256 `943e6145860038f5587ae2feca8d4809f0dbefcfc718ca6bfbff9f8e5903e624` |
| `apps/qt/target/release/merlin-qt` | SHA-256 `e2feb9d24018ade20457af1234f7ef27f68ec2e43f48a1bac1ce3ca5ebe4bb26`, project-local Qt 6.8.3 offscreen for admission |
| `target/release/examples/generate_upstream_rxmer` | SHA-256 `b7b1b338dbcbfcf9c43c38a2c27bd42e42c238911c8122460bf4a87e825afd46` |
| Previously installed `merlin-ofdm` distribution | 0.5.1, native extension SHA-256 `b4cdb4a474e033fc238dc1b95157be627aa8cda5779a06f44b4deec2506d4441` |

Historical receipts include actual Qt model runs and post-run resource-grid, response, QAM, spectrum and FEC observations for all four projects, plus a genuine native Open/Start and PRBS-RX inspection. The initial ideal RxMER state is “Not used”, and PRBS-RX is “Awaiting results” until a run. Historical evidence also records the existing presentation-limit notice. These receipts concern the pre-builder UI and make no claim for new graphics. [Readiness review](../workbench-examples/readiness-review.json) · [Scenario acceptance](../workbench-examples/scenario-acceptance.json) · [Synthetic generation evidence](../upstream-synthetic-rxmer/test-results.json)

## Independent acceptance plan

| Gate | Test and evidence to require |
| --- | --- |
| M2 contract | For each spacing, transcribe independently checkable frequency and group expectations with their pinned clause/table and simulator policy. Specify exact Hz edges, carrier zero, interval convention, inclusive canonical ends, untouched adjacent boundaries, and error fields/categories. Include unknown/kind/version, oversized integer and input-size cases. Compare against fixed expected data authored independently of the builder. |
| M3 conversion | Exercise both ends of the FFT, integer alignment, reversed/empty/overflowing/out-of-channel intervals, overlaps, exclusions, unused bands and active-resource holes. Test default modulation with no overrides, two overrides in one data IUC, two IUCs on the same physical grid, zero-loading and ineligible pattern/minislot transitions. Compare the full generated groups, physical spans, edge pilots/complementary cells, selected grant, interleaving and LDPC capacity/shortening/padding against independent literals and existing scientific vectors. Reject unrepresentable layouts atomically. |
| M3 public consumers | Feed identical simplified bytes and equivalent canonical controls through Rust, installed native Python and CLI. Compare semantic canonical output, planned grant, execution settings, retained original/source provenance, actual codeword outcomes, BER and measured-availability states. Compare errors by structured category and field. Keep process-relative identities out of cross-process equality. |
| M4 example registry and compatibility | Add an automated inventory test that independently enumerates delivered files; enforce unique registered paths, proper loader/class/version, bundle joins against the existing project manifest, source/provenance digests and each expected result. Test the wrong-loader traps described above. Recheck the corrected ideal README records alongside all other packaged bytes. Maintain independently authored positive/negative fixtures for new inputs. |
| M4, M5–M8 user paths | For every runnable source use its documented entry, check admitted settings, selected IUC, exact physical UCD/IUC/grant views when available, readiness and actual bounded RxMER/FEC/PRBS observations. Use each saved project for Save As/reopen with exact input/retention policies. Keep measured projects inspectable on the admitted planes. Failure, Cancel and stale preview must preserve the accepted runnable project. Missing optional input and a valid empty/unavailable result retain their explicit state. |
| M5–M8 visual evidence | Capture the running application on actual 25/50 kHz input at a consistent 1600×900 or larger. Inspect dark/light, readable legend and geometry, clipping, scaling, selection and keyboard/zoom behavior. The lead inspects each rendered milestone before proceeding under the [continuous execution authorization](execution-authorization.md). Screenshots of an existing dialog or a test mock cannot exercise these new workflows. |
| M9 integration | Run complete applicable workspace, Qt/QML, installed Rust/Python parity, CLI, directional projects and packaging at the integration gate. Preserve the downstream selected-profile and incomplete-recovery regression oracles. Compare delivered source/CLI/UI inventories against their package scopes. Record platform, commands, timing, pass/fail, exclusions and evidence in the official record. |

Reuse the existing [canonical document tests](../../../../crates/ofdma/tests/configuration_json.rs), [grant capacity vectors](../../../../crates/ofdma/tests/grant_plan.rs), [pilot vectors](../../../../crates/ofdma/tests/upstream_pilots.rs), [resource grid API tests](../../../../crates/ofdma/tests/api_resource_grid.rs), [CLI parity cases](../../../../crates/cli/tests/upstream.rs) and [measured association tests](../../../../crates/pnm-input/tests/upstream_association.rs). Compare against the scientific expectations and provenance in the [DOCSIS compliance matrix](compliance.md). A paired implementation and a self-recovered waveform are compatibility evidence. Specification claims require their separately sourced numerical expectations.

For save/load and packaging, extend [directional Rust cases](../../../../crates/pnm-input/tests/directional_workbench_examples.rs), [installed parity cases](../../../../bindings/python/tests/test_directional_workbench_examples.py), [Qt transactional project tests](../../../../apps/qt/src/upstream/workbench/project_tests.rs), [QML grid tests](../../../../apps/qt/tests/upstream/tst_resource_grid.qml) and [package inventory checks](../../../../tools/packaging/test_packaging.py). M0 did not rerun the full regressions or build wheels. Rerun affected consumer gates when public admission or saved-source handling changes.

## Post-review package verification

At the M1 baseline the full-CLI payload test failed on the packaged 50 kHz
README (1,744 bytes, recorded 1,309). Both ideal manifests now record length and
SHA-256 from the exact tracked README blobs, including the 1,853-byte 25 kHz
README. The other 26 entries and four original-source digests matched. All 26
packaging tests passed locally after the repair. The four scientific inputs and
saved projects retain their original bytes. This resolves the README portion
of [OFCFG-M4](../../checklist.md#task-ofcfg-m4). New Basic examples and the
remaining M4 acceptance tests depend on the builder.

The [hosted preflight](https://github.com/mgarcia01752/merlin/actions/runs/46755101799/job/143028401434)
on `e743fc0d` failed at the same size assertion. Its Ubuntu desktop, source
analysis and RustSec jobs passed. Windows and native jobs were skipped. The
[earlier Ubuntu desktop log](https://github.com/mgarcia01752/merlin/actions/runs/46733318726/job/142950320125)
records a timed-out receive in the downstream closed-loop terminal-disposal test.
The [earlier Windows log](https://github.com/mgarcia01752/merlin/actions/runs/46408995950/job/141815291277)
records two project-load failures with Windows error 161, four recovery
fixture failures on original-path validation and one failed protected capture
path assertion. Those logs establish the failing operations. They do not
establish a Windows pass for a later revision. Another
[preflight log](https://github.com/mgarcia01752/merlin/actions/runs/46716405594/job/142889556426)
records denied access to a process executable under `/proc` in two cleanup tests.
The cleanup tool refused to proceed on incomplete inspection.


## Basic example delivery and regression checks

The [upstream CLI examples](../../../../examples/cli/upstream/README.md) provide
uniform and mixed profiles at each spacing. The
[50 kHz desktop starter](../../../../examples/workbench/upstream/basic-mixed-50khz/README.md)
embeds the same exact mixed recipe. Its schema-4 envelope was generated and
reopened using the installed native Python API. The bundle's provenance records
the original reviewed vector revision and every distributed member's digest.
[OFCFG-M4](../../checklist.md#task-ofcfg-m4) traces this delivery to
[REQ-OFCFG-06](../../../requirements.md#req-ofcfg-06) and
[REQ-OFCFG-07](../../../requirements.md#req-ofcfg-07).

| Executed Linux check | Result |
| --- | --- |
| [Independent example inventory](../../../../tools/validation/test_ofcfg_examples.py) | All 71 classified files and 20 accompanying documentation/license paths resolved. The package manifest and classified saved files matched. All five upstream source digests and all 33 member lengths and SHA-256 digests matched. |
| [Actual CLI example gate](../../../../tools/testing/ofcfg_cli_examples.py) | Exercised 51 delivered inputs. Fourteen configuration and measured runs recovered every generated bit with zero errors. Uniform 25/50 kHz runs compared 36,016/17,152 bits and mixed 25/50 kHz runs compared 46,728/21,840 bits. All 20 raw capture entries decoded. The controls-only input returned its expected unsupported execution diagnostic. Metadata, generator requests and projects rejected at the configuration entry. |
| Installed [native example loaders](../../../../bindings/python/tests/test_ofcfg_example_loaders.py) and [saved-project parity](../../../../bindings/python/tests/test_directional_workbench_examples.py) | All four Basic recipes reopened with the same plan, exposed actual TX/RX spectra and QAM points, and recovered their source. Raw inputs preserved their original bytes and SHA-256. Wrong loaders rejected. All five saved projects matched separately executed Rust reports, per-grant codewords and retained observation counts. |
| [Registered programs](examples.json) | All 18 Rust and two Python programs ran through their documented entry points, with 28 invocations across generation modes and alternate measured/synthetic inputs. The independent Rust and Python generator outputs agreed for every plain/design and spacing combination. Both plain binary/sidecar pairs reproduced the shipped files. |
| [Qt project model](../../../../apps/qt/src/upstream/workbench/project_tests.rs) | Each of the five upstream starters opened idle, retained the accepted project through a native Save As and reopened. All five then completed through the Qt worker with recovery, grid, QAM, spectrum and response inspection. The original files were unchanged. |
| Package staging | All 26 package unit tests passed. The actual Linux CLI payload and separately staged desktop examples each preserved all 33 upstream bundle member digests, including both corrected ideal README files. The CLI staged all four Basic recipes. The desktop staged its saved starter and companion recipe. |

To repeat the CLI catalog gate with the built CLI, provide a new result directory.
The runner creates temporary exports inside it and retains the per-file results.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
python3 tools/testing/ofcfg_cli_examples.py \
  --cli target/debug/ofdm-fec \
  --output docs/development/local/ofcfg-cli-examples
```
