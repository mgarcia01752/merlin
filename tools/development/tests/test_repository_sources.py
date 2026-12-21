#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Protect the self-contained source closure and immutable decoder evidence."""
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("merlin_sources", ROOT / "tools/development/check_sources.py")
SOURCES = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(SOURCES)


class RepositorySourceTests(unittest.TestCase):
    """Check real source identities and reject hidden external dependencies."""

    def test_accepted_pnm_revision_and_all_build_graphs(self) -> None:
        """Require an explicit consumer review for each retained source upgrade."""
        origin = json.loads((ROOT / "third-party/raven/pnm/provenance.json").read_text())
        self.assertEqual(origin["revision"], "467eb07405204f45a10c250162337ad592cdaca0")
        self.assertEqual(origin["version"], "1.0.0")
        for folder in ("", "bindings/python", "apps/qt", "third-party/raven/pnm",
                       "examples/api/third-party-upstream-rust"):
            with self.subTest(folder=folder):
                lock = (ROOT / folder / "Cargo.lock").read_text()
                self.assertEqual(lock.count('name = "pnm"\nversion = "1.0.0"'), 1)
                self.assertNotIn('source = "git+', lock)

    def test_source_verification_does_not_need_a_cargo_or_git_cache(self) -> None:
        """An empty cache cannot change whether tracked decoder bytes are ready."""
        with tempfile.TemporaryDirectory() as directory:
            with patch.dict(os.environ, CARGO_HOME=directory, GIT_ALLOW_PROTOCOL="file"):
                self.assertEqual(SOURCES.local_source(), ROOT / "third-party/raven/pnm/crates/core")
            self.assertEqual(list(Path(directory).iterdir()), [])

    def test_all_local_cargo_graphs_reject_git_repository_dependencies(self) -> None:
        """Future changes cannot silently reintroduce private Git source access."""
        manifests = [ROOT / "Cargo.toml", ROOT / "apps/qt/Cargo.toml",
                     ROOT / "bindings/python/Cargo.toml", ROOT / "third-party/raven/pnm/Cargo.toml"]
        manifests += list((ROOT / "crates").glob("*/Cargo.toml"))
        manifests += list((ROOT / "third-party/raven/pnm").glob("**/Cargo.toml"))
        for manifest in manifests:
            with self.subTest(manifest=manifest.relative_to(ROOT)):
                text = manifest.read_text()
                self.assertNotRegex(text, r"\bgit\s*=")

                # Dependency and target-source paths must stay inside this checkout.
                for relative in re.findall(r'\bpath\s*=\s*"([^"\n]+)"', text):
                    self.assertFalse(Path(relative).is_absolute())
                    target = (manifest.parent / relative).resolve()
                    self.assertTrue(target.is_relative_to(ROOT), (manifest, relative))
                    self.assertTrue(target.exists(), (manifest, relative))
        for name in ("Cargo.lock", "apps/qt/Cargo.lock", "bindings/python/Cargo.lock",
                     "third-party/raven/pnm/Cargo.lock"):
            with self.subTest(lockfile=name):
                self.assertNotIn('source = "git+', (ROOT / name).read_text())

    def test_redirected_upstream_project_directory_fails_readiness(self) -> None:
        """A symlink to a different vendor directory cannot supply RAVEN's identity."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            vendor_root = root / "third-party"
            other_project = vendor_root / "alternate"
            (other_project / "pnm").mkdir(parents=True)
            (vendor_root / "raven").symlink_to(other_project, target_is_directory=True)
            with self.assertRaisesRegex(ValueError, "PNM source must remain at its reviewed location"):
                SOURCES.local_source(root)

    def test_unowned_source_file_and_unindexed_component_are_rejected(self) -> None:
        """Every shipped component belongs to a project and has an index entry."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            vendor = root / "third-party"
            vendor.mkdir()
            (vendor / "README.md").write_text("", encoding="utf-8")
            flat = vendor / "decoder.rs"
            flat.touch()
            with self.assertRaisesRegex(ValueError, "project directory"):
                SOURCES.verify_vendored_sources(root)
            flat.unlink()
            shutil.copytree(ROOT / "third-party/raven", vendor / "raven",
                            ignore=shutil.ignore_patterns("target"))
            with self.assertRaisesRegex(ValueError, "provenance links differ"):
                SOURCES.verify_vendored_sources(root)
            shutil.copyfile(ROOT / "third-party/README.md", vendor / "README.md")
            manifest = vendor / "raven/pnm/provenance.json"
            record = json.loads(manifest.read_text(encoding="utf-8"))
            del record["update_procedure"]
            manifest.write_text(json.dumps(record), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "Incomplete vendor provenance"):
                SOURCES.verify_vendored_sources(root)

    def test_component_ownership_covers_licenses_and_rejects_unreviewed_files(self) -> None:
        """A missing notice entry, loose source or invalid repository URL breaks provenance."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            shutil.copytree(ROOT / "third-party", root / "third-party", ignore=shutil.ignore_patterns("target"))
            component = root / "third-party/raven/pnm"
            manifest = component / "provenance.json"
            record = json.loads(manifest.read_text(encoding="utf-8"))
            (component / "extra.rs").touch()
            with self.assertRaisesRegex(ValueError, "ownership inventory"):
                SOURCES.verify_vendored_sources(root)
            (component / "extra.rs").unlink()
            record["files"] = [item for item in record["files"] if item["path"] != "NOTICE"]
            manifest.write_text(json.dumps(record), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "ownership inventory"):
                SOURCES.verify_vendored_sources(root)
            record["repository"] = "no upstream URL"
            manifest.write_text(json.dumps(record), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "repository URL"):
                SOURCES.verify_vendored_sources(root)

    def test_new_supplier_digests_survive_windows_checkout_conversion(self) -> None:
        """The same attribute preserves reviewed bytes for new suppliers under core.autocrlf."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "third-party/another/parser/src/data.txt"
            source.parent.mkdir(parents=True)
            shutil.copyfile(ROOT / ".gitattributes", root / ".gitattributes")
            original = b"header\ncontents\n"
            source.write_bytes(original)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            subprocess.run(["git", "-c", "core.autocrlf=false", "add", "."], cwd=root, check=True)
            source.unlink()
            subprocess.run(["git", "-c", "core.autocrlf=true", "checkout-index", "--all", "--force"],
                           cwd=root, check=True)
            self.assertEqual(source.read_bytes(), original)

    def test_changed_or_missing_decoder_source_fails_readiness(self) -> None:
        """A copied provenance record never legitimizes altered decoder code."""
        area = ROOT / "docs/development/local"
        area.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=area) as directory:
            root = Path(directory)
            shutil.copytree(ROOT / "third-party/raven/pnm", root / "third-party/raven/pnm",
                            ignore=shutil.ignore_patterns("target"))
            shutil.copyfile(ROOT / "third-party/README.md", root / "third-party/README.md")
            for name in ("apps/qt/Cargo.toml", "crates/pnm-input/Cargo.toml"):
                target = root / name
                target.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / name, target)
            origin = json.loads((root / "third-party/raven/pnm/provenance.json").read_text())
            source = root / "third-party/raven/pnm" / origin["files"][0]["path"]
            source.write_bytes(source.read_bytes() + b"changed\n")
            with self.assertRaisesRegex(ValueError, "checksum changed"):
                SOURCES.local_source(root)
            source.unlink()
            with self.assertRaises(OSError):
                SOURCES.local_source(root)


if __name__ == "__main__":
    unittest.main()
