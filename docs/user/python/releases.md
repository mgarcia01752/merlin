# Python wheel releases

[Python installation and API guide](README.md) · [Downstream installation](integration.md) · [Release overview](../install/README.md)

This page describes MERLIN's Python release assets and their required checks.
It is separate from the installation guide so package delivery rules and native
validation evidence have one maintained location.

## Release targets and filenames

The release builders produce one **CPython 3.12 stable ABI** wheel per x64 platform. Each wheel supports CPython 3.12, 3.13 and 3.14:

| Native runner | Release wheel pattern | Library inside |
| --- | --- | --- |
| Ubuntu 24.04 x86_64 | `merlin_ofdm-<version>-cp312-abi3-linux_x86_64.whl` | `merlin/_native.abi3.so` |
| Windows 2022 x64, MSVC | `merlin_ofdm-<version>-cp312-abi3-win_amd64.whl` | `merlin/_native.pyd` |

Install the wheel, not the raw `.so` or `.pyd`. Each wheel includes the Rust
engine, native Python bindings and complete dependency notices. The consumer
needs neither Qt, a MERLIN CLI executable nor a Rust compiler. CPython ABI and
architecture must match. A native `linux_x86_64` wheel is not a manylinux promise;
other Linux distributions/Python versions and macOS are outside this release matrix.

## Release gate

Only a version-tag Release run enables the shared workflow's `python-wheels`
job. Ordinary master/PR validation skips this matrix. Ubuntu and Windows each:

1. Install CPython 3.12 x64, Rust 1.100.1 and the [pinned wheel and QA tools](../../../tools/python/typing-requirements.txt). Windows selects MSVC
   and uses PowerShell; Ubuntu uses Bash. Git Bash must not precede MSVC with its
   unrelated `link.exe` utility. Both Windows jobs use the shared native
   `scripts/windows/setup-msvc-ci.ps1` helper; no Node-based MSVC action is needed.
2. Fetch the locked binding graph and build the optimized wheel through
   `tools/python/build_wheel.py`, preserving licenses/notices.
3. Verify filename, distribution/version, CPython ABI/platform tags, native
   extension type and required legal files.
4. Create a fresh temporary venv, install that wheel with no dependencies/network,
   and verify the imported native module resides inside that environment. Run strict
   mypy consumers with that interpreter as the package-discovery target.
5. Run the actual single-capture and explicit CM channel-estimate examples using isolated
   Python from outside the checkout. It must complete with this fixture's
   82 total codewords, zero corrected/uncorrectable words and BER `0.000e+00`.
   These are actual engine outcomes, not replacement estimates.
6. Stage only the successful wheel and its `SHA256SUMS`, retaining a separate JSON
   report with platform, native path, output, checksum, elapsed time and status.

Both native wheel artifacts are required by release collection. Missing artifacts,
failed jobs or modified checksummed bytes block publication. Existing CodeQL,
RustSec and application test/package gates remain required. Wheel jobs add no
Windows CLI package or desktop dependency.

The installed API jobs run Python examples in a clean environment on Windows
and Ubuntu. For example, [Windows Server 2022 validation at 40bf58c7](https://github.com/mgarcia01752/merlin/actions/runs/50508985275/job/155851792677)
passed all 11 examples and 292 installed parity tests. Check the release assets
for the wheel published for your version. A successful runner test covers that
environment only.

## Download, verify and install

Select the stable ABI wheel for your supported CPython interpreter and OS from the chosen
MERLIN GitHub release. Download its `SHA256SUMS` alongside it. Pin the exact
version and verified hash in the consuming project; do not infer asset existence
from a tag or this filename pattern.

On Ubuntu, verify downloaded assets with `sha256sum --ignore-missing --check
SHA256SUMS`. On Windows, compare `Get-FileHash <wheel-file> -Algorithm SHA256`
with that wheel's entry in `SHA256SUMS`. Then use the consuming environment's
interpreter to install the downloaded file:

```text
python -m pip install --no-index --only-binary=:all: <downloaded-wheel-file>
python -c "import merlin; print(merlin.__version__)"
```

Use a venv rather than a system-wide install. The [downstream integration guide](integration.md)
explains local environments, exact version/tag requirements and hash-pinned
consumer dependencies. The native API [examples](../../../examples/api/README.md)
require their documented fixture files from the matching source checkout;
these measurement examples are not embedded in the wheel.

## Local validation helper

After building a fresh wheel directory, run this with the matching development
interpreter that has the pinned mypy installed. The helper creates an independent
consumer environment for the wheel.

```text
python tools/python/smoke_wheel.py --wheel-dir <new-wheel-directory> --output <new-asset-directory> --report <report.json>
```

The helper creates/removes its temporary venv, leaves inputs untouched and rejects
an existing output directory. It publishes nothing. Reports/artifacts belong in
ignored `local/`, `dist/` or `docs/development/local/` folders. Native Windows
validation must run on Windows; a passing Linux check cannot verify its `.pyd`.

## Ubuntu 24.04 and 26.04 compatibility

Support covers the x64 LTS target family, with explicit release checks on
24.04 and 26.04. It is not a promise for every future Ubuntu release.
The `ubuntu24.04` asset name identifies the build baseline and identifies new releases.
The release-only `ubuntu-compatibility` matrix downloads the original 24.04
wheel and desktop DEB, verifies checksums, runs the Python single-capture examples
in a clean CPython 3.12 environment, and exercises desktop install/reinstall/
removal. No replacement packages are built on newer hosts. Both jobs must pass
before publication. The newly added 24.04/26.04 installed checks are pending
hosted execution; configuration alone is not runtime evidence.

### API example timing

Shared Rust checks run `tools/testing/api_examples.py` through the all/example
phases of `scripts/test-local.sh`. Per-example elapsed wall time includes
incremental compilation; logs and timing JSON are under `local/api-example-tests/`.
Native wheel smoke checks record `example_elapsed_seconds` separately from
`elapsed_seconds` for the complete isolated-wheel validation. Both print timing
on failure as well as success; release publication still requires passing checks.

The isolated wheel check runs both `run_single_capture.py` and
`run_single_capture_cm_chan_est.py`. It validates each fixture's completed FEC
output, records each example's elapsed seconds under `examples`, and records
summed example time under `example_elapsed_seconds`. Total `elapsed_seconds`
also includes environment creation and installation. A failed example blocks
asset staging; the timing record is still written.

## Python-only installer validation

The shared Master/Release workflow also exercises `install.sh --install-pymerlin`
on Ubuntu 24.04/26.04 with CPython 3.12/3.13/3.14 respectively and Windows
with CPython 3.14. The installer smoke reads `merlin.__version__`; it does not run
a simulation. Existing wheel/example validation remains separate. These source
build checks do not add new release-wheel assets or establish future Python
compatibility. Hosted results remain required.
