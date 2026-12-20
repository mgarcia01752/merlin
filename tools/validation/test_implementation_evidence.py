#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Independent temporary contracts for accepted-chain and historical-identity gates."""
from __future__ import annotations
from typing import TypedDict
from audit_types import AcceptanceInventory, BuildMetadata, HistoricalAcceptance, NextestSuite
from copy import deepcopy
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from implementation_evidence import FIELDS, audit, candidate_revision, compiled_cases, fingerprint, rust_case, rust_case_source


class Candidate(TypedDict):
    """Git base, per-file digests and combined fingerprint supplied by a test fixture."""

    base_revision: str
    files: list[dict[str, str]]
    sha256: str


class EvidenceFixture(TypedDict):
    """Editable evidence rows used to exercise both valid and malformed fields."""

    completion_authority: str
    records: list[dict[str, object]]


class ImplementationEvidenceTests(unittest.TestCase):
    """Synthetic records test the validator; they are never MERLIN science evidence."""

    def setUp(self) -> None:
        """Create one isolated Git base and a complete declared working candidate."""
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.write('README', 'Independent fixture.\n')
        self.write('docs/development/checklist.md', '- [ ] **INT-TOOLS-01** Not accepted yet.\n')
        self.git('init', '-q')
        self.git('add', '.')
        self.git('commit', '-qm', 'Fixture base')
        base = self.git('rev-parse', 'HEAD').strip()
        for path, body in {
            'docs/architecture.md': '## Owner\nCurrent owner.\n',
            'docs/requirements.md': '#### REQ-COM-TRACE-02\nComplete evidence.\n',
            'docs/development/checklist.md': '- [x] **INT-TOOLS-01** Verify chains.\n',
            'docs/design.md': '# Design\nExact owners.\n',
            'tools/engine.py': 'def actual():\n    return 1\n',
            'tests/native.py': 'class Accepted:\n    def test_actual(self):\n        pass\n',
        }.items():
            self.write(path, body)
        files = [{'path': name, 'sha256': hashlib.sha256((self.root / name).read_bytes()).hexdigest()}
                 for name in ['tools/engine.py', 'tests/native.py']]
        self.candidate: Candidate = {'base_revision': base, 'files': files, 'sha256': fingerprint(files)}
        self.write_json('candidate.json', self.candidate)
        self.record: dict[str, object] = {'requirement_id': 'REQ-COM-TRACE-02', 'architecture_owner': 'docs/architecture.md#owner',
            'feature_design': 'docs/design.md', 'checklist_task': 'INT-TOOLS-01',
            'implementing_crate': 'development validation tools', 'source_file': 'tools/engine.py',
            'symbol': 'actual', 'test_file': 'tests/native.py', 'qualified_test_case': 'Accepted.test_actual',
            'validation_command': 'python -m unittest tests/native.py', 'observed_result': 'pass',
            'tested_candidate': {'record': 'candidate.json', 'sha256': self.candidate['sha256']},
            'status': 'integrated-validated fixture', 'limitations': 'Synthetic validator input only.'}
        self.evidence: EvidenceFixture = {'completion_authority': 'docs/development/checklist.md', 'records': [self.record]}
        self.run_receipt: dict[str, object] = {'command': self.record['validation_command'], 'exit_code': 0, 'passed': 1,
            'candidate_record': 'candidate.json', 'candidate_sha256': self.candidate['sha256'],
            'cases': [{'test_file': 'tests/native.py', 'qualified_test_case': 'Accepted.test_actual'}]}
        self.inventory: AcceptanceInventory = {'integration_tasks': [{'id': 'INT-TOOLS-01', 'architecture': 'owner',
                                               'requirements': ['REQ-COM-TRACE-02']}],
            'implementation_acceptance': {'completion_authority': 'docs/development/checklist.md',
                                         'historical_tasks': [], 'evidence_files': ['evidence.json'],
                                         'execution_files': ['run.json'], 'operation_matrix': 'matrix.json'}}
        self.write_json('matrix.json', {'type_exports': {}})
        self.save()

    def git(self, *arguments: str) -> str:
        """Use Git only in this disposable fixture, never the user's checkout."""
        return subprocess.run(['git', '-C', str(self.root), '-c', 'user.name=Fixture',
            '-c', 'user.email=fixture@example.invalid', '-c', 'commit.gpgsign=false',
            '-c', f'core.hooksPath={self.root / "no-hooks"}', *arguments],
            check=True, capture_output=True, text=True).stdout

    def write(self, name: str, body: str) -> None:
        """Write one independently authored fixture file."""
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body)

    def write_json(self, name: str, data: object) -> None:
        """Persist one synthetic contract without sharing production generators."""
        self.write(name, json.dumps(data))

    def save(self) -> None:
        """Persist the current evidence and execution inputs for this fixture."""
        self.write_json('evidence.json', self.evidence)
        self.write_json('run.json', self.run_receipt)

    def test_compiled_unit_owner_resolves_path_and_inline_modules(self) -> None:
        """Require the actual Rust module chain for a compiled unit test."""
        (self.root / "main.rs").write_text('mod nested;', encoding="utf-8")
        (self.root / "nested.rs").write_text('#[path = "other.rs"]\nmod checks;', encoding="utf-8")
        (self.root / "other.rs").write_text("mod inner { #[test] fn real() {} }", encoding="utf-8")
        self.assertEqual(rust_case_source(self.root, "main.rs", "nested::checks::inner::real"), "other.rs")
        self.assertIsNone(rust_case_source(self.root, "main.rs", "nested::checks::wrong::real"))

    def test_complete_working_candidate_and_exact_case(self) -> None:
        """Accept a fully linked, internally consistent synthetic contract."""
        self.assertEqual(audit(self.root, self.inventory), [])

    def test_every_field_is_required_and_unknown_owners_fail(self) -> None:
        """Nonempty records still require exact identities, owners and source symbols."""
        for field in FIELDS:
            data = deepcopy(self.evidence)
            del data['records'][0][field]
            self.write_json('evidence.json', data)
            self.assertTrue(audit(self.root, self.inventory), field)
        invalid_limitations: tuple[object, ...] = (False, 0, [], '   ')
        for value in invalid_limitations:
            data = deepcopy(self.evidence)
            data['records'][0]['limitations'] = value
            self.write_json('evidence.json', data)
            self.assertTrue(audit(self.root, self.inventory), repr(value))
        for field, value in [('symbol', 'actual_more'), ('implementing_crate', 'invented'),
                             ('architecture_owner', 'docs/architecture.md#missing'),
                             ('qualified_test_case', 'WrongClass.test_actual'),
                             ('requirement_id', 'REQ-COM-TRACE-99')]:
            data = deepcopy(self.evidence)
            data['records'][0][field] = value
            self.write_json('evidence.json', data)
            self.assertTrue(audit(self.root, self.inventory), field)

    def test_failed_unexecuted_and_candidate_mismatched_runs_fail(self) -> None:
        """A test declaration or successful unrelated run cannot establish acceptance."""
        for field, value in [('exit_code', 1), ('passed', 2), ('command', ''),
                             ('candidate_sha256', '0' * 64)]:
            run = deepcopy(self.run_receipt)
            run[field] = value
            self.write_json('run.json', run)
            self.assertTrue(audit(self.root, self.inventory), field)
        run = deepcopy(self.run_receipt)
        run.update(passed=0, cases=[])
        self.write_json('run.json', run)
        self.assertTrue(any('no successful execution' in error for error in audit(self.root, self.inventory)))

    def test_tampered_candidates_and_duplicate_chains_fail(self) -> None:
        """Do not cache mutable acceptance or accept duplicated identity rows."""
        self.assertEqual(audit(self.root, self.inventory), [])
        altered = deepcopy(self.candidate)
        altered['files'][0]['sha256'] = '0' * 64
        self.write_json('candidate.json', altered)
        self.assertTrue(audit(self.root, self.inventory))
        self.write_json('candidate.json', self.candidate)
        self.evidence['records'].append(deepcopy(self.record))
        self.save()
        self.assertTrue(any('duplicate implementation' in error for error in audit(self.root, self.inventory)))

    def test_accepted_task_cannot_drop_its_requirement_chain(self) -> None:
        """Check the official state, independently of a nonempty supporting catalog."""
        self.evidence['records'] = []
        self.save()
        self.assertTrue(any('accepted task lacks' in error for error in audit(self.root, self.inventory)))

    def test_historical_candidate_survives_later_source_changes(self) -> None:
        """Verify actual committed bytes; later edits do not invalidate valid history."""
        self.git('add', '.')
        self.git('commit', '-qm', 'Fixture accepted candidate')
        accepted = self.git('rev-parse', 'HEAD').strip()
        self.write('tools/engine.py', 'def actual():\n    return 2\n')
        self.assertEqual(candidate_revision(str(self.root), 'candidate.json',
                                           self.candidate['sha256'], accepted), accepted)
        self.assertEqual(audit(self.root, self.inventory), [])

    @patch('implementation_evidence.MAX_CANDIDATE_DESCENDANTS', 1)
    def test_old_candidate_remains_verifiable_within_the_search_budget(self) -> None:
        """Later unrelated commits must not hide an exact match or extend the search."""
        self.git('add', '.')
        self.git('commit', '-qm', 'Fixture accepted candidate')
        accepted = self.git('rev-parse', 'HEAD').strip()
        self.write('tools/engine.py', 'def actual():\n    return 2\n')
        self.git('add', 'tools/engine.py')
        self.git('commit', '-qm', 'Later implementation')
        head = self.git('rev-parse', 'HEAD').strip()
        self.assertEqual(candidate_revision(str(self.root), 'candidate.json',
                                            self.candidate['sha256'], head), accepted)
        later = deepcopy(self.candidate)
        later['files'][0]['sha256'] = hashlib.sha256((self.root / 'tools/engine.py').read_bytes()).hexdigest()
        later['sha256'] = fingerprint(later['files'])
        self.write_json('later.json', later)
        self.write('tools/engine.py', 'def actual():\n    return 3\n')
        with self.assertRaisesRegex(ValueError, 'no match within 1 descendant'):
            candidate_revision(str(self.root), 'later.json', later['sha256'], head)

    def test_historical_exceptions_require_prior_accepted_state(self) -> None:
        """Retain valid old formats while rejecting a new task disguised as history."""
        self.git('add', '.')
        self.git('commit', '-qm', 'Fixture old acceptance')
        revision = self.git('rev-parse', 'HEAD').strip()
        entry: HistoricalAcceptance = {'task': 'INT-TOOLS-01', 'revision': revision, 'evidence': 'docs/design.md',
                 'reason': 'Previously accepted fixture format.'}
        self.inventory['implementation_acceptance']['historical_tasks'] = [entry]
        self.evidence['records'] = []
        self.save()
        self.assertEqual(audit(self.root, self.inventory), [])
        entry['revision'] = self.candidate['base_revision']
        self.assertTrue(any('historical exception' in error.lower() for error in audit(self.root, self.inventory)))

    def test_qualified_rust_discovery_rejects_wrong_modules_and_comment_functions(self) -> None:
        """Root targets resolve exact inline/external module paths, never suffixes."""
        self.write('src/lib.rs', 'mod science;\n')
        self.write('src/science.rs', 'mod tests { #[test] fn actual() {} }\n// fn fake() {}\n')
        self.assertTrue(rust_case(self.root, 'src/lib.rs', 'science::tests::actual'))
        self.assertFalse(rust_case(self.root, 'src/lib.rs', 'wrong::tests::actual'))
        self.assertFalse(rust_case(self.root, 'src/lib.rs', 'science::fake'))
        self.assertFalse(rust_case(self.root, 'src/lib.rs', 'science::tests::actual_more'))

    def test_compiled_discovery_requires_the_exact_cargo_target_and_active_case(self) -> None:
        """Reject renamed binaries and ignore unexecuted disabled tests."""
        metadata: BuildMetadata = {'workspace_root': str(self.root), 'packages': [{'id': 'id', 'name': 'crate',
            'targets': [{'name': 'acceptance', 'kind': ['test'], 'src_path': str(self.root / 'tests/a.rs')}]}]}
        suite: NextestSuite = {'package-id': 'id', 'package-name': 'crate', 'binary-name': 'acceptance', 'kind': 'test',
                 'testcases': {'actual': {'ignored': False, 'filter-match': {'status': 'matches'}},
                               'ignored': {'ignored': True, 'filter-match': {'status': 'matches'}}}}
        self.assertEqual(compiled_cases(self.root, metadata, {'rust-suites': {'id': suite}}),
                         {('tests/a.rs', 'actual')})
        suite['binary-name'] = 'wrong'
        with self.assertRaises(ValueError):
            compiled_cases(self.root, metadata, {'rust-suites': {'id': suite}})


if __name__ == '__main__':
    unittest.main()
