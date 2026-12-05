# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Verify delivered upstream examples through their actual installed admission paths."""
from __future__ import annotations
from collections.abc import Iterator
import hashlib
import json
from pathlib import Path
import unittest

from merlin import upstream
from merlin.common import Project

ROOT = Path(__file__).resolve().parents[3]
CATALOG = json.loads((ROOT / 'docs/development/features/simplified-ofdma/examples.json').read_bytes())


def members(workflow: str, directory: str | None = None) -> Iterator[Path]:
    """Yield classified paths for one loader, optionally restricted to one delivered folder."""
    for group in CATALOG['groups']:
        if group['workflow'] == workflow and (directory is None or group['directory'] == directory):
            for filename in group['files']:
                yield ROOT / group['directory'] / filename


class ExampleLoaderTests(unittest.TestCase):
    """Load every shipped upstream configuration and distinguish configuration from ancillary files."""
    def test_each_shipped_basic_recipe_inspects_all_advertised_profiles_and_recovers(self) -> None:
        """Inspect every advertised profile and verify payload recovery on each shipped recipe."""
        for path in members('basic', 'examples/cli/upstream'):
            with self.subTest(path=path.name):
                source = path.read_bytes()
                recipe = json.loads(source)
                basic = upstream.BasicOfdmaConfiguration.from_json(source)
                sim = upstream.Simulation()
                sim.configure_basic(basic)
                selected = recipe['simulation']['selected_iuc']
                for profile in recipe['iuc_profiles']:
                    inspection = json.loads(basic.inspect_profile(profile['iuc']).to_json())
                    self.assertEqual(inspection['selected_iuc'], selected)
                    self.assertEqual(inspection['iuc'], profile['iuc'])
                    self.assertTrue(inspection['groups'])
                # Opening a schema-4 copy retains the accepted configuration and stays idle.
                project = Project.from_upstream_basic(sim)
                restored = Project.from_bytes(project.to_json().encode()).upstream_simulation()
                self.assertEqual(restored.basic_source().original_bytes(), source)
                self.assertEqual(restored.preview().to_json(), sim.preview().to_json())
                report = restored.run()
                self.assertTrue(report.reference_recovered)
                self.assertEqual(report.bit_errors, 0)
                self.assertEqual(report.compared_source_bits, restored.preview().source_bits)
                spacing = recipe['channel']['subcarrier_spacing_khz']
                for tap in ('TxOutput', 'RxInput'):
                    self.assertTrue(report.spectrum(tap, spacing).frequency_hz)
                for tap in ('TxGrid', 'TxPreEq', 'RxFft', 'RxEqualized'):
                    self.assertTrue(report.qam(tap).values)
                self.assertTrue(json.loads(report.to_json())['grants'][0]['words'])

    def test_raw_inputs_and_sidecars_use_their_own_loader_without_configuration_fallback(self) -> None:
        """Route raw inputs and provenance sidecars through their documented loaders."""
        decoders = {'ucd': upstream.UcdCapture.from_mac_management,
                    'pre_eq': upstream.PreEqCapture.from_pnm,
                    'rxmer': upstream.RxmerCapture.from_pnm}
        for workflow, decoder in decoders.items():
            for path in members(workflow):
                with self.subTest(path=path.relative_to(ROOT)):
                    raw = bytes.fromhex(path.read_text()) if path.suffix == '.hex' else path.read_bytes()
                    captured = decoder(raw)
                    self.assertEqual(captured.original_bytes(), raw)
                    self.assertEqual(captured.original_sha256(), hashlib.sha256(raw).hexdigest())
                    with self.assertRaises(upstream.ApiError):
                        upstream.BasicOfdmaConfiguration.from_json(raw)
        for workflow in ('generate', 'design', 'sidecar', 'project', 'basic_project', 'measured'):
            for path in members(workflow):
                with self.subTest(path=path.relative_to(ROOT)):
                    raw = path.read_bytes()
                    with self.assertRaises(upstream.ApiError):
                        upstream.BasicOfdmaConfiguration.from_json(raw)
                    with self.assertRaises(upstream.ApiError):
                        upstream.ConfigurationDocument.from_json(raw)
                    if workflow in ('generate', 'design', 'sidecar', 'measured'):
                        with self.assertRaises(upstream.ApiError):
                            Project.from_bytes(raw)

    def test_canonical_inspection_only_remains_specific_and_preserves_an_accepted_session(self) -> None:
        """Keep the accepted session usable after an inspection-only configuration."""
        for path in members('controls'):
            source = path.read_bytes()
            controls = upstream.ConfigurationDocument.from_json(source)
            self.assertEqual(controls.original_bytes(), source)
            self.assertEqual(upstream.ConfigurationDocument.from_json(controls.to_json().encode()).to_json(),
                             controls.to_json())
            sim = upstream.Simulation()
            working = next(members('basic', 'examples/cli/upstream')).read_bytes()
            sim.configure_basic(upstream.BasicOfdmaConfiguration.from_json(working))
            with self.assertRaises(upstream.ApiError) as rejected:
                sim.configure_document(controls)
            self.assertEqual(rejected.exception.code, upstream.ErrorCode.UnsupportedCapability)
            self.assertEqual(sim.basic_source().original_bytes(), working)
