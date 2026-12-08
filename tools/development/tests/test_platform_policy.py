# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Validate platform admission and independently declared native compatibility."""
import importlib.util
import json
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[3]
POLICY = ROOT / "tools/development/platform-support.json"
SPEC = importlib.util.spec_from_file_location("platform_policy", POLICY.with_name("platform_policy.py"))
policy = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(policy)


class PlatformPolicyTests(unittest.TestCase):
    """Exercise platform lifecycle decisions and detect drift across consumers."""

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
