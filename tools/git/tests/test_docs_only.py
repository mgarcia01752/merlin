#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Verify docs-only policy against real, isolated Git histories."""
from __future__ import annotations
import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location(
    'docs_only', Path(__file__).resolve().parents[1] / 'docs_only.py')
POLICY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(POLICY)


class DocsOnlyTests(unittest.TestCase):
    """Classify outgoing commits using isolated Git repositories."""
    def setUp(self) -> None:
        """Create a temporary Git history for classifying outgoing changes."""
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.git('init', '-b', 'master')
        self.git('config', 'user.name', 'Test')
        self.git('config', 'user.email', 'test@example.invalid')
        self.commit('source.rs', 'initial')
        self.base = self.git('rev-parse', 'HEAD').strip()

    def git(self, *arguments: str) -> str:
        """Run Git in the disposable classification repository."""
        return subprocess.run(['git', '-C', str(self.root), *arguments], check=True,
                              capture_output=True, text=True).stdout

    def commit(self, name: str, content: str) -> None:
        """Commit the supplied file content to the test history."""
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content)
        self.git('add', '--all')
        self.git('commit', '-m', 'test')

    def classify(self) -> bool:
        """Classify the outgoing range using the production documentation rules."""
        return POLICY.docs_only(self.root, self.base, 'HEAD')

    def test_docs_and_images_skip(self) -> None:
        """Permit the documentation-only path for prose and supported image changes."""
        self.commit('README.md', 'readme')
        self.commit('docs/user/guide.md', 'guide')
        self.commit('docs/images/workspace.png', 'image')
        self.assertTrue(self.classify())

    def test_mixed_range_requires_gate(self) -> None:
        """Require validation for a range containing both code and documentation."""
        self.commit('source.rs', 'changed')
        self.commit('README.md', 'readme')
        self.assertFalse(self.classify())

    def test_reverted_code_still_requires_gate(self) -> None:
        """Validate a code change even if a later commit reverted it."""
        self.commit('source.rs', 'changed')
        self.commit('source.rs', 'initial')
        self.commit('README.md', 'readme')
        self.assertFalse(self.classify())

    def test_code_renamed_to_markdown_requires_gate(self) -> None:
        """Treat a code-to-Markdown rename as a code change for validation."""
        self.git('mv', 'source.rs', 'README.md')
        self.git('commit', '-m', 'rename')
        self.assertFalse(self.classify())

    def test_empty_range_requires_gate(self) -> None:
        """Require ordinary validation for an empty outgoing range."""
        self.assertFalse(self.classify())

    def test_missing_object_fails(self) -> None:
        """Fail closed when a required Git object cannot be inspected."""
        with self.assertRaises(subprocess.CalledProcessError):
            POLICY.docs_only(self.root, 'missing-ref', 'HEAD')

    def test_merged_code_requires_gate(self) -> None:
        """Inspect merged code changes when deciding the outgoing validation scope."""
        self.git('checkout', '-b', 'topic')
        self.commit('source.rs', 'topic')
        self.git('checkout', 'master')
        self.commit('README.md', 'readme')
        self.git('merge', '--no-ff', 'topic', '-m', 'merge')
        self.assertFalse(self.classify())

    def test_non_documentation_paths_require_gate(self) -> None:
        """Keep executable inputs out of the documentation-only classification."""
        for name in ['AGENTS.md', 'skills/example/SKILL.md', 'Cargo.toml',
                     '.github/workflows/ci.yml', 'docs/input.json', 'docs/run.sh',
                     'tests/fixture.md', 'docs/images/source.rs']:
            self.assertFalse(POLICY.documentation_path(name), name)
