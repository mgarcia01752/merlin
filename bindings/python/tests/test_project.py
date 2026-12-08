# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Installed direction-project admission and separate Rust-process execution parity."""
from __future__ import annotations
from merlin.types import JsonValue
from typing import Literal, NoReturn, TypedDict, overload
from project_fixtures import DownstreamFixture, single_profile_fixture
import base64
import hashlib
import json
from collections.abc import Sequence
import os
from pathlib import Path
import tempfile
import unittest

import merlin
from merlin import common, downstream, upstream

ROOT = Path(__file__).resolve().parents[3]
DOWNSTREAM = ROOT / 'examples/workbench/downstream/single/workbench.merlin.json'
UPSTREAM = ROOT / 'examples/cli/upstream/us-50khz.json'
# A transport split deliberately unrelated to waveform symbol dimensions.
CHUNK_SAMPLES = 257
# Small actual I/Q history, independent of transport chunks and receiver estimates.
RETAINED_IQ_POINTS = 128
# Cartesian storage for one 4096-bin estimate; also admits the smaller FFT.
ESTIMATE_SCALAR_SLOTS = 8192
# One actual transmitted LDPC word's input-metric budget, independent of cell retention.
WORD_LLR_BUDGET = 16200


class UpstreamContents(TypedDict):
    """Original input text, execution options and observer settings passed to the project loader."""

    input: dict[str, str]
    options: dict[str, JsonValue]
    receiver_observations: dict[str, JsonValue]


class UpstreamFixture(TypedDict):
    """Saved upstream envelope used for positive and malformed-input tests."""

    schema_version: int
    application: str
    direction: str
    contents: UpstreamContents


class DownstreamReference(TypedDict):
    """Rust results for the saved downstream project compared by this fixture."""

    project: str
    inputs: dict[str, JsonValue]
    settings: dict[str, JsonValue]
    observation_stats: dict[str, JsonValue]
    plan: dict[str, JsonValue]
    status: str
    summary: dict[str, JsonValue]


class UpstreamReference(TypedDict):
    """Rust results for one saved upstream project and its observed receiver report."""

    project: str
    report: dict[str, JsonValue]
    collection: dict[str, JsonValue]
    receiver_observations: dict[str, JsonValue]


class ProjectReference(TypedDict):
    """Directional reference runs produced independently by Rust."""

    downstream: DownstreamReference
    upstream: list[UpstreamReference]


def legacy() -> DownstreamFixture:
    """Read the original downstream file and select only its active profile."""
    return single_profile_fixture(DOWNSTREAM)


def envelope(direction: str, contents: UpstreamContents) -> UpstreamFixture:
    """Build the schema-3 test transport for admission by Rust."""
    return {'schema_version': 3, 'application': 'MERLIN', 'direction': direction, 'contents': contents}


def upstream_value(kind: str = 'configuration', path: Path = UPSTREAM) -> UpstreamFixture:
    """Copy existing source settings without implementing any scientific calculation."""
    original = path.read_bytes().decode("utf-8")
    source = json.loads(original)
    settings = source['simulation'] if kind == 'configuration' else source['configuration']['simulation']
    options = {key: settings[key] for key in ['grants', 'maximum_samples', 'chunk_samples',
               'timeout_ms', 'retained_points', 'retained_taps']}
    options.update(chunk_samples=CHUNK_SAMPLES, retained_points=RETAINED_IQ_POINTS)
    return envelope('upstream', {'input': {'kind': kind, 'document': original},
        'options': options, 'receiver_observations': {'maximum_frames': 1,
        'maximum_scalar_slots': ESTIMATE_SCALAR_SLOTS, 'soft': {'maximum_cells': 4,
        'maximum_words': 1, 'maximum_word_llrs': WORD_LLR_BUDGET}}})


def admit(value: UpstreamFixture) -> common.Project:
    """Send complete immutable transport bytes to the installed native Rust adapter."""
    return common.Project.from_bytes(json.dumps(value).encode())


