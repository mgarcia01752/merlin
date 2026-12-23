# Development setup

## DEV-01: Explicit Ubuntu development installer

### Optional Git configuration

[DEV-01](../../checklist.md#task-dev-01) covers the
[installer requirement](../../../requirements.md#ds-dev-01).
Reuse `install.sh` argument forwarding. Edit `scripts/install-development.sh`
to share one settings list across preview, readiness and installation.
Require explicit opt-in because the identity applies across repositories.
Write as the invoking user after registration and propagate Git failures.
Earlier successful writes may remain if a later key fails. Exercise the installer
with disposable Git configuration and simulated dependencies alongside
`tools/development/tests/test_setup.py`.

On 2026-12-20, the working tree based on `6e725794` passed Bash syntax,
`shellcheck -x install.sh scripts/install-development.sh` and all eight tests in
`python3 -B -m unittest tools.development.tests.test_setup`. An isolated run using
`SetupTests` with stubbed prerequisites and real Git verified default setup,
preview, failed and successful checks, all six global values, unchanged repeat
installation and preservation of `core.editor`. Clean-host installation remains
open under DEV-03. No simulation or Qt behavior changed.

Executed: `python3 -B -m unittest tools.development.tests.test_setup` — exit 0 — 8 setup tests passed.

### GitHub access

[DEV-01](../../checklist.md#task-dev-01) extends the [setup requirement](../../../requirements.md#ds-dev-01).
Keep `install.sh` forwarding unchanged. Edit `scripts/install-development.sh`
to provision missing `gh` on request, check GitHub.com status without printing
account information and run browser login only when required in a terminal.
Propagate failed login or HTTPS helper setup. Use the same Git preferences
including `core.editor=vi` for both options, adding identity only for `--configure-git`. Test using disposable command
stubs in `tools/development/tests/test_github_auth.sh`.

Executed: `bash tools/development/tests/test_github_auth.sh` — exit 0 — Git defaults, vi, identity, login reuse, terminal login and helper failure tests passed.

On 2026-12-21 the working tree based on `617098ea` passed ShellCheck and the
eight existing setup tests. Git used isolated global configuration. GitHub CLI,
registration and package prerequisites were simulated. Live OAuth, package
provisioning and an interactive vi session remain unverified. Simulation and
Qt suites are outside this installer change.

### Original installer scope

Provide `install.sh --development` for Ubuntu 22.04/24.04/26.04 x64. Install only
missing apt prerequisites, then project-local Rust 1.85.1 with rustfmt/Clippy,
Qt 6.8.3 gcc_64 through aqtinstall 3.3.0, and locked Cargo dependency sources.
Do not compile, test, change shell profiles, install MERLIN system-wide or start
services. Only apt uses sudo; run the script as the normal development user.
Reject redirected project-local tool roots before installation writes.

`--check` reports readiness and returns nonzero if incomplete. `--dry-run` prints
the plan. Both are read-only: no downloads, elevation or directory creation.
Qt SDK checks include the version, QML controls/dialogs and QML test tools.
The [Python QA provisioner](../../../../tools/development/python_qa_env.py)
installs and verifies the development tool pins in `local/qa`. Its read-only
plan and check are also used by the parent installer.
[Python QA ownership](../../../architecture.md#python-software-qa).
An explicit complete QT_SDK_DIR is reusable read-only; an incomplete external
SDK override is rejected rather than installed into another checkout.

Packages cover C/C++ Qt interop tooling, Rust build prerequisites, XCB/OpenGL,
GTK native dialogs, fonts, Python development tools, headless QML tests, desktop
validation and local package-building tools. The Qt SDK, not Ubuntu's potentially
different Qt release, supplies Qt libraries and QML modules. There is no C/C++ DSP
or Python production runtime. See scripts/install-development.sh for the list.

## DEV-02: Pinned decoder source fetch

This section retains the original fetch-stage history. The current implementation
uses the ingested source under `third-party/raven/pnm`, verified by
`tools/development/check_sources.py`; its
[source/provenance guide](../../../../third-party/raven/pnm/README.md) supersedes the
former Git-cache prerequisite described below. No sibling checkout is required.

The Qt Cargo manifest and lockfile pin pnm 0.3.6 to upstream revision
5fbd5561f3e06b73486546b5ffa520279080a5eb. Cargo fetches that source into ignored
local/merlin-cargo/git; no RAVEN source is vendored in tracked MERLIN files.
Retain dependency notices under apps/qt/third-party and include applicable notices
in future distributions. The application links the Rust library and needs no
upstream checkout, decoder subprocess, service or network at runtime.

Check cached source identity against the manifest without fetching. Existing
parser evidence remains upstream; focused adapter tests compare the sanitized
binary and its existing JSON export through MERLIN's shared profile validator.
Internet access is required for initial setup; successful source fetching does
not claim support for pristine offline installation.

## Validation

Exercise safe modes and malformed options in a disposable MERLIN-local checkout
with fake host commands that cannot install/download. Check incomplete/wrong SDK
modules. Run host syntax checks and a real dry-run; do not install packages merely
to validate setup tooling. A full clean-machine provisioning run on each Ubuntu
version remains a separate evidence requirement.

Validated safe modes on Ubuntu 22.04: three isolated setup tests pass, shell
syntax/ShellCheck pass, existing SDK checks pass (including libexec/qmlcachegen),
and the real dry-run reports readiness/missing packages without installation.
All 70 declared packages are present in this host's configured Ubuntu metadata.
Pinned cached Git source identity matches the manifest. No apt install or fresh
Rust/Qt provisioning was executed. Pristine setup on all three Ubuntu versions
remains DEV-03 and is not claimed by these checks.

### DEV-01 local picker prerequisites

[DEV-01](../../checklist.md#task-dev-01) provisions the tools in the [local picker guide](../../setup.md#local-picker-testing).
On 2026-12-10, APT resolved the picker package set with `--no-install-recommends`
in clean Ubuntu 24.04 and 26.04 amd64 containers (Wine 9.0 and 10.0 respectively).

Executed: `local/qa/bin/python -m unittest discover -s tools/development/tests -p test_setup.py` — exit 0 — seven installer tests passed, including package reporting in both safe modes.

Full host provisioning remains
tracked under [DEV-03](../../checklist.md#task-dev-03).

## DEV-01 correction: VM display and standalone launch references

The XCB development launcher must discover `DISPLAY` when absent, including
Wayland desktop sessions that already supply `WAYLAND_DISPLAY`. Preserve an
explicit display/authorization for forwarded sessions and reject an unavailable
XCB display before invoking Cargo. Explicit offscreen execution remains valid.
Owner: `scripts/qt-desktop.sh`; acceptance:
`tools/development/tests/test_qt_display.py` and the existing binary's real XCB
startup smoke. This repairs the existing setup contract rather than changing
scientific, API, persistence or UI behavior. DEV-03 provisioning remains open.

The ignored VM launcher must use MERLIN's existing binary and an owned Qt
runtime, without Cargo or a sibling repository. Remove stale dangling toolchain
references to the former viewer checkout. RAVEN is the current upstream product
name; immutable GitHub source identities, imported bytes and copyright holders
remain historical evidence. The architecture retains its former section anchor.

Validation passed: four isolated launcher regression cases, `bash -n`,
ShellCheck and requirement/architecture/feature-link checks. The real existing
Qt binary passed `--smoke-test` through the repaired VM launcher with `DISPLAY`
and `XAUTHORITY` initially absent and `WAYLAND_DISPLAY` present. The launcher
discovered the live desktop and exited zero with `MERLIN_QT_STYLE=Fusion`.
`xdpyinfo` confirmed access; `libxcb-cursor.so.0` was already installed and no
system installation was needed. The ignored launcher uses MERLIN's installed
`/usr/lib/merlin` runtime, not a reference repository SDK. Its configuration and
the removed dangling links remain VM-local changes.

No Rust/Qt source, scientific algorithms or public API changed. Full simulation,
Qt rebuild/QML regression, Python wheel and release suites were not required
or executed. This launch smoke does not establish that the prebuilt executable
was rebuilt from the current checkout or establish pristine provisioning.
