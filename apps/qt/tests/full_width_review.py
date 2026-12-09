#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: GPL-3.0-only
"""Exercise one full-width saved project using the native File menu, GTK pickers and Qt receiver."""
from __future__ import annotations
from review_types import ReviewRecord, ReviewValue
import argparse
import ctypes
from ctypes.util import find_library
import hashlib
import json
import math
import os
from pathlib import Path
import re
import signal
import statistics
import subprocess
import time

ROOT = Path(__file__).resolve().parents[3]
PICKER_TITLES = {"original": "Open MERLIN Workbench", "save-as": "Save MERLIN Upstream Workbench",
                 "reopen": "Open MERLIN Workbench"}
GUI_DEADLINE_SECONDS = 65 * 60
PICKER_DEADLINE_SECONDS = 30
POLL_SECONDS = 0.1
KEY_SETTLE_SECONDS = 0.15
TEXT_READ_BYTES = 64 * 1024
MAX_PENDING_BYTES = 8 * 1024 * 1024
MAX_PARENT_DEPTH = 32
X11_REVERT_TO_PARENT = 2
X11_CURRENT_TIME = 0
OPEN_LOCATION = {"_": ("Shift_L", "minus"), "-": ("minus",), ".": ("period",),
                 "/": ("slash",), " ": ("space",), ":": ("Shift_L", "semicolon")}


class NativePicker:
    """Address only visible native chooser windows that descend from this Qt process on its X display."""

    def __init__(self, pid: int) -> None:
        """Open an X11 input connection for the native picker owned by the given process."""
        self.pid = pid
        self.x = ctypes.CDLL(find_library("X11"))
        self.xtest = ctypes.CDLL(find_library("Xtst"))
        self.x.XOpenDisplay.argtypes = [ctypes.c_char_p]
        self.x.XOpenDisplay.restype = ctypes.c_void_p
        self.display = self.x.XOpenDisplay(os.fsencode(os.environ["DISPLAY"]))
        if not self.display:
            raise RuntimeError("Cannot open the test X display")
        self.x.XStringToKeysym.argtypes = [ctypes.c_char_p]
        self.x.XStringToKeysym.restype = ctypes.c_ulong
        self.x.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
        self.x.XSetInputFocus.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong]
        self.x.XFlush.argtypes = [ctypes.c_void_p]
        self.x.XCloseDisplay.argtypes = [ctypes.c_void_p]
        self.xtest.XTestFakeKeyEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]

    def owned(self, child: int) -> bool:
        """Check whether a window process descends from the workbench under review."""
        for _ in range(MAX_PARENT_DEPTH):
            if child == self.pid:
                return True
            if child <= 1:
                return False
            try:
                child = int(Path(f"/proc/{child}/stat").read_text().rpartition(") ")[2].split()[1])
            except (OSError, ValueError, IndexError):
                return False
        return False

    def locate(self, title: str) -> int | None:
        """Find a visible picker with the requested title belonging to the workbench."""
        tree = subprocess.run(["xwininfo", "-root", "-tree"], capture_output=True, text=True, check=False)
        if tree.returncode and any(error in tree.stderr for error in ("Bad Window", "Bad Drawable")):
            # A picker or tooltip disappeared during enumeration. Poll the next snapshot.
            return None
        tree.check_returncode()
        for window in re.findall(r'(0x[0-9a-fA-F]+) "' + re.escape(title) + r'"', tree.stdout):
            owner = subprocess.run(["xprop", "-id", window, "_NET_WM_PID"], capture_output=True, text=True, check=False)
            pid = re.search(r"= (\d+)", owner.stdout)
            if pid and self.owned(int(pid[1])):
                info = subprocess.run(["xwininfo", "-id", window], capture_output=True, text=True, check=False)
                if "Map State: IsViewable" in info.stdout:
                    return int(window, 16)
        return None

    def press(self, *names: str) -> None:
        """Send the requested key sequence to the native window."""
        codes = [self.x.XKeysymToKeycode(self.display, self.x.XStringToKeysym(name.encode())) for name in names]
        if not all(codes):
            raise ValueError(f"Unknown native key in {names}")
        for code in codes:
            self.xtest.XTestFakeKeyEvent(self.display, code, True, 0)
        for code in reversed(codes):
            self.xtest.XTestFakeKeyEvent(self.display, code, False, 0)
        self.x.XFlush(self.display)

    def select(self, title: str, path: Path) -> str:
        """Enter the file path in the matching picker and return its window identifier."""
        timeout = time.monotonic() + PICKER_DEADLINE_SECONDS
        while not (window := self.locate(title)):
            if time.monotonic() > timeout:
                raise TimeoutError(f"Native chooser did not open: {title}")
            time.sleep(POLL_SECONDS)
        self.x.XSetInputFocus(self.display, window, X11_REVERT_TO_PARENT, X11_CURRENT_TIME)
        self.x.XFlush(self.display)
        time.sleep(KEY_SETTLE_SECONDS)
        self.press("Control_L", "l")
        time.sleep(KEY_SETTLE_SECONDS)
        self.press("Control_L", "a")
        for character in str(path):
            if character.isascii() and character.isalnum():
                keys = ("Shift_L", character.lower()) if character.isupper() else (character,)
            else:
                keys = OPEN_LOCATION[character]
            self.press(*keys)
        self.press("Return")
        return hex(window)

    def close(self) -> None:
        """Release the native display connection after the review."""
        self.x.XCloseDisplay(self.display)