def reference() -> ProjectReference:
    """Require the acceptance runner's separately executed Rust project reference."""
    path = os.environ.get('MERLIN_UPSTREAM_RUST_PROJECT_JSON')
    if path is None:
        raise AssertionError('Installed project parity requires a separate Rust reference')
    results: ProjectReference = json.loads(Path(path).read_text())
    return results


class ProjectTests(unittest.TestCase):
    """Exercise native project admission, file limits and independently restored simulation state."""
    def test_inspection_project_rejects_incompatible_originals_with_correct_digests(self) -> None:
        """A valid hash cannot associate two upstream captures from different modems."""
        plan = json.loads((ROOT / "examples/measurements/upstream/measured/capture-driven.json").read_bytes())
        original = bytes(plan["pre_eq_initial"]["bytes"])
        changed = bytearray(original)
        # Last CM MAC octet in the OSSI upstream Pre-Eq capture header.
        modem_address_last_octet = 16
        changed[modem_address_last_octet] ^= 1
        originals = [{"name": "initial.bin", "sha256": hashlib.sha256(original).hexdigest(),
                      "base64": base64.b64encode(original).decode("ascii")}]
        wire = {"schema_version": 6, "application": "MERLIN", "direction": "upstream",
                "contents": {"base_project": None, "originals": originals}}
        accepted = common.Project.from_bytes(json.dumps(wire).encode())
        self.assertEqual(accepted.direction, "upstream")
        with self.assertRaisesRegex(downstream.ApiError, "Inspection only"):
            accepted.upstream_simulation()
        originals.append({"name": "other.bin", "sha256": hashlib.sha256(changed).hexdigest(),
                          "base64": base64.b64encode(changed).decode("ascii")})
        with self.assertRaisesRegex(downstream.ApiError, "cm_mac"):
            common.Project.from_bytes(json.dumps(wire).encode())
        self.assertEqual(len(json.loads(accepted.to_json())["contents"]["originals"]), 1)

    def test_real_common_namespace_legacy_originals_idle_ownership_and_precancel(self) -> None:
        """Restore original project inputs and keep idle and precancelled states distinct."""
        self.assertEqual(common.Project.__module__, 'merlin.common')
        self.assertIs(merlin.Simulation, downstream.Simulation)
        for version in [1, 2]:  # Both historical downstream file-format versions.
            saved = legacy()
            saved['schema_version'] = version
            if version == 2:
                saved['receiver']['selected_profile_ids'] = [saved['sections']['profile']['profile_id']]
            original = json.dumps(saved, indent=2).encode()
            project = common.Project.from_bytes(original)
            self.assertEqual(project.direction, 'downstream')
            self.assertEqual(project.original_document, original)
            exported = project.to_json()
            wire = json.loads(exported)
            self.assertEqual(wire['schema_version'], 3)
            self.assertEqual(wire['contents']['workbench'].encode(), original)
            restored = common.Project.from_bytes(exported.encode())
            plan = restored.downstream_plan()
            with self.assertRaises(downstream.ApiError) as caught:
                restored.upstream_simulation()
            self.assertEqual(caught.exception.code, common.ErrorCode.InvalidInput)
            del restored, project
            request = plan.request(0)
            self.assertEqual(request.options.settings['noise_seed'], saved['receiver']['noise_seed'])
            control = downstream.FullLoopControl()
            control.cancel()
            self.assertEqual(request.run(control).report()['summary']['comparison']['bits_tested'], 0)

    def test_saved_downstream_actual_fec_observations_and_separate_rust_parity(self) -> None:
        """Compare a saved downstream project's FEC observations with Rust."""
        expected = reference()['downstream']
        project = common.Project.from_bytes(expected['project'].encode())
        plan = project.downstream_plan()
        self.assertEqual(plan.info, expected['plan'])
        request = plan.request(0)
        self.assertEqual(request.settings, expected['settings'])
        policy = request.observation_policy
        assert policy is not None
        self.assertEqual(policy.settings, downstream.FullLoopObservationPolicy().settings)
        del project, plan
        result = request.run()
        self.assertEqual(result.report()['status'], expected['status'])
        self.assertEqual(result.report()['summary'], expected['summary'])
        self.assertEqual(result.input_summary(), expected['inputs'])
        self.assertEqual(result.observation_stats(), expected['observation_stats'])
        self.assertGreater(result.report()['summary']['comparison']['bits_tested'], 0)

    def test_saved_upstream_configuration_measured_sources_actual_run_and_rust_parity(self) -> None:
        """Compare the restored upstream measured inputs and run results with Rust."""
        expected = reference()
        ds_project = common.Project.from_bytes(expected['downstream']['project'].encode())
        keys = ['configuration', 'options', 'planned', 'status', 'generated_source_bits',
                'compared_source_bits', 'bit_errors', 'ber', 'reference_recovered',
                'not_started_grants', 'source_configuration_json', 'source_configuration_original',
                'source_configuration_sha256', 'measurement_provenance_json']
        for item in expected['upstream']:
            project = common.Project.from_bytes(item['project'].encode())
            self.assertEqual(project.direction, 'upstream')
            self.assertEqual(common.Project.collection_info([ds_project, project]), item['collection'])
            session = project.upstream_simulation()
            self.assertIsInstance(session, upstream.Simulation)
            with self.assertRaises(upstream.ApiError) as caught:
                project.downstream_plan()
            self.assertEqual(caught.exception.code, common.ErrorCode.InvalidInput)
            del project
            result = session.run()
            report = json.loads(result.to_json())
            for key in keys:
                self.assertEqual(report[key], item['report'][key], key)
            grants = item['report']['grants']
            assert isinstance(grants, list)
            expected_words = []
            for grant in grants:
                assert isinstance(grant, dict)
                expected_words.append(grant['words'])
            self.assertEqual([grant['words'] for grant in report['grants']], expected_words)
            observations = result.receiver_observations()
            counters: tuple[Literal['policy', 'completed_frames', 'retained_frames', 'dropped_frames', 'used_scalar_slots'], ...] = (
                'policy', 'completed_frames', 'retained_frames', 'dropped_frames', 'used_scalar_slots')
            for counter in counters:
                self.assertEqual(observations[counter], item['receiver_observations'][counter])
            self.assertTrue(report['reference_recovered'])
            self.assertEqual(report['options']['chunk_samples'], CHUNK_SAMPLES)
            self.assertEqual(report['options']['retained_points'], RETAINED_IQ_POINTS)

    def test_upstream_project_keeps_original_crlf_configuration_bytes(self) -> None:
        """Round-trip the original external configuration with its Windows line endings."""
        original = UPSTREAM.read_bytes().replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
        with tempfile.TemporaryDirectory() as directory:
            source = Path(directory) / "configuration.json"
            source.write_bytes(original)
            project = admit(upstream_value(path=source))
            restored = common.Project.from_bytes(project.to_json().encode("utf-8"))
            self.assertEqual(restored.upstream_simulation().document().original_bytes(), original)

    def test_25khz_original_configuration_and_measured_lineage_survive_round_trip(self) -> None:
        """Keep 25 kHz configuration and original measurement lineage across serialization."""
        for kind, path in [('configuration', ROOT / 'examples/cli/upstream/us-25khz.json'),
                           ('measured', ROOT / 'examples/measurements/upstream/measured/capture-driven-25khz.json')]:
            project = admit(upstream_value(kind, path))
            restored = common.Project.from_bytes(project.to_json().encode())
            document = json.loads(restored.to_json())['contents']['input']['document']
            self.assertEqual(document.encode("utf-8"), path.read_bytes())
            result = restored.upstream_simulation().run()
            self.assertTrue(result.reference_recovered)
            report = json.loads(result.to_json())
            if kind == 'measured':
                provenance = json.loads(report['measurement_provenance_json'])
                self.assertEqual(bytes(provenance['original_plan_bytes']), path.read_bytes())
            else:
                self.assertEqual(bytes(report['source_configuration_original']), path.read_bytes())

    def test_invalid_envelopes_policies_duplicate_fields_and_collections_are_atomic(self) -> None:
        """Reject malformed envelopes, duplicate fields and invalid collections atomically."""
        accepted = admit(upstream_value())
        before = accepted.to_json()
        for key, value in [('direction', 'downstream'), ('schema_version', 99),
                           ('application', 'other'), ('unknown', True)]:
            candidate = upstream_value()
            candidate[key] = value  # type: ignore[literal-required]  # Inject malformed envelope fields.
            with self.assertRaises(downstream.ApiError):
                admit(candidate)
        candidate = upstream_value()
        candidate['contents']['options']['chunk_samples'] = 0
        with self.assertRaises(downstream.ApiError):
            admit(candidate)
        text = json.dumps(upstream_value(), separators=(',', ':'))
        duplicate = text.replace('"chunk_samples":257', '"chunk_samples":257,"chunk_samples":258')
        self.assertNotEqual(duplicate, text)
        with self.assertRaises(downstream.ApiError) as caught:
            common.Project.from_bytes(duplicate.encode())
        self.assertEqual(caught.exception.code, common.ErrorCode.InvalidInput)
        with self.assertRaises(downstream.ApiError) as caught:
            common.Project.collection_info([accepted, accepted])
        self.assertEqual(caught.exception.code, common.ErrorCode.InvalidInput)
        with self.assertRaises(downstream.ApiError) as caught:
            common.Project.collection_info([accepted, accepted, accepted])
        self.assertEqual(caught.exception.code, common.ErrorCode.ResourceLimit)
        class IndexedProjectSequence(Sequence[common.Project]):
            """Expose a single project through bounded indexing to detect accidental iteration."""
            def __len__(self) -> int:
                """Expose exactly one accepted project to bounded native sequence admission."""
                return 1

            @overload
            def __getitem__(self, index: int) -> common.Project:
                """Select one indexed project."""
                ...

            @overload
            def __getitem__(self, index: slice) -> Sequence[common.Project]:
                """Reject slices to detect reads outside the indexed admission contract."""
                ...

            def __getitem__(self, index: int | slice) -> common.Project | Sequence[common.Project]:
                """Return the accepted project for its single valid index."""
                if index != 0:
                    raise IndexError(index)
                return accepted

            def __iter__(self) -> NoReturn:
                """Fail if the native consumer attempts unbounded iteration."""
                raise AssertionError('Native admission must use only the bounded index range')

        self.assertEqual(common.Project.collection_info(IndexedProjectSequence())['projects'], 1)
        self.assertEqual(common.Project.collection_info([])['projects'], 0)
        self.assertEqual(accepted.to_json(), before)

    def test_readonly_file_limits_and_nonregular_inputs(self) -> None:
        """Reject nonregular or oversized project inputs before reading them."""
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / 'opaque.data'
            data = json.dumps(legacy()).encode()
            path.write_bytes(data)
            project = common.Project.from_file(str(path))
            self.assertEqual(project.original_document, data)
            self.assertEqual(path.read_bytes(), data)
            with self.assertRaises(downstream.ApiError) as caught:
                common.Project.from_file(directory)
            self.assertEqual(caught.exception.code, common.ErrorCode.Io)
            # Independent saved-document policy anchor; sparse extension allocates no payload.
            with path.open('wb') as stream:
                stream.truncate(144 * 1024 * 1024 + 1)
            with self.assertRaises(downstream.ApiError) as caught:
                common.Project.from_file(str(path))
            self.assertEqual(caught.exception.code, common.ErrorCode.ResourceLimit)
            if hasattr(os, 'mkfifo'):
                fifo = Path(directory) / 'pipe'
                os.mkfifo(fifo)
                with self.assertRaises(downstream.ApiError) as caught:
                    common.Project.from_file(str(fifo))
                self.assertEqual(caught.exception.code, common.ErrorCode.Io)


if __name__ == '__main__':
    unittest.main()
