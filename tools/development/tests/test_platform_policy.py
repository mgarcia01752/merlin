# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Validate platform admission and independently declared native compatibility."""
from datetime import date
import importlib.util
import json
from pathlib import Path
import re
import tomllib
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[3]
POLICY = ROOT / "tools/development/platform-support.json"
SPEC = importlib.util.spec_from_file_location("platform_policy", POLICY.with_name("platform_policy.py"))
policy = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(policy)


class PlatformPolicyTests(unittest.TestCase):
    """Exercise platform lifecycle decisions and detect drift across consumers."""

    def test_rust_toolchain_declarations(self) -> None:
        """Keep compiler requirements and native build selectors aligned with rustup."""
        pin = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]
        version = pin["channel"]
        self.assertRegex(version, r"^\d+\.\d+\.\d+$")
        self.assertTrue({"rustfmt", "clippy"}.issubset(pin["components"]))
        workspace = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]
        self.assertEqual(workspace["package"]["rust-version"], version)
        for member in workspace["members"]:
            with self.subTest(member=member):
                manifest = tomllib.loads((ROOT / member / "Cargo.toml").read_text())
                self.assertEqual(manifest["package"]["rust-version"], {"workspace": True})
        for owner in ("apps/qt", "bindings/python", "examples/api/third-party-upstream-rust"):
            with self.subTest(owner=owner):
                manifest = tomllib.loads((ROOT / owner / "Cargo.toml").read_text())
                self.assertEqual(manifest["package"]["rust-version"], version)

    def test_explicit_rust_build_selectors(self) -> None:
        """Detect stale runner, source-installer and Windows Cargo overrides."""
        version = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
        for path, selector in (
            (".github/workflows/ci.yml", r"(?:rustup toolchain install |RUSTUP_TOOLCHAIN: )([^\s]+)"),
            ("scripts/python-api/install.py", r'"--toolchain", "([^"]+)"'),
            ("scripts/windows/qt-desktop.ps1", r"\+(\d+[\w.-]*)"),
            ("tools/python/build_wheel.py", r'"\+([^"]+)"'),
            ("tools/packaging/notices.py", r'"\+([^"]+)"'),
            ("tools/testing/native_api.py", r"'\+([^']+)'"),
        ):
            with self.subTest(path=path):
                self.assertEqual(set(re.findall(selector, (ROOT / path).read_text())), {version})

    def test_admission(self) -> None:
        """Keep unvalidated future releases and retired versions outside provisioning."""
        for family, baseline, supported, retired, future in (
            ("ubuntu", "24.04", "26.04", "22.04", "28.04"),
            ("cpython", "3.12", "3.14", "3.11", "3.15"),
        ):
            with self.subTest(family=family):
                policy.require_version(family, baseline, release_build=True)
                policy.require_version(family, supported)
                with self.assertRaisesRegex(ValueError, "Build release"):
                    policy.require_version(family, supported, release_build=True)
                for version, diagnostic in ((retired, "retired"), (future, "not validated"),
                                            ("unknown", "not validated")):
                    with self.assertRaisesRegex(ValueError, diagnostic):
                        policy.require_version(family, version)

    def test_development_exception(self) -> None:
        """Limit the migration exception to its host, purpose and dates."""
        entry = dict(project="merlin", scope="development", family="ubuntu", version="22.04",
                     effective="2026-12-18", review="2027-04-30")
        with patch.object(policy, "local_development_exception", return_value=[]):
            with self.assertRaisesRegex(ValueError, "retired"):
                policy.require_version("ubuntu", "22.04", development=True)
        with (patch.object(policy, "local_development_exception", return_value=[entry]),
              patch.object(policy, "date", wraps=date) as clock):
            clock.today.return_value = date(2026, 12, 18)
            policy.require_version("ubuntu", "22.04", development=True)
            for family, version in (("ubuntu", "20.04"), ("cpython", "3.10")):
                with self.assertRaisesRegex(ValueError, "retired"):
                    policy.require_version(family, version, development=True)
            with self.assertRaisesRegex(ValueError, "retired"):
                policy.require_version("ubuntu", "22.04", development=True, release_build=True)
            clock.today.return_value = date(2027, 5, 1)
            with self.assertRaisesRegex(ValueError, "retired"):
                policy.require_version("ubuntu", "22.04", development=True)

    def test_native_declarations(self) -> None:
        """Cross-check independent installer, build, typing, ABI and runner declarations."""
        manifest = json.loads(POLICY.read_text(encoding="utf-8"))
        self.assertEqual(manifest["exceptions"], [])
        ubuntu = manifest["ubuntu"]
        python = manifest["cpython"]
        workflow = (ROOT / ".github/workflows/ci.yml").read_text()
        updater = (ROOT / "apps/qt/src/platform/updates/install.rs").read_text()
        for version in ubuntu["supported"]:
            self.assertIn(f"ubuntu-{version}", workflow)
            self.assertIn(f'"{version}"', updater)
        self.assertNotIn("ubuntu-" + ubuntu["retired_through"], workflow)
        for version in python["supported"]:
            self.assertIn(f"python: '{version}'", workflow)
        baseline = python["minimum"]
        upper = python["supported"][-1].split(".")
        ceiling = f"{upper[0]}.{int(upper[1]) + 1}"
        abi = baseline.replace(".", "")
        for name, expected in (
            ("bindings/python/pyproject.toml", f'">={baseline},<{ceiling}"'),
            ("tools/python/mypy-public.ini", f"python_version = {baseline}"),
            ("tools/python/ruff.toml", f'"py{abi}"'),
            ("tools/python/pylintrc", f"py-version={baseline}"),
            (".github/workflows/ci.yml", f"-cp{abi}-"),
            (".github/workflows/ci.yml", "build_wheel.py --release"),
            ("tools/packaging/desktop.py", f"libc6 (>= {ubuntu['release_glibc']})"),
            ("tools/packaging/linux.py", f"libc6 (>= {ubuntu['release_glibc']})"),
            ("apps/qt/src/platform/updates/release.rs", f"ubuntu{ubuntu['minimum']}_amd64.deb"),
        ):
            with self.subTest(path=name):
                self.assertIn(expected, (ROOT / name).read_text())
