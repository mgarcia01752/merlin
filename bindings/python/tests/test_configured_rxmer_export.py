# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Native Python parity for exporting one identified accepted CMTS input."""
from hashlib import sha256
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest import TestCase

from merlin.upstream import ApiError, ConfigurationDocument, ConfiguredRxmerExport, MeasuredExperiment

ROOT = Path(__file__).resolve().parents[3]


class ConfiguredRxmerExportTests(TestCase):
    """Verify exported CMTS RxMER bytes against the accepted upstream sources."""
    def test_native_export_preserves_both_master_inputs_and_fails_on_collision(self) -> None:
        """Export original CMTS inputs and refuse to overwrite a prior export."""
        directory = ROOT / "examples/workbench/upstream/full-width-iuc-performance"
        for spacing in (25, 50):
            master = json.loads((directory / f"{spacing}khz/master.merlin.json").read_text())
            document = master["contents"]["input"]["document"]
            source = json.loads(document)["rxmer"][0]
            accepted = MeasuredExperiment.from_json(document.encode())
            artifact = ConfiguredRxmerExport.from_measured(accepted, source["id"])
            self.assertEqual(artifact.binary(), bytes(source["bytes"]))
            sidecar = json.loads(artifact.sidecar())
            self.assertEqual(sidecar["origin"], "synthetic")
            self.assertEqual(sidecar["binary_sha256"], sha256(artifact.binary()).hexdigest())
            with TemporaryDirectory() as parent:
                path = Path(parent) / "accepted.bin"
                artifact.save(str(path))
                self.assertEqual(path.read_bytes(), artifact.binary())
                self.assertEqual(Path(str(path) + ".merlin.json").read_text(), artifact.sidecar())
                with self.assertRaises(ApiError):
                    artifact.save(str(path))
            with self.assertRaises(ApiError):
                ConfiguredRxmerExport.from_measured(accepted, 0)

    def test_materialized_model_selects_one_individual_source(self) -> None:
        """Resolve a materialized model to its selected source identity."""
        wire = (ROOT / "examples/cli/upstream/us-synthetic-playback.json").read_bytes()
        configuration = ConfigurationDocument.from_json(wire)
        target = json.loads(wire)["simulation"]["synthetic_rxmer"]
        for source in target["sources"]:
            artifact = ConfiguredRxmerExport.from_configuration(configuration, source["id"])
            sidecar = json.loads(artifact.sidecar())
            self.assertEqual(sidecar["source_id"], str(source["id"]))
            self.assertEqual(sidecar["requested_readings_db"], source["mer_db"])
            self.assertEqual(sidecar["conversion"]["missing"], source["mer_db"].count(None))
            self.assertEqual(sidecar["metadata_origin"], "merlin_synthetic_model_defaults")
