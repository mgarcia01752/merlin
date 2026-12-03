# US-RXMER-SYN-01: Synthetic CMTS RxMER files

Implement an offline generator and paired Rust/Python examples on the current
backend baseline. This initial step does not add the upstream Qt Designer or
change RAVEN. The subsequent [native Designer](designer.md) extends this generator
without replacing its original requirements or evidence. A future RAVEN parser consumes the standard bytes; no sibling
checkout, parser service or device connection is required by MERLIN.

## Contract and evidence

Authority: CableLabs `CM-SP-CCAP-OSSIv3.1-I18-200610`, sections 7.3.2.5,
7.3.3.1 and 7.3.5.5, Tables 409/410, printed pages 396–397 and 418–420.
Pinned PDF SHA-256:
`a74611960b377d8f23e9d9929af6c272c671164eba858a087432e7ce66c0d0aa`.
Table 410 was visually inspected; the private PDF stays ignored under
`docs/development/local/upstream-synthetic-rxmer/`.

Generate major 2/minor 0 `0x504E4E69` files with the existing explicit
most-significant-octet-first adapter profile. The header is 297 bytes; data uses
one quarter-dB octet per physical carrier, including unavailable `0xFF` readings.
Preserve 25/50 kHz grids and explicit CM/CCAP/RPD/interface/time identities.
Number of averages is a two-byte file field, but generator requests respect
Table 409's unsigned-byte control domain and require a positive count. Metadata
does not mean MERLIN executed probes or their leaky-integrator averaging.

The Rust request supports a flat sequence with explicit missing physical carriers
or explicit per-carrier values. Reject invalid grids, unsupported spacing,
nonfinite values, duplicate missing positions and resource excesses. Existing
Reject/Clamp export policy controls finite out-of-range readings; nearest-quarter
rounding uses positive half-ties up. Preserve the request and conversion summary.
Every result includes synthetic provenance, exact binary hash and OSSI identity.
The binary alone does not encode origin: keep its provenance sidecar when exporting.

## Owners and API parity

| Owner | Disposition / responsibility |
| --- | --- |
| `crates/pnm-input/src/common/rxmer.rs` | Add shared quarter-dB conversion/limits; reuse from downstream export and upstream generation. |
| `crates/pnm-input/src/upstream/rxmer_format.rs` | Add single header/offset owner reused by decoder and generator. |
| `crates/pnm-input/src/upstream/synthetic_rxmer.rs` | Add typed bounded request and immutable generated artifact; no I/O or simulation. |
| `bindings/python/src/upstream/synthetic_rxmer.rs` | Add thin native conversion; Rust owns validation, generation and provenance. |
| Rust/Python examples and synthetic request JSON | Add exclusive new output directory containing binary and sidecar; never overwrite user files. |
| `tools/testing/native_api.py` | Generate both fresh Rust reference pairs for the existing complete installed-wheel gate; retain their paths in run evidence. |
| Existing decoder/export tests | Reuse independent authored hex/scaling vectors and retain downstream behavior. |

