# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise the installed QA binaries with independent positive and negative inputs."""
from configparser import ConfigParser
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from python_style import ROOT
from sw_qa import COVERAGE_POLICY, RUFF_POLICY, checks, execute


class InstalledToolContracts(unittest.TestCase):
    """Verify real tool behavior in the same interpreter and policies as SW-QA."""

    def test_ruff_rejects_new_or_uncheckable_source(self) -> None:
        """Require a real lint failure and a missing-module failure to reach the gate."""
        source = Path("tools/validation/python_style.py")
        selected = next(command for command in checks({source}, False) if "ruff" in command)
        with tempfile.TemporaryDirectory() as directory:
            fixture = Path(directory) / "defaults.py"
            fixture.write_text("def append(value=[]):\n    return value\n", encoding="utf-8")
            command = [*selected[:selected.index(RUFF_POLICY) + 1], str(fixture)]
            result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
            self.assertIn("B006", result.stdout)
            self.assertEqual(execute([command]), 1)
            fixture.write_text("def create():\n    return []\n", encoding="utf-8")
            self.assertEqual(execute([command]), 0)
            # Isolated startup without site-packages reproduces an absent installed module.
            self.assertEqual(execute([[command[0], "-S", *command[1:]]]), 1)

    def test_missing_coverage_fails_policy_run(self) -> None:
        """An unavailable reporter must fail a full policy run even without a percentage floor."""
        command = next(command for command in checks({Path(COVERAGE_POLICY)}, False)
                       if "coverage" in command and "report" in command)
        self.assertEqual(execute([[command[0], "-S", *command[1:]]]), 1)

    def test_coverage_counts_unexecuted_lines_and_omits_test_sources(self) -> None:
        """Measure a known branch, an unused tool and a test module using the real scope."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            tools = root / "tools/validation"
            policy_file = ConfigParser()
            policy_file.read(ROOT / COVERAGE_POLICY)
            for source in policy_file["run"]["source_dirs"].split():
                (root / source).mkdir(parents=True)

            entry = tools / "sample.py"
            entry.write_text("if __name__ == '__main__':\n    value = 1\nelse:\n    value = 2\n",
                             encoding="utf-8")
            for name in ("unused.py", "test_example.py", "audit_types.py"):
                (tools / name).write_text("value = 1\n", encoding="utf-8")
            coverage = [sys.executable, "-I", "-m", "coverage"]
            policy = ["--rcfile", str(ROOT / COVERAGE_POLICY)]
            subprocess.run([*coverage, "run", *policy, str(entry)], cwd=root, check=True)
            subprocess.run([*coverage, "json", *policy], cwd=root, check=True)
            files = json.loads((root / "coverage.json").read_text(encoding="utf-8"))["files"]
            self.assertEqual(set(files), {"tools/validation/sample.py", "tools/validation/unused.py"})
            self.assertEqual(files["tools/validation/sample.py"]["missing_lines"], [4])
            self.assertEqual(files["tools/validation/unused.py"]["executed_lines"], [])
