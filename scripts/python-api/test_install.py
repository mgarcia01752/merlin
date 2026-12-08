#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Offline installer contract checks; never install system packages."""
from __future__ import annotations
import hashlib
import importlib.util
import json
from pathlib import Path
from types import SimpleNamespace
import tempfile
import unittest
from unittest.mock import patch

SPEC = importlib.util.spec_from_file_location("installer", Path(__file__).with_name("install.py"))
installer = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(installer)


class InstallerTests(unittest.TestCase):
    """Cover mutation guards, release integrity and explicit source dispatch."""

    def test_newer_python_versions(self) -> None:
        """Accept modern CPython and reject unsupported runtimes.

        Interpreter metadata is mocked without invoking an installation.
        """
        for version in ([3, 9], [3, 10], [3, 11], [3, 12], [3, 13], [3, 14], [3, 15]):
            data = dict(version=version, implementation="CPython", bits=64,
                        machine="x86_64", ssl=True, free_threaded=False)
            with patch.object(installer, "run", return_value=SimpleNamespace(stdout=json.dumps(data))):
                if version < [3, 12] or version > [3, 14]:
                    with self.assertRaises(ValueError):
                        installer.probe(["python"])
                else:
                    self.assertEqual(installer.probe(["python"])["version"], version)

    def test_free_threaded_runtime(self) -> None:
        """Reject a runtime that cannot load a standard stable ABI wheel."""
        data = dict(version=[3, 14], implementation="CPython", bits=64,
                    machine="x86_64", ssl=True, free_threaded=True)
        with patch.object(installer, "run", return_value=SimpleNamespace(stdout=json.dumps(data))):
            with self.assertRaisesRegex(ValueError, "GIL-enabled"):
                installer.probe(["python"])

    def test_platform_lifecycle(self) -> None:
        """Reject retired or unvalidated Ubuntu versions before touching user state."""
        with patch.object(installer.sys, "platform", "linux"), patch.object(
            installer.platform, "machine", return_value="x86_64"
        ):
            for version in ("20.04", "22.04", "24.04", "25.10", "26.04", "28.04"):
                with self.subTest(version=version), patch.object(
                    installer, "ubuntu_info", return_value={"ID": "ubuntu", "VERSION_ID": version}
                ):
                    if version in {"24.04", "26.04"}:
                        self.assertEqual(installer.host_platform(), "linux_x86_64")
                    else:
                        with self.assertRaisesRegex(ValueError, "retired|not validated"):
                            installer.host_platform()
        with patch.object(installer.platform, "machine", return_value="AMD64"):
            with patch.object(installer.sys, "platform", "win32"):
                self.assertEqual(installer.host_platform(), "win_amd64")
            with patch.object(installer.sys, "platform", "darwin"), self.assertRaises(ValueError):
                installer.host_platform()

    def test_standalone_installer_matches_policy(self) -> None:
        """Check the standalone download's declarations without adding a network dependency."""
        root = Path(__file__).resolve().parents[2]
        policy = json.loads((root / "tools/development/platform-support.json").read_text())
        self.assertEqual(list(installer.SUPPORTED_UBUNTU), policy["ubuntu"]["supported"])
        versions = [f"{major}.{minor}" for major, minor in installer.SUPPORTED_CPYTHON]
        self.assertEqual(versions, policy["cpython"]["supported"])

    def test_tag_validation(self) -> None:
        """Accept stable tags and reject arbitrary paths or moving references.

        No subprocesses or network calls are required.
        """
        self.assertEqual(installer.release_identity("0.3.1"), ("v0.3.1", "0.3.1"))
        for invalid in ("master", "../v0.3.1", "v01.2.3", "v1.2.3;true"):
            with self.assertRaises(ValueError):
                installer.release_identity(invalid)

    def test_unrelated_destination(self) -> None:
        """Protect a populated non-environment folder from modification.

        Temporary input remains intact after rejection.
        """
        with tempfile.TemporaryDirectory() as directory:
            target = Path(directory)
            (target / "keep").write_text("original")
            with self.assertRaises(ValueError):
                installer.check_destination(target)
            self.assertEqual((target / "keep").read_text(), "original")

    def test_check_has_no_install(self) -> None:
        """Dry runs must never download or elevate, even with the apt flag.

        Mock compatible host prerequisites and assert mutation boundaries.
        """
        with patch.object(installer, "host_platform", return_value="linux_x86_64"), \
             patch.object(installer, "check_destination", return_value=False), \
             patch.object(installer, "find_python", return_value=(["python"], {"venv": True, "ensurepip": True, "version": [3, 12]})), \
             patch.object(installer, "verified_wheel") as download, \
             patch.object(installer, "install_prerequisites") as apt:
            installer.main(["--tag", "v0.3.1", "--check", "--install-prerequisites"])
            download.assert_not_called()
            apt.assert_not_called()

    def test_verified_and_corrupt_wheels(self) -> None:
        """Accept exact published checksums and reject altered wheel bytes.

        Downloads are replaced by deterministic temporary fixtures.
        """
        original = b"test wheel bytes"
        for payload in (original, b"corrupt"):
            name = "merlin_ofdm-0.3.1-cp312-abi3-linux_x86_64.whl"
            def download(url: str, destination: Path, limit: int) -> None:
                """Write the requested fixture without network access.

                The checksum always describes the original payload.
                """
                if url.endswith("v0.3.1"):
                    destination.write_text(json.dumps({"tag_name": "v0.3.1", "assets": [{"name": name}, {"name": "SHA256SUMS"}]}))
                elif url.endswith("SHA256SUMS"):
                    destination.write_text(hashlib.sha256(original).hexdigest() + "  " + name)
                else:
                    destination.write_bytes(payload)
            with tempfile.TemporaryDirectory() as directory, patch.object(installer, "download", side_effect=download):
                if payload == original:
                    self.assertEqual(installer.verified_wheel("v0.3.1", "0.3.1", "linux_x86_64", Path(directory)).read_bytes(), original)
                else:
                    with self.assertRaisesRegex(ValueError, "mismatch"):
                        installer.verified_wheel("v0.3.1", "0.3.1", "linux_x86_64", Path(directory))


if __name__ == "__main__":
    unittest.main()
