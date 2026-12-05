#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Exercise both Workbench Open routes on a private X11/AT-SPI desktop."""
from __future__ import annotations
from collections.abc import Callable, Iterator
from typing import TypeVar
import argparse
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time

import pyatspi


# The type of a successful, nonempty observation returned by the polled desktop operation.
Observation = TypeVar("Observation")


TIMEOUT_SECONDS = 30
POLL_SECONDS = 0.2
EXAMPLE = Path("downstream/single/workbench.merlin.json")
OPEN_TITLE = "Open MERLIN Workbench"
SAVE_TITLE = "Save MERLIN Workbench"


def _wait_for(observe: Callable[[], Observation | None], description: str) -> Observation:
    """Wait for a native window, accessible element or saved file to appear."""
    deadline = time.monotonic() + TIMEOUT_SECONDS
    while time.monotonic() < deadline:
        try:
            result = observe()
        except RuntimeError:  # An accessible node can disappear between events.
            result = None
        if result:
            return result
        time.sleep(POLL_SECONDS)
    raise TimeoutError(description)


def _xdo(*arguments: str, check: bool = True) -> str:
    """Send input to the private display or find a visible native window."""
    result = subprocess.run(["xdotool", *arguments], check=check,
                            capture_output=True, text=True, timeout=TIMEOUT_SECONDS)
    return result.stdout.strip()


def _windows(title: str) -> list[str]:
    """Read matching native window identifiers from the X11 window list."""
    return _xdo("search", "--onlyvisible", "--name", title, check=False).splitlines()


def _descend(node: pyatspi.Accessible | None) -> Iterator[pyatspi.Accessible]:
    """Traverse accessibility nodes to locate children of the native picker."""
    if node is not None:
        yield node
        for child in node:
            yield from _descend(child)


def _click_button(name: str) -> None:
    """Invoke the visible QML button through Qt accessibility."""
    def find() -> pyatspi.Accessible | None:
        """Find the requested accessibility object while polling the running workbench."""
        return next((node for node in _descend(pyatspi.Registry.getDesktop(0))
                     if node.name == name and node.getRoleName() == "push button"
                     and node.getState().contains(pyatspi.STATE_SHOWING)), None)
    button = _wait_for(find, name)
    if not button.queryAction().doAction(0):
        raise AssertionError(f"Could not invoke {name}")


def _direction_folders_visible(examples: Path) -> bool:
    """Check the native picker exposes both direction-specific example folders."""
    for application in pyatspi.Registry.getDesktop(0):
        for dialog in application:
            if dialog.name == OPEN_TITLE:
                names = {node.name for node in _descend(dialog)
                         if node.getState().contains(pyatspi.STATE_SHOWING)}
                if {"downstream", "upstream"} <= names:
                    environment = Path(f"/proc/{dialog.get_process_id()}/environ").read_bytes()
                    assert b"MERLIN_NATIVE_OPEN_DIRECTORY=" + os.fsencode(examples) in environment.split(b"\0")
                    return True
    return False


def _workbench_ready() -> bool:
    """Wait until the project owner has drained the last file operation."""
    return any(n.name == "Start simulation" and n.getState().contains(pyatspi.STATE_ENABLED)
               and n.getState().contains(pyatspi.STATE_SHOWING)
               for n in _descend(pyatspi.Registry.getDesktop(0)))


def _workbench_answers_accessibility(process_id: int) -> bool:
    """Ask the Qt GUI thread for live window geometry while the helper is open."""
    for app in pyatspi.Registry.getDesktop(0):
        if app.get_process_id() == process_id:
            return any(window.queryComponent().getExtents(pyatspi.DESKTOP_COORDS).width > 0
                       for window in app)
    return False


def _picker(main: str, examples: Path, *, configure: bool = False, save: bool = False, path: Path | None = None) -> None:
    """Open the real native dialog, then cancel or select a local path."""
    if configure:
        _click_button("Configure WorkBench")
        _click_button("Open Existing…")
    else:
        _xdo("windowfocus", "--sync", main)
        _xdo("key", "--clearmodifiers", "ctrl+shift+s" if save else "ctrl+o")
    title = SAVE_TITLE if save else OPEN_TITLE
    window = _wait_for(lambda: _windows("^" + title), title)[-1]
    _xdo("windowfocus", "--sync", window)
    if save:
        process_id = int(_xdo("getwindowpid", main))
        _wait_for(lambda: _workbench_answers_accessibility(process_id), "responsive workbench during Save As")
    else:
        _wait_for(lambda: _direction_folders_visible(examples), f"Both direction folders in {title}")
    if path is None:
        _xdo("key", "Escape")
    else:
        if not save:
            _xdo("key", "ctrl+l")
        _xdo("key", "ctrl+a")
        _xdo("type", "--clearmodifiers", str(path))
        _xdo("key", "Return")
    _wait_for(lambda: window not in _windows("^" + title), f"{title} closed")


def exercise(executable: Path, examples: Path, evidence: Path) -> None:
    """Verify both native Open routes and Save As on the current private X11 display.

    Args:
        executable: Installed launcher or freshly built desktop executable.
        examples: Expected absolute examples directory for that executable.
        evidence: Writable parent for the isolated profile, saved copy and log.
    Raises:
        TimeoutError if a dialog or accepted project state never appears.
        AssertionError if the folder, restored content or original file differs.
    """
    scratch = Path(tempfile.mkdtemp(prefix="gtk-picker-", dir=evidence))
    environment = os.environ | {
        "QT_QUICK_BACKEND": "software", "QT_QPA_PLATFORM": "xcb",
        "QT_LINUX_ACCESSIBILITY_ALWAYS_ON": "1", "GTK_USE_PORTAL": "0",
        "GSETTINGS_BACKEND": "memory", "XDG_CONFIG_HOME": str(scratch / "config"),
        "XDG_CACHE_HOME": str(scratch / "cache"), "XDG_DATA_HOME": str(scratch / "data"),
        "XDG_STATE_HOME": str(scratch / "state"),
    }
    original = (examples / EXAMPLE).read_bytes()
    with (scratch / "app.log").open("w") as log:
        app = subprocess.Popen([executable], cwd=scratch, env=environment, stdout=log, stderr=log)
        try:
            main = _wait_for(lambda: _windows("^MERLIN.*Workbench"), "Workbench main window")[-1]
            _picker(main, examples, configure=True)
            _picker(main, examples, path=EXAMPLE)

            # Enabled Start confirms that the real project loader finished.
            _wait_for(_workbench_ready, "accepted project")
            _picker(main, examples)
            _wait_for(_workbench_ready, "ready after Open cancellation")
            _picker(main, examples, save=True)
            _wait_for(_workbench_ready, "ready after Save As cancellation")
            saved = scratch / "copy.merlin.json"
            _picker(main, examples, save=True, path=saved)
            _wait_for(saved.is_file, "saved Workbench")
            envelope = json.loads(saved.read_bytes())
            assert envelope["direction"] == "downstream"
            restored = json.loads(envelope["contents"]["workbench"])
            source = json.loads(original)
            for key in ("sections", "transmission"):
                assert restored[key] == source[key], key
            assert (examples / EXAMPLE).read_bytes() == original
            print(f"PASS both native Open routes, cancellation and Save As: {examples} ({scratch})")
        finally:
            app.terminate()
            app.wait(timeout=TIMEOUT_SECONDS)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for field in ("executable", "examples", "evidence"):
        parser.add_argument(field, type=Path)
    args = parser.parse_args()
    args.evidence.mkdir(parents=True, exist_ok=True)
    exercise(args.executable.resolve(), args.examples.resolve(), args.evidence.resolve())
