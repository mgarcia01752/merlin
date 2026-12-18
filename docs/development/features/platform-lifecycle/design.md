# Platform and runtime lifecycle

## Adoption, December 7, 2026

MERLIN adopted the owner's dated platform policy against local master
`5d3f45a4`. The supplied instruction identifies no foundation Git revision.
The [architecture](../../../architecture.md#platform-runtime-lifecycle),
[requirement](../../../requirements.md#req-platform-lifecycle-01) and
[acceptance task](../../checklist.md#platform-lifecycle-01) own this change.

The pre-change inventory found Ubuntu 22.04 in development provisioning,
native build jobs, DEB dependencies and filenames, installed updater guards
and wheel compatibility tests. The Python source installer admitted future
versions and the release builder targeted CPython 3.10. Existing 24.04 and
26.04 validation jobs used artifacts built on 22.04. Windows x64, deferred
macOS, Qt, Rust and application functionality have separate existing owners.

[Platform policy](../../../../tools/development/platform-support.json) governs
new source installations, builds and release candidates. MINIMUM_BASELINE and
SUPPORTED admit the listed x64 versions. DEPRECATED requires an explicit
transition plan, RETIRED ends active maintenance, EXPERIMENTAL is evaluation
only and NOT_VALIDATED covers unlisted versions. Retirement is a MERLIN
maintenance decision. Canonical publishes its own [release lifecycle](https://ubuntu.com/about/release-cycle).

New Linux release artifacts are built on the minimum baseline. The same
artifacts must pass compatibility checks on both supported Ubuntu versions.
The wheel builder checks the current host before staging notices. CI invokes
it with `--release` to enforce Ubuntu 24.04 for distributable Linux wheels.
The cp312-abi3 wheel targets the CPython stable ABI across all listed minors. Existing tags, asset names, hashes and recorded
results describe those releases only. Move an older installation to a supported
OS and install the first compatible release manually if its updater expects
the retired asset name. Keep the OS-managed interpreter intact.

Changing support requires review of native package metadata, update selection,
standalone Python bootstrap, static analysis, runner labels and clean installs.
Record any explicitly approved exception with project, version, engineering
justification, scope, owner, obligations, validation, review date and retirement
condition. An exception requires a reviewed implementation and tests in its
own scope. The installer rejects Ubuntu 22.04 by default. Only a dated, machine-bound development approval outside the checkout can admit the migrated VM. Release and Python baselines remain unchanged. Consumers adopting this
policy compare their own revision and declarations, reconcile their own ARC,
and retain separate evidence for each release.

## Native Python distribution

The package declares no Python runtime dependencies. PyO3 0.30.1 exposes the
CPython limited API through `abi3-py312`. Maturin 1.16.0 selects extension
linkage at build time. Linux wheels use the native x86_64 platform tag and
Windows uses win_amd64. The stable ABI applies to standard GIL-enabled CPython.
A clean consumer venv installs a binary wheel offline with pip. Source builds,
static analysis, and the Qt application have separate development prerequisites.

The dependency review selected Rust 1.100.1, the current stable patch on
December 7, and kept the locked PyO3 0.30.1 and serde_json 1.0.157 releases.
Maturin is pinned in both the build backend and development tooling.
Scientific algorithms and their independent reference data retain their owners.
[Stable Rust releases](https://blog.rust-lang.org/releases/) ·
[PyO3 releases](https://crates.io/crates/pyo3) ·
[Maturin releases](https://pypi.org/project/maturin/) ·
[Python packaging requirement](../../../requirements.md#req-py-abi3-01).

## Local validation

Executed: `./install.sh --development --dry-run` — exit 0 on Ubuntu 24.04
(CPython 3.12.3, glibc 2.39) and 26.04 (CPython 3.14.4, glibc 2.43) in
disposable x64 containers. APT resolved the declared development packages in
both images. The same command on Ubuntu 22.04 exited 2 before package setup.

The Linux wheel built on Ubuntu 24.04 installed with pip offline in fresh
environments on Ubuntu 24.04 and 26.04. CPython 3.12.16, 3.13.18 and
3.14.10 each passed all five installed namespace tests on both hosts. Wheel
metadata declares zero runtime dependencies. The rebuilt Linux wheel tested across
all six combinations has SHA-256
`411efc03d6e1dbf6d7c90170bc57856eb79d3da2fe2df2558734739e10f06e98`.
All ten standalone Python API
examples ran against the installed wheel on Ubuntu 24.04, including the
multi-capture example invoked with ordinary script import semantics.

| Simulation and reference | Reproduced result |
| --- | --- |
| [4096-QAM notch](../../../user/impairments/experiments.md) | Corrected words increased from 1,057 to 1,273 of 1,273, with zero post-FEC BER in both runs. |
| [256-QAM stress](../../../user/impairments/experiments.md) | At 12, 11 and 9 dB the receiver counted 0, 483 and 74,575 errors respectively in 3,614,928 compared bits. At 9 dB all 254 words were uncorrectable. |
| [50 kHz IUC comparison](../profile-performance/full-width-results.json) | Against the saved 1 MiB runs, IUC 13 reproduced 916 clean words and zero errors. IUC 9 reproduced 648 nonconverged words and 185,777 bit errors. |

The installed Linux wheel passed all 280 native Python cases on Ubuntu 24.04
using fresh Rust reference outputs. The installed inventory found 686 class
operations and eight module functions. The first parity run identified two
test-harness defects. The signature comparison now distinguishes a type-stub
ellipsis from a literal default. The downstream cancellation test gives a
scheduled worker time to acknowledge an interrupt and still requires the
later profiles to remain idle. It passed 12 consecutive targeted runs.
Downstream, upstream and paused full-loop interpreter-interrupt tests also
passed with Python's cross-platform signal delivery.

The Rust workspace run passed 1,052 tests with four skipped by its configured
runner. The separate analysis-only run passed 140 tests. Workspace and
native-binding Clippy passed with warnings denied. Qt passed 721 Rust tests
with two ignored and all 621 QML tests. RustSec found zero vulnerabilities in
the core, Python, Qt and vendored decoder lockfiles. The existing informational
warnings for unmaintained `humantime` and yanked `pin-project-lite` releases
remain visible in the [dependency audit history](../security-checks/design.md).

The owner selected GitHub Actions for Windows x64 acceptance. The
[v0.6.7 release record](#v067-hosted-acceptance) contains the native results.

## Rust toolchain verification

On December 7, 2026, master `b1b8d5c3` already selected Rust 1.100.1.
Its parent used 1.85.1. The release team published 1.100.1 on November 27
to correct iterator trait inference. The stable distribution lists Cargo,
rustfmt and Clippy for x86_64 GNU/Linux and x86_64 Windows MSVC.
[Official announcement](https://blog.rust-lang.org/2026/11/27/Rust-1.100.1/) ·
[Stable distribution manifest](https://static.rust-lang.org/dist/channel-rust-stable.toml).

The remaining change aligns project-owned Cargo compiler requirements, checks
explicit build pins and corrects the setup and external-consumer guides.
The independent decoder keeps its imported manifest and license history.
[Architecture](../../../architecture.md#platform-runtime-lifecycle) ·
[Requirement](../../../requirements.md#req-rust-toolchain-01) ·
[Acceptance task](../../checklist.md#rust-toolchain-01).

On Ubuntu 24.04 x64, `./install.sh --development --dry-run` reported
`Local Rust 1.100.1 ready: 1` with the checkout's toolchain. The
[development installer](../../../../scripts/install-development.sh) reads the
pin from `rust-toolchain.toml` and probes rustc, rustfmt and Clippy under
the project's rustup directory. The dry run performs no installation.

Cargo 1.100.1 reports the requested compiler floor for all eight root workspace
members and the independent Qt, PyO3 and external consumer packages. The
imported decoder's minimum is 1.85. Both PHY build scripts compile the original
QAM geometry source with Clippy checking that upstream minimum. Raising the
downstream minimum enabled diagnostics on fixed-size slices and divisibility
checks. The replacements preserve complete-group order and trailing-remainder
handling. PLC phase divisors are nonzero for both supported numerologies.
The imported bytes, scientific vectors and Cargo lockfiles are unchanged.

Executed: `local/qa/bin/python tools/validation/sw_qa.py ci` — exit 0 — 23
checks on the candidate from `b1b8d5c3`, including Pylint, Ruff, strict mypy,
installed binding smoke, source provenance, rustfmt and warnings-denied
workspace Clippy. Tooling line coverage was 64.1%. The compiler reported
rustc/Cargo 1.100.1, rustfmt 1.11.0 and Clippy 0.1.100.

Executed: `scripts/security-audit.sh` — exit 0 — zero vulnerabilities in
the core, Qt, Python and decoder graphs. The previously recorded unmaintained
and yanked-package warnings remain visible.

Executed: `python tools/python/build_wheel.py --release --out /results/wheel` — exit 0 —
Ubuntu 24.04 x64 produced the 0.6.5 cp312-abi3 Linux wheel. SHA-256
`1a4bda0b4d367d0098ce9634329d3f020d034f06667d944b55511cc8fdf24d8f`.
Offline installation of that same file passed five installed namespace cases
per interpreter on Ubuntu 24.04 and 26.04 with CPython 3.12.16, 3.13.18 and
3.14.10. The consumer environments installed no dependencies. The builder
verified every bundled notice against the staged originals.

The rebuilt wheel ran the two published downstream notch configurations. Both
compared with zero post-FEC errors. Corrected words rose from 1,057 to 1,273
of 1,273. At 50 kHz, the complete upstream verification records for IUC 9 and
13 matched the [saved references](../profile-performance/full-width-results.json).
Both compared 8,388,608 bits. IUC 9 recorded 185,777 bit errors in 648 completed
words and IUC 13 recorded zero in 916. These are independent source comparisons
inside the simulator. The bit and word counts use exact integer equality.

Executed: `scripts/test-local.sh all` — exit 0 — the rerun after the VM restart
passed 1,052 workspace tests (four configured skips), four RxMER variant tests,
14 Rust example invocations, 140 analysis-only tests and the doctest phases.
The interrupted run ended with SIGTERM and provided no whole-suite pass.

Executed: `scripts/cargo-local.sh test --workspace --locked --manifest-path third-party/raven/pnm/Cargo.toml` — exit 0 —
102 tests passed on Ubuntu 24.04. The independent Rust consumer compiled,
and native Python binding formatting and all-target Clippy passed.

The release CLI reproduced 0, 483 and 74,575 errors in 3,614,928 bits for
the 12, 11 and 9 dB downstream stress cases. At 9 dB all 254 words were
uncorrectable. Each case used the documented impairment generator and CLI
channel command. The Ubuntu 24.04 CLI DEB built and its native binary passed
the CLI smoke tests. [Stress experiment](../../../user/impairments/experiments.md#reproduce-the-sweep-from-the-cli).

On Ubuntu 24.04, `scripts/qt-desktop.sh check` passed the public API boundary,
formatting, all-target Clippy, 721 Rust adapter tests (two ignored), the native
debug build and 621 offscreen Qt/QML tests. The build container's modified
Rust sources and native manifests matched the checkout by SHA-256.

The optimized 24.04 desktop DEB passed the extracted-package smoke, including
all bundled workbenches, 105 guide links, private ELF dependencies and offline
startup. On a fresh Ubuntu 26.04 container the same hashed CLI and desktop
DEBs passed installed CLI and desktop smokes. Desktop reinstall, a second
smoke and removal of both packages passed. The container's first apt fetch
failed TLS certificate discovery before installation. The retry supplied the
trusted CA bundle path and retained certificate and package verification.

On Ubuntu 24.04 with CPython 3.12.16, `tools/testing/native_api.py` generated
fresh Rust references, installed the release wheel offline and passed all 280
installed API cases, all ten shipped Python examples and the export inventory.
Its receipt records 54 successful commands, the wheel hash and each test name.
Native Windows, hosted validation and release publication are separate gates.

### Ubuntu FreeType readiness

The v0.6.6 Ubuntu desktop jobs installed `libfreetype-dev` successfully
and then queried dpkg for `libfreetype6-dev`. The missing alias stopped
setup before Qt compilation. The installer now requests and checks
`libfreetype-dev`. The two regression cases reproduced both incorrect
readiness messages before the fix. After the change all six setup tests
and ShellCheck passed. [Master job](https://github.com/mgarcia01752/merlin/actions/runs/48002729918/job/147261529671) ·
[Release job](https://github.com/mgarcia01752/merlin/actions/runs/48002730231/job/147261653919).

### Installed parity time budget

On Windows x64 the v0.6.6 release runner completed every Rust reference and
all ten installed Python examples. Its 280-case unittest process then reached
the 900-second limit used for individual references. The receipt has no exit
code for that process. The whole suite now receives 45 minutes within the
existing two-hour job. References and examples retain their 15-minute limits.
The runner records the applied timeout, preserves its verbose suite log in
the CI artifact and requires all named cases to pass. Four focused runner tests,
Ruff and the testing-tool Pylint gate passed locally.
[Windows run](https://github.com/mgarcia01752/merlin/actions/runs/48002730231/job/147266061159).

The subsequent Windows run reached 45 minutes in the bounded-output comparison.
That case compares a 153 MB independent reference. A deliberate mismatch in a
large report now names the differing field without formatting the entire
report. The installed suite stops on its first failure and CI retains the
Rust reference for reproduction. Every case is still required for a pass.
Both processes use release builds. As a control, an Ubuntu 22.04 reference
compared with the hosted wheel on 24.04 exposed a carrier error-power
difference of about 2 × 10⁻¹⁸. Executing the same Rust binary and installed
wheel together on 24.04 passed all seven bounded-output tests in 21 seconds,
including the injected diagnostic regression. [Windows failure](https://github.com/mgarcia01752/merlin/actions/runs/48011696131/job/147294897752).

Windows then passed the bounded-output comparison and exposed a different
failure on installed test 102. Reading the Rust unity-view JSON through
code page 1252 corrupted the range dash and ellipsis. Reading the JSON bytes
preserves all four projections exactly. Six installed Windows-wheel checks
passed under Wine with the legacy code page, including a CRLF source retained
byte-for-byte through Save/Open. The suite also selects UTF-8 explicitly
for other text readouts. [Native diagnosis](https://github.com/mgarcia01752/merlin/actions/runs/48027727601/job/147349175737).

## v0.6.7 hosted acceptance

[RUST-TOOLCHAIN-01](../../checklist.md#rust-toolchain-01) ·
[PLATFORM-LIFECYCLE-01](../../checklist.md#platform-lifecycle-01) ·
[PY-ABI3-01](../../checklist.md#py-abi3-01).

Executed: `python tools/testing/native_api.py --wheel-dir local/abi3-input --output local/native-api-parity` — exit 0 — 282 installed cases passed on each native parity runner.
Executed: `./scripts/windows/test-installed.ps1` — exit 0 — the installed Windows UI, repair and uninstall checks passed.

On December 8, 2026, the tagged commit
`1afee9e3150b7c239f2038e4acb99ea6314882af` passed the
[Master workflow](https://github.com/mgarcia01752/merlin/actions/runs/48042752265)
and all 29 [Release jobs](https://github.com/mgarcia01752/merlin/actions/runs/48042752817).
The native installation matrix exercised the same platform wheel on CPython
3.12, 3.13 and 3.14 on Windows x64 and both supported Ubuntu x64 versions.
Each independent parity job recorded 282 passing cases, ten installed examples
and 54 successful commands. The hashes below match the published artifacts.

| Tested wheel | SHA-256 | Native parity |
| --- | --- | --- |
| Linux x86_64, cp312-abi3 | `3e988e95ae78060a07898986057ff6eefd45f3d5a643fbcceb4ec231ec7c02bf` | [Ubuntu 24.04](https://github.com/mgarcia01752/merlin/actions/runs/48042752817/job/147400637527) |
| Windows x64, cp312-abi3 | `8b82826b7bd25e2287fe28dc93413de477f4e0285b405d917d2ae1b3b786f6cd` | [Windows Server 2022](https://github.com/mgarcia01752/merlin/actions/runs/48042752817/job/147400637518) |

The release packages passed the [Ubuntu 24.04](https://github.com/mgarcia01752/merlin/actions/runs/48042752817/job/147414211549)
and [Ubuntu 26.04](https://github.com/mgarcia01752/merlin/actions/runs/48042752817/job/147414211436)
installation, execution and removal checks. The Windows desktop passed its
[installed UI, repair and uninstall tests](https://github.com/mgarcia01752/merlin/actions/runs/48042752817/job/147419521186).
The publication job uploaded the Windows MSI, Ubuntu desktop and CLI packages,
Linux CLI archive, both wheels and their [release checksums](https://github.com/mgarcia01752/merlin/releases/tag/v0.6.7).
