# Common MERLIN commands

[Documentation](../README.md) · [Developer guide](README.md)

Run these in Bash after [registering the checkout environment](project-environment.md).
`MERLIN_PROJECT_ROOT` is loaded by new Bash sessions or the documented source command.
Commands do not require a workstation-specific checkout path or another repository.

## Load the checkout environment

New Bash sessions load the registered root automatically. To use it immediately
in an existing terminal:

```bash
. "${XDG_CONFIG_HOME:-$HOME/.config}/project-env/merlin.sh" &&
cd "${MERLIN_PROJECT_ROOT:?Run environment registration first}"
```

All paths below refer to this registered checkout. If registration is missing,
follow [environment setup](project-environment.md) from the cloned checkout.

## View MERLIN on the VM

The existing VM has a local launch-only wrapper. Use the MERLIN-local Qt runtime:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
MERLIN_QT_RUNTIME_DIR="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64" \
"$MERLIN_PROJECT_ROOT/local/workbench/launch.sh"
```

It discovers the desktop display when DISPLAY is unset and opens the existing
optimized executable without a build. This wrapper is generated/ignored local
state, so it is not guaranteed in a fresh checkout. If it is absent or has been
regenerated to use Cargo, launch the existing binary directly:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
if [[ -z "${DISPLAY:-}" ]]; then
  while IFS='=' read -r setting value; do
    case "$setting" in
      DISPLAY|XAUTHORITY) export "$setting=$value" ;;
    esac
  done < <(systemctl --user show-environment)
fi &&
LD_LIBRARY_PATH="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
QT_PLUGIN_PATH="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64/plugins" \
QML_IMPORT_PATH="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64/qml" \
QML2_IMPORT_PATH="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64/qml" \
QT_QPA_PLATFORM=xcb QT_QUICK_CONTROLS_STYLE=Fusion \
"$MERLIN_PROJECT_ROOT/apps/qt/target/release/merlin-qt"
```

Log in to the VM desktop first. If no display is available, open its desktop
terminal or configure display forwarding. Never reuse an old XWayland
authorization filename. Both recipes require the existing executable and local
Qt SDK; neither builds them. See [Qt setup and VM launch](qt.md).

## Open a complete upstream example on the VM

This opens the checkout executable directly with the synthetic 25 kHz scenario.
It includes UCD, CMTS RxMER, Pre-Eq and the saved instrument budgets:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
MERLIN_QT_RUNTIME_DIR="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64" \
"$MERLIN_PROJECT_ROOT/local/workbench/launch.sh" \
  --workbench "$MERLIN_PROJECT_ROOT/examples/workbench/upstream/synthetic-rxmer-25khz/workbench.merlin.json"
```

Press **Start**, then open **PRBS-RX** to check actual recovery. See the
[block exercise guide](../user/workbench-examples.md#exercise-the-upstream-blocks).
Use `synthetic-rxmer-50khz` in the path for the other numerology. The ideal
examples run too, but intentionally have no RxMER input. Loading stays idle;
verification becomes green only after a successful run.

This uses the optional local wrapper described above. If it is absent, append
the same `--workbench` argument to the direct-executable launch recipe. A desktop
icon or the `merlin` command can select a separately installed, older application;
check its version separately from this checkout. To check this executable:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
LD_LIBRARY_PATH="$MERLIN_PROJECT_ROOT/local/qt/6.8.3/gcc_64/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
"$MERLIN_PROJECT_ROOT/apps/qt/target/release/merlin-qt" --version
```

## Rebuild after UI changes

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
scripts/qt-desktop.sh build
```

This updates the optimized executable, including embedded QML. Use the launch
recipe above afterwards. `scripts/qt-desktop.sh run` is another option, but it
invokes Cargo and may compile before opening the UI.

## Check the affected Qt feature

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
scripts/qt-desktop.sh check
```

Runs the Qt API boundary, formatting, Clippy, adapter and QML checks. Select
targeted tests for smaller changes under the [testing strategy](features/unified-qt-workbench/testing-strategy.md).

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
The save helper stages all non-ignored changes; review pending files first.

## Verification

Checked on 2026-12-01: current executable, MERLIN-local Qt libraries and the
desktop display were inspected read-only; display access passed `xdpyinfo`.
Command syntax, links and skill discovery are checked separately. Launch, build,
tests, cleanup apply and Git mutation are not implied by documenting these recipes.
