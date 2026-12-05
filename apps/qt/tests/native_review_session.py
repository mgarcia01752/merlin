# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Launch a native MERLIN review in an isolated profile and read bounded event records."""
from __future__ import annotations
from collections.abc import Iterator, Sequence
from typing import BinaryIO
from contextlib import contextmanager
import os
from pathlib import Path
import signal
import subprocess
import time

from full_width_review import (
    MAX_PENDING_BYTES, NativePicker, PICKER_DEADLINE_SECONDS, POLL_SECONDS,
    ROOT, TEXT_READ_BYTES,
)


def records(reader: BinaryIO, process: subprocess.Popen[bytes], deadline: float) -> Iterator[tuple[str, str]]:
    """Yield complete marker/data pairs until the native desktop exits or the deadline expires."""
    pending = b""
    while time.monotonic() < deadline:
        chunk = reader.read(TEXT_READ_BYTES)
        if not chunk:
            if process.poll() is not None:
                return
            time.sleep(POLL_SECONDS)
            continue
        pending += chunk
        if len(pending) > MAX_PENDING_BYTES:
            raise ValueError("oversized native diagnostic record")
        lines = pending.split(b"\n")
        pending = lines.pop()
        for line in lines:
            record = line.decode(errors="replace").partition("MERLIN_")[2]
            marker, _, data = record.partition(" ")
            yield marker, data
    raise TimeoutError("native review exceeded its deadline")


@contextmanager
def session(command: Sequence[str | Path], output: Path, duration: float) -> Iterator[tuple[subprocess.Popen[bytes], NativePicker, Iterator[tuple[str, str]]]]:
    """Run a native X11 window and its file choosers, preserving stdout/stderr and cleanup."""
    if not os.environ.get("DISPLAY"):
        raise ValueError("Use a private X display such as xvfb-run -a")
    sdk = Path(os.environ.get("QT_SDK_DIR", ROOT / "local/qt/6.8.3/gcc_64")).resolve()
    env = {**os.environ, "LC_ALL": "C.UTF-8", "QT_QPA_PLATFORM": "xcb", "QT_QUICK_BACKEND": "software",
           "QT_QUICK_CONTROLS_STYLE": "Fusion", "LD_LIBRARY_PATH": str(sdk / "lib"),
           "QML_IMPORT_PATH": str(sdk / "qml"), "QT_PLUGIN_PATH": str(sdk / "plugins"),
           "XDG_CONFIG_HOME": str(output / "config"), "XDG_CACHE_HOME": str(output / "cache"),
           "GSETTINGS_BACKEND": "memory"}
    log_path = output / "native.log"
    with log_path.open("xb") as log, log_path.open("rb") as reader:
        process = subprocess.Popen(command, cwd=ROOT, env=env, stdout=log, stderr=subprocess.STDOUT,
                                   start_new_session=True)
        picker = None
        try:
            picker = NativePicker(process.pid)
            yield process, picker, records(reader, process, time.monotonic() + duration)
        finally:
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGTERM)
                process.wait(timeout=PICKER_DEADLINE_SECONDS)
            if picker:
                picker.close()
