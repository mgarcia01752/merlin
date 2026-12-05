# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Independently discover maintained upstream files and check the compatibility inventory."""
import hashlib
import json
import re
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
FEATURE = ROOT / "docs/development/features/simplified-ofdma"
UPSTREAM_PATHS = ("examples/workbench/upstream", "examples/cli/upstream",
                  "examples/measurements/upstream")
API_IMPORT = re.compile(r"\b(?:upstream|docsis_ofdma|MeasuredExperiment)\b|merlin\.common\s+import\s+Project",
                        re.IGNORECASE)


class ExampleInventoryTests(unittest.TestCase):
    """Check upstream example inventories against shipped configuration and provenance."""
    def test_each_discovered_file_has_a_loader_or_an_ancillary_role(self) -> None:
        """Require a loader or an ancillary-file classification for each example input."""
        inventory = json.loads((FEATURE / "examples.json").read_bytes())
        classified: set[Path] = set()
        for group in inventory["groups"]:
            workflow = inventory["workflows"][group["workflow"]]
            for role in ("class", "format", "loader", "admission", "inspection", "execution", "round_trip"):
                self.assertTrue(workflow[role], group)
            for name in group["files"]:
                path = ROOT / group["directory"] / name
                self.assertTrue(path.is_file(), path)
                self.assertNotIn(path, classified)
                classified.add(path)

        ancillary = inventory["ancillary_files"]
        indexes = {ROOT / name for name in ancillary["directory_indexes"]}
        # The manifest distinguishes licensed distribution bundles from their companion projects.
        workbenches = ROOT / "examples/workbench"
        manifest = json.loads((workbenches / "manifest.json").read_bytes())
        for bundle in manifest["bundles"]:
            if bundle["direction"] != "upstream":
                continue
            workbench = workbenches / bundle["workbench"]
            for name in ancillary["every_saved_project_directory"]:
                indexes.add(workbench.parent / name)
        self.assertTrue(all(path.is_file() for path in indexes))
        self.assertFalse(indexes.intersection(classified))

        for relative in UPSTREAM_PATHS:
            folder = ROOT / relative
            discovered = {p for p in folder.rglob("*") if p.is_file()}
            covered = {p for p in classified | indexes if folder in p.parents}
            self.assertEqual(discovered, covered, relative)

        # Examples can be added without touching this registry. Discover every
        # upstream-owned crate example and each language's public upstream consumers.
        programs = set((ROOT / "crates/ofdma/examples").glob("*.rs"))
        public_source = [ROOT / "examples/api"]
        for crate in ("merlin", "cli", "pnm-input"):
            public_source.append(ROOT / "crates" / crate / "examples")
        for folder in public_source:
            for path in folder.rglob("*"):
                if path.suffix in (".py", ".rs") and API_IMPORT.search(path.read_text()):
                    programs.add(path)
        registered = {p for p in classified if p.suffix in (".rs", ".py")}
        self.assertEqual(programs, registered)

    def test_public_manifest_joins_inventory_and_embedded_sources_match_provenance(self) -> None:
        """Reconcile the public example inventory with embedded source provenance."""
        inventory = json.loads((FEATURE / "examples.json").read_bytes())
        workbench = ROOT / "examples/workbench"
        public = json.loads((workbench / "manifest.json").read_bytes())
        upstream = [item for item in public["bundles"] if item["direction"] == "upstream"]
        registered = {ROOT / entry["directory"] / name for entry in inventory["groups"]
                      if entry["workflow"] in ("project", "basic_project") for name in entry["files"]}
        self.assertEqual({workbench / item["workbench"] for item in upstream}, registered)
        for item in upstream:
            with self.subTest(bundle=item["id"]):
                saved = workbench / item["workbench"]
                source = (workbench / item["source_document"]).read_bytes()
                provenance = json.loads((workbench / item["provenance"]).read_bytes())
                self.assertEqual((ROOT / provenance["source_document"]).read_bytes(), source)
                self.assertEqual(hashlib.sha256(source).hexdigest(), provenance["source_sha256"])
                records = [row["file"] for row in provenance["files"]]
                self.assertCountEqual(records, [path.name for path in saved.parent.iterdir()
                                                if path.name != "provenance.json"])
                for record in provenance["files"]:
                    content = (saved.parent / record["file"]).read_bytes()
                    self.assertEqual(len(content), record["bytes"])
                    self.assertEqual(hashlib.sha256(content).hexdigest(), record["sha256"])

    def test_independent_mixed_vectors_and_delivery_originals(self) -> None:
        """Preserve independent numerical vectors and the original distributed fixtures."""
        cli = ROOT / "examples/cli/upstream"
        for spacing in (25, 50):
            vector = (FEATURE / f"vectors/mixed-{spacing}khz.json").read_bytes()
            self.assertEqual((cli / f"basic-mixed-{spacing}khz.json").read_bytes(), vector)
            uniform = json.loads((cli / f"basic-uniform-{spacing}khz.json").read_bytes())
            self.assertTrue(all(not p.get("frequency_overrides") for p in uniform["iuc_profiles"]))
            self.assertEqual(uniform["channel"], json.loads(vector)["channel"])
        desktop = ROOT / "examples/workbench/upstream/basic-mixed-50khz"
        saved = json.loads((desktop / "workbench.merlin.json").read_bytes())
        self.assertEqual(saved["contents"]["input"]["basic_document"].encode(), (desktop / "basic.json").read_bytes())
        self.assertEqual((desktop / "basic.json").read_bytes(), (cli / "basic-mixed-50khz.json").read_bytes())