Rust `SyntheticRxmerCapture::generate(&SyntheticRxmerRequest)` is typed;
`from_json(&str)` is its bounded transport adapter. Python
`merlin.upstream.SyntheticRxmerCapture.from_json(request)` invokes that same
operation. Rust `capture()` exposes the existing decoder observation; Python
returns owned binary bytes. Both `to_json()` operations return the synthetic
provenance artifact. Construction neither configures nor starts a simulation.
Rust exports `MAX_SYNTHETIC_RXMER_REQUEST_BYTES`; Python exposes the same value
as `SyntheticRxmerCapture.MAX_REQUEST_BYTES`, with no duplicated numerical limit.
The [operation matrix](../high-level-api/compatibility-matrix.md#subsequent-focused-extensions)
adds all four Rust methods and four native methods/constants while retaining
historical acceptance records unchanged.

Architecture: [PNM ownership](../../../architecture.md#unified-pnm-and-capture-admission).
Requirement: [REQ-US-RXMER-SYN-01](../../../requirements.md#req-us-rxmer-syn-01).
Task: [US-RXMER-SYN-01](../../checklist.md#task-us-rxmer-syn-01).

Acceptance requires literal header/scaling expectations independent of generation,
both spacings, missing carriers, range policies, invalid/resource limits, immutable
provenance, original decoder regression and downstream export regression. Compare
actual installed native Python output with the independently executed Rust example;
check signatures, structured errors, ownership and no-clobber example behavior.
Use targeted tests, formatting, affected Clippy and documentation/traceability
checks. Full FEC/Qt suites and release packaging are outside this change.

RAVEN follow-up: independently implement/validate the same Table 410 profile with
these synthetic files as additional fixtures, retaining unsupported-version and
unknown metadata behavior. Generated fixtures are not field interoperability
evidence and do not replace independent literal parser vectors.

## Executed validation

Local acceptance passed on Linux x86_64 with CPython 3.10. Commands reuse the
existing MERLIN-local Cargo cache, target and Rust 1.85.1 toolchain. Evidence:
[named cases, source hashes, commands and timings](test-results.json).

| Executed check | Observed result |
| --- | --- |
| `scripts/cargo-local.sh test -p pnm-input --locked` | 73 passed in 163.12 s; includes downstream workbench, capture/export and upstream admission regressions. |
| `scripts/cargo-local.sh test -p pnm-input --test upstream_synthetic_rxmer --test upstream_rxmer --test rxmer_export --locked` | Final 16 cases passed in 1.90 s, including the subsequently added shipped-fixture test and expanded version rejection cases. Production Rust behavior was unchanged after the complete crate run. |
| Installed fresh native wheel: synthetic generation, existing upstream RxMER decoder, downstream export and selected namespace/typing tests | Nine cases passed, with separate Rust reference processes for both generated grids and the original decoder fixtures. |
| Rust and Python examples, both grids | Identical binary and sidecar bytes; repeat invocations reject existing directories and preserve every output hash. |
| `clippy -p pnm-input --all-targets --locked -- -D warnings` | Passed, 17.10 s. |
| Binding manifest `clippy --all-targets --locked -- -D warnings` | Passed, 30.23 s. |
| Workspace and binding-manifest `fmt --all -- --check` | Passed. |
| Fresh rustdoc and installed operation inventories | Four new Rust declarations match compiler signatures; all 377 native matrix entries match the current installed inventory. Historical behavior records remain historical; affected native tests were rerun. |
| Native acceptance-runner tooling tests | Two passed; fresh references are wired into the existing full wheel gate. |
| Feature links, requirement/checklist/architecture and operation matrix | Passed. |

The final native wheel was rebuilt after its export audit found that a public
module constant did not fit the documented class-based export contract. Moving
the same Rust limit onto the native class resolved that failure; final installed
tests and inventory were rerun. No failed run is recorded as accepted.

Full workspace FEC/PHY/CLI, Qt/QML and release packaging were not required:
no engine, session, CXX-Qt registration, project serialization, CLI or packaging
contract changed. Complete affected adapter tests and downstream conversion
regressions were executed. Other platforms, hosted CI and release publication
were not executed for this local implementation.

Delivered usage and fixtures: [generator guide](../../../user/upstream/synthetic-rxmer.md),
[paired examples](../../../../examples/api/README.md#synthetic-cmts-rxmer-in-both-languages)
and [binary/provenance pairs](../../../../examples/measurements/upstream/synthetic-rxmer/README.md).

## Configured source export

[WB-US-RXMER-EXPORT-01](../../checklist.md#task-wb-us-rxmer-export-01) implements the [viewer export contract](../../../architecture.md#upstream-configured-rxmer-export). Reuse the association, active derivative, native synthetic model and CCAP-OSSI I18 Table 410 codec. Bind the Qt action to an admitted source and original workbench identity, and request a native save destination. Publish both artifacts with the existing guarded filesystem mechanism. Reject ambiguous source selections. Validate original bytes, materialized edits including nulls, full grids, native Save/Open, cancellation and failure.

[Scientific Rust and installed native Python test evidence](configured-export-operation-results.json) records the source, binary, metadata and publication cases.

### Configured export validation

The Linux Qt desktop opened both unmodified full-width masters directly from `examples/workbench/upstream/full-width-iuc-performance/{25khz,50khz}/master.merlin.json`. In each case source ID 1 was available before Start. The binary matched the embedded input **and** the standalone measurement file. Changing to IUC 13 and 512 KiB, then saving and reopening the workbench, reproduced the original bytes. Applying a tilt to the loaded source in the Designer changed the file. After a second Save As/Open, its bytes matched the accepted derivative, its original header and every reading in the persisted edit. No simulation ran. The native driver checked project revision, source, dirty state and execution policy across each export.

| Source and revision | Physical indices | Center frequencies (MHz) | Represented readings | Changed readings | Exported binary SHA-256 |
| --- | --- | --- | ---: | ---: | --- |
| 25khz original | 152–3943 | 85.600–180.375 | 3,792 | 0 | `bed2e5408479b8a26b5d10376e5797c7f0b128fcc96b32a635f3fdb18e171d5b` |
| 25khz derived | 152–3943 | 85.600–180.375 | 3,792 | 3,673 | `9ef725421bc90110b3d40cbfe4a586368596882035bf9cfb2ba266eb88af2f11` |
| 50khz original | 76–1971 | 85.600–180.350 | 1,896 | 0 | `a30b66a4d6fa812c07e3b661f68dfc64e50290016adedb8b9a9ee5b76fff68a4` |
| 50khz derived | 76–1971 | 85.600–180.350 | 1,896 | 1,836 | `e4446c0e6f8d35fe1c65b97ee8f019e5cca6dde291e8f75e663a79e046dbcca8` |
| 50khz-missing original | 75–1971 | 85.550–180.350 | 1,897 | 0 | `b322b584ac14b7e3133a8e72114adc504e6ad778bbc9f73cdcfbb41c26762e31` |
| 50khz-missing derived | 75–1971 | 85.550–180.350 | 1,897 | 1,837 | `4e49d4fb25b5f0b2afb2b2d3ebee9b330e58221328863008849be07df522fb14` |

All three grids use physical carrier zero at 81.8 MHz. The original masters contain no unavailable samples. A companion produced with the established Rust encoder adds one unavailable sample at physical carrier 75 (85.55 MHz) before the 50 kHz master’s first reading. Its original, edited and reopened exports all preserve `0xFF` at that position. The test checks each decoded quarter-dB value, original header, source and hash against the admitted workbench. It also verifies that cancel produces no success notice and an existing sidecar produces an error and survives byte-for-byte without a new binary.

Executed: `apps/qt/tests/configured_rxmer_export_review.py` using the installed wheel and native X11 desktop, at 25 kHz, 50 kHz and 50 kHz with `--missing` — exit 0 for all three. The binary SHA-256 was `8ca666c52cd97db133bdf009359e6809b5d3e38d29399e788e18753398332fb2`. Each receipt and actual artifact is under `docs/development/local/configured-rxmer/{25khz,50khz,50khz-missing}/`. Each contains `{original,changed,restored,edited,derived}/synthetic-cmts-rxmer.bin` and its `.merlin.json` sidecar, both saved workbenches and `results.json`. The inspected native PNGs are `viewer.png`, `destination.png`, `viewer-original.png` and `viewer-collision.png`. The dark desktop was 1600×900; the light workbench was 960×640. [Native graph and export control](../../../user/upstream/synthetic-rxmer.md#export-the-configured-measurement-from-a-workbench).

Executed: `scripts/cargo-local.sh test --release -p pnm-input --locked` — exit 0 — 147 tests passed, one test was ignored. The five focused tests cover original and derived material, multiple input identities, a valid vendor header with opaque metadata, range rejection, missing markers, cancellation, missing parent and binary/sidecar collisions. [Scientific test cases](../../../../crates/pnm-input/tests/configured_rxmer_export.rs).

Executed: `scripts/cargo-local.sh test --release --locked --manifest-path apps/qt/Cargo.toml -- --test-threads=2` — exit 0 — 701 tests passed, two opt-in exports were ignored. The new adapter regression verifies zoom, stale and ambiguous selections, chooser cancellation and unchanged session state. The configured viewer and Designer QML suites passed 14 and 29 cases. [Native viewer probe](../../../../apps/qt/qml/validation/ConfiguredRxmerExportProbe.qml) · [Export and decoding review driver](../../../../apps/qt/tests/configured_rxmer_export_review.py).

Executed: the locally built CPython 3.10 wheel passed two configured-export tests, three full-width project tests and nine regression tests covering generation, Designer, downstream export and the upstream viewer API. Both independent Rust generator/Designer examples ran at each spacing. All five new Rust operations and their five installed Python projections matched their compiled and installed signatures and executed tests. Rust formatting, affected Clippy targets, the final Qt API dependency check and the strict Python reference build passed. No receiver, scheduler or workbench schema changed. Installed Windows and external RAVEN GUI import were outside the executed checks.

The binary carries no origin flag. The original full-width association preserves the seed and target statistics in its source-bound provenance. Materialized measured edits preserve the accepted quarter-dB sequence and source hashes. A lost editing recipe or pre-quantization request cannot be recovered from a saved sequence. An unclassified embedded input stays unclassified. Model-only sources use the documented synthetic metadata. The full-width measurements are generated data. User implementation review remains open.
