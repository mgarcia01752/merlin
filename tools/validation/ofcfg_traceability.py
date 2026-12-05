# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Validate the Basic OFDMA contract against its canonical checklist and review matrix."""
from __future__ import annotations
from collections.abc import Collection
from pathlib import Path
import re

from integration_traceability import (
    ARCHITECTURE, CHECKLIST, REQUIREMENTS, _has_link, _heading_block, _links,
)

FEATURE = Path("docs/development/features/simplified-ofdma")
EVIDENCE = FEATURE / "validation.md"
OWNER = "simplified-upstream-ofdma-configuration"
# Frozen M0–M9 and REQ-OFCFG-01–10 inventories from the reviewed master prompt.
TASK_IDS = tuple(f"OFCFG-M{number}" for number in range(10))
REQUIREMENT_IDS = tuple(f"REQ-OFCFG-{number:02}" for number in range(1, 11))


def references(text: str, source: Path, destination: Path, ids: Collection[str], anchor_prefix: str, errors: list[str]) -> set[str]:
    """Return IDs whose matching Markdown labels resolve to their canonical anchors."""
    found = set()
    for label, target in _links(text):
        if "OFCFG-" not in label:
            continue
        fragment = anchor_prefix + label.lower()
        if label not in ids or not _has_link(f"[{label}]({target})", source, destination, fragment):
            errors.append(f"{source.name}: invalid OFCFG link {label} ({target})")
        elif label in found:
            errors.append(f"{source.name}: duplicate OFCFG link {label}")
        found.add(label)
    return found


def evidence_rows(root: Path, evidence: str, errors: list[str]) -> dict[str, list[str]]:
    """Index the seven-column matrix by unique canonical milestone link."""
    section = _heading_block(evidence, "requirement-to-evidence-matrix") or ""
    rows = {}
    for line in section.splitlines():
        if not line.startswith("|") or "#task-ofcfg-" not in line:
            continue
        columns = [value.strip() for value in line.strip("|").split("|")]
        if len(columns) != 7 or not all(columns):
            errors.append("OFCFG evidence matrix: missing architecture, ownership, test, evidence or state")
            continue
        task_links = _links(columns[2])
        task = "OFCFG-" + task_links[0][0] if len(task_links) == 1 else ""
        if (task not in TASK_IDS or task in rows or not _has_link(
                columns[2], root / EVIDENCE, root / CHECKLIST, "task-" + task.lower())):
            errors.append(f"OFCFG evidence matrix: invalid or duplicate milestone {task}")
        rows[task] = columns
    if set(rows) != set(TASK_IDS):
        errors.append("OFCFG evidence matrix: milestone IDs differ from the approved inventory")
    return rows


