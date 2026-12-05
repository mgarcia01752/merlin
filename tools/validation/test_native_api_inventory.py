#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Protect legacy native metadata against permissive namespace acceptance."""
from __future__ import annotations
from typing import TYPE_CHECKING
from copy import deepcopy
from pathlib import Path
from types import SimpleNamespace
import sys
import tempfile
import unittest
from unittest.mock import patch

from native_api_inventory import LegacyClass, main, verify_legacy

if TYPE_CHECKING:
    from api_reference_support import NativeClass, NativeInventory


class LegacyNativeInventoryTests(unittest.TestCase):
    """Compare installed exports with the preserved legacy inventory."""
    def test_native_inventory_rejects_python_stubs_before_writing_evidence(self) -> None:
        """A .so-looking path cannot replace a real extension import loader."""
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory) / 'inventory.json'
            fake = SimpleNamespace(_native=SimpleNamespace(
                __file__='pretend.so', __spec__=SimpleNamespace(loader=object())))
            with patch.dict(sys.modules, {'merlin': fake}), patch.object(sys, 'argv',
                    ['native_api_inventory.py', '--output', str(output)]):
                with self.assertRaisesRegex(ValueError, 'real extension loader'):
                    main()
            self.assertFalse(output.exists())

    def test_all_old_defaults_aliases_and_descriptors_survive_additive_changes(self) -> None:
        """Extra members are valid; changed signatures and property kinds are not."""
        old: LegacyClass = {'name': 'Alias', 'canonical_name': 'Value', 'signature': '(count=7)',
               'constructible': True, 'members': ['read'],
               'details': {'read': {'signature': '(self, /)', 'property': False}}}
        current: NativeClass = {
            'name': old['name'], 'canonical_name': old['canonical_name'], 'signature': old['signature'],
            'constructible': True, 'module': 'merlin', 'members': ['read', 'added'],
            'operations': [{'name': 'read', 'signature': '(self, /)', 'kind': 'method'},
                           {'name': 'added', 'signature': None, 'kind': 'property'}],
        }
        installed: NativeInventory = {
            'version': 'fixture', 'native_artifact': 'fixture', 'root_class_names': ['Alias'],
            'classes': [current], 'namespaces': {}, 'functions': [],
        }
        self.assertEqual(verify_legacy(installed, {'classes': [old]}), 1)
        with self.assertRaisesRegex(ValueError, 'root import disappeared'):
            verify_legacy({**installed, 'root_class_names': []}, {'classes': [old]})
        for field in ('signature', 'canonical_name', 'member signature', 'member kind'):
            changed = deepcopy(installed)
            cls = changed['classes'][0]
            if field == 'signature':
                cls['signature'] = '(count=8)'
            elif field == 'canonical_name':
                cls['canonical_name'] = 'Other'
            elif field == 'member signature':
                cls['operations'][0]['signature'] = '(self, /, input)'
            else:
                cls['operations'][0]['kind'] = 'property'
            with self.subTest(field=field), self.assertRaises(ValueError):
                verify_legacy(changed, {'classes': [old]})
        with self.assertRaises(ValueError):
            verify_legacy({**installed, 'classes': []}, {'classes': [old]})


if __name__ == '__main__':
    unittest.main()
