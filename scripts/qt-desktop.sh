#!/usr/bin/env bash
#
# Copyright 2026 RAVEN contributors
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
# Build, run or test the MERLIN Qt shell using an explicitly available SDK.
# Arguments: run/build (release), run-debug/build-debug, check, lock.
# No SDK downloads or system installations. Checks retain development profiles.
set -euo pipefail
SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd -- "${SCRIPT_DIR}/.." && pwd)"
ACTION="${1:-run}"
if [[ "${ACTION}" == --help ]]; then
  echo 'Usage: scripts/qt-desktop.sh [run|build|run-debug|build-debug|check|test|lint|lock]'
  echo 'run/build use optimized release mode; debug builds require an explicit action.'
  echo 'Set QT_SDK_DIR to Qt 6.8.3 gcc_64; default: local/qt/6.8.3/gcc_64.'
  exit 0
fi
QT_SDK_DIR="${QT_SDK_DIR:-${PROJECT_DIR}/local/qt/6.8.3/gcc_64}"
if [[ ! -x "${QT_SDK_DIR}/bin/qmake" ]]; then
  echo 'Qt SDK missing. Set QT_SDK_DIR; see docs/development/qt.md.' >&2
  exit 1
fi
export PATH="${QT_SDK_DIR}/bin:${PATH}"
export LD_LIBRARY_PATH="${QT_SDK_DIR}/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
export QMAKE="${QT_SDK_DIR}/bin/qmake"
if [[ "$("${QMAKE}" -query QT_VERSION)" != 6.8.3 ]]; then
  echo "Expected pinned Qt 6.8.3 SDK." >&2
  exit 1
fi
export QT_VERSION_MAJOR=6
export QT_QUICK_CONTROLS_STYLE=Fusion
# Use an independent Cargo cache; existing local/cargo may link into the reference repo.
export PATH="${PROJECT_DIR}/local/cargo/bin:${PATH}"
export CARGO_HOME="${CARGO_HOME:-${PROJECT_DIR}/local/merlin-cargo}"
export CARGO_INCREMENTAL=0
export CARGO_PROFILE_DEV_DEBUG=0
export CARGO_PROFILE_TEST_DEBUG=0
MANIFEST="${PROJECT_DIR}/apps/qt/Cargo.toml"
CARGO=("${SCRIPT_DIR}/cargo-local.sh")
BUILD_PROFILE=(--release)
case "${ACTION}" in
  run-debug|build-debug) BUILD_PROFILE=() ;;
esac
case "${ACTION}" in
  lock) "${CARGO[@]}" generate-lockfile --manifest-path "${MANIFEST}" ;;
  build|build-debug) "${CARGO[@]}" build --manifest-path "${MANIFEST}" "${BUILD_PROFILE[@]}" --locked ;;
  check|lint|test)
    if [[ "${ACTION}" != test ]]; then
      python3 "${PROJECT_DIR}/tools/validation/qt_api_boundary.py"
      "${CARGO[@]}" fmt --manifest-path "${MANIFEST}" -- --check
      "${CARGO[@]}" clippy --manifest-path "${MANIFEST}" --all-targets --locked -- -D warnings
    fi
    if [[ "${ACTION}" == lint ]]; then exit 0; fi
    "${CARGO[@]}" test --manifest-path "${MANIFEST}" --locked
    "${CARGO[@]}" build --manifest-path "${MANIFEST}" --locked
    mkdir -p "${PROJECT_DIR}/docs/development/local/visual-workspace"
    cd "${PROJECT_DIR}/docs/development/local/visual-workspace"
    QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software "${QT_SDK_DIR}/bin/qmltestrunner" -input "${PROJECT_DIR}/apps/qt/tests"
    ;;
  run|run-debug)
    # The pinned development SDK uses XCB, including under XWayland sessions.
    export QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-xcb}"
    # XCB needs DISPLAY even when a Wayland desktop advertises WAYLAND_DISPLAY.
    # Preserve an explicit DISPLAY, including an SSH-forwarded X server.
    if [[ -z "${DISPLAY:-}" ]]; then
      while IFS='=' read -r setting value; do
        case "${setting}" in
          DISPLAY|XAUTHORITY) export "${setting}=${value}" ;;
        esac
      done < <(systemctl --user show-environment 2>/dev/null || true)
    fi
    if [[ -z "${DISPLAY:-}" && ( "${QT_QPA_PLATFORM}" == xcb || -z "${WAYLAND_DISPLAY:-}" ) && "${QT_QPA_PLATFORM}" != offscreen ]]; then
      echo 'Run from the VM desktop terminal, or configure display forwarding.' >&2
      exit 1
    fi
    # Cargo owns the artifact path, including custom target directories.
    # Launch the interactive desktop outside the compiler's CPU affinity.
    executable="$("${CARGO[@]}" build --manifest-path "${MANIFEST}" "${BUILD_PROFILE[@]}" --locked \
      --message-format=json-render-diagnostics | python3 -c '
import json, sys
for message in map(json.loads, sys.stdin):
    if (message.get("reason") == "compiler-artifact" and message["target"]["name"] == "merlin-qt"
            and "bin" in message["target"]["kind"] and message.get("executable")):
        print(message["executable"])
')"
    if [[ ! -x "$executable" ]]; then
      echo 'Cargo did not report the MERLIN desktop executable.' >&2
      exit 1
    fi
    exec "$executable"
    ;;
  *) echo 'Expected run, build, run-debug, build-debug, check, test, lint or lock.' >&2; exit 2 ;;
esac
