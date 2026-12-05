# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise both directions of the governance gate against independent literal records."""
from __future__ import annotations
import json
from pathlib import Path
import tempfile
import unittest

from audit_types import AcceptanceTask
from arc_history import CANONICAL, changed_record_errors, functional_range_errors, git, history_errors, successful_receipt
from checklist_traceability import (
    ARCHITECTURE, BACKFILL, CHECKLIST, REQUIREMENTS, REVIEW, UI, audit, checklist_tasks, governance_errors,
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

    def setUp(self) -> None:
        """Seed a small, fully routed open task and its current disposition."""
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.set(ARCHITECTURE, "# Signal\n")
        self.set(REQUIREMENTS, DEFINITION)
        self.set(CHECKLIST, TASK)
        self.set(REVIEW, "## Current checklist reconciliation\n" + REVIEW_ROW)

    def set(self, path: Path, text: str) -> None:
        """Create or replace one repository-relative fixture file."""
        location = self.root / path
        location.parent.mkdir(parents=True, exist_ok=True)
        location.write_text(text, encoding="utf-8")

    def errors(self) -> str:
        """Run the actual structural check and expose its complete diagnostics."""
        return "\n".join(audit(self.root))

    def test_current_route(self) -> None:
        """Resolve an active requirement through its current local delivery route."""
        self.assertEqual(self.errors(), "")

    def test_orphan_requirement_and_missing_architecture(self) -> None:
        """Flag requirements missing delivery or architecture ownership."""
        self.set(REQUIREMENTS, DEFINITION + '| <a id="req-orphan"></a>REQ-ORPHAN | Missing |\n')
        errors = self.errors()
        self.assertIn("req-orphan: requirement lacks an architecture", errors)
        self.assertIn("req-orphan: requirement lacks a delivery task", errors)

    def test_task_backlink_must_identify_its_requirement(self) -> None:
        """Require each task backlink to name its owning requirement."""
        self.set(CHECKLIST, TASK.replace(REQUIREMENT_LINK, "[index](../requirements.md)"))
        errors = self.errors()
        self.assertIn("task-a: missing canonical requirement", errors)
        self.assertIn("req-a: delivery task task-a lacks a reverse requirement", errors)

    def test_external_url_cannot_supply_local_delivery(self) -> None:
        """Reject external URLs offered as local delivery evidence."""
        self.set(REQUIREMENTS, DEFINITION.replace(
            TASK_LINK, "[delivery](https://example.invalid/docs/development/checklist.md#task-a)"))
        errors = self.errors()
        self.assertIn("missing reverse task link from req-a", errors)
        self.assertIn("req-a: requirement lacks a delivery task", errors)

    def test_supplemental_route_covers_aliases_of_same_definition(self) -> None:
        """Allow locally recorded aliases to share the same governing definition."""
        self.set(REQUIREMENTS, '| <a id="req-a"></a><a id="req-legacy"></a>REQ-A / REQ-LEGACY |\n'
                 + "| [REQ-A](requirements.md#req-a) | " + ARCH_LINK + " | " + TASK_LINK + " |\n")
        self.assertEqual(self.errors(), "")

    def test_external_supplement_does_not_govern_original_requirement(self) -> None:
        """Keep an external supplement from replacing an original requirement's authority."""
        self.set(REQUIREMENTS, '| <a id="req-a"></a>REQ-A |\n'
                 + "| [REQ-A](https://example.invalid/requirements.md#req-a) | "
                 + ARCH_LINK + " | " + TASK_LINK + " |\n")
        self.assertIn("req-a: requirement lacks a delivery task", self.errors())

    def test_retired_identifiers_inherit_only_their_local_group_disposition(self) -> None:
        """Preserve local group disposition when resolving retired aliases."""
        self.set(LOCAL_VALIDATION, "# Retired source\n")
        self.set(REQUIREMENTS, DEFINITION + '\n<a id="old-profiles"></a>\n'
                 "Historical references retained in [profile](development/features/fixture/validation.md).\n"
                 '\n<a id="req-old-01"></a>REQ-OLD-01 ·\n'
                 '\n## New scope\n| <a id="req-new-01"></a>REQ-NEW-01 |\n')
        errors = self.errors()
        self.assertNotIn("req-old-01:", errors)
        self.assertIn("req-new-01: requirement lacks a delivery task", errors)

    def test_design_only_historical_evidence_can_stand(self) -> None:
        """Accept historical design evidence for a design-only milestone."""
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

    def test_prior_or_external_disposition_cannot_satisfy_current_task(self) -> None:
        """Exclude historical or external outcomes from current task acceptance."""
        self.set(REVIEW, "## Current checklist reconciliation\n" + REVIEW_ROW.replace(
            "checklist.md#", "https://example.invalid/checklist.md#") + "## Prior audit\n" + REVIEW_ROW)
        self.assertIn("task-a: open task has no current disposition", self.errors())

    def test_duplicate_parent_and_requirement_identity(self) -> None:
        """Detect duplicate parent tasks and requirement identifiers."""
        self.set(CHECKLIST, TASK + TASK.replace('id="task-a"', 'id="second"'))
        self.set(REQUIREMENTS, DEFINITION * 2)
        errors = self.errors()
        self.assertIn("duplicate official task TASK-A", errors)
        self.assertIn("duplicate canonical requirement definition", errors)

    def test_nested_steps_must_have_owner_with_consistent_state(self) -> None:
        """Require each nested step to belong to a compatible parent state."""
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + "  - [ ] Remaining proof.\n"
                 + "## Another section\n  - [x] Orphan after heading.\n")
        errors = self.errors()
        self.assertIn("completed parent has an unchecked nested step", errors)
        self.assertIn("Nested checklist step lacks a parent", errors)

    def test_nested_disposition_describes_outstanding_substep(self) -> None:
        """Record the remaining work when a nested step is still open."""
        self.set(CHECKLIST, TASK + "  - [ ] Installer lifecycle.\n")
        self.assertIn("unchecked nested step lacks a current disposition", self.errors())
        self.set(REVIEW, "## Current checklist reconciliation\n" + REVIEW_ROW.replace(
            "fixture validation", "installer-lifecycle substep"))
        self.assertEqual(self.errors(), "")

    def test_checked_delivery_requires_proof_even_with_all_navigation(self) -> None:
        """Require executed proof for completed tasks even when all links resolve."""
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]"))
        self.set(REVIEW, "")
        self.assertEqual(audit(self.root), [
            "task-a: completed task lacks linked validation evidence or a historical evidence gap"
        ])

    def test_future_only_validation_document_does_not_establish_completion(self) -> None:
        """Keep future validation plans from satisfying a completed checklist task."""
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + "  [plan](features/fixture/validation.md)\n")
        self.set(LOCAL_VALIDATION, "# Validation plan\nExercise the native implementation after it lands.\n")
        self.assertIn("completed task lacks linked validation evidence", self.errors())

    def test_profile_specification_and_remote_receipt_are_not_executed_evidence(self) -> None:
        """Distinguish a specification or remote record from locally executed evidence."""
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

    def test_observations_must_come_from_the_cited_section(self) -> None:
        """Read observations from the specific section cited by the checklist."""
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + "  [profile](features/fixture/validation.md#new-profile)\n")
        self.set(LOCAL_VALIDATION, "## Historic profile\nThe old profile passed.\n"
                 "## New profile\nA new fixture is pending.\n")
        self.assertIn("completed task lacks linked validation evidence", self.errors())

    def test_historical_ui_detail_requires_a_stable_checkbox(self) -> None:
        """Require a stable checkbox reference for a historical UI subtask."""
        self.set(UI, '## Introduction\n<a id="detail-a"></a>\n- [x] **UI-A** Original task.\n')
        self.set(REQUIREMENTS, DEFINITION + '| <a id="req-old"></a>REQ-OLD | ' + ARCH_LINK
                 + " | [historic](development/ui-checklist.md#detail-a) |\n")
        self.assertEqual(self.errors(), "")
        self.set(UI, "## Detail A\n<a id=\"detail-a\"></a>\nUnrelated profile.\n")
        self.assertIn("req-old: requirement lacks a delivery task", self.errors())

    def test_missing_inputs_and_mismatched_requirement_anchor(self) -> None:
        """Reject missing inputs and a backlink to the wrong requirement anchor."""
        (self.root / ARCHITECTURE).unlink()
        self.set(REQUIREMENTS, DEFINITION + '| <a id="req-lost"></a>REQ-DIFFERENT |\n')
        errors = self.errors()
        self.assertIn("missing canonical document", errors)
        self.assertIn("req-lost: canonical anchor has no matching requirement", errors)

    def test_dependencies_use_ids_links_and_multiline_continuations(self) -> None:
        """Resolve linked prerequisites and continuation lines into dependency IDs."""
        other = TASK.replace("TASK-A", "TASK-B").replace("task-a", "task-b")
        self.set(CHECKLIST, TASK + other + "  Dependencies: [first](#task-a).\n")
        self.assertNotIn("prerequisite", self.errors())
        self.set(CHECKLIST, TASK + "  Dependencies: TASK-B,\n    UNKNOWN-ID.\n" + other
                 + "  Dependencies: [first](#task-a).\n")
        errors = self.errors()
        self.assertIn("Dependency cycle:", errors)
        self.assertIn("Unknown prerequisite: task-a -> UNKNOWN-ID", errors)
        self.set(CHECKLIST, TASK + "  Dependencies: [wrong document](../architecture.md#signal).")
        self.assertIn("Unknown prerequisite", self.errors())

    def test_missing_visible_task_identifier(self) -> None:
        """Report a task anchor that lacks a visible checklist identifier."""
        self.set(CHECKLIST, TASK.replace("**TASK-A**", "Delivery"))
        self.assertIn("official task lacks a stable identifier", self.errors())

    def test_lifecycle_requires_reason_decision_and_disposition(self) -> None:
        """Require an explicit reason and disposition for requirement lifecycle changes."""
        for state in ("Deferred", "Deprecated", "Removed from active implementation", "Superseded"):
            with self.subTest(state=state):
                block = f"Lifecycle: {state}; Reason: ; Change: ;"
                errors = governance_errors({"req-old": block}, {}, "# Signal")
                self.assertTrue(any("reason and change" in err for err in errors))
                self.assertTrue(any("needs a successor" in err for err in errors))
        reason = "Reason:\nChange: review 17; Disposition: retired without replacement."
        errors = governance_errors({"req-old": "Lifecycle: Deprecated; " + reason}, {}, "")
        self.assertTrue(any("reason and change" in err for err in errors))
        retired = "Lifecycle: Removed from active implementation; Reason: withdrawn; Change: review 17; Disposition: no replacement."
        self.assertEqual(governance_errors({"req-old": retired}, {}, ""), [])

    def test_successors_must_be_distinct_local_records_with_acyclic_history(self) -> None:
        """Reject self-referential, external and cyclic successor chains."""
        base = "Status: Superseded; Reason: incompatible units; Change: review 18; Successor: "
        for target in ("#req-old", "#absent", "architecture.md#signal", "https://example.invalid/#req-new"):
            with self.subTest(target=target):
                errors = governance_errors({"req-old": base + f"[next]({target})", "req-new": ""}, {}, "")
                self.assertIn("req-old: invalid successor", errors)
        records = {"req-a": base + "[next](#req-b)", "req-b": base + "[next](#req-c)", "req-c": ""}
        self.assertEqual(governance_errors(records, {}, ""), [])
        records["req-c"] = base + "[next](#req-a)"
        self.assertTrue(any("successor Dependency cycle" in err for err in governance_errors(records, {}, "")))

    def test_retired_dependencies_and_explicit_historical_citations(self) -> None:
        """Keep historical dependency citations distinct from active prerequisites."""
        retired = "Lifecycle: Deprecated; Reason: replaced; Change: review 17; Disposition: retired."
        tasks = checklist_tasks(TASK + "  Dependencies: TASK-B.\n" +
                               TASK.replace("TASK-A", "TASK-B").replace("task-a", "task-b") + retired, [], {})
        architecture = '<a id="old-section"></a>\n## Old design\n' + retired + "\n## Signal\n"
        records = {"req-a": "Dependencies: REQ-OLD; [old](architecture.md#old-section)", "req-old": retired}
        errors = governance_errors(records, tasks, architecture)
        self.assertIn("task-a: active dependency on retired task task-b", errors)
        self.assertIn("req-a: invalid or retired requirement dependency REQ-OLD", errors)
        self.assertIn("req-a: active requirement uses retired owner old-section", errors)
        tasks["task-a"]["body"] = TASK + "Historical references: [previous](../requirements.md#req-old)."
        records["req-a"] = "Historical: [previous](development/checklist.md#task-b)."
        self.assertEqual(governance_errors(records, tasks, architecture), [])

    def commit_fixture(self) -> str:
        """Commit only in this test's disposable repository."""
        git(self.root, "add", ".")
        git(self.root, "-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid",
            "-c", "commit.gpgSign=false", "commit", "-qm", "fixture revision")
        return git(self.root, "rev-parse", "HEAD").strip()

    def documents(self) -> dict[Path, str]:
        """Generate a canonical document set for the current synthetic task history."""
        return {path: (self.root / path).read_text() for path in CANONICAL}

    def test_git_preserves_ids_sections_completions_and_evidence(self) -> None:
        """Detect lost IDs, accepted states and evidence using the Git baseline."""
        git(self.root, "init", "-q")
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + "  - [x] Confirm vectors.\n"
                 + "  Evidence: [result](features/fixture/report.md#proof).\n")
        baseline = self.commit_fixture()
        self.set(CHECKLIST, TASK)
        self.set(REQUIREMENTS, "")
        self.set(ARCHITECTURE, "# New scope")
        errors = "\n".join(history_errors(self.root, [], baseline))
        for expected in ("removed historical completed: task-a", "removed historical completed substep",
                         "removed historical evidence: task-a", "removed historical section: signal",
                         "removed historical requirement: req-a"):
            self.assertIn(expected, errors)
        self.set(CHECKLIST, "")
        self.assertIn("removed historical task: task-a TASK-A", "\n".join(history_errors(self.root, [], baseline)))

    def test_history_includes_intervening_committed_records(self) -> None:
        """Check intervening committed records as well as the endpoints of the range."""
        git(self.root, "init", "-q")
        baseline = self.commit_fixture()
        self.set(ARCHITECTURE, "# Signal\n## Later design\nDetailed decision.\n")
        self.commit_fixture()
        self.set(ARCHITECTURE, "# Signal\nMore details.\n")
        self.commit_fixture()
        self.assertIn("removed historical section: later-design", "\n".join(history_errors(self.root, [], baseline)))

    def test_parallel_arc_names_and_unavailable_git_history(self) -> None:
        """Reject parallel ARC files and an unavailable historical baseline."""
        git(self.root, "init", "-q")
        self.set(Path("docs/development/ui-checklist.md"), "# Existing subordinate")
        baseline = self.commit_fixture()
        names = ["docs/architecture-v2.md", "docs/requirements-new.md", "docs/feature-checklist.md",
                 "docs/development/ui-checklist.md", "docs/development/features/fixture/validation.md"]
        errors = history_errors(self.root, names, baseline)
        self.assertEqual({err.split(":")[0] for err in errors}, set(names[:3]))
        self.assertTrue(any("Cannot verify original ARC history" in err
                            for err in history_errors(self.root, [], "missing-revision")))

    def test_receipt_edits_preserve_recorded_outcomes_behind_existing_link(self) -> None:
        """Preserve the previously recorded outcome when a referenced receipt changes."""
        git(self.root, "init", "-q")
        self.set(CHECKLIST, TASK + "  Evidence: [proof](features/fixture/validation.md#result).")
        original = "## Result\nExecuted: `check-one` — exit 0 — 2 tests passed.\n"
        self.set(LOCAL_VALIDATION, original)
        baseline = self.commit_fixture()
        extra = "Executed: `check-two` — exit 1 — 1 failed.\n"
        self.set(LOCAL_VALIDATION, original + extra)
        self.assertEqual(history_errors(self.root, [], baseline), [])
        self.commit_fixture()
        self.set(LOCAL_VALIDATION, original)
        self.assertTrue(any("removed historical execution result" in err
                            for err in history_errors(self.root, [], baseline)))

    def test_functional_range_requires_every_changed_requirement_and_task(self) -> None:
        """Require a changed architecture and delivery route for each affected requirement."""
        git(self.root, "init", "-q")
        baseline = self.commit_fixture()
        self.set(Path("src/engine.rs"), "// code-only change")
        self.assertTrue(functional_range_errors(self.root, baseline, {}))
        self.set(ARCHITECTURE, "# Signal\n[contract](requirements.md#req-a)\n")
        self.set(REQUIREMENTS, DEFINITION.replace(" |", " Revision: support new source units. |", 1))
        self.set(CHECKLIST, TASK + "  Acceptance: check accepted units.\n")
        self.assertEqual(functional_range_errors(self.root, baseline, {}), [])
        self.set(REQUIREMENTS, self.documents()[REQUIREMENTS] + DEFINITION.replace("req-a", "req-b").replace("REQ-A", "REQ-B"))
        self.assertTrue(any("req-b:" in err for err in functional_range_errors(self.root, baseline, {})))
        self.set(CHECKLIST, self.documents()[CHECKLIST] + TASK.replace("task-a", "task-b").replace("TASK-A", "TASK-B"))
        self.assertTrue(any("task-b:" in err for err in functional_range_errors(self.root, baseline, {})))

    def test_new_or_revised_task_has_owners_tests_acceptance_and_receipt(self) -> None:
        """Verify owners, tests and acceptance evidence for a materially changed task."""
        before = self.documents()
        self.set(REQUIREMENTS, DEFINITION.replace(" |", " New units. |", 1))
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]"))
        errors = "\n".join(changed_record_errors(self.root, before, self.documents(), {}))
        for phrase in ("architecture section lacks", "revision and rationale", "declare prerequisites",
                       "missing Implementation", "missing Tests", "missing acceptance", "requires task-linked executed"):
            self.assertIn(phrase, errors)
        self.set(ARCHITECTURE, "# Signal\n[governs](requirements.md#req-a)\n")
        self.set(REQUIREMENTS, DEFINITION.replace(" |", " Revision: 2026-12-02 to support new units. |", 1))
        self.set(Path("tests/test_units.py"), "# Test fixture.")
        self.set(Path("src/units.rs"), "// Source fixture.")
        fields = ("  Dependencies: none\n  Implementation: [units](../../src/units.rs)\n"
                  "  Tests: [units](../../tests/test_units.py)\n  Acceptance: preserves source units.\n"
                  "  Evidence: [proof](features/fixture/validation.md#result)\n")
        self.set(LOCAL_VALIDATION, "## Result\n[TASK-A](../../checklist.md#task-a)\n"
                 "Executed: `python3 tests/test_units.py` — exit 0 — 2 tests passed.\n")
        self.set(CHECKLIST, TASK.replace("[ ]", "[x]") + fields)
        self.assertEqual(changed_record_errors(self.root, before, self.documents(), {}), [])
        self.set(CHECKLIST, TASK + fields.replace("[units](../../src/units.rs)", "planned `src/new.rs`"))
        self.assertEqual(changed_record_errors(self.root, before, self.documents(), {}), [])

    def test_passing_receipt_must_record_execution_and_link_exact_task(self) -> None:
        """Link an executed passing receipt back to the exact checklist task."""
        header = "## Result\n[task](../../checklist.md#task-a)\n"
        task: AcceptanceTask = {"anchor": "task-a", "id": "TASK-A"}
        valid = "Executed: `python3 -m unittest` — exit 0 — 2 tests passed."
        for report in ("Not executed.", valid.replace("exit 0", "exit 1"), valid.replace("2 tests", "0 tests"),
                       valid.replace("2 tests passed", "2 tests passed, 1 failed"), valid.replace("`python3 -m unittest`", "` `"),
                       "## Other task\n" + valid):
            with self.subTest(report=report):
                self.set(LOCAL_VALIDATION, header + report)
                self.assertFalse(successful_receipt(self.root, LOCAL_VALIDATION, "result", task))
        self.set(LOCAL_VALIDATION, header.replace("task-a", "task-b") + valid)
        self.assertFalse(successful_receipt(self.root, LOCAL_VALIDATION, "result", task))
        self.set(LOCAL_VALIDATION, header + valid)
        self.assertTrue(successful_receipt(self.root, LOCAL_VALIDATION, "result", task))
        self.assertFalse(successful_receipt(self.root, LOCAL_VALIDATION, "result", task, header + valid))
        self.set(LOCAL_VALIDATION, header + valid + "\n" + valid.replace("2 tests passed", "3 tests passed"))
        self.assertTrue(successful_receipt(self.root, LOCAL_VALIDATION, "result", task, header + valid))
        receipt = LOCAL_VALIDATION.with_suffix(".json")
        data = {"task": "TASK-A", "command": "cargo test", "exit_code": 0, "outcome": "passed"}
        self.set(receipt, json.dumps(data))
        self.assertTrue(successful_receipt(self.root, receipt, "", task))
        for overrides in ({"task": "TASK-B"}, {"command": ""}, {"exit_code": False}, {"outcome": "failed"}):
            self.set(receipt, json.dumps(data | overrides))
            self.assertFalse(successful_receipt(self.root, receipt, "", task))


if __name__ == "__main__":
    unittest.main()
