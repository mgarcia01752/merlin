#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Protect installed native acceptance identity and retained command failures."""
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from native_api import DOWNSTREAM_REFERENCES, passed_cases, run


class NativeApiRunnerTests(unittest.TestCase):
    """Check the inventory of tests accepted by the native wheel runner."""
    def test_complete_runner_supplies_every_optional_and_required_reference(self) -> None:
        """New scientific parity cases must have real Rust sources wired into the full gate."""
        root = Path(__file__).resolve().parents[2]
        required = set()
        for path in (root / 'bindings/python/tests').glob('test_*.py'):
            required.update(re.findall(
                r"os\.environ(?:\.get\(|\[)['\"](MERLIN_\w+_REFERENCE)['\"]",
                path.read_text()))
        self.assertEqual(required, {row[0] for row in DOWNSTREAM_REFERENCES})
        for _, package, example in DOWNSTREAM_REFERENCES:
            crate = {'docsis-ofdm-fec': 'ofdm', 'docsis-ofdma': 'ofdma',
                     'ofdm-fec-cli': 'cli'}.get(package, package)
            self.assertTrue((root / 'crates' / crate / 'examples' / (example + '.rs')).is_file())

    def test_complete_named_passes_exclude_failed_skipped_and_duplicate_runs(self) -> None:
        """No count-only, skipped or partial run becomes native acceptance."""
        body = ('test_actual (test_api.NativeTests)\nActual work. ... ok\n\n'
                '----------------------------------------------------------------------\nRan 1 tests in 0.01s\n\nOK\n')
        self.assertEqual(passed_cases(body), [{'test_file': 'bindings/python/tests/test_api.py',
                                             'qualified_test_case': 'NativeTests.test_actual'}])
        qualified = body.replace('test_api.NativeTests)', 'test_api.NativeTests.test_actual)')
        self.assertEqual(passed_cases(qualified), passed_cases(body))
        for changed in (qualified.replace('.test_actual)', '.test_other)'), body.replace('Ran 1', 'Ran 2'), body.replace('OK\n', 'FAILED\n'),
                        body.replace('OK\n', 'OK (skipped=1)\n'), body.replace('test_actual (test_api.NativeTests)', 'unknown'),
                        body.replace('Ran 1', 'Ran 2').replace('----------------------------------------------------------------------',
                            'test_actual (test_api.NativeTests)\nDuplicate. ... ok\n----------------------------------------------------------------------')):
            with self.assertRaises(ValueError):
                passed_cases(changed)

    def test_actual_child_failure_keeps_both_streams_and_exit_identity(self) -> None:
        """Run an independent tiny process; never mock a native/scientific pass."""
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            report = []
            command = [sys.executable, '-c', 'import sys; print("out"); print("err", file=sys.stderr); sys.exit(7)']
            with self.assertRaises(subprocess.CalledProcessError):
                run(command, directory, os.environ.copy(), 'failure', report, cwd=directory)
            self.assertEqual(report[0]['exit_code'], 7)
            self.assertGreaterEqual(report[0]['elapsed_seconds'], 0)
            self.assertEqual((directory / 'failure.stdout').read_text().strip(), 'out')
            self.assertEqual((directory / 'failure.stderr').read_text().strip(), 'err')
