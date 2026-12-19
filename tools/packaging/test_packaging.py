#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Package safety, no-clobber behavior and complete resource ownership."""
import re
import shutil
import tempfile
import subprocess
import unittest
import hashlib
import json
from pathlib import Path
from unittest.mock import patch
from common import checksums, copy_tree, stage, version
from package import package
from release_notes import render


class PackageTests(unittest.TestCase):
    """Validate staged binaries, version identity and packaged resources."""
    def test_capture_checkout_preserves_bytes_with_windows_autocrlf(self) -> None:
        """Keep provenance and embedded originals exact under Windows Git settings."""
        source = Path(__file__).resolve().parents[2]
        paths = (
            Path("examples/workbench/downstream/cl-192mhz-8mhz-notch/modulation_profile.json"),
            Path("examples/measurements/downstream/single-channel/rxmer.json"),
            Path("examples/cli/downstream/channel-widths/24mhz/channel-profile-0.json"),
        )
        with tempfile.TemporaryDirectory() as directory:
            checkout = Path(directory)
            (checkout / ".gitattributes").write_bytes((source / ".gitattributes").read_bytes())
            subprocess.run(["git", "init", "--quiet"], cwd=checkout, check=True)
            git = ["git", "-c", "core.autocrlf=true"]
            for relative in paths:
                with self.subTest(relative=relative):
                    original = (source / relative).read_bytes()
                    staged = checkout / relative
                    staged.parent.mkdir(parents=True, exist_ok=True)
                    staged.write_bytes(original)
                    subprocess.run([*git, "add", ".gitattributes", relative.as_posix()],
                                   cwd=checkout, check=True, capture_output=True)
                    staged.unlink()
                    subprocess.run([*git, "checkout-index", "--force", relative.as_posix()],
                                   cwd=checkout, check=True, capture_output=True)
                    self.assertEqual(staged.read_bytes(), original)

    def test_existing_output_preserved(self) -> None:
        """Leave an existing package output intact on a repeated invocation."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = root / "ofdm-fec"
            binary.write_text("placeholder", encoding="ascii")
            output = root / "existing"
            output.mkdir()
            sentinel = output / "keep"
            sentinel.write_text("unchanged", encoding="ascii")
            with self.assertRaises(FileExistsError):
                package(binary, output)
            self.assertEqual(sentinel.read_text(), "unchanged")

    def test_symlink_resources_reject(self) -> None:
        """Reject symlinked package resources before staging."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "source"
            source.mkdir()
            try:
                (source / "link").symlink_to(root)
            except OSError:
                self.skipTest("Host does not permit unprivileged symlinks")
            with self.assertRaises(ValueError):
                copy_tree(source, root / "destination")
            self.assertFalse((root / "destination").exists())

    def test_matching_binary_resources_licenses_and_checksums(self) -> None:
        """Check the executable, shipped resources, notices and published checksums together."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            binary = root / "ofdm-fec"
            binary.write_bytes(b"placeholder binary")
            with patch("common.subprocess.run") as run, patch("common.collect_notices"):
                run.return_value.stdout = f"ofdm-fec {version()}\n"
                payload = stage(binary, root / "payload")
            resources = payload / "share/merlin"
            for name in ("THIRD_PARTY_NOTICES.md", "THIRD_PARTY_QT.md", "THIRD_PARTY_LICENSES.md",
                         "LICENSE", "NOTICE", "fec-codec-LICENSE-MIT", "examples/cli/awgn.json", "crates/ofdm/resources/qam-table/NOTICE",
                         "examples/cli/upstream/us-50khz.json", "examples/cli/upstream/us-25khz.json",
                         "examples/measurements/upstream/measured/capture-driven.json",
                         "docs/user/upstream/cli.md", "docs/user/python/upstream.md"):
                self.assertTrue((resources / name).is_file(), name)
            source_examples = Path(__file__).resolve().parents[2] / "examples"
            for name in ("measurements", "cli/downstream"):
                source = source_examples / name
                delivered = resources / "examples" / name
                files = {f.relative_to(source) for f in source.rglob("*") if f.is_file()}
                self.assertEqual(files, {f.relative_to(delivered) for f in delivered.rglob("*") if f.is_file()})
                for relative in files:
                    self.assertEqual((source / relative).read_bytes(), (delivered / relative).read_bytes(), relative)
            for spacing in (25, 50):
                for loading in ("uniform", "mixed"):
                    recipe = Path("cli/upstream") / f"basic-{loading}-{spacing}khz.json"
                    self.assertEqual((resources / "examples" / recipe).read_bytes(),
                                     (source_examples / recipe).read_bytes())
            examples = resources / "examples/workbench"
            manifest = json.loads((examples / "manifest.json").read_text())
            bundle_ids = [bundle["id"] for bundle in manifest["bundles"]]
            self.assertCountEqual(bundle_ids, [
                "single", "multi-rxmer", "multi-rxmer-2", "cl-192mhz-8mhz-notch",
                "upstream-ideal-50khz", "upstream-ideal-25khz", "upstream-basic-mixed-50khz",
                "upstream-synthetic-rxmer-50khz", "upstream-synthetic-rxmer-25khz",
            ])
            advertised = [path for bundle in manifest['bundles']
                          for path in [bundle['workbench'], *bundle.get('companions', [])]]
            advertised.extend(manifest["combined_projects"])
            self.assertCountEqual(advertised, [str(path.relative_to(examples))
                                              for path in examples.rglob('*.merlin.json')])
            original_examples = source_examples / 'workbench'
            for relative in advertised:
                self.assertEqual((examples / relative).read_bytes(),
                                 (original_examples / relative).read_bytes())
            for bundle in manifest["bundles"]:
                workbench = examples / bundle["workbench"]
                self.assertTrue(workbench.is_file())
                saved = json.loads(workbench.read_text())
                self.assertEqual(workbench.relative_to(examples).parts[0], bundle['direction'])
                if bundle['direction'] == 'downstream':
                    self.assertEqual(saved["receiver"]["receiver_mode"], "supplied_channel")
                else:
                    self.assertEqual(saved['direction'], 'upstream')

                    # Independent on-disk versions for the original and Basic envelopes.
                    basic = bundle["mode"] == "basic"
                    field = "basic_document" if basic else "document"
                    self.assertEqual(saved['schema_version'], 4 if basic else 3)
                    self.assertEqual(saved['contents']['input'][field].encode(),
                                     (examples / bundle['source_document']).read_bytes())
                self.assertTrue((workbench.parent / "LICENSE").is_file())
                self.assertTrue((workbench.parent / "NOTICE").is_file())
                provenance = json.loads((examples / bundle["provenance"]).read_text())
                for capture in provenance["files"]:
                    payload = (workbench.parent / capture["file"]).read_bytes()
                    self.assertEqual(len(payload), capture["bytes"])
                    self.assertEqual(hashlib.sha256(payload).hexdigest(), capture["sha256"])
            output = root / "assets"
            output.mkdir()
            (output / "example").write_bytes(b"abc")
            checksums(output)
            self.assertEqual((output / "SHA256SUMS").read_text(),
                             "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad  example\n")
            with self.assertRaises(FileExistsError):
                checksums(output)

    def test_wrong_binary_version_rejects(self) -> None:
        """Reject a binary whose reported version differs from the checkout version."""
        with tempfile.TemporaryDirectory() as directory:
            with patch("common.subprocess.run") as run:
                run.return_value.stdout = "ofdm-fec 999.0.0\n"
                with self.assertRaises(ValueError):
                    stage(Path(directory) / "ofdm-fec", Path(directory) / "payload")


class ReleaseCollectionTests(unittest.TestCase):
    """Verify release asset collection, checksums and exact-tag links."""
    def test_checksums_collection_tampering_and_existing_output(self) -> None:
        """Reject altered checksums and an existing release collection destination."""
        from collect_release import collect
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            native = root / "inputs/linux"
            native.mkdir(parents=True)
            (native / "merlin.tar.gz").write_bytes(b"test artifact")
            checksums(native)
            output = root / "release"
            collect(root / "inputs", output)
            self.assertEqual((output / "merlin.tar.gz").read_bytes(), b"test artifact")
            with self.assertRaises(FileExistsError):
                collect(root / "inputs", output)
            (native / "merlin.tar.gz").write_bytes(b"corrupted")
            with self.assertRaises(ValueError):
                collect(root / "inputs", root / "bad")
            self.assertFalse((root / "bad").exists())

    def test_release_requires_both_checksummed_wheel_artifacts(self) -> None:
        """Missing platforms and modified wheel bytes prevent release collection."""
        from collect_release import collect
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            expected = ['python-ubuntu', 'python-windows']
            linux = root / 'inputs/python-ubuntu'
            windows = root / 'inputs/python-windows'
            linux.mkdir(parents=True)
            name = 'merlin_ofdm-1.2.3-cp312-abi3-linux_x86_64.whl'
            (linux / name).write_bytes(b'wheel collection fixture')
            checksums(linux)
            with self.assertRaises(ValueError):
                collect(root / 'inputs', root / 'missing', expected)
            windows.mkdir()
            win_name = 'merlin_ofdm-1.2.3-cp312-abi3-win_amd64.whl'
            (windows / win_name).write_bytes(b'Windows collection fixture')
            checksums(windows)
            collect(root / 'inputs', root / 'valid', expected)
            self.assertTrue((root / 'valid' / win_name).is_file())
            (windows / win_name).write_bytes(b'tampered wheel')
            with self.assertRaises(ValueError):
                collect(root / 'inputs', root / 'tampered', expected)


class ReleaseNotesTests(unittest.TestCase):
    """Check candidate-specific download instructions without rebuilding packages."""

    def setUp(self) -> None:
        """Stage six small, independently named packages with unequal platform sizes."""
        self.assets = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.assets)
        self.tag = f"v{version()}"
        self.repository = "example/MERLIN"
        self.stage_release(version())

    def stage_release(self, release: str) -> None:
        """Use distinct package sizes to detect comparisons across platforms."""
        for name, size in (
            (f"merlin-desktop_{release}_ubuntu24.04_amd64.deb", 100_000),
            (f"merlin-desktop_{release}_windows_amd64.msi", 200_000),
            (f"merlin-cli_{release}_ubuntu24.04_amd64.deb", 30_000),
            (f"merlin-cli_{release}_linux_amd64.tar.gz", 40_000),
            (f"merlin_ofdm-{release}-cp312-abi3-linux_x86_64.whl", 10_000),
            (f"merlin_ofdm-{release}-cp312-abi3-win_amd64.whl", 50_000),
        ):
            (self.assets / name).write_bytes(b"x" * size)
        checksums(self.assets)

    def test_release_links_use_exact_tag_and_repository(self) -> None:
        """Render release links using the requested repository and exact tag."""
        contents = render(self.repository, self.tag, self.assets)
        self.assertNotIn("@VERSION@", contents)
        self.assertIn(f"sudo apt install ./merlin-desktop_{version()}_ubuntu24.04_amd64.deb", contents)
        self.assertIn(f"merlin-cli_{version()}_linux_amd64.tar.gz", contents)
        self.assertNotIn(f"merlin_{version()}_ubuntu24.04_amd64.deb", contents)
        self.assertNotIn("merlin_0.1.0_", contents)
        self.assertNotIn("@TAG@", contents)
        self.assertNotIn("@REPOSITORY@", contents)
        self.assertIn("/docs/user/install/windows.md", contents)
        self.assertNotIn("/docs/user/install/macos.md", contents)
        self.assertIn(f"https://github.com/example/MERLIN/blob/v{version()}/docs/user/install/linux.md", contents)
        with self.assertRaises(ValueError):
            render(self.repository, "main", self.assets)

    def test_measured_downloads(self) -> None:
        """Match sizes to links and recompute only the affected platform reduction."""
        notes = render(self.repository, self.tag, self.assets)
        self.assertEqual(notes, render(self.repository, self.tag, self.assets))
        self.assertIn("90.0% smaller than the Ubuntu desktop DEB", notes)
        self.assertIn("75.0% smaller than the Windows MSI", notes)
        self.assertIn("0.10 MB Ubuntu", notes)
        for path in self.assets.iterdir():
            self.assertIn(f"https://github.com/{self.repository}/releases/download/{self.tag}/{path.name})", notes)
            if path.name != "SHA256SUMS":
                self.assertIn(f"/{path.name}) | {path.stat().st_size:,} |", notes)
        wheel = next(self.assets.glob("*win_amd64.whl"))
        wheel.write_bytes(b"y" * 20_000)
        with self.assertRaisesRegex(ValueError, "checksum mismatch"):
            render(self.repository, self.tag, self.assets)
        (self.assets / "SHA256SUMS").unlink()
        checksums(self.assets)
        updated = render(self.repository, self.tag, self.assets)
        self.assertIn("90.0% smaller than the Windows MSI", updated)
        self.assertIn("0.02 MB Windows", updated)
        self.assertIn("90.0% smaller than the Ubuntu desktop DEB", updated)

    def test_reject_incomplete_or_unsupported_inventory(self) -> None:
        """Even a checksummed subset or an extra platform must block publication."""
        extra = self.assets / "unsupported.zip"
        extra.write_bytes(b"extra")
        with self.assertRaises(ValueError):
            render(self.repository, self.tag, self.assets)
        extra.unlink()
        next(self.assets.glob("*.msi")).unlink()
        (self.assets / "SHA256SUMS").unlink()
        checksums(self.assets)
        with self.assertRaises(ValueError):
            render(self.repository, self.tag, self.assets)

    def test_new_release_references(self) -> None:
        """Resolve all examples, guides and notices under a different candidate tag."""
        self.assets = self.assets / "next"
        self.assets.mkdir()
        self.stage_release("9.8.7")
        with patch("release_notes.version", return_value="9.8.7"):
            notes = render(self.repository, "v9.8.7", self.assets)
        self.assertNotIn("/master/", notes)
        self.assertNotIn("macOS", notes)
        self.assertNotIn("windows_amd64.zip", notes)
        self.assertNotRegex(notes, r"@[A-Z_]+@")
        root = Path(__file__).resolve().parents[2]
        for url in re.findall(r"\]\((https://[^)]+)\)", notes):
            self.assertTrue(url.startswith("https://github.com/example/MERLIN/"))
            self.assertIn("/v9.8.7/", url)
            if "/releases/download/" not in url:
                self.assertTrue((root / url.split("/v9.8.7/")[1]).exists(), url)
        for example in ("run_single_capture", "run_single_capture_cm_chan_est", "run_all_profiles",
                        "run_designed_rxmer", "run_upstream", "run_third_party_upstream", "generate_upstream_rxmer"):
            self.assertIn(f"/examples/api/python/{example}.py)", notes)
        for path in ("examples/api/rust", "examples/api/third-party-upstream-rust", "THIRD_PARTY_NOTICES.md",
                     "apps/qt/LICENSE", "crates/fec-codec/LICENSE-MIT", "NOTICE", "LICENSE"):
            self.assertIn(f"/v9.8.7/{path})", notes)
        for platform in ("win_amd64", "linux_x86_64"):
            self.assertIn(f"merlin_ofdm-9.8.7-cp312-abi3-{platform}.whl", notes)
        self.assertEqual(notes.count("pip install --no-index --only-binary=:all:"), 2)
        self.assertIn("tar -xzf merlin-cli_9.8.7_linux_amd64.tar.gz", notes)
        self.assertIn("## API-Only / Headless Installation", notes)
        self.assertEqual(notes.count("```") % 2, 0)
        self.assertEqual(notes.count("| --- | --- | ---: |"), 2)

    def test_reject_empty_and_redirected_packages(self) -> None:
        """Reject empty or symlinked files even when their contents match the manifest."""
        archive = next(self.assets.glob("*.tar.gz"))
        archive.write_bytes(b"")
        (self.assets / "SHA256SUMS").unlink()
        checksums(self.assets)
        with self.assertRaisesRegex(ValueError, "nonempty"):
            render(self.repository, self.tag, self.assets)
        archive.unlink()
        archive.symlink_to(next(self.assets.glob("*.msi")).name)
        (self.assets / "SHA256SUMS").unlink()
        checksums(self.assets)
        with self.assertRaisesRegex(ValueError, "regular"):
            render(self.repository, self.tag, self.assets)
