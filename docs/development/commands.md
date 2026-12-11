# Common MERLIN commands

[Documentation](../README.md) · [Developer guide](README.md)

Use Bash on the VM. The installed desktop app can be opened from any directory.
Development commands use the [registered checkout environment](project-environment.md).

## View MERLIN on the VM

**Installed Ubuntu desktop app.** From a terminal on the VM’s graphical desktop:

```bash
merlin
```

The Ubuntu desktop package supplies the launcher and its Qt runtime. To check
which launcher the shell resolves and which desktop version it runs:

```bash
command -v merlin && merlin --version
```

**Development checkout, already built.** To open the existing release binary
on the VM desktop, run this as the user signed in to that desktop. It also
works from a VS Code or SSH terminal with an empty `DISPLAY`. The user service
manager supplies the desktop's current display and X11 credentials.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
qt_sdk="${QT_SDK_DIR:-$PWD/local/qt/6.8.3/gcc_64}" &&
systemd-run --user --collect --working-directory="$PWD" \
  --setenv="LD_LIBRARY_PATH=$qt_sdk/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  --setenv="QT_PLUGIN_PATH=$qt_sdk/plugins" \
  --setenv="QML_IMPORT_PATH=$qt_sdk/qml" \
  --setenv=QT_QPA_PLATFORM=xcb \
  "$PWD/apps/qt/target/release/merlin-qt"
```

This launches directly on the VM screen and returns the terminal prompt.
If the desktop session is unavailable, sign in to the VM graphical desktop.

**Development checkout, build and run.** To run the UI from your source changes, use the
tracked helper from any directory:

```bash
"${MERLIN_PROJECT_ROOT:?Load the project environment first}/scripts/qt-desktop.sh" run
```

This checks the optimized build with Cargo before launching. It uses the SDK
from development setup or an explicit `QT_SDK_DIR` and locates the executable
through Cargo. Run from the VM’s graphical terminal. With X11 forwarding, the
helper honors the current `DISPLAY`; if it is unset, the helper checks the user
session for `DISPLAY` and `XAUTHORITY`. See [Qt development](qt.md) and the
[Ubuntu desktop installation guide](../user/install/ubuntu-desktop.md).

## Load the checkout environment

New Bash sessions load the registered root automatically. To load it in an
existing terminal:

```bash
. "${XDG_CONFIG_HOME:-$HOME/.config}/project-env/merlin.sh"
```

If the registration file is missing, follow [environment setup](project-environment.md)
from your cloned checkout. The installed app works independently of this variable.

## Open a complete upstream example on the VM

With the Ubuntu desktop package installed, locate the example in the package’s
file list and open it directly:

```bash
wb=$(dpkg-query -L merlin | grep '/examples/workbench/upstream/synthetic-rxmer-25khz/workbench\.merlin\.json$') &&
    test -f "$wb" && merlin --workbench "$wb"
```

In a development checkout, launch the tracked helper above. Use **File → Open**
and select `examples/workbench/upstream/synthetic-rxmer-25khz/workbench.merlin.json`
inside your registered checkout. The example includes UCD, CMTS RxMER, Pre-Eq
and saved instrument budgets. Press **Start**, then open **PRBS-RX** to check
recovery. Choose `synthetic-rxmer-50khz` for the other spacing.
[Upstream block exercise guide](../user/workbench-examples.md#exercise-the-upstream-blocks)

## Rebuild after UI changes

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
scripts/qt-desktop.sh build
```

This updates the optimized executable, including embedded QML. Use the development
checkout launch command above to open that build.

## Check the affected Qt feature

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
scripts/qt-desktop.sh check
```

Runs the Qt API boundary, formatting, Clippy, adapter and QML checks. Select
targeted tests for smaller changes under the [testing strategy](features/unified-qt-workbench/testing-strategy.md).

## Quiet test output in VS Code

To disable the animated nextest bar in VS Code’s integrated Bash terminal,
add this block to `~/.bashrc` on the VM and open a new VS Code terminal:

```bash
if [[ "${TERM_PROGRAM:-}" == "vscode" ]]; then
    export NEXTEST_SHOW_PROGRESS=none
    export NEXTEST_STATUS_LEVEL=fail
fi
```

Failures and the final summary remain visible. This changes nextest reporting
for new VS Code shells. The VM console keeps its usual display, and the release
helper uses the same tests and worker count. [Local test runner](build.md)

## Disk cleanup

Preview this checkout's inactive debug compiler caches first:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
python3 -B tools/maintenance/disk_cleanup.py --repo .
```

After reviewing the selection, remove only the eligible caches:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
python3 -B tools/maintenance/disk_cleanup.py --repo . --apply
```

For compiled debug test outputs only, preview with the command below. Add
`--apply` after reviewing its output.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
python3 -B tools/maintenance/disk_cleanup.py --repo . --debug-test-outputs-only
```

To reclaim those same outputs before a patch push on the VM:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/git/git-push.sh --tag-patch --clean-debug
```

For a branch push, use `--master --clean-debug`. Eligible tests may rebuild
during validation. The standalone command above previews the selection first.

For the whole debug build tree, use `--clean-debug-build`. To preview all supported
cache families, including release builds, old VS Code servers and user caches:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
python3 -B tools/maintenance/disk_cleanup.py --repo . --force-clean-all
```

Add `--apply` to reclaim the listed space. To apply the same selection before
a patch push, use `tools/git/git-push.sh --tag-patch --force-clean-all`.

The tool rechecks active use, Git/source protection, artifacts and Cargo locks.
Release caches, editor/user caches and historical Python environments require
additional explicit options. Use `--keep PATH` for retained runtime data or
environments. Read [cleanup scope, wider options and limits](../user/disk-cleanup.md).
Cleanup can make the next build slower; skipped paths are not reclaimed space.

## Disk and Git status

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
df -h .
```

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
git status --short --branch
```

For local save and guarded push commands, use the [Git workflow](git.md).
A plain `tools/git/git-save.sh --commit-msg "<message>"` stages all non-ignored changes and commits locally. Add `--test` for applicable tests, `--lint-checker` for static checks, or both flags. Review pending files first.
