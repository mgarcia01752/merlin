# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Regression tests for mandatory tools, scope selection and diagnostic debt."""
from collections import Counter
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

from pylint_gate import Diagnostic, check_directory, identity
from python_style import ROOT, inspect_source
from sw_qa import COVERAGE_POLICY, RUFF_POLICY, CheckScope, changed_paths, checks, execute, scientific_checks


class QaGateTests(unittest.TestCase):
    """Exercise the same check planner and execution path used by CI and git-save."""

    def test_scientific_modes_use_the_installed_wheel_without_extended_sweeps(self) -> None:
        """Protect both flat and shaped acceptance while keeping characterization explicit."""
        for fast in (False, True):
            commands = list(scientific_checks("installed-python", fast))
            self.assertTrue(all(command[:2] == ["installed-python", "-B"] for command in commands))
            expected = ["controls", "replay", "sensitivity"] + (["shaped_replay"] if fast else [])
            self.assertEqual([Path(command[-1]).stem for command in commands], expected)

    def test_python_tools_are_required_in_both_modes(self) -> None:
        """Changing Python and running comprehensive preflight select every static tool."""
        for comprehensive in (False, True):
            commands = list(checks({Path("tools/validation/python_style.py")}, comprehensive))
            for mandatory in ("verify", "compile", "tools/validation/python_style.py",
                              "tools/validation/pylint_gate.py", "tools/python/mypy-public.ini",
                              "--strict", "unittest", "ruff"):
                self.assertTrue(any(mandatory in command for command in commands), mandatory)

    def test_vendored_content_selects_source_verification(self) -> None:
        """A vendored resource change selects the integrity gate even without Rust or Python edits."""
        command = [sys.executable, "tools/development/check_sources.py"]
        self.assertIn(command, list(checks({Path("third-party/example/parser/LICENSE")}, False)))
        self.assertIn(command, list(checks(set(), True)))
        other = list(checks({Path("third-party/another/project/lib.rs")}, False))
        self.assertIn(command, other)
        self.assertFalse(any("clippy" in check or "fmt" in check for check in other))

    def test_scope_changes_select_full_lint_and_docs_avoid_compilation(self) -> None:
        """Policy changes include every import group, while prose runs the two ARC checks."""
        policy = list(checks({Path("tools/python/pylintrc")}, False))
        self.assertIn([sys.executable, "tools/validation/pylint_gate.py"], policy)
        docs = list(checks({Path("docs/architecture.md")}, False))
        self.assertEqual([command[1] for command in docs], [
            "tools/validation/integration_traceability.py", "tools/validation/feature_documentation.py"])

    def test_changed_files_and_policy_select_ruff_inputs(self) -> None:
        """Focused lint ignores a deletion and a vendored file, while either policy selects all."""
        source = Path("tools/validation/python_style.py")
        changed = {source, Path("removed.py"), Path("third-party/example.py")}
        selected = next(command for command in checks(changed, False) if "ruff" in command)
        self.assertEqual(selected[selected.index(RUFF_POLICY) + 1:], [str(source)])
        for policy in (RUFF_POLICY, COVERAGE_POLICY):
            commands = list(checks({Path(policy)}, False))
            full = next(command for command in commands if "ruff" in command)
            self.assertIn("bindings/python/python/merlin/upstream.pyi", full)
            self.assertTrue(any("coverage" in command and "json" in command for command in commands))

    def test_local_filters_separate_rust_qt_and_python_checks(self) -> None:
        """A single opt-in selects only its family, including the Qt entry point."""
        changes = {Path("crates/ofdm/src/lib.rs"), Path("apps/qt/view.qml"),
                   Path("tools/validation/sw_qa.py")}
        test = list(checks(changes, False, scope=CheckScope.TEST))
        lint = list(checks(changes, False, scope=CheckScope.LINT))
        self.assertIn(["scripts/qt-desktop.sh", "test"], test)
        self.assertIn(["scripts/qt-desktop.sh", "lint"], lint)
        self.assertIn(["scripts/test-local.sh", "all"], test)
        self.assertNotIn(["scripts/test-local.sh", "all"], lint)
        self.assertTrue(any("coverage" in command for command in test))
        self.assertFalse(any("coverage" in command for command in lint))
        shell_edits = {Path("tools/git/git-push.sh")}
        self.assertTrue(any("unittest" in cmd for cmd in checks(shell_edits, False, scope=CheckScope.TEST)))
        self.assertFalse(any("unittest" in cmd for cmd in checks(shell_edits, False, scope=CheckScope.LINT)))
        for tool in ("clippy", "ruff", "mypy"):
            self.assertTrue(any(tool in command for command in lint))
            self.assertFalse(any(tool in command for command in test))

    def test_ci_and_save_share_policy(self) -> None:
        """CI and the guarded local save must keep invoking the same checked-in driver."""
        workflow = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        self.assertIn("local/qa/bin/python tools/validation/sw_qa.py ci", workflow)
        self.assertIn("local/qa-coverage/ci-*/coverage.json", workflow)
        helper = (ROOT / "tools/git/git-save.sh").read_text(encoding="utf-8")
        self.assertLess(helper.index('sw_qa.py" focused'), helper.index("add --all"))

    def test_missing_and_failed_checks_do_not_short_circuit(self) -> None:
        """Both missing tools and tool findings fail the aggregate while later checks still execute."""
        commands = [["tool-one"], ["tool-two"]]
        failures: list[OSError | subprocess.CompletedProcess[str]] = [
            FileNotFoundError("missing"), subprocess.CompletedProcess([], 2)]
        for failure in failures:
            with patch("sw_qa.subprocess.run", side_effect=[failure, subprocess.CompletedProcess([], 0)]) as run:
                self.assertNotEqual(execute(commands), 0)
                self.assertEqual(run.call_count, len(commands))

    def test_pylint_findings_have_exact_owner_and_multiplicity(self) -> None:
        """A new or repeated diagnostic cannot consume another owner's historical allowance."""
        finding: Diagnostic = {"path": "test.py", "symbol": "unused-variable", "line": 2,
                               "obj": "process", "message": "Unused variable 'length'"}
        diagnostics = subprocess.CompletedProcess([], 4, json.dumps([finding, finding]), "")
        with patch("pylint_gate.subprocess.run", return_value=diagnostics) as run:
            self.assertFalse(check_directory([Path("test.py")], Counter({identity(finding): 1})))
            self.assertIn("--rcfile=tools/python/pylintrc", run.call_args.args[0])
            self.assertNotIn("--disable=all", run.call_args.args[0])
            self.assertTrue(check_directory([Path("test.py")], Counter({identity(finding): 2})))

    def test_native_edits_schedule_installed_compatibility(self) -> None:
        """Rust binding edits alone select a current wheel and the Python contracts."""
        selected = list(checks({Path("bindings/python/src/lib.rs")}, False))
        self.assertIn([sys.executable, "tools/python/check_binding.py"], selected)
        self.assertTrue(any("tools/python/mypy-public.ini" in command for command in selected))

    def test_working_tree_scope_includes_untracked_files_and_deletions(self) -> None:
        """Track the same candidate that git-save will stage, even after an indexed rename."""
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / "old.py").write_text("", encoding="utf-8")
            subprocess.run(["git", "add", "old.py"], cwd=root, check=True)
            subprocess.run(["git", "-c", "user.name=QA", "-c", "user.email=qa@example.invalid",
                            "commit", "-qm", "fixture"], cwd=root, check=True)
            subprocess.run(["git", "mv", "old.py", "moved.py"], cwd=root, check=True)
            (root / "new file.py").write_text("", encoding="utf-8")
            with patch("sw_qa.ROOT", root):
                self.assertEqual(changed_paths(), {Path("new file.py"), Path("old.py"), Path("moved.py")})

    def test_export_layout(self) -> None:
        """Reject a crowded export list and admit the same ordered names on two lines."""
        crowded = '__all__ = ["one", "two", "three"]'
        self.assertEqual([entry.kind for entry in inspect_source(crowded, stub=True)], ["export layout"])
        self.assertFalse(list(inspect_source(crowded.replace('"three"', '\n"three"'), stub=True)))
