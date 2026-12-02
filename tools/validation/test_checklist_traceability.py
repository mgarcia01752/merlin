# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise both directions of the governance gate against independent literal records."""
import json
from pathlib import Path
import tempfile
import unittest

from checklist_traceability import (
    ARCHITECTURE, BACKFILL, CHECKLIST, REQUIREMENTS, REVIEW, UI, audit,
)

ARCH_LINK = "[design](architecture.md#signal)"
TASK_LINK = "[delivery](development/checklist.md#task-a)"
REQUIREMENT_LINK = "[requirement](../requirements.md#req-a)"
DEFINITION = '| <a id="req-a"></a>**REQ-A** | ' + ARCH_LINK + " | " + TASK_LINK + " |\n"
TASK = '<a id="task-a"></a>\n- [ ] **TASK-A** ' + REQUIREMENT_LINK + " [owner](../architecture.md#signal).\n"
REVIEW_ROW = "| [TASK-A](checklist.md#task-a) | Pending fixture validation. |\n"
LOCAL_VALIDATION = Path("docs/development/features/fixture/validation.md")


class ChecklistGovernanceTests(unittest.TestCase):
    """Use an isolated canonical baseline without test-discovery or network dependencies."""

    def setUp(self):
        """Seed a small, fully routed open task and its current disposition."""
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.set(ARCHITECTURE, "# Signal\n")
        self.set(REQUIREMENTS, DEFINITION)
        self.set(CHECKLIST, TASK)
        self.set(REVIEW, "## Current checklist reconciliation\n" + REVIEW_ROW)

    def set(self, path, text):
        """Create or replace one repository-relative fixture file."""
        location = self.root / path
        location.parent.mkdir(parents=True, exist_ok=True)
        location.write_text(text, encoding="utf-8")

    def errors(self):
        """Run the actual structural check and expose its complete diagnostics."""
        return "\n".join(audit(self.root))

    def test_current_route(self):
        self.assertEqual(self.errors(), "")

    def test_orphan_requirement_and_missing_architecture(self):
        self.set(REQUIREMENTS, DEFINITION + '| <a id="req-orphan"></a>REQ-ORPHAN | Missing |\n')
        errors = self.errors()
        self.assertIn("req-orphan: requirement lacks an architecture", errors)
        self.assertIn("req-orphan: requirement lacks a delivery task", errors)

    def test_task_backlink_must_identify_its_requirement(self):
        self.set(CHECKLIST, TASK.replace(REQUIREMENT_LINK, "[index](../requirements.md)"))
        errors = self.errors()
        self.assertIn("task-a: missing canonical requirement", errors)
        self.assertIn("req-a: delivery task task-a lacks a reverse requirement", errors)

    def test_external_url_cannot_supply_local_delivery(self):
        self.set(REQUIREMENTS, DEFINITION.replace(
            TASK_LINK, "[delivery](https://example.invalid/docs/development/checklist.md#task-a)"))
        errors = self.errors()
        self.assertIn("missing reverse task link from req-a", errors)
        self.assertIn("req-a: requirement lacks a delivery task", errors)

    def test_supplemental_route_covers_aliases_of_same_definition(self):
        self.set(REQUIREMENTS, '| <a id="req-a"></a><a id="req-legacy"></a>REQ-A / REQ-LEGACY |\n'
                 + "| [REQ-A](requirements.md#req-a) | " + ARCH_LINK + " | " + TASK_LINK + " |\n")
        self.assertEqual(self.errors(), "")

    def test_external_supplement_does_not_govern_original_requirement(self):
        self.set(REQUIREMENTS, '| <a id="req-a"></a>REQ-A |\n'
                 + "| [REQ-A](https://example.invalid/requirements.md#req-a) | "
                 + ARCH_LINK + " | " + TASK_LINK + " |\n")
        self.assertIn("req-a: requirement lacks a delivery task", self.errors())

    def test_retired_identifiers_inherit_only_their_local_group_disposition(self):
        self.set(LOCAL_VALIDATION, "# Retired source\n")
        self.set(REQUIREMENTS, DEFINITION + '\n<a id="old-profiles"></a>\n'
                 "Historical references retained in [profile](development/features/fixture/validation.md).\n"
                 '\n<a id="req-old-01"></a>REQ-OLD-01 ·\n'
                 '\n## New scope\n| <a id="req-new-01"></a>REQ-NEW-01 |\n')
        errors = self.errors()
        self.assertNotIn("req-old-01:", errors)
        self.assertIn("req-new-01: requirement lacks a delivery task", errors)

    def test_design_only_historical_evidence_can_stand(self):
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]"))
        self.set(LOCAL_VALIDATION, "# Design review\nThe design was reviewed.\n")
        self.set(BACKFILL, json.dumps({
            "routes": {"design": {"architecture": "docs/architecture.md#signal",
                                  "owners": ["docs/architecture.md"], "tests": [],
                                  "records": [str(LOCAL_VALIDATION)]}},
            "requirements": [{"id": "TASK-A", "anchor": "req-a", "route": "design",
                              "tasks": [{"path": str(CHECKLIST), "anchor": "task-a"}]}],
        }))
        self.assertEqual(self.errors(), "")

    def test_prior_or_external_disposition_cannot_satisfy_current_task(self):
        self.set(REVIEW, "## Current checklist reconciliation\n" + REVIEW_ROW.replace(
            "checklist.md#", "https://example.invalid/checklist.md#") + "## Prior audit\n" + REVIEW_ROW)
        self.assertIn("task-a: open task has no current disposition", self.errors())

    def test_duplicate_parent_and_requirement_identity(self):
        self.set(CHECKLIST, TASK + TASK.replace('id="task-a"', 'id="second"'))
        self.set(REQUIREMENTS, DEFINITION * 2)
        errors = self.errors()
        self.assertIn("duplicate official task TASK-A", errors)
        self.assertIn("duplicate canonical requirement definition", errors)

    def test_nested_steps_must_have_owner_with_consistent_state(self):
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + "  - [ ] Remaining proof.\n"
                 + "## Another section\n  - [x] Orphan after heading.\n")
        errors = self.errors()
        self.assertIn("completed parent has an unchecked nested step", errors)
        self.assertIn("Nested checklist step lacks a parent", errors)

    def test_nested_disposition_describes_outstanding_substep(self):
        self.set(CHECKLIST, TASK + "  - [ ] Installer lifecycle.\n")
        self.assertIn("unchecked nested step lacks a current disposition", self.errors())
        self.set(REVIEW, "## Current checklist reconciliation\n" + REVIEW_ROW.replace(
            "fixture validation", "installer-lifecycle substep"))
        self.assertEqual(self.errors(), "")

    def test_checked_delivery_requires_proof_even_with_all_navigation(self):
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]"))
        self.set(REVIEW, "")
        self.assertEqual(audit(self.root), [
            "task-a: completed task lacks linked validation evidence or a historical evidence gap"
        ])

    def test_future_only_validation_document_does_not_establish_completion(self):
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + "  [plan](features/fixture/validation.md)\n")
        self.set(LOCAL_VALIDATION, "# Validation plan\nExercise the native implementation after it lands.\n")
        self.assertIn("completed task lacks linked validation evidence", self.errors())

    def test_profile_specification_and_remote_receipt_are_not_executed_evidence(self):
        profile = Path("docs/development/features/fixture/profile.md")
        self.set(profile, "# Profile design\nFuture validation will exercise the profile.\n")
        completed = TASK.replace("[ ]", "[x]") + (
            "  [profile](features/fixture/profile.md) "
            "[remote](https://example.invalid/validation.md)\n")
        self.set(CHECKLIST, completed)
        self.assertIn("completed task lacks linked validation evidence", self.errors())
        self.set(LOCAL_VALIDATION, "")
        self.set(CHECKLIST, completed + "  [receipt](features/fixture/validation.md)\n")
        self.assertIn("completed task lacks linked validation evidence", self.errors())
        self.set(LOCAL_VALIDATION, "# Evidence\nThe fixture passed the decoder check.\n")
        self.assertEqual(self.errors(), "")

    def test_observations_must_come_from_the_cited_section(self):
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + "  [profile](features/fixture/validation.md#new-profile)\n")
        self.set(LOCAL_VALIDATION, "## Historic profile\nThe old profile passed.\n"
                 "## New profile\nA new fixture is pending.\n")
        self.assertIn("completed task lacks linked validation evidence", self.errors())

    def test_historical_ui_detail_requires_a_stable_checkbox(self):
        self.set(UI, '## Introduction\n<a id="detail-a"></a>\n- [x] **UI-A** Original task.\n')
        self.set(REQUIREMENTS, DEFINITION + '| <a id="req-old"></a>REQ-OLD | ' + ARCH_LINK
                 + " | [historic](development/ui-checklist.md#detail-a) |\n")
        self.assertEqual(self.errors(), "")
        self.set(UI, "## Detail A\n<a id=\"detail-a\"></a>\nUnrelated profile.\n")
        self.assertIn("req-old: requirement lacks a delivery task", self.errors())

    def test_missing_inputs_and_mismatched_requirement_anchor(self):
        (self.root / ARCHITECTURE).unlink()
        self.set(REQUIREMENTS, DEFINITION + '| <a id="req-lost"></a>REQ-DIFFERENT |\n')
        errors = self.errors()
        self.assertIn("missing canonical document", errors)
        self.assertIn("req-lost: canonical anchor has no matching requirement", errors)


if __name__ == "__main__":
    unittest.main()
