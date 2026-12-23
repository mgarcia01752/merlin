# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise the installed Basic v1, inspection and schema-4 native API end to end."""
from __future__ import annotations
from merlin.types import JsonValue
import hashlib
import json
from pathlib import Path
import unittest

from merlin import upstream
from merlin.common import Project

VECTORS = Path(__file__).resolve().parents[3] / 'docs/development/features/simplified-ofdma/vectors'
ORACLES = json.loads((VECTORS / 'expectations.json').read_bytes())


def changed(document: dict[str, JsonValue], patch: list[dict[str, JsonValue]]) -> bytes:
    """Apply one recorded RFC 6902 vector to a fresh Basic JSON object."""
    for operation in patch:
        components = operation['path'].strip('/').split('/')
        parent = document
        for name in components[:-1]:
            parent = parent[int(name) if isinstance(parent, list) else name]
        key = int(components[-1]) if isinstance(parent, list) else components[-1]
        if operation['op'] == 'remove':
            del parent[key]
        else:
            assert operation['op'] in ('replace', 'add')
            parent[key] = operation['value']
    return json.dumps(document).encode()


class BasicOfdmaTests(unittest.TestCase):
    """Verify Basic upstream recipes preserve admitted profiles and original engineering inputs."""
    def test_pilot_inventory(self) -> None:
        """Verify the ordinary, boosted and zero-loaded pilot families at both spacings."""
        for spacing, normal, boosted in ((25, 8, 12), (50, 1, 5)):
            self.assertFalse(upstream.BasicOfdmaConfiguration.pilot_family(spacing, 2, normal))
            self.assertTrue(upstream.BasicOfdmaConfiguration.pilot_family(spacing, 2, boosted))
            self.assertIsNone(upstream.BasicOfdmaConfiguration.pilot_family(spacing, 0, 0))
            with self.assertRaises(upstream.ApiError):
                upstream.BasicOfdmaConfiguration.pilot_family(spacing, 0, normal)

    def test_regional_channel_defaults(self) -> None:
        """Both native numerologies fit the widest complete slots inside each split."""
        for region, width in (("low_split", 36_800_000), ("mid_split", 79_600_000), ("high_split", 94_800_000)):
            for spacing in (25, 50):
                first, end = upstream.BasicOfdmaConfiguration.default_channel(region, spacing)
                self.assertEqual(first, 5_000_000 + spacing * 1000)
                self.assertEqual(end - first, width)

    def test_fm_exclusion(self) -> None:
        """Verify the channel-only planner and independent native admission at both spacings."""
        for spacing, first in [(25, 5_025_000), (50, 5_050_000)]:
            channel = {"lower_frequency_hz": first, "upper_frequency_hz": first + 94_800_000,
                       "subcarrier_spacing_khz": spacing}
            plan = upstream.BasicOfdmaConfiguration.plan_fm_exclusion
            bounds = plan(json.dumps(channel).encode(), 100_000)
            self.assertEqual(bounds, (first + 82_800_000, first + 94_800_000))
            lower, upper = bounds
            channel["excluded_bands"] = [{"lower_frequency_hz": lower, "upper_frequency_hz": upper}]
            source = {"format": "merlin.ofdma", "schema_version": 1, "channel": channel,
                      "iuc_profiles": [{"iuc": 13, "default_modulation": "qpsk",
                                        "default_pilot_pattern": 8 if spacing == 25 else 1}],
                      "simulation": {"selected_iuc": 13}}
            admitted = upstream.BasicOfdmaConfiguration.from_json(json.dumps(source).encode())
            self.assertEqual(json.loads(admitted.inspect_profile(13).to_json())["physical_edges_hz"],
                             [first - spacing * 500, lower - spacing * 500])
            with self.assertRaises(upstream.BasicOfdmaError) as error:
                plan(json.dumps(channel).encode(), 0)
            self.assertEqual(error.exception.field, 'geometry.fm_overlap')
            del channel['excluded_bands']
            channel['upper_frequency_hz'] = first + 24_000_000
            self.assertIsNone(plan(json.dumps(channel).encode(), 0))

    def test_both_exact_sources_build_independent_canonical_controls_and_recover(self) -> None:
        """Recover the payload using independent canonical sessions from both input forms."""
        # Independent M2 canonical waveform runs determine these reference bit totals.
        for spacing, recovered_bits in [('25', 46_728), ('50', 21_840)]:
            with self.subTest(spacing=spacing):
                source = (VECTORS / ORACLES['base_files'][spacing]).read_bytes()
                canonical = json.loads((VECTORS / ORACLES['canonical_controls'][spacing]).read_bytes())
                basic = upstream.BasicOfdmaConfiguration.from_json(source)
                self.assertEqual(basic.original_bytes(), source)
                self.assertEqual(basic.original_sha256(), hashlib.sha256(source).hexdigest())
                self.assertEqual(json.loads(basic.document().to_json()), canonical)
                simulation = upstream.Simulation()
                self.assertIsNone(simulation.basic_source())
                simulation.configure_basic(basic)
                inspected = basic.inspect_profile(13)
                del basic
                self.assertEqual(simulation.basic_source().original_bytes(), source)
                info = json.loads(inspected.to_json())
                self.assertEqual(info['iuc'], 13)
                self.assertEqual(info['selected_iuc'], 5)
                self.assertEqual(info['physical_edges_hz'], ORACLES['expectations'][spacing]['physical_edges_hz'])
                preview = simulation.preview()
                self.assertEqual(preview.source_bits, recovered_bits)
                samples = 12 * (info["fft_bins"] + 192) + 64
                self.assertAlmostEqual(preview.estimated_payload_bps, recovered_bits * 102_400_000 / samples)
                coded_bits = {"25": 53_032, "50": 25_384}[spacing]
                self.assertAlmostEqual(preview.estimated_coded_bps, coded_bits * 102_400_000 / samples)
                self.assertEqual(preview.estimated_schedule_bps, preview.estimated_payload_bps)
                report = simulation.run()
                self.assertTrue(report.reference_recovered)
                self.assertEqual(report.compared_source_bits, recovered_bits)
                self.assertEqual(report.bit_errors, 0)

    def test_detached_candidate_preserves_source_and_matches_apply(self) -> None:
        """Inspect another scheduled IUC at both spacings before applying its exact recipe."""
        for spacing in ("25", "50"):
            with self.subTest(spacing=spacing):
                source = (VECTORS / ORACLES["base_files"][spacing]).read_bytes()
                basic = upstream.BasicOfdmaConfiguration.from_json(source)
                accepted = upstream.Simulation()
                accepted.configure_basic(basic)
                selected = basic.with_selected_iuc(13)
                candidate = accepted.prepare_basic(selected)
                self.assertEqual(accepted.basic_source().original_bytes(), source)
                self.assertEqual(candidate.basic_source().original_bytes(), selected.original_bytes())
                self.assertEqual(candidate.basic_source().document().to_json(), selected.document().to_json())
                accepted.configure_basic(selected)
                self.assertEqual(accepted.preview().source_bits, candidate.preview().source_bits)

    def test_each_rejection_has_the_contract_category_field_and_pointer(self) -> None:
        """Return the native category, field and input pointer for each rejection."""
        for spacing, filename in ORACLES['base_files'].items():
            source = (VECTORS / filename).read_bytes()
            cases = ORACLES['negative_cases_both_spacings'] + [ORACLES['additional_negative_by_spacing'][spacing]]
            inputs = [(case, changed(json.loads(source), case['patch'])) for case in cases]
            for case in ORACLES['raw_bytes_negative_both_spacings']:
                if case['id'] == 'oversize':
                    invalid = source.ljust(case['value'], b' ')
                else:
                    self.assertEqual(case['id'], 'duplicate-key')
                    invalid = source.replace(b'{', b'{' + case['utf8'].encode(), 1)
                inputs.append((case, invalid))
            for case, invalid in inputs:
                with self.subTest(spacing=spacing, case=case['id']):
                    with self.assertRaises(upstream.BasicOfdmaError) as failure:
                        upstream.BasicOfdmaConfiguration.from_json(invalid)
                    diagnostic = failure.exception
                    expected = case['expected']
                    self.assertIsInstance(diagnostic, upstream.ApiError)
                    self.assertEqual(diagnostic.category, expected['category'])
                    self.assertEqual(diagnostic.code, getattr(upstream.ErrorCode, expected['category']))
                    self.assertEqual(diagnostic.field, expected['field'])
                    self.assertEqual(diagnostic.pointer, expected['pointer'])
                    for name in ('interval', 'iuc', 'cause'):
                        self.assertTrue(hasattr(diagnostic, name))

    def test_schema_four_preserves_lineage_after_advanced_edit_and_atomic_rejection(self) -> None:
        """Preserve recipe lineage through advanced edits and rejected changes."""
        # Trailing whitespace is a deliberate original-byte preservation oracle.
        source = (VECTORS / 'mixed-50khz.json').read_bytes() + b' \n'
        basic = upstream.BasicOfdmaConfiguration.from_json(source)
        simulation = upstream.Simulation()
        simulation.configure_basic(basic)
        first_wire = Project.from_upstream_basic(simulation).to_json()
        restored = Project.from_bytes(first_wire.encode()).upstream_simulation()
        self.assertEqual(restored.basic_source().original_bytes(), source)
        controls = json.loads(restored.document().to_json())
        controls['simulation']['source_seed'] += 1
        edited = upstream.ConfigurationDocument.from_json(json.dumps(controls).encode())
        disabled = upstream.ReceiverObservationPolicy()
        restored.configure_basic_edit(restored.document(), restored.options(), disabled)
        policy_only = Project.from_upstream_basic(restored)
        self.assertEqual(json.loads(policy_only.upstream_simulation().document().to_json()),
                         json.loads(basic.document().to_json()))
        self.assertEqual(policy_only.upstream_simulation().receiver_observation_policy().info(),
                         disabled.info())
        # Exercise an options-only override separately from the source document's chunk size.
        advanced_options = upstream.ExperimentOptions(chunk_samples=controls['simulation']['chunk_samples'] + 1)
        restored.configure_basic_edit(edited, advanced_options, disabled)
        after_advanced = Project.from_upstream_basic(restored).to_json()
        wire = json.loads(after_advanced)
        self.assertEqual(wire['schema_version'], 4)
        self.assertEqual(wire['contents']['input']['basic_document'].encode(), source)
        reopened = Project.from_bytes(after_advanced.encode()).upstream_simulation()
        self.assertEqual(reopened.basic_source().original_sha256(), basic.original_sha256())
        self.assertEqual(json.loads(reopened.basic_source().document().to_json()),
                         json.loads(basic.document().to_json()))
        self.assertEqual(json.loads(reopened.document().to_json()), controls)
        self.assertEqual(reopened.receiver_observation_policy().info(), disabled.info())
        self.assertEqual(wire['contents']['options']['chunk_samples'],
                         controls['simulation']['chunk_samples'] + 1)
        too_few_samples = upstream.ExperimentOptions(maximum_samples=1, chunk_samples=1)
        with self.assertRaises(upstream.ApiError):
            reopened.configure_basic_edit(edited, too_few_samples, disabled)
        self.assertEqual(Project.from_upstream_basic(reopened).to_json(), after_advanced)
        self.assertTrue(reopened.run().reference_recovered)
        reopened.configure_document(edited)
        self.assertIsNone(reopened.basic_source())
        with self.assertRaises(upstream.ApiError):
            Project.from_upstream_basic(reopened)

    def test_project_rejects_corrupt_basic_and_inequivalent_generated_document(self) -> None:
        """Reject mismatches between a stored Basic recipe and its generated configuration."""
        source = (VECTORS / 'mixed-50khz.json').read_bytes()
        simulation = upstream.Simulation()
        simulation.configure_basic(upstream.BasicOfdmaConfiguration.from_json(source))
        accepted = Project.from_upstream_basic(simulation)
        retained = accepted.to_json()
        for case in ('bad-basic-hash', 'inequivalent-generated', 'future-version', 'oversize-basic'):
            with self.subTest(case=case):
                project = json.loads(retained)
                inputs = project['contents']['input']
                if case == 'bad-basic-hash':
                    inputs['basic_document'] += ' '
                elif case == 'inequivalent-generated':
                    generated = json.loads(inputs['generated_document'])
                    generated['simulation']['source_seed'] += 1
                    inputs['generated_document'] = json.dumps(generated)
                    inputs['generated_sha256'] = hashlib.sha256(inputs['generated_document'].encode()).hexdigest()
                elif case == 'oversize-basic':
                    reject_size = next(item['value'] for item in ORACLES['raw_bytes_negative_both_spacings']
                                       if item['id'] == 'oversize')
                    inputs['basic_document'] = inputs['basic_document'].ljust(reject_size)
                    inputs['basic_sha256'] = hashlib.sha256(inputs['basic_document'].encode()).hexdigest()
                else:
                    project['schema_version'] += 1
                with self.assertRaises(upstream.ApiError):
                    Project.from_bytes(json.dumps(project).encode())
        self.assertEqual(accepted.to_json(), retained)
        self.assertEqual(accepted.upstream_simulation().basic_source().original_bytes(), source)

    def test_selecting_an_iuc_creates_a_recipe_and_keeps_an_explicit_assignment_binding(self) -> None:
        """Bind the new recipe to the IUC selected by the caller."""
        raw = (VECTORS / 'mixed-50khz.json').read_bytes()
        basic = upstream.BasicOfdmaConfiguration.from_json(raw)
        selected = basic.with_selected_iuc(13)
        self.assertEqual(basic.original_bytes(), raw)
        self.assertEqual(selected.original_bytes(), raw.replace(b'"selected_iuc": 5', b'"selected_iuc": 13'))
        self.assertEqual(json.loads(selected.inspect_profile(5).to_json())['assigned_iucs'], [13])
        explicit = json.loads(raw)
        explicit['simulation']['assigned_iucs'] = [5]
        assigned = upstream.BasicOfdmaConfiguration.from_json(json.dumps(explicit).encode())
        with self.assertRaises(upstream.BasicOfdmaError) as rejected:
            assigned.with_selected_iuc(13)
        self.assertEqual(rejected.exception.field, 'grant.unassigned_iuc')
        self.assertEqual(json.loads(assigned.inspect_profile(13).to_json())['selected_iuc'], 5)

    def test_effective_profile_uses_accepted_loading_and_marks_unknown_source_fields(self) -> None:
        """Show accepted modulation loading and keep unknown source fields unavailable."""
        sim = upstream.Simulation()
        with self.assertRaises(upstream.ApiError) as missing:
            sim.inspect_profile(5)
        self.assertEqual(missing.exception.code, upstream.ErrorCode.MissingSetting)
        raw = (VECTORS / 'mixed-50khz.json').read_bytes()
        basic = upstream.BasicOfdmaConfiguration.from_json(raw)
        sim.configure_basic(basic)
        saved = sim.inspect_profile(5)
        manual = json.loads(basic.document().to_json())
        groups = manual['presets'][0]['channel']['bursts'][0]['data_profile']
        # Set the first retained group to 64-QAM using the fixture's next group's known loading.
        first_override_loading = groups[1]['modulation_index']
        groups[0]['modulation_index'] = first_override_loading
        edited = upstream.ConfigurationDocument.from_json(json.dumps(manual).encode())
        sim.configure_basic_edit(edited, sim.options(), sim.receiver_observation_policy())
        effective = json.loads(sim.inspect_profile(5).to_json())
        self.assertEqual(effective['groups'][0]['modulation_index'], first_override_loading)
        self.assertIsNone(effective['overrides'])
        self.assertIsNone(effective['field_origins'])
        self.assertTrue(json.loads(saved.to_json())['overrides'])
        self.assertEqual(json.loads(sim.inspect_profile(13).to_json())['selected_iuc'], 5)
        sim.configure_document(edited)
        canonical = json.loads(sim.inspect_profile(5).to_json())
        # The independently supplied fixture places carrier 74 at the lower bound of 58 MHz.
        self.assertEqual(canonical['carrier_centers_hz'][74], 58_000_000)
        self.assertIsNone(canonical['overrides'])
