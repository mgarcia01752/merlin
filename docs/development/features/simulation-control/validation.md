# Simulation Control validation

[Architecture](../../../architecture.md#requested-prbs-payload-length) · [Meaningful source requirement](../../../requirements.md#req-prbs-length-01) · [Source task](../../checklist.md#task-prbs-length-01) · [Acceptance matrix](design.md#validation)

## Downstream meaningful source observation

At baseline `8b23dca6`, requesting one continuous PRBS15 bit produced a source-probe event with 14,232 entries. TX and RX still agreed on one meaningful bit. The [channel runner](../../../../crates/ofdm/src/simulation/channel/runner.rs) now uses the advance of the source's own bit cursor to bound the observed slice. The physical encoder still consumes a full information word. This distinguishes simulator source data from BCH input padding under the existing [admitted downstream transport](../../../user/payload-transport/README.md).

The [regression](../../../../crates/ofdm/tests/file_source_channel.rs) selects the entire source event and checks both its declared extent and contents. It exercises the first bit of seed 1 and the eight MSB-first bits of the exact binary file byte 0x96 through the actual waveform. The independent receiver verified one and eight bits respectively with zero errors. The neighboring tests cover file/fill and observer invariance at both subcarrier spacings.

| Command in the working candidate | Observed outcome |
| --- | --- |
| `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test file_source_channel source_probe_excludes_final_bch_padding_for_exact_prbs_and_file_bits` | Failed before the fix. The first source event held 14,232 bits for a one-bit request. |
| `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test file_source_channel --test channel_playback` | All five source-channel and three playback cases passed after the fix. |
| `scripts/cargo-local.sh fmt -p docsis-ofdm-fec -- --check` and `scripts/cargo-local.sh clippy --locked -p docsis-ofdm-fec --all-features --test file_source_channel -- -D warnings` | Both passed. |

This is source-stage and receiver regression evidence for PRBS-LENGTH-01. Full UI, Python, example and cross-direction acceptance belongs to the remaining execution tasks. The observation fix introduces no new DOCSIS packing or FEC rule.

## Shipped exact-payload examples

[REQ-EXEC-CLIENTS](../../../requirements.md#req-exec-clients) · [EXEC-CLIENTS](../../checklist.md#task-exec-clients) · [Saved-project tests](../../../../crates/pnm-input/tests/directional_workbench_examples.rs) · [Example inventory](../../../../examples/workbench/README.md)

The DS single-capture and US ideal 50 kHz bundles each include a 1,500-byte companion. Relative to each original project, the only changed JSON value is the added 12,000-bit policy. Both manifest entries and provenance hashes were checked against the saved files. The two original projects still request allocation-driven execution.

`scripts/cargo-local.sh test --release --locked -p pnm-input --test directional_workbench_examples shipped_payload_workbenches_reopen_and_verify_the_requested_bytes` passed on the combined working candidate for `3c56d346`. The test reopened the serialized projects and ran all four selected downstream profiles and the upstream example. Every run transmitted and independently compared exactly 12,000 bits with zero errors. The packaging suite passed 26 cases. Installer UI and cross-platform example acceptance retain their separate gates.

## One MiB downstream execution under load

[EXEC-PLAN](../../checklist.md#task-exec-plan) · [EXEC-RESULTS](../../checklist.md#task-exec-results) · [Real waveform case](../../../../crates/ofdm/tests/api_full_loop.rs)

The unoptimized workspace run reached the short fixture’s 60-second active host limit and returned `RuntimeExceeded`. For the 1 MiB complete-recovery case, the test now requests the public API’s existing finite default runtime. Short timeout and cancellation tests still exercise their own budgets. The focused rerun under concurrent development load took 82.34 seconds and passed, including pre-cancellation, complete recovery of 8,388,608 bits and zero comparison errors.

```bash
scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --all-features --test api_full_loop payload_policy_one_mib_extends_geometry_and_precancel_preserves_requested_count
```

## Downstream transmission credit on receiver failure

[REQ-EXEC-RESULTS](../../../requirements.md#req-exec-results) · [EXEC-RESULTS](../../checklist.md#task-exec-results) · [Waveform transfer](../../../../crates/ofdm/src/simulation/channel/link.rs) · [Channel counters](../../../../crates/ofdm/src/simulation/channel/runner.rs) · [Failure regression](../../../../crates/ofdm/tests/channel_runner.rs)

A downstream symbol earns transmission credit when the modeled channel accepts its complete TX waveform. At that point the runner advances the physical sample clock and the counter for the current phase. For payload it also credits the meaningful, coding-padding and other bits at the symbol's actual interleaver positions. The receiver and verifier continue to update their own counters at their respective stages. The downstream execution symbol count covers payload placement during observation and queued-word completion. Acquisition and interleaver drain retain their separate counters.

At revision `518a6b0b`, the first payload-bearing symbol in the 50 kHz real-waveform fixture carried 185 meaningful bits. A failure injected into the restored-cell observer returned zero transmitted bits for that same symbol. The new regression takes its expected values from the clean run at the same physical index. It injects failures at the channel-input observation before the transfer, at the channel-output observation after the transfer and at the restored-cell observation after payload RX. Each failed job must preserve the applicable transmission, overhead, pending and independent receiver counts.

The scoped Rust run passed all five channel-runner tests, six channel-job tests and five file-source channel tests, including cancellation, failed observers and each subcarrier spacing. Three payload-waveform and two shortened-transport cases also passed against the existing reference transfer entry point. Rust formatting, focused Clippy with warnings denied and all 19 links in this validation record passed. This change exercises the native downstream runtime. Installed client and cross-direction acceptance remain with their separate checklist gates.

## Directional scientific acceptance evidence

[Source and bit counts](../../../requirements.md#req-prbs-length-01) · [Allocation](../../../requirements.md#req-exec-plan) · [Partial and terminal counters](../../../requirements.md#req-exec-results) · [Execution task sequence](../../checklist.md#task-prbs-length-01) · [Specification scope](design.md#scientific-references)

| Direction and reference plane | Executed cases and observations |
| --- | --- |
| DS source and independent comparison | The [native loop](../../../../crates/ofdm/tests/api_full_loop.rs) rejected zero and recovered 1, 7, 8, 13, 12,000, 14,232 and 14,237 meaningful PRBS bits. Finite file/fill requires the exact configured count and preserves the original bytes. The [source observation](#downstream-meaningful-source-observation) excludes final coding padding. |
| DS allocation and partial transmission | Each selected profile uses its admitted per-position bit loading, pilot/control reservations and actual symbol packer. The 1 MiB run generated, transmitted and independently compared 8,388,608 bits. The interleaved systematic-position case checks the count before an entire word leaves TX. The [receiver-failure case](#downstream-transmission-credit-on-receiver-failure) verifies the actual TX reference plane. |
| DS prepared requests | `49c14e20` retains immutable admitted timing. Its deterministic placement-pass test observed one placement for initial admission and policy replacement, then zero further placements for preview, ordinary execution or the precancelled bounded run. Raw settings still execute their own validation. |
| US resource and FEC accounting | The [real grant suite](../../../../crates/ofdma/tests/execution_policy.rs) covers 25/50 kHz, mixed loading, small non-byte targets, multiple words/grants, original input relocation and fixed MAP rejection. For 12,000 bits the two ideal fixtures use respectively 3 and 7 grants, 6 and 14 frames, and 36 and 84 physical symbols. The 50 kHz case uses 21 codewords, 1,832 transport padding bits and 28 coding fill bits. |
| US admission and partial runs | The [no-transmission regression](../../../../crates/ofdma/tests/report_retention.rs) verifies typed rejection on a positive target, unchanged accepted options, zero meaningful transmission and unavailable BER for the original empty schedule. Existing finite grant and decision-retention bounds reject oversized requests including 1 MiB. The before-first-grant and one-completed-grant cancellation cases retain the exact outstanding meaningful prefix. |

These receipts cover the admitted simulator configurations. The DS waveform uses its existing full BCH information-word padding convention. US repeats only admitted simulator-generated schedules. The source and padding policies add no independent DOCSIS compliance or external interoperability claim.

The combined native science run on `49c14e20` passed all 978 executed workspace cases, with four existing skipped cases, followed by the workspace doctests. The analysis-only phase passed 140 cases and its doctests. The separate example phase passed four preparation-example cases and its API example invocations. A targeted additional downstream control test ran in both allocation and exact-payload modes. After a midstream pause, resume and stop, both returned independently compared partial data. The exact-payload case retained the original target and reported outstanding bits equal to the target less actual transmitted bits.

| Command | Scope |
| --- | --- |
| `scripts/test-local.sh workspace` | Combined Rust workspace and doctests |
| `scripts/test-local.sh example` and `scripts/test-local.sh analysis` | Existing API and preparation examples, analysis-only regressions and doctests |
| `scripts/cargo-local.sh test --release --locked -p docsis-ofdm-fec --all-features --test api_full_loop pause_resume` | Both native downstream pause, resume and early-stop cases passed |
| `scripts/cargo-local.sh test --release --locked -p docsis-ofdma --test report_retention no_transmission_grants_preserve_legacy_source_and_unavailable_observations` | Positive payload rejection, intact allocation-mode zero-data result and unavailable BER |

Combined development logs are in `docs/development/local/simulation-control/`. The earlier debug run with the narrow test timeout is recorded above. The runs establish local simulator behavior under the admitted PHY configurations.

## Client acceptance

[Execution architecture](../../../architecture.md#requested-prbs-payload-length) · [REQ-EXEC-CLIENTS](../../../requirements.md#req-exec-clients) · [EXEC-CLIENTS](../../checklist.md#task-exec-clients) · [Workbench and API guide](../../../user/simulation/execution-control.md)

### Native Qt workbenches

The production Qt 6.8.3 release binary opened the legacy downstream single-capture and upstream ideal 50 kHz workbenches. In each window the [render probe](../../../../apps/qt/qml/validation/ExecutionReviewProbe.qml) entered 1,500 bytes, applied the change, waited for the updated session, started the actual simulation and read the native counters before capturing the window. Each of four runs reported 12,000 bits requested, generated, transmitted, recovered and independently compared, zero errors and zero outstanding bits.

| Visible result | Downstream single-capture | Upstream ideal 50 kHz |
| --- | --- | --- |
| Native allocation | Four independent profile plans. The displayed terminal result was profile 3. | Seven simulator-generated grants across 14 frames and 84 symbols. |
| Coding and results | One fully emitted TX word and 2,232 coding padding bits on the displayed profile. | 21 receiver codeword decisions, 28 coding padding bits and 1,832 planned transport padding bits. |
| Inspected dark capture, 1600 × 900 | `execution-control-downstream-dark-wide.png` | `execution-control-upstream-dark-wide.png` |
| Inspected light capture, 960 × 640 logical at 125% | `execution-control-downstream-light-narrow.png` | `execution-control-upstream-light-narrow.png` |

The PNGs are local artifacts under `docs/development/local/ui-review/`. All four show the controls, terminal counts and separate calculated plan. The downstream detail pane scrolls through the four profile plans. The narrow upstream view shows part of its pannable diagram while keeping the full control row visible. Native rendering used Qt's offscreen platform and software scene graph.

| Executed command | Result |
| --- | --- |
| `scripts/qt-desktop.sh build` | Optimized Qt application built with the repository-local SDK. |
| `qmltestrunner -input apps/qt/tests` | 515 passed, including [exact decimal editing and admission](../../../../apps/qt/tests/shell/tst_simulation_control.qml), navigation and lifecycle coverage. |
| `merlin-qt --workbench <shipped-project> --execution-review <direction-theme-layout> <new-png>` | Four release-binary captures. The probe asserted the exact independent comparison and transmission counts for each. |
| `python3 tools/validation/qt_api_boundary.py --final` | Zero direct scientific-engine dependencies and zero frozen legacy files. |
| `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked -- --test-threads=1` | 667 passed. One artifact-dependent GUI consumer test is selected separately. The suite includes downstream proposal rejection, all-profile Save/Open and upstream preview, Apply, fresh restore and execution. |
| `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --locked actual_gui_project_files_load_and_run_through_public_rust_for_native_python_parity -- --ignored` | Passed separately with the three original, archived GUI-saved projects and a fresh reference directory. The installed Python wheel then retained every original byte and matched all four selected downstream report fields on both files and all 22 deterministic upstream report fields. Elapsed time was measured separately in the two processes. |
| `scripts/cargo-local.sh clippy --manifest-path apps/qt/Cargo.toml --all-targets --locked -- -D warnings` and Cargo formatting for both manifests | Passed. |

### Installed native Python, examples and saved projects

The offline Linux x86-64 CPython 3.10 wheel passed all 239 installed tests using independently generated Rust references, including exact quantities, changed policy, allocations, partial words, original measurement association and saved example playback. The wheel SHA-256 was `5a33399be12f311b7348791f596c2c360b6ef8c267e9c6e46fe2e18ae212d341`. Its source build was `49c14e20`. Later commits changed client integration, testing or documentation. The [Python guide example](../../../user/simulation/execution-control.md#run-the-same-policy-from-python-or-rust) independently returned 12,000 compared bits for each direction on the installed wheel.

| Executed coverage | Observed result |
| --- | --- |
| [Directional workbench evidence](../../../../crates/pnm-input/tests/directional_workbench_examples.rs) and [installed downstream profile playback](../../../../bindings/python/tests/test_workbench_scenario_acceptance.py) | 23 shipped project files. Downstream ran 28 profile experiments across 17 files. Upstream ran five original examples and the new 1,500-byte companion. The two new files also passed the [dedicated exact comparison](#shipped-exact-payload-examples). The legacy stress cases retained their actual decoder outcomes. |
| [Downstream project restore](../../../../apps/qt/src/downstream/workbench/project_file.rs) and [upstream plan, accept, save and reopen](../../../../apps/qt/src/upstream/workbench/execution_control.rs) | A new project owner restored the accepted bit count. Downstream restored each selected profile. Upstream restored its original configuration and ran against the restored policy. Input direction, measurement provenance and independent source comparison remained intact. |
| `python -m unittest discover -s bindings/python/tests` in the installed-wheel reference environment | 239 passed. Retained-size reference values were refreshed from the actual Rust producer after the change to cached downstream timing. |
| `scripts/cargo-local.sh test -p merlin --features native-input --locked --test native_inputs` | All 12 facade tests passed. Both downstream [public controllers](../../../../crates/merlin/tests/native_inputs.rs) previewed a different policy without changing their accepted configuration and retained their last valid policy after rejecting zero. Replacing the sweep policy affected each new profile request and preserved every original profile request. |
| [Installed controller compatibility](../../../../bindings/python/tests/test_api.py) | One additional direct test passed after full discovery. Across three real runs, both Python controller names preserved their accepted state after preview and invalid replacement. The original allocation produced 86 FEC words. The seven-bit target produced one. |
| [API operation matrix](../high-level-api/operation-matrix.json) and [named execution evidence](operation-test-results.json) | Fresh rustdoc including `merlin/native-input` exposed 673 methods. The complete matrix matched 675 Rust rows including two documented hidden helpers, plus 632 installed native class operations and two module functions. All tests referenced by these rows resolved to passing records. Strict Sphinx verified 202 public import pages. |

The integrated checkout passed `python3 tools/validation/api_operation_matrix.py` with the fresh Rust and wheel inventories and 59 matching tracked execution records. An initial check selected records by filename and missed the older RxMER Designer receipt. The complete check selected by recorded test cases, including [that earlier receipt](../upstream-synthetic-rxmer/designer-api-results.json). The [checklist audit](../../checklist-review.md#current-checklist-reconciliation) preserves the earlier snapshot. Structural traceability, Markdown links and all 43 traceability regressions passed.

At the original finite-execution acceptance, a DS 1 MiB request passed; the upstream fixture explicitly rejected 1 MiB under its admitted limits. Continuous execution remains a [separate milestone](design.md#contracts-and-ownership). Desktop installation, hosted CI, distribution publishing and external receiver interoperability have their own evidence. No new release packaging or remote validation was run for this local feature.

## Payload amount and error popup regression

[Planning and client correction](design.md#exec-clients-and-exec-plan-payload-entry-correction) · [REQ-EXEC-PLAN](../../../requirements.md#req-exec-plan) · [REQ-EXEC-CLIENTS](../../../requirements.md#req-exec-clients) · [Execution tasks](../../checklist.md#task-exec-clients) · [Engineer guide and renders](../../../user/simulation/execution-control.md#how-much-data-can-i-send)

This section records the earlier single-window implementation. At `6308b885`, the installed native planner returned `experiment.payload_grants` for 1,000,000 bits on the original ideal 50 kHz workbench. The same saved project admitted 1,976 meaningful bits in one grant. The [planner correction](../../../../crates/ofdma/src/simulation/request.rs) preserves the 256-grant limit on manually configured repetitions and validates payload-generated schedules against the workload and storage limits.

| Check on the development VM | Observed result |
| --- | --- |
| Locked release tests for `docsis-ofdma`, followed by its [eight execution-policy regressions](../../../../crates/ofdma/tests/execution_policy.rs) | 191 upstream tests passed, one existing test ignored. The 1,000,000-bit real run needed 507 grants, 1,521 codewords and 13,660,608 received samples. All meaningful bits compared with zero errors. A lower caller-defined sample budget and the existing oversized/immutable-schedule cases still rejected. |
| Optimized Qt release binary, original upstream 50 kHz project, `--execution-review upstream-dark-wide-popup` and `upstream-dark-wide-retry` | An 8,388,608-bit request opened one error popup with the waveform budget as the cause. Absence of inline error text, readable modal controls and preserved amount were inspected. After dismissal, the same window accepted 1,000,000 bits and completed with 1,000,000 generated, transmitted, recovered and compared, zero errors and zero outstanding bits. See the [popup](../../../images/workbench/payload-limit-popup-dark.png) and [completed run](../../../images/workbench/payload-million-upstream-dark.png). |
| Optimized Qt release binary, original downstream single project, `--execution-review downstream-light-narrow-retry` | A zero-bit entry was rejected once. After dismissal the same field accepted 1,500 bytes and retained its byte unit. The completed profile compared 12,000 bits with zero errors. Inspected the native 1200 × 800 capture at 125% scaling. |
| `qmltestrunner -input apps/qt/tests`, plus Qt Rust `upstream::workbench::execution_control::tests` and `closed_loop::session_tests` | 518 QML checks, both upstream adapter cases and all nine downstream lifecycle cases passed. Two existing lifecycle watchdogs expired in the concurrent Rust run during an optimized build. The complete nine-case group passed serially with the original timeouts. |
| [Installed native Python](../../../../bindings/python/tests/test_upstream_execution_policy.py) | A new local Linux CPython 3.10 wheel passed all three upstream execution-policy cases. Real runs through the same public session compared 1,229,072 bits on ideal 50 kHz and 1,370,200 bits on ideal 25 kHz with zero errors. On each project exactly one extra bit was rejected at the received-sample limit. |

Local captures, payload counters, exact bound probes and test logs are retained under `docs/development/local/simulation-control/payload-correction/`. Qt used its software renderer and offscreen platform. Rust formatting, all-target Clippy for the OFDMA and Qt crates, the Qt API boundary, UI skill validation and documentation traceability passed. It adds no specification-derived PHY change, file-format migration, installed desktop upgrade or release.

## Long finite upstream execution

[EXEC-US-LONG](../../checklist.md#task-exec-us-long) · [Execution design](design.md#long-finite-upstream-payloads) · [Planner](../../../../crates/ofdma/src/simulation/request.rs) · [Grant loop](../../../../crates/ofdma/src/simulation/run.rs) · [Result bounds](../../../../crates/ofdma/src/simulation/report_retention.rs)

| Executed check | Observed result |
| --- | --- |
| Locked release tests for `docsis-ofdma` | 195 passed. One existing test remained ignored. The [planner regressions](../../../../crates/ofdma/tests/execution_policy.rs) exercised 100 MiB and much larger representable requests on both ideal numerologies, explicit lower budgets, indivisible-grant rejection, fixed MAP rules and whole-schedule arithmetic overflow. |
| [Bounded report test](../../../../crates/ofdma/src/api/session/report_retention.rs) | Cancelled a 100 MiB job after ten full grants on a destructive channel. Eight grant details were retained. The ten-grant full-detail reference agreed on FEC flags, sample counts, source comparisons and BER, including the two grants beyond the detail prefix. |
| [Native Python payload policy](../../../../bindings/python/tests/test_upstream_execution_policy.py) | Five installed-wheel tests passed. The ideal 50 kHz session ran 1 MiB through independent verification, preserved all whole-run FEC counts and exported bounded detail. The 100 MiB project round-tripped, and a pre-cancelled run accounted for every scheduled grant without generating source bits. |
| [Native Python recovery views](../../../../bindings/python/tests/test_upstream_recovery_views.py) | Five installed-wheel tests passed, including separate Rust-produced 25 and 50 kHz references. |
| Project, project configuration edits and directional workbench examples in `pnm-input` | All 15 release integration tests passed. |
| Qt `upstream::` native adapter and session tests | All 184 passed, including lifecycle, report reservations, retained observations and large-payload Apply. |
| Native Ubuntu Qt release executable, `--execution-review upstream-dark-wide-100-mib`, [ideal 50 kHz workbench](../../../../examples/workbench/upstream/ideal-50khz/workbench.merlin.json) | The main controls accepted 100 MiB. The transmitter generated and sent 838,860,800 meaningful bits. The receiver recovered and independently compared all of them, with zero bit errors and zero unsent bits. Observed counts matched the plan for 424,525 grants, 849,050 frames, 5,094,300 symbols and 1,273,575 codewords. The completed 1600 × 900 capture showed the amount and lifecycle state with the results popup closed. [Native execution receipt](native-100-mib-result.json). |

The 100 MiB run and the 1 MiB popup check below used the same scientific grant loop. The desktop executable was rebuilt during the longer run to correct popup rendering. The 1 MiB and downstream popup captures used that rebuilt executable.

## Plan and progress popup on the desktop

[Client requirement](../../../requirements.md#req-exec-clients) · [EXEC-CLIENTS](../../checklist.md#task-exec-clients) · [Popup design](design.md#plan-and-progress-popup) · [Qt owner](../../../../apps/qt/qml/shell/directions/ExecutionDetailsDialog.qml)

The production Qt release binary loaded the original upstream ideal 50 kHz project and the downstream single project. The inspected [1600 × 900 upstream main window](https://github.com/mgarcia01752/merlin/blob/891257463d871f929c68756ff66da34abf780b5c/docs/images/workbench/payload-controls-main-dark.png) showed the entered amount and Completed state with no result rows or elapsed time. The [upstream dark popup](https://github.com/mgarcia01752/merlin/blob/891257463d871f929c68756ff66da34abf780b5c/docs/images/workbench/execution-details-upstream-dark.png) displayed 8,388,608 compared bits, 4,246 grants and zero errors. In the [downstream light popup](https://github.com/mgarcia01752/merlin/blob/891257463d871f929c68756ff66da34abf780b5c/docs/images/workbench/execution-details-downstream-light.png) the completed profile showed 12,000 compared bits and zero errors. Both captures used the native Qt software renderer. The scrollable table distinguishes observations from the calculated plan.

All 519 QML tests passed with the shared workbench popup, including opening, dismissal, subsequent retrieval, context change, keyboard error recovery and Apply without inline output. An initial top-level Qt popup froze during a production offscreen render. Using the application's existing workbench dialog overlay corrected this and the affected interaction checks passed. The Qt API dependency boundary, Rust formatting, Qt all-target Clippy and MERLIN's UI design skill check also passed. No release packaging or hosted platform validation was run for this local change.

## Upstream Simulation Setup

[WB-US-CONTROLS-01](../../checklist.md#task-wb-us-controls-01) exercises the [setup requirement](../../../requirements.md#req-wb-us-controls-01), [upstream dialog](../../../../apps/qt/qml/shell/directions/UpstreamSimulationSetup.qml) and [atomic native admission](../../../../apps/qt/src/upstream/workbench/simulation_setup.rs). The original [inline selection results](../profile-performance/full-width-validation.md#selectable-iuc-master-projects) remain available for the previous task.

Executed: `scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml -- --test-threads=2` — exit 0 — 700 Qt Rust cases passed and two opt-in exports were ignored. The six joint-setup regressions covered exact plan and revision ownership, genuine New, immutable capture policy edits, cancellation, no-op report retention, stale generations, the global run lease and a sample-budget case that succeeds only when both changes are prepared together. The paused lifecycle regression included read-only upstream state.

Executed: `qmltestrunner -input apps/qt/tests` — exit 0 — 580 Qt 6.8.3 QML cases passed with offscreen software rendering, including setup keyboard access, rejection, Cancel, restored units, compact footer width and downstream compatibility. A fresh-window regression reproduced the footer failing to open Plan / Progress before the first visit to Setup. It passed after the progress dialog was attached directly to the main window overlay.

Executed: `scripts/cargo-local.sh clippy --locked --all-targets --manifest-path apps/qt/Cargo.toml -- -D warnings` — exit 0 — Qt all-target Clippy passed. Formatting, the final Qt scientific dependency boundary check and three installed native Python full-width project admission tests passed. Both master files and all ten original fixtures match the preceding Git revision. The project schema, PHY, receiver measurement algorithms and public Rust/Python contracts did not change. Release packaging and hosted platform checks are outside this UI acceptance run.

The [native desktop review](../../../../apps/qt/tests/simulation_setup_review.py) started with Setup disabled, then exercised both ways to enable it. File → New opened a blank workbench with inspection available. Opening a full-width master made Setup editable and displayed its accepted IUC 9 and 1 MiB. Keyboard input, draft Preview and Cancel preserved the original project revision. The largest unsigned 64-bit bit count triggered the native scheduling diagnostic and preserved both accepted settings. Applying IUC 13 and 512 KiB advanced the revision once; Start remained a separate action.

| Full-width master | Native plan and completed run | Independent receiver verification |
| --- | --- | --- |
| 25 kHz | 55 grants, 330 symbols, 385 clean codewords | 4,194,304 bits compared, zero errors, both before and after Save As/Open |
| 50 kHz | 115 grants, 690 symbols, 460 clean codewords | 4,194,304 bits compared, zero errors, both before and after Save As/Open |

The accepted file matched the corresponding IUC 13 fixture with only the requested payload changed. Reopening produced a fresh run identity at each spacing. While running and paused, Plan / Progress showed actual counters and Setup exposed the accepted pair read-only. The native review images cover dark 1600×900, light 960×640, paused inspection and CMTS receiver results. At the minimum width the live status and elapsed time occupy the row above the five actions. [Native dark view in the engineer guide](../../../user/upstream-workbench.md#full-width-iuc-comparison)

The existing downstream and upstream execution probes each transmitted and independently compared 12,000 bits with zero errors. The fixed 50 kHz IUC 13 fixture completed its original 1 MiB run and opened Plan / Progress from the footer without a prior visit to Setup.

Executed: `python3 apps/qt/tests/simulation_setup_review.py 25 docs/development/local/ui-review/simulation-setup/handoff-25khz` — exit 0 on the optimized X11 desktop.

Executed: `python3 apps/qt/tests/simulation_setup_review.py 50 docs/development/local/ui-review/simulation-setup/handoff-50khz` — exit 0 on the same binary, SHA-256 `5ca64ad20bc7cf8388a0d8ed42139b7bc2473cb24f7420afa7106aae91675b3c`. Each output directory contains `results.json`, both receiver reports, the saved project and four inspected native PNGs. The native driver waits for the visible Start button to adopt the accepted revision before clicking it.

The [50 kHz selector regression](../../../../apps/qt/tests/iuc_selection_review.py) also passed all six 1 MiB runs on the same binary. It exercised IUCs 9–13 in succession, compared their respective receiver and decoder outcomes with the original fixtures, then saved and reopened IUC 13 and ran it again. Its receipt is `docs/development/local/ui-review/simulation-setup/handoff-iuc-selector/results.json`. The executable used for this sweep had a stable path throughout, including the native file pickers.

### Shared startup controls

[WB-RUN-CONTROLS-01](../../checklist.md#task-wb-run-controls-01) tests the [cross-direction footer requirement](../../../requirements.md#req-wb-run-controls-01) and [shared startup controls](../../../architecture.md#shared-workbench-run-controls) from planning revision `6d7f179497606f0651d8df8f6bfd011c53881a0c`. The native desktop review uses the [paired Workbench](../../../../examples/workbench/combined/ds-us-full-workbench.merlin.json) to exercise both tabs with admitted inputs and separate empty-start processes for gating.

Executed: `QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software qmltestrunner -input apps/qt/tests/shell` — exit 0 — 81 tests passed. The two directions had identical button geometry and enablement in empty-footer fixtures at 960 and 1600 pixels. Keyboard activation, configured and explicit blank Setup, exact downstream policy entry, per-profile draft preview, Cancel, Apply, read-only inspection and the existing upstream IUC transaction passed. The first downstream test exposed an undefined empty preview on reopen. The shared dialog now consistently represents an empty preview as null.

Executed: `python3 tools/validation/qt_api_boundary.py --final` — exit 0 — verified zero direct scientific-engine dependencies in the Qt adapter. The change uses the existing downstream profile planner and upstream joint transaction.

Executed: the Qt release build and Qt release Clippy across all targets with warnings denied both passed. Qt Cargo formatting passed. The release test binary ran 71 affected closed-loop, bridge and Setup cases with zero failures, including the 10 downstream session cases. A 13-bit draft and a cancelled queued Apply preserved the accepted downstream profile plan. The existing upstream joint IUC/policy tests used the same native test binary.

The first native wide-window comparison exposed wrapping at 1600 px even though the two tabs matched. The shell now chooses the layout using its available width. The desktop probe checks the physical row occupied by Plan / Progress against the row of run actions after the window settles.

Executed: `scripts/qt-desktop.sh build` and native Linux Qt/X11 review with `--execution-review`. Each direction passed `startup-footer-empty-dark`, `startup-footer-ready-dark`, `startup-footer-ready-light-narrow` and `startup-footer-editor-light-narrow`. Captures at 1600×900 and 960×640 confirm matching button order, readable labels, startup readiness and the shared Setup grid. A pixel comparison of the six action buttons matched exactly on the empty and configured dark desktop and the configured narrow light footer. The upstream grid also shows the transmitting IUC. The eight native captures, named with their direction and case, are under `docs/development/local/ui-review/startup-controls/`. The README uses the rendered, configured [downstream footer](../../../images/workbench/unified-downstream-dark.png) and [upstream footer](../../../images/workbench/unified-upstream-dark.png).

Both tabs opened Plan / Progress from the footer and reported the native 1,500-byte plan. The paired project's downstream run and the [ideal 50 kHz upstream project](../../../../examples/workbench/upstream/ideal-50khz/workbench.merlin.json) each transmitted and compared 12,000 meaningful bits with zero errors. The original zero-error probe also ran against the paired upstream project and rejected its result. That project embeds the [full-width IUC 9 input](../../../../examples/workbench/upstream/full-width-iuc-performance/50khz/master.merlin.json) byte for byte. Running that same source with `Project.upstream_simulation()`, `payload_policy(1500, "bytes")` and `run_with_control` in native Python produced 12,000 transmitted and compared bits with 130 errors. The native desktop case `upstream-paired-iuc9-details-dark` passed against those three counts and captured its result popup.

Scope: Linux source-checkout validation covers the changed Qt presentation, native adapters and both existing planners. Full workspace, new Python wheels, Windows installer and hosted CI suites were outside this focused desktop change. The public simulation API, PHY algorithms and persisted project schema have no changes.

## Checked upstream IUCs

[WB-US-IUC-BATCH-01](../../checklist.md#task-wb-us-iuc-batch-01) uses the existing
native per-IUC admission, retained receiver history and terminal events.

Executed: `qmltestrunner -input apps/qt/tests/shell/tst_upstream_simulation_setup.qml` — exit 0 — eight cases passed. Mouse and keyboard selected individual IUCs. The shared-total preview exposed both member plans. An empty selection disabled Preview and Apply.

Executed: `scripts/cargo-local.sh test --manifest-path apps/qt/Cargo.toml --release --locked upstream::workbench::simulation_setup::tests` — exit 0 — eight tests passed. The full-width 50 kHz example advertised five selectable IUCs. Actual native receivers on IUCs 9 and 13 independently compared 51 and 50 bits in shared mode and 101 each in per-IUC mode. Stop during preparation cleared the remaining queue. A one-bit shared total across two IUCs was rejected on the 25 kHz example.

An installed local Linux cp312-abi3 wheel admitted both saved scopes through `merlin.common.Project`. Its JSON writer preserved the selection, and its existing single-session upstream receiver compared the scheduled IUC's 51 or 101 bits, respectively.

The batch regression wrote each selection with the desktop Save As operation and opened it in a fresh desktop model. The checked set, scope and original 101-bit request survived. Seventeen project regressions passed across the basic-project, project and configuration-edit suites, including legacy projects and combined direction files. The shared shell, IUC Performance, upstream instrument and spectrum QML suites passed 22, 10, 26 and 8 cases respectively.

The [native setup capture](../../../images/workbench/upstream-simulation-setup-dark.png) was inspected at 1600 × 900. All five eligible IUCs, the shared-total selection, the payload unit and the dialog actions fit without clipping. Seven transport-retention and six fixed-retention cases passed. Focused SW-QA lint passed all 12 checks and the functional ARC range audit reported zero errors.
