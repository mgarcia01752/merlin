#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Reject incomplete API contracts using independent source/export/run fixtures."""
from __future__ import annotations
from audit_types import NativeContract, OperationMatrix, RustContract, RustInventory, RustMethod
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from api_reference_support import NativeInventory, NativeFunction
from copy import deepcopy
import json
from pathlib import Path
import tempfile
import unittest

from api_operation_matrix import COLUMNS, executed_cases, validate, validate_native
from rust_api_inventory import source_owner


class OperationMatrixTests(unittest.TestCase):
    """Verify exact signatures, test names and successful execution boundaries."""

    def test_shared_dsp_source_owner(self) -> None:
        """Map the compiler link on a re-export without accepting unrelated crates."""
        page = Path("doc/docsis_ofdm_fec/api/struct.DecisionBoundary.html")
        self.assertEqual(source_owner(page, "../../src/merlin_dsp/qam.rs.html#27"),
                         "crates/dsp/src/qam.rs")
        self.assertIsNone(source_owner(page, "../../src/foreign/qam.rs.html#27"))

    def setUp(self) -> None:
        """Create one complete contract independent of project matrix generation."""
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        for name, body in {
            'docs/requirements.md': '#### REQ-US-API-01\nSupported operation.\n',
            'docs/development/checklist.md': '- [ ] **INT-RUST-01** Deliver API.\n',
            'src/api.rs': 'pub fn new() -> Value { Value }',
            'tests/api.rs': '#[test]\nfn exact_case() {}\nfn exact_case_more() {}',
            'tests/native.py': 'class NativeTests:\n    def test_real(self): pass\n',
        }.items():
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(body)
        self.method: RustMethod = {'operation': 'merlin::upstream::Value::new',
                      'signature': 'pub fn new() -> Value', 'source_file': 'src/api.rs'}
        row: RustContract = {
            'operation': self.method['operation'], 'direction': 'upstream',
            'rust_namespace': 'merlin::upstream', 'python_namespace': 'merlin.upstream',
            'rust_type_method': {'source_file': 'src/api.rs', 'signature': self.method['signature']},
            'python_type_method': {'declaration': 'Value()'}, 'report_contract': {'return': 'Value'},
            'requirement': ['REQ-US-API-01'], 'checklist': ['INT-RUST-01'],
            'tests': {'rust': ['tests/api.rs::exact_case'], 'python': {
                'status': 'existing root case', 'cases': ['tests/native.py::NativeTests.test_real']}},
            'input_ownership': 'contract', 'units': 'contract', 'error_behavior': 'contract',
            'lifecycle_behavior': 'contract', 'compatibility': 'contract', 'evidence': 'contract',
            'status': 'contract',
        }
        self.data: OperationMatrix = {'contracts': {'contract': 'An explicit contract.'}, 'operations': [row]}
        self.exports: RustInventory = {'upstream': [{'export': 'merlin::upstream::Value', 'kind': 'struct',
                                                     'methods': [self.method]}]}
        self.executions = {'tests/api.rs::exact_case'}

    def test_complete_contract_and_exact_export_execution(self) -> None:
        """Accept complete explicit cells against a real named source/pass tuple."""
        self.assertEqual(validate(self.root, self.data, self.exports, self.executions), [])

    def test_missing_empty_duplicate_and_unknown_references(self) -> None:
        """Reject structural gaps before an accepted task can conceal them."""
        for field in COLUMNS:
            data = deepcopy(self.data)
            del data['operations'][0][field]  # type: ignore[misc]  # Exercise every missing required column.
            self.assertTrue(validate(self.root, data))
        data = deepcopy(self.data)
        data['operations'][0]['units'] = ''
        self.assertTrue(validate(self.root, data))
        data = deepcopy(self.data)
        data['operations'].append(deepcopy(data['operations'][0]))
        self.assertTrue(any('duplicate' in error for error in validate(self.root, data)))
        for column in ('units', 'requirement', 'checklist'):
            data = deepcopy(self.data)
            row = data['operations'][0]
            if column == 'units':
                row['units'] = 'unknown'
            elif column == 'requirement':
                row['requirement'] = ['REQ-US-API-99']
            else:
                row['checklist'] = ['INT-UNKNOWN-01']
            self.assertTrue(validate(self.root, data))

    def test_stale_signature_missing_export_and_unexecuted_case(self) -> None:
        """Compilation/source existence cannot substitute for the exact contract."""
        data = deepcopy(self.data)
        data['operations'][0]['rust_type_method']['signature'] = 'pub fn new() -> Other'
        self.assertTrue(any('stale' in error for error in validate(self.root, data, self.exports)))
        self.assertTrue(any('no matching' in error for error in validate(self.root, self.data, {})))
        data = deepcopy(self.data)
        data['operations'] = []
        self.assertTrue(any('lacks a matrix row' in error for error in validate(self.root, data, self.exports)))
        self.assertTrue(any('no successful execution' in error
                            for error in validate(self.root, self.data, self.exports, set())))
        data = deepcopy(self.data)
        data['operations'][0]['tests']['rust'] = ['tests/api.rs::exact_case_mor']
        self.assertTrue(any('missing exact Rust' in error for error in validate(self.root, data)))
        data = deepcopy(self.data)
        data['operations'][0]['tests']['python']['cases'] = ['tests/native.py::Other.test_real']
        self.assertTrue(any('missing exact Python' in error for error in validate(self.root, data)))

    def test_wrong_namespace_direction_and_duplicate_execution_are_rejected(self) -> None:
        """Nonempty cells still need exact export scope and unique named passes."""
        data = deepcopy(self.data)
        data['operations'][0]['direction'] = 'both'
        self.assertTrue(validate(self.root, data, self.exports))
        data = deepcopy(self.data)
        data['operations'][0]['rust_namespace'] = 'other'
        self.assertTrue(validate(self.root, data, self.exports))
        row = {'test_file': 'tests/api.rs', 'qualified_test_case': 'exact_case'}
        (self.root / 'run.json').write_text(json.dumps({'exit_code': 0, 'passed': 2, 'cases': [row, row]}))
        with self.assertRaises(ValueError):
            executed_cases(self.root, ['run.json'])

    def test_failed_or_mismatched_run_records_do_not_become_evidence(self) -> None:
        """Only exit-zero runs with complete named-case counts are admitted."""
        record = {'exit_code': 0, 'passed': 1, 'cases': [
            {'test_file': 'tests/api.rs', 'qualified_test_case': 'exact_case'}]}
        path = self.root / 'run.json'
        path.write_text(json.dumps(record))
        self.assertEqual(executed_cases(self.root, ['run.json']), self.executions)
        for field, value in [('exit_code', 1), ('passed', 2)]:
            changed = deepcopy(record)
            changed[field] = value
            path.write_text(json.dumps(changed))
            with self.assertRaises(ValueError):
                executed_cases(self.root, ['run.json'])

    def native_fixture(self) -> tuple[OperationMatrix, NativeInventory, set[str]]:
        """Define a distinct native constructor and its real core conversion owner."""
        native: NativeInventory = {
            'version': 'fixture', 'native_artifact': 'fixture', 'classes': [], 'root_class_names': [], 'functions': [],
            'namespaces': {'upstream': [{
                'name': 'Value', 'canonical_name': 'Value', 'module': 'merlin.upstream',
                'signature': '()', 'constructible': True, 'members': ['__init__'],
                'operations': [{'name': '__init__', 'kind': 'constructor', 'signature': '()'}],
            }]},
        }
        data = deepcopy(self.data)
        data['type_exports'] = {'upstream': [{'export': 'merlin::upstream::Value'}]}
        data['native_type_exports'] = {'upstream': [{'name': 'Value', 'canonical_name': 'Value',
            'module': 'merlin.upstream', 'signature': '()', 'constructible': True}]}
        row: NativeContract = {
            **data['operations'][0], 'operation': 'merlin.upstream.Value.__init__',
            'rust_type_method': {'export': 'merlin::upstream::Value', 'source_file': 'src/api.rs',
                                'symbol': 'Value', 'signature': self.method['signature'],
                                'delegated_operation': self.method['operation']},
            'python_type_method': {'name': '__init__', 'kind': 'constructor', 'signature': '()'},
        }
        data['python_operations'] = [row]
        executions = self.executions | {'tests/native.py::NativeTests.test_real'}
        return data, native, executions

    def test_native_complete_alias_signature_and_executed_owner_contract(self) -> None:
        """Require actual native rows and preserve deliberate typed projections."""
        data, native, executions = self.native_fixture()
        self.assertEqual(validate_native(self.root, data, native, executions), [])
        data['python_operations'][0]['rust_type_method']['delegated_operation'] = None
        self.assertEqual(validate_native(self.root, data, native, executions), [])

    def test_native_module_function_requires_its_own_row_and_exact_signature(self) -> None:
        """Free functions have no artificial class or constructor in their import path."""
        data, native, executions = self.native_fixture()
        function: NativeFunction = {'namespace': 'merlin.upstream', 'kind': 'function',
                    'module': 'merlin.upstream', 'canonical_name': 'inspect_value',
                    'name': 'inspect_value', 'signature': '(value, /)'}
        native['functions'] = [function]
        path = 'merlin.upstream.inspect_value'
        self.assertIn(f'{path}: native export lacks a matrix row',
                      validate_native(self.root, data, native, executions))
        row = deepcopy(data['python_operations'][0])
        row['operation'] = path
        row['python_type_method'] = {'kind': function['kind'], 'name': function['name'],
                                     'signature': function['signature']}
        data['python_operations'].append(row)
        self.assertEqual(validate_native(self.root, data, native, executions), [])
        row['python_type_method']['signature'] = '(value=1)'
        self.assertIn(f'{path}: stale native signature/descriptor',
                      validate_native(self.root, data, native, executions))

    def test_native_omission_drift_and_unexecuted_evidence_are_rejected(self) -> None:
        """New exports, stale defaults, wrong owners and declared-only tests fail."""
        for mutation in ('omitted', 'signature', 'alias', 'owner', 'core', 'composed', 'duplicate'):
            data, native, executions = self.native_fixture()
            row = data['python_operations'][0]
            if mutation == 'omitted':
                data['python_operations'] = []
            elif mutation == 'signature':
                row['python_type_method']['signature'] = '(count=1)'
            elif mutation == 'alias':
                data['native_type_exports']['upstream'][0]['canonical_name'] = 'Other'
            elif mutation == 'owner':
                row['rust_type_method']['symbol'] = 'Missing'
            elif mutation == 'core':
                row['rust_type_method']['signature'] = 'pub fn new() -> Other'
            elif mutation == 'composed':
                row['rust_type_method']['delegated_operations'] = [
                    {'operation': self.method['operation'], 'signature': 'pub fn new() -> Other',
                     'source_file': 'src/api.rs'}]
            else:
                data['python_operations'].append(deepcopy(row))
            self.assertTrue(validate_native(self.root, data, native, executions), mutation)
        data, native, executions = self.native_fixture()
        self.assertTrue(any('no successful execution' in error for error in
                            validate_native(self.root, data, native, self.executions)))


if __name__ == '__main__':
    unittest.main()
