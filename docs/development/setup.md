# Development setup on Ubuntu

Local full tests use `scripts/test-local.sh all`. First use downloads a pinned,
checksum-verified nextest binary into ignored local storage; no extra host
package or global installation is required. See [parallel validation](build.md#parallel-local-tests).

Development setup supports Ubuntu 24.04 and 26.04 x64. Ubuntu 24.04 is
the minimum build host for Linux release artifacts. See the [platform validation
record](features/platform-lifecycle/design.md#local-validation). Run from a MERLIN checkout as your normal user:

```bash
./install.sh --development --dry-run
./install.sh --development
./install.sh --development --check
```

The install action uses sudo apt-get for missing system packages. It prepares
the Rust version in [rust-toolchain.toml](../../rust-toolchain.toml), rustfmt/Clippy, Qt 6.8.3 gcc_64 and locked
Cargo dependencies. It does not compile, test, install the application or start
services. Successful setup also [registers the checkout root](project-environment.md)
in managed user Bash blocks, with backups. Check and dry-run never install,
download or change shell files.
The development installer delegates Python QA setup to
[`python_qa_env.py`](../../tools/development/python_qa_env.py), which uses the
[same pins as CI](../../tools/python/typing-requirements.txt). The commit helper
uses this interpreter automatically. To repair only those tools, run
`python3 -IB tools/development/python_qa_env.py install`.
The exact package list lives in scripts/install-development.sh.

### Global Git settings

Run `./install.sh --development --git-defaults` for `core.editor=vi`, `pull.ff=only`,
`fetch.prune=true` and `diff.algorithm=histogram`. This preserves your identity. Both Git options install `vim-tiny` if `vi` is missing.
For the same preferences plus GitHub sign-in, use

```bash
./install.sh --development --git-defaults --github-auth
```

Run `./install.sh --development --configure-git --dry-run` to preview the values.
Run `./install.sh --development --configure-git` to replace these settings for
**all repositories under your user account** after setup succeeds.
Ordinary setup leaves Git configuration alone. Add `--check` to the opt-in
command to verify the settings without writing.

| Global key | Value | Effect |
| --- | --- | --- |
| core.editor | vi | Open Git commit messages in vi |
| user.name | Maurice Garcia | Default commit author name |
| user.email | mgarcia01752@outlook.com | Default commit email |
| user.useConfigOnly | true | Require a configured identity instead of guessing |
| pull.ff | only | Stop when a pull requires reconciling divergent histories |
| fetch.prune | true | Remove stale remote-tracking references on fetch |
| diff.algorithm | histogram | Match less frequent lines when computing diffs |

### GitHub access

Run `./install.sh --development --github-auth` from a terminal to include
GitHub.com access. Setup installs Ubuntu's `gh` package if the CLI is missing.
It reuses a working login or starts [browser sign-in](https://cli.github.com/manual/gh_auth_login).
It then [configures the Git credential helper](https://cli.github.com/manual/gh_auth_setup-git)
for GitHub.com HTTPS repositories under your account. Existing SSH remotes stay unchanged.
Your GitHub permissions determine which repositories and release assets you can manage.

Add `--dry-run` to preview without contacting GitHub. Add `--check` to test
[login status](https://cli.github.com/manual/gh_auth_status) without signing in.
Combine with `--configure-git` only if you also want the global settings above.
Omit `--github-auth` to skip GitHub setup entirely.

### Development packages

| Development area | Included prerequisites |
| --- | --- |
| Builds and Qt bridge | GCC/C++, CMake, Ninja, pkg-config, Clang, linker tools |
| Qt rendering/dialogs | OpenGL/EGL, XCB/XKB, GTK/GLib, fonts and related headers |
| Local tooling | Pinned Pylint, mypy, Ruff, coverage.py and maturin in `local/qa`, Python virtual environments, PIL/GTK screenshot support, shellcheck |
| GUI tests and packaging | Xvfb, Xauth, X11 utilities, desktop-file validation, dpkg tools |
| Downloads/source | CA certificates, curl, Git and archive tools |

### Local picker testing

Development setup installs Ubuntu's Wine x64 runtime, `msiextract` (from
`msitools`), Openbox and Xvfb for exercising a Windows Workbench on a private
display. It also installs xdotool, D-Bus and Python AT-SPI for the Linux
picker test. Setup only provisions the tools. To check an existing development
installation, run `./install.sh --development --check`.

Verify a downloaded Windows x64 MSI against the release checksums, extract it
with `msiextract -C <empty-directory> <package.msi>`, and launch the extracted
`MERLIN/merlin-qt.exe` with `wine` in your desktop session. Keep the adjacent
DLLs, plugins and examples together. Open **Configure WorkBench → Open Existing**,
cancel, then select **File → Open** and verify both direction folders appear.
For automated Linux testing, see the [GTK picker command and native Windows
acceptance checks](features/workbench-examples/design.md#windows-native-open-regression).

The Qt/XCB list follows the [Qt Linux requirements](https://doc.qt.io/qt-6.8/linux-requirements.html).
Qt archives include qtbase, qtdeclarative (Quick/Controls/Dialogs), qtshadertools,
qtsvg, qttools and ICU. The pinned aqtinstall 3.3.0 runs only in the development
virtual environment under local/qt-tools; no Python sidecar is used by MERLIN.

Downloaded SDKs/toolchains and registry caches live under ignored local/.
The PNM 1.0.0 codec, its original tests and licensed fixture closure are
tracked under [third-party/raven/pnm](../../third-party/raven/pnm/README.md). All consumers
use local Cargo paths, with original source hashes and notices preserved.
No other project repository, private repository credential or warm Git source
cache is required. `tools/development/check_sources.py` verifies the imported
source inventory without network access or writes. Both `--check` and
`--dry-run` report pinned source readiness. Development setup verifies the
reviewed source at `467eb07405204f45a10c250162337ad592cdaca0` and uses locked
dependencies. Rust, wheel, CLI and desktop builds include the native library.
No separate RAVEN application or Python package is required.

Build and run after setup:

```bash
scripts/qt-desktop.sh build
scripts/qt-desktop.sh run
```

The helper defaults to local/qt/6.8.3/gcc_64 and launches through XCB/XWayland
unless QT_QPA_PLATFORM is explicitly selected. Native Wayland-specific validation
is not claimed. To reuse an existing complete SDK,
set QT_SDK_DIR before running setup/check/build; setup only validates that override
and never installs into it. Local tool roots redirected outside MERLIN are
rejected during installation to avoid modifying another checkout.

Internet access and configured Ubuntu repositories are needed for first setup.
An existing cached build may work offline; this is not a pristine offline-install
promise. Re-running setup preserves Cargo build outputs and installs only missing
apt packages. See [Qt development](qt.md), [Rust builds](build.md) and
[setup design](features/development-setup/design.md).
