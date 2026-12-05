#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Native upstream Designer parity; all effect calculations remain in Rust."""
import json
import os
from pathlib import Path
import unittest

from merlin.upstream import ApiError, ConfigurationDocument, ErrorCode, SyntheticRxmerCapture

ROOT = Path(__file__).resolve().parents[3]
REQUESTS = ROOT / "examples/measurements/upstream/rxmer/generated"


class UpstreamRxmerDesignTests(unittest.TestCase):
    """Verify upstream measurement design and its admitted configuration and source identity."""
    def test_installed_design_matches_separate_rust_and_owns_provenance(self) -> None:
        """Compare actual native bytes and JSON with independently run Rust examples."""
        reference = os.environ.get("MERLIN_UPSTREAM_RXMER_DESIGN_RUST_OUTPUT")
        if not reference:
            self.skipTest("Separate Rust Designer outputs are required for this parity gate")
        for spacing in (25, 50):
            name = f"design-us-{spacing}khz"
            request = (REQUESTS / (name + ".json")).read_text()
            design = SyntheticRxmerCapture.design_from_json(request)
            binary, provenance = design.original_bytes(), design.to_json()
            del design
            expected = Path(reference) / name
            self.assertEqual(binary, (expected / "synthetic-cmts-rxmer.bin").read_bytes())
            self.assertEqual(json.loads(provenance), json.loads((expected / "synthetic-cmts-rxmer.bin.merlin.json").read_text()))
            declared = json.loads(request)
            retained = json.loads(provenance)["design"]
            self.assertEqual(retained["request"], declared["request"])
            for effect, value in declared["recipe"].items():
                self.assertEqual(retained["recipe"][effect], value)
            self.assertFalse(json.loads(provenance)["measurement_performed"])

    def test_literal_tilt_missing_values_and_shared_invalid_errors(self) -> None:
        """Independent four-point tilt and quarter-dB/null expectations."""
        envelope = json.loads((REQUESTS / "design-us-50khz.json").read_text())
        envelope["request"]["values"] = {"kind": "samples", "readings_db": [40, 40, None, 40]}
        envelope["recipe"] = {"tilt": {"scope": {"mode": "all"}, "tilt_db": -3}}
        design = SyntheticRxmerCapture.design_from_json(json.dumps(envelope))
        self.assertEqual(json.loads(design.to_json())["readings_db"], [40, 39, None, 37])
        envelope["recipe"]["tilt"]["tilt_db"] = 61
        with self.assertRaises(ApiError) as rejected:
            SyntheticRxmerCapture.design_from_json(json.dumps(envelope))
        self.assertEqual(rejected.exception.code, ErrorCode.InvalidInput)
        self.assertEqual(rejected.exception.field, "synthetic_rxmer.recipe")

    def test_apply_materializes_native_configuration_without_changing_source(self) -> None:
        """Both normative FFT extents produce same-schema, idle reusable documents."""
        for spacing, fft_length in ((25, 4096), (50, 2048)):
            source = (ROOT / f"examples/cli/upstream/us-{spacing}khz.json").read_bytes()
            document = ConfigurationDocument.from_json(source)
            original = document.to_json()
            envelope = json.loads((REQUESTS / f"design-us-{spacing}khz.json").read_text())
            envelope["request"].update(subcarrier_zero_hz=0, first_active_subcarrier=0)
            envelope["request"]["values"] = {"kind": "flat", "mer_db": 40, "count": fft_length, "missing_subcarriers": []}
            envelope["recipe"] = {}
            design = SyntheticRxmerCapture.design_from_json(json.dumps(envelope))
            applied = design.apply_to_configuration(document)
            self.assertEqual(document.to_json(), original)
            materialized = json.loads(applied.to_json())
            self.assertEqual(materialized["simulation"]["synthetic_rxmer"]["sources"][0]["mer_db"], [40] * fft_length)
            ConfigurationDocument.from_json(applied.to_json().encode())
