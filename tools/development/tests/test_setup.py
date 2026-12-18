#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Check development setup without package installation or network access."""
from __future__ import annotations
import importlib.util
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[3]


class SetupTests(unittest.TestCase):
    """Exercise safe installer modes in an isolated checkout."""

    def setUp(self) -> None:
        """Create a disposable project under MERLIN's ignored test storage."""
        area = ROOT / "docs/development/local"
        area.mkdir(parents=True, exist_ok=True)
        self.workspace = tempfile.TemporaryDirectory(dir=area)
        self.addCleanup(self.workspace.cleanup)
        self.root = Path(self.workspace.name)
        for name in ("install.sh", "scripts/install-development.sh", "tools/development/project_environment.py", "rust-toolchain.toml"):
            target = self.root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, target)
        script = self.root / "scripts/install-development.sh"
        script.write_text(script.read_text().replace("source /etc/os-release", "ID=ubuntu; VERSION_ID=24.04; PRETTY_NAME='Test Ubuntu'"))
        self.bin = self.root / "fake-bin"
        self.bin.mkdir()
        self.command("uname", 'case "$1" in -s) echo Linux;; -m) echo x86_64;; esac')
        self.command("dpkg-query", "printf 'install ok installed'")
        self.command("python3", 'if [[ "$*" == *"platform_policy.py development" ]]; then exit 0; fi; if [[ "$*" == *"python_qa_env.py plan" ]]; then echo "Python QA plan"; exit 0; fi; exit 1')
        for command in ("sudo", "curl"):
            self.command(command, f'touch "{self.root}/forbidden"; exit 99')
        self.environment = dict(os.environ, PATH=f"{self.bin}:{os.environ['PATH']}", HOME=str(self.root / "home"), XDG_CONFIG_HOME=str(self.root / "home/.config"))
        (self.root / "home").mkdir()
        self.environment.pop("QT_SDK_DIR", None)

    def command(self, name: str, body: str) -> None:
        """Write one fake host command, isolated from production PATH."""
        path = self.bin / name
        path.write_text(f"#!/bin/bash\n{body}\n")
        path.chmod(0o755)

    def run_setup(self, *arguments: str) -> subprocess.CompletedProcess[str]:
        """Run setup outside its project and capture its status/output."""
        return subprocess.run(["bash", str(self.root / "install.sh"), *arguments],
                              cwd=ROOT, env=self.environment, text=True, capture_output=True)

    def test_safe_modes_and_argument_errors(self) -> None:
        """Help/plan/check never install, fetch or create local tool roots."""
        self.assertEqual(self.run_setup("--help").returncode, 0)
        for arguments in ((), ("--unknown",), ("--check",),
                          ("--development", "--check", "--dry-run")):
            self.assertEqual(self.run_setup(*arguments).returncode, 2)
        plan = self.run_setup("--development", "--dry-run")
        self.assertEqual(plan.returncode, 0, plan.stderr)
        self.assertIn("cargo fetch --locked", plan.stdout)
        self.assertIn("Python QA plan", plan.stdout)
        self.assertEqual(self.run_setup("--development", "--check").returncode, 1)
        self.assertFalse((self.root / "local").exists())
        self.assertFalse((self.root / "forbidden").exists())

    def test_jammy_checks_dbus_provider(self) -> None:
        """Check the concrete Jammy package instead of its virtual daemon name."""
        script = self.root / "scripts/install-development.sh"
        script.write_text(script.read_text().replace("VERSION_ID=24.04", "VERSION_ID=22.04"))
        self.command("dpkg-query", "exit 1")
        plan = self.run_setup("--development", "--dry-run")
        self.assertEqual(plan.returncode, 0, plan.stderr)
        self.assertIn("dbus", plan.stdout.split())
        self.assertNotIn("dbus-daemon", plan.stdout.split())
        self.assertFalse((self.root / "forbidden").exists())

    def test_picker_tools_are_required_in_both_safe_modes(self) -> None:
        """Report missing picker packages without launching Wine or installing software."""
        self.command("dpkg-query", 'case "${!#}" in wine|wine64|msitools|openbox|xdotool|python3-pyatspi|dbus-daemon) exit 1;; esac; printf "install ok installed"')
        self.command("wine", f'touch "{self.root}/forbidden"; exit 99')
        expected = {"wine", "wine64", "msitools", "openbox", "xdotool", "python3-pyatspi", "dbus-daemon"}
        for mode, status in (("--check", 1), ("--dry-run", 0)):
            with self.subTest(mode=mode):
                result = self.run_setup("--development", mode)
                self.assertEqual(result.returncode, status, result.stderr)
                missing = next(line for line in result.stdout.splitlines() if line.startswith("Missing apt packages:"))
                self.assertEqual(set(missing.partition(":")[2].split()), expected)
        self.assertFalse((self.root / "forbidden").exists())

    def test_freetype_readiness_uses_the_installed_binary_package(self) -> None:
        """Admit installed Ubuntu FreeType headers and report a missing package by name."""
        for installed in (True, False):
            with self.subTest(installed=installed):
                self.command("dpkg-query", 'case "${!#}" in\n'
                             '  libfreetype6-dev) exit 1 ;;\n'
                             f'  libfreetype-dev) {"true" if installed else "exit 1"} ;;\n'
                             "esac\nprintf 'install ok installed'")
                plan = self.run_setup("--development", "--dry-run")
                self.assertEqual(plan.returncode, 0, plan.stderr)
                expected = "none" if installed else "libfreetype-dev"
                self.assertIn(f"Missing apt packages: {expected}", plan.stdout.splitlines())

    def test_python_qa_uses_local_versions_without_installing_in_check_mode(self) -> None:
        """The standalone setup plan and status use the shared pins and reject a missing venv."""
        for name in ("tools/development/python_qa_env.py", "tools/python/typing-requirements.txt"):
            destination = self.root / name
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, destination)
        helper = [sys.executable, "-IB", str(self.root / "tools/development/python_qa_env.py")]
        plan = subprocess.run([*helper, "plan"], capture_output=True, text=True, check=True)
        for pin in (self.root / "tools/python/typing-requirements.txt").read_text(encoding="utf-8").splitlines():
            if pin and not pin.startswith("#"):
                self.assertIn(pin, plan.stdout)
        self.assertNotEqual(subprocess.run([*helper, "check"], check=False).returncode, 0)
        self.assertFalse((self.root / "local").exists())

    def test_unsupported_platform_is_rejected_before_installation(self) -> None:
        """An unsupported CPU cannot reach package installation."""
        self.command("uname", 'case "$1" in -s) echo Linux;; -m) echo aarch64;; esac')
        self.assertEqual(self.run_setup("--development", "--dry-run").returncode, 2)
        self.assertFalse((self.root / "forbidden").exists())

    def test_qt_checks_require_dialog_and_test_modules(self) -> None:
        """An incomplete SDK or wrong version cannot be reported ready."""
        spec = importlib.util.spec_from_file_location("merlin_qt_sdk", ROOT / "tools/development/qt_sdk.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        sdk = self.root / "sdk"
        sdk.mkdir()
        with self.assertRaises(ValueError):
            module.check_sdk(sdk)
        for name in ("bin/qmake", "bin/qmltestrunner", "bin/qmlcachegen",
                     "qml/QtQuick/Controls/qmldir", "qml/QtQuick/Dialogs/qmldir"):
            path = sdk / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
        with patch.object(module.subprocess, "check_output", return_value="6.8.3\n"):
            module.check_sdk(sdk)
        with patch.object(module.subprocess, "check_output", return_value="6.9.0\n"):
            with self.assertRaises(ValueError):
                module.check_sdk(sdk)

    def test_windows_qt_sdk_checks_native_executables(self) -> None:
        """Windows SDK checks use .exe names and reject mismatched Qt versions."""
        spec = importlib.util.spec_from_file_location("merlin_windows_qt_sdk", ROOT / "tools/development/qt_sdk.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        sdk = self.root / "windows-sdk"
        for name in ("bin/qmake.exe", "bin/qmltestrunner.exe", "bin/qmlcachegen.exe",
                     "qml/QtQuick/Controls/qmldir", "qml/QtQuick/Dialogs/qmldir"):
            path = sdk / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.touch()
        with patch.object(module.platform, "system", return_value="Windows"), \
                patch.object(module.subprocess, "check_output", return_value="6.8.3\n") as probe:
            module.check_sdk(sdk)
            self.assertTrue(probe.call_args.args[0][0].endswith('qmake.exe'))



if __name__ == "__main__":
    unittest.main()
