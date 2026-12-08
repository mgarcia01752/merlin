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
own scope. No exception is currently authorized. Consumers adopting this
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

The owner selected GitHub Actions on the next separately authorized push for
Windows x64 acceptance. The Windows builder, three CPython installation jobs,
and native parity job must pass before the release can be accepted.