def audit(root: Path, architecture: str, requirements: str, checklist: str) -> list[str]:
    """Check ownership, reciprocal links and evidence classifications without running the PHY."""
    errors: list[str] = []
    if not (root / EVIDENCE).is_file():
        return [f"OFCFG: missing milestone evidence {EVIDENCE}"]
    evidence = (root / EVIDENCE).read_text(encoding="utf-8")
    matrix = evidence_rows(root, evidence, errors)
    owner = _heading_block(architecture, OWNER) or ""
    for ids, doc, prefix in ((TASK_IDS, CHECKLIST, "task-"), (REQUIREMENT_IDS, REQUIREMENTS, "")):
        # The architecture lists both inventories; read only the line for this destination.
        label = "Delivery:" if doc == CHECKLIST else "Requirements:"
        field = next((line for line in owner.splitlines() if line.startswith(label)), "")
        if references(field, root / ARCHITECTURE, root / doc, ids, prefix, errors) != set(ids):
            errors.append(f"OFCFG: architecture {label} lacks its complete inventory")

    # Each definition starts at its explicit anchor. Limit both task and requirement
    # bodies to their own paragraph/row so a later task cannot satisfy a missing link.
    task_pattern = r'^<a id="task-(ofcfg-m\d+)"></a>\n- \[([ x])\] \*\*(OFCFG-M\d+)\*\*([^\n]*(?:\n  [^\n]*)*)'
    req_pattern = r'^\| <a id="(req-ofcfg-\d+)"></a>\*\*(REQ-OFCFG-\d+)\*\*([^\n]*)'
    tasks = re.findall(task_pattern, checklist, re.MULTILINE)
    rows = re.findall(req_pattern, requirements, re.MULTILINE)
    if sorted(entry[2] for entry in tasks) != sorted(TASK_IDS):
        errors.append("OFCFG checklist IDs or definition anchors differ from approved inventory")
    if sorted(entry[1] for entry in rows) != sorted(REQUIREMENT_IDS):
        errors.append("OFCFG requirement IDs or definition anchors differ from approved inventory")
    backlinks = {}
    for anchor, requirement, row in rows:
        if anchor != requirement.lower() or requirements.count(f'id="{anchor}"') != 1:
            errors.append(f"{requirement}: incorrect or duplicate definition anchor")
        if not _has_link(row, root / REQUIREMENTS, root / ARCHITECTURE, OWNER):
            errors.append(f"{requirement}: missing architecture owner")
        backlinks[requirement] = references(row, root / REQUIREMENTS, root / CHECKLIST, TASK_IDS, "task-", errors)
        if not backlinks[requirement]:
            errors.append(f"{requirement}: no delivery task")

    for anchor, check, task, block in tasks:
        if anchor != task.lower() or checklist.count(f'id="task-{anchor}"') != 1:
            errors.append(f"{task}: incorrect or duplicate definition anchor")
        if not _has_link(block, root / CHECKLIST, root / ARCHITECTURE, OWNER):
            errors.append(f"{task}: missing architecture owner")
        if not re.search(r'^  Owners and acceptance: \S', block, re.MULTILINE):
            errors.append(f"{task}: missing implementation owner and acceptance")
        requirement_field = re.search(r'^  Requirements: (.+)$', block, re.MULTILINE)
        forward = references(requirement_field[1] if requirement_field else "", root / CHECKLIST, root / REQUIREMENTS,
                             REQUIREMENT_IDS, "", errors)
        if not forward or forward != {key for key, linked in backlinks.items() if task in linked}:
            errors.append(f"{task}: requirement links are empty or nonreciprocal")
        columns = matrix.get(task)
        if columns is None:
            continue
        matrix_requirements = set()
        for short_id, target in _links(columns[1]):
            requirement = "REQ-OFCFG-" + short_id
            if _has_link(f"[{short_id}]({target})", root / EVIDENCE, root / REQUIREMENTS, requirement.lower()):
                matrix_requirements.add(requirement)
        if matrix_requirements != forward or len(_links(columns[1])) != len(forward):
            errors.append(f"{task}: evidence matrix requirement links differ")
        completed = check == "x"
        receipt = "executed-" + task.lower()
        status = re.search(r'^  Status: ([^.]+)\.', block, re.MULTILINE)
        if not status or (status[1] == "Complete") != completed or completed != columns[6].startswith("Complete"):
            errors.append(f"{task}: checklist and evidence status disagree")
        linked_result = _has_link(columns[5], root / EVIDENCE, root / EVIDENCE, receipt)
        tagged_result = f'<a id="{receipt}"></a>'
        receipt_rows = [line for line in evidence.splitlines() if line.startswith(f"| {tagged_result}{task} |")]
        if completed:
            result_fields = receipt_rows[0].strip("|").split("|") if len(receipt_rows) == 1 else []
            has_outcome = len(result_fields) == 3 and result_fields[1].strip() and _links(result_fields[2])
            if (not linked_result or not has_outcome or evidence.count(tagged_result) != 1
                    or not _has_link(block, root / CHECKLIST, root / EVIDENCE, receipt)):
                errors.append(f"{task}: completion requires a linked executed-result record")
        elif linked_result or tagged_result in evidence:
            errors.append(f"{task}: open milestone claims final executed evidence")
    return errors
