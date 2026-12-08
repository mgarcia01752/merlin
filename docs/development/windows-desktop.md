# Windows desktop build and MSI

[Native delivery](native-delivery.md) · [Design](features/windows-desktop/design.md)

Use native Windows x64 and PowerShell 7 in a Visual Studio 2022 x64 Native Tools
environment. Install the C++ desktop workload/Windows SDK (cl.exe, link.exe and
rc.exe), Rust 1.100.1 with rustfmt/Clippy, Python3.12, CMake and Ninja. WiX3.14.1
is needed only for the MSI. These are development prerequisites, not installed
application dependencies. No execution-policy bypass is needed or supported.

```powershell
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy
./scripts/windows/qt-desktop.ps1 setup
./scripts/windows/qt-desktop.ps1 check
```

Setup explicitly downloads the pinned Qt6.8.3 MSVC2022 x64 SDK through
`aqtinstall==3.3.0` into checkout-local `local/`. Build/check reuse existing tools.
A complete explicit `QT_SDK_DIR` remains read-only. SDKs/caches are not release
payload. The native job uses windows-2022 and caches by platform/toolchain/locks.

Both Windows CI jobs initialize MSVC through
`scripts/windows/setup-msvc-ci.ps1`. It finds VS 2022 with the x64 C++ workload,
loads Microsoft's `Launch-VsDevShell.ps1`, checks the selected linker and SDK
tools, and exports changed environment variables for subsequent steps. This
replaces the Node 20-based `ilammy/msvc-dev-cmd@v1` action without requiring a
JavaScript runtime. PowerShell remains the Windows build shell. Local workflow
checks cover wiring; native execution of this replacement remains pending CI.
See [Microsoft's developer-shell documentation](https://learn.microsoft.com/en-us/visualstudio/ide/reference/command-prompt-powershell?view=visualstudio).

With WiX3.14.1 installed and `WIX_BIN` pointing to its bin directory:

```powershell
./scripts/windows/qt-desktop.ps1 package
```

This compiles release `merlin-qt.exe`, embeds the MERLIN icon/version resource,
uses windeployqt to resolve QML/native plugins, copies app-local redistributable
CRT files and stages the shared examples/docs/notices. The relocated GUI/examples
are exercised with SDK paths removed. No Windows CLI is built or packaged.
Desktop staging excludes standalone requests in `examples/cli/`; the
[example index](../../examples/README.md) explains the retained UI/shared data.
The MSI uses the normal installation UI, selectable folder, unchecked desktop
shortcut and Start menu entry. It never launches the app elevated.

Fresh output `dist/windows-desktop/` contains only the canonical MSI and
SHA256SUMS. Existing output/stage/report directories are rejected. Retain the
sibling `windows-desktop-stage`, `windows-desktop-wix` and
`windows-desktop-report.json` as local evidence. The report separates installer
bytes, installed file bytes, prerequisites and unsigned status. No Windows size
measurement is claimed before native packaging. No package is installed here.

Regenerate the tracked ICO/BMP artwork with `python tools/branding-windows.py`
using Pillow (development only; Ubuntu development setup already provides it).
`packaging/windows/provenance.json` records source/output hashes. WiX's adapted
installer UI retains its upstream notice, reciprocal license and source provenance.
Original input artwork remains untouched; no macOS assets are generated.

On disposable GitHub Windows runners only, `scripts/windows/test-installed.ps1`
checks default install, repair, removal, opted-in shortcut install, offline GUI/
examples and final removal while preserving a user WB. It retains MSI logs.
For tag releases and manual `windows_msi_review` runs, **Windows x64 desktop UI**
uploads the MSI and SHA256SUMS. **Windows x64 installed UI and MSI lifecycle**
downloads that run's package and verifies its bytes before installation. If only
the installer job fails, choose **Re-run failed jobs** to reuse the successful
build. The build report is in `merlin-windows-packaging-evidence` and installed
picker and MSI logs are in `merlin-windows-installer-evidence`.
Do not run machine-changing tests on a normal development workstation.

Local Linux Python/Qt checks validate source contracts and Linux regression
behavior. v0.2.7 passes hosted Windows compilation/runtime, MSI installation,
registered icon/hash, repair, optional shortcut and uninstall checks. Common Item
Dialog interaction, MSI wizard appearance, SmartScreen behavior and cross-version
upgrade/downgrade still need interactive/native evidence. See the
[hosted record](features/windows-desktop/validation.md#ui-msi-02-successful-native-release-validation). Signing, automatic Windows updates/restart and macOS are
out of scope. Master/Release retain their existing Ubuntu/security gates and
publish only after every required job succeeds; no push is implied by this work.

Reviewed third-party notice resources under `tools/packaging/resources/` must
retain their original bytes on every checkout. The scoped `.gitattributes` rule
disables Git line-ending conversion there because provenance hashes verify the
exact files. Never update a reviewed digest solely to accommodate checkout CRLF;
a checksum failure reports the source path and expected/actual hashes.
