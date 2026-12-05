# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise OFDMA checklist mutations against the actual approved inventory."""
from __future__ import annotations
from pathlib import Path
import tempfile
import unittest

from integration_traceability import ARCHITECTURE, CHECKLIST, REQUIREMENTS, ROOT
from ofcfg_traceability import EVIDENCE, audit


class OfcfgTraceabilityTests(unittest.TestCase):
    """Keep corrupt test records isolated from the canonical documents."""

    def setUp(self) -> None:
        """Create a disposable traceability fixture for the upstream configuration checks."""
        self.area = tempfile.TemporaryDirectory()
        self.addCleanup(self.area.cleanup)
        self.root = Path(self.area.name)
        self.architecture = (ROOT / ARCHITECTURE).read_text()
        self.requirements = (ROOT / REQUIREMENTS).read_text()
        self.checklist = (ROOT / CHECKLIST).read_text()
        self.evidence = self.root / EVIDENCE
        self.evidence.parent.mkdir(parents=True)
        self.evidence.write_bytes((ROOT / EVIDENCE).read_bytes())

    def errors(self) -> list[str]:
        """Run the current fixture through the canonical traceability audit."""
        return audit(self.root, self.architecture, self.requirements, self.checklist)

    def test_reviewed_inventory_passes(self) -> None:
        """Validate every entry in the reviewed upstream configuration inventory."""
        self.assertEqual(self.errors(), [])

    def test_missing_requirement_backlink(self) -> None:
        """Reject a requirement with no backlink to its owning development task."""
        backlink = '[OFCFG-M0](development/checklist.md#task-ofcfg-m0)'
        self.requirements = self.requirements.replace(backlink, '', 1)
        self.assertIn('OFCFG-M0: requirement links are empty or nonreciprocal', self.errors())

    def test_link_label_cannot_name_a_different_milestone(self) -> None:
        """Match each link label with the milestone actually addressed by its anchor."""
        self.requirements = self.requirements.replace(
            '[OFCFG-M0](development/checklist.md#task-ofcfg-m0)',
            '[OFCFG-M0](development/checklist.md#task-ofcfg-m1)', 1)
        self.assertTrue(any('invalid OFCFG link OFCFG-M0' in error for error in self.errors()))

    def test_missing_implementation_owner(self) -> None:
        """Detect a missing implementation owner in the traceability matrix."""
        task = self.checklist.index('<a id="task-ofcfg-m0">')
        self.checklist = self.checklist[:task] + self.checklist[task:].replace('Owners and acceptance:', '', 1)
        self.assertIn('OFCFG-M0: missing implementation owner and acceptance', self.errors())

    def test_planned_evidence_cannot_replace_an_executed_record(self) -> None:
        """Reject a future test plan offered as evidence of a completed run."""
        self.evidence.write_text(self.evidence.read_text().replace('id="executed-ofcfg-m0"', 'id="planned-m0"'))
        self.assertIn('OFCFG-M0: completion requires a linked executed-result record', self.errors())

    def test_empty_executed_outcome_fails(self) -> None:
        """Require a nonempty outcome on every executed validation record."""
        lines = self.evidence.read_text().splitlines()
        for i, line in enumerate(lines):
            if line.startswith('| <a id="executed-ofcfg-m0">'):
                fields = line.split('|')
                fields[2] = ' '
                lines[i] = '|'.join(fields)
        self.evidence.write_text('\n'.join(lines))
        self.assertIn('OFCFG-M0: completion requires a linked executed-result record', self.errors())

    def test_missing_definition_fails(self) -> None:
        """Detect an undocumented Rust declaration in the audit fixture."""
        self.checklist = self.checklist.replace('id="task-ofcfg-m0"', 'id="task-ofcfg-m99"', 1)
        self.assertTrue(any('definition anchor' in error for error in self.errors()))