def write_json(path: Path, value: ReviewValue) -> None:
    """Write the native review record as JSON at the requested output path."""
    with path.open("x", encoding="utf-8") as output:
        json.dump(value, output, indent=2, allow_nan=False)
        output.write("\n")


def summarize(report: ReviewRecord) -> ReviewRecord:
    """Summarize the actual dB samples in the rendered physical viewport with explicit coverage."""
    viewport = report.pop("viewport")
    values = [value for value in viewport["points"] if value is not None and math.isfinite(value)]
    reference = [value for value in viewport["reference"] if value is not None]
    return {**report, "physical_view": {key: viewport[key] for key in
            ("start", "count", "total", "first_hz", "last_hz")}, "receiver_mer_db": {
                "scope": "unweighted statistics across finite native per-carrier dB values",
                "finite_carriers": len(values), "unavailable_or_infinite": viewport["count"] - len(values),
                "minimum": min(values) if values else None, "mean": statistics.fmean(values) if values else None,
                "maximum": max(values) if values else None},
            "configured_reference_carriers": len(reference)}


def run(project: Path, case: str, output: Path, binary: Path, deadline: float, source_qml: bool = False, replacement: Path | None = None, capture: Path | None = None) -> None:
    """Drive one full-width project through the selected native review workflow."""
    if ("lifecycle" in case) != bool(replacement) or project == replacement:
        raise ValueError("Select a distinct replacement project for the lifecycle scenario")
    if ("raw-input" in case) != bool(capture):
        raise ValueError("Select the original measurement binary for the raw-input scenario")
    output.mkdir(parents=True, exist_ok=False)
    # A short, new Save As target also makes exact input integrity independently inspectable.
    saved = output / "reopened.merlin.json"
    picker_titles = dict(PICKER_TITLES)
    targets = {"original": project, "save-as": saved, "reopen": saved}
    if capture:
        targets["capture"] = capture
        picker_titles["capture"] = "Load Upstream RxMER Capture"
    if replacement:
        invalid = output / "invalid.merlin.json"
        invalid.write_text("{invalid", encoding="utf-8")
        targets.update(invalid=invalid, replacement=replacement)
        picker_titles.update(invalid=PICKER_TITLES["original"], replacement=PICKER_TITLES["original"])
    png = output / ("original-rxmer.png" if capture else "iuc-performance.png")
    sdk = Path(os.environ.get("QT_SDK_DIR", ROOT / "local/qt/6.8.3/gcc_64")).resolve()
    environment = {**os.environ, "LC_ALL": "C.UTF-8", "QT_QPA_PLATFORM": "xcb",
                   "QT_QUICK_CONTROLS_STYLE": "Fusion", "QT_QUICK_BACKEND": "software",
                   "QT_PLUGIN_PATH": str(sdk / "plugins"), "QML_IMPORT_PATH": str(sdk / "qml"),
                   "LD_LIBRARY_PATH": str(sdk / "lib"), "XDG_CONFIG_HOME": str(output / "config"),
                   "XDG_CACHE_HOME": str(output / "cache"), "GSETTINGS_BACKEND": "memory"}
    command = [str(binary), "--iuc-performance-review", case, str(png)]
    if source_qml:
        command.append("--review-source-qml")
    logfile = output / "native.log"
    before = hashlib.sha256(project.read_bytes()).hexdigest()
    state = {"case": case, "command": command, "file_sha256": before,
             "executable_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(), "pickers": []}
    first = time.monotonic()
    with logfile.open("xb") as log, logfile.open("rb") as read:
        process = subprocess.Popen(command, cwd=ROOT, env=environment, stdout=log, stderr=subprocess.STDOUT,
                                   start_new_session=True)
        picker = None
        try:
            picker = NativePicker(process.pid)
            pending = b""
            while True:
                if time.monotonic() - first > deadline:
                    raise TimeoutError("Native launch exceeded overall deadline")
                chunk = read.read(TEXT_READ_BYTES)
                if not chunk:
                    if process.poll() is not None:
                        break
                    time.sleep(POLL_SECONDS)
                    continue
                pending += chunk
                if len(pending) > MAX_PENDING_BYTES:
                    raise ValueError("Native diagnostic exceeded capture budget")
                records = pending.split(b"\n")
                pending = records.pop()
                for record in records:
                    line = record.decode("utf-8", errors="replace")
                    if "MERLIN_FULL_WIDTH_PICKER " in line:
                        tag = line.split("MERLIN_FULL_WIDTH_PICKER ")[1].strip()
                        position = len(state["pickers"])
                        if position >= len(picker_titles) or tag != list(picker_titles)[position]:
                            raise ValueError(f"Unexpected native picker {tag}")
                        window = picker.select(picker_titles[tag], targets[tag])
                        state["pickers"].append({"operation": tag, "window": window})
                    elif "MERLIN_FULL_WIDTH_READY " in line:
                        state["ready"] = json.loads(line.split("MERLIN_FULL_WIDTH_READY ", 1)[1])
                    elif "MERLIN_FULL_WIDTH_REPORT " in line:
                        report = json.loads(line.split("MERLIN_FULL_WIDTH_REPORT ", 1)[1])
                        write_json(output / "receiver.json", report)
                        state["report"] = summarize(report)
                    elif "MERLIN_FULL_WIDTH_INPUT " in line:
                        state["input"] = json.loads(line.split("MERLIN_FULL_WIDTH_INPUT ", 1)[1])
                    elif "MERLIN_FULL_WIDTH_LIFECYCLE " in line:
                        state["lifecycle"] = json.loads(line.split("MERLIN_FULL_WIDTH_LIFECYCLE ", 1)[1])
                    elif "IUC Performance review {" in line:
                        state["rendered"] = json.loads(line.split("IUC Performance review ", 1)[1])
            if process.returncode or "rendered" not in state or ("input" if capture else "report") not in state:
                raise RuntimeError(f"Native acceptance failed; see {logfile}")
            if capture and state["input"]["sha256"] != hashlib.sha256(capture.read_bytes()).hexdigest():
                raise ValueError("Original capture hash differs from the native inspector")
            if replacement and ("lifecycle" not in state or Path(state["lifecycle"]["replacement"]) != replacement):
                raise ValueError("Missing native lifecycle receipt")
            if not saved.is_file() or not png.stat().st_size or hashlib.sha256(project.read_bytes()).hexdigest() != before:
                raise ValueError("Original input, saved project or native image failed verification")
            state["saved_sha256"] = hashlib.sha256(saved.read_bytes()).hexdigest()
            state["success"] = True
        except BaseException as error:
            state["error"] = str(error)
            if process.poll() is None:
                os.killpg(process.pid, signal.SIGTERM)
                process.wait(timeout=PICKER_DEADLINE_SECONDS)
            raise
        finally:
            if picker:
                picker.close()
            state["exit_code"] = process.poll()
            state["seconds"] = time.monotonic() - first
            write_json(output / "results.json", state)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("project", type=Path)
    parser.add_argument("case", help="full-width-25k-09 through full-width-50k-13; optional -light/-minimum/-partial")
    parser.add_argument("output", type=Path, help="new validation directory, on the same machine as the native picker")
    parser.add_argument("--binary", type=Path, default=ROOT / "apps/qt/target/release/merlin-qt")
    parser.add_argument("--deadline", type=int, default=GUI_DEADLINE_SECONDS)
    parser.add_argument("--source-qml", action="store_true", help="use checkout QML for a debug review build")
    parser.add_argument("--replacement", type=Path, help="second real project for an optional lifecycle review")
    parser.add_argument("--capture", type=Path, help="original PNM binary for an optional passive raw-input review")
    args = parser.parse_args()
    run(args.project.resolve(strict=True), args.case, args.output.resolve(), args.binary.resolve(strict=True), args.deadline, args.source_qml,
        args.replacement.resolve(strict=True) if args.replacement else None,
        args.capture.resolve(strict=True) if args.capture else None)
