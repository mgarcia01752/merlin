# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Git preservation checks for the existing canonical-document audit."""
from __future__ import annotations
from collections.abc import Iterable
from audit_types import AcceptanceTask, DocumentLink, HistoryIdentity
from collections import Counter
from pathlib import Path
import json
import re
import subprocess

from checklist_traceability import (
    ARCHITECTURE, CHECKLIST, REQUIREMENTS, MARKER, TASK, checklist_tasks,
    _evidence_section, active_fields, field, historical_routes, lifecycle, local_links, requirement_records,
    BACKFILL, FEATURES, DEPENDENCIES, dependencies,
)
from feature_documentation import _visible, anchors

# Last integrated tree before repository-wide ARC governance took effect.
BASELINE = "381fe7968f2954a2ff28b392873e8feb0f2ba4d0"
CANONICAL = (ARCHITECTURE, REQUIREMENTS, CHECKLIST)


def git(root: Path, *args: str | Path) -> str:
    """Run Git in root and return its UTF-8 output.

    Callers supply the command and arguments separately. An unsuccessful
    command raises CalledProcessError so missing history cannot pass the gate.
    """
    return subprocess.run(["git", "-C", str(root), *map(str, args)], check=True,
                          capture_output=True, encoding="utf-8").stdout


def competing_document(path: Path | str) -> bool:
    """Recognize names that designate another ARC register.

    The caller supplies a newly introduced repository path. Supporting names
    such as architecture-review.md remain available for design and evidence.
    """
    # Treat a role as a filename token, including architecture-v2 and feature-checklist.
    name = Path(path)
    tokens = re.split(r"[-_. ]+", name.stem.casefold())
    roles = {"architecture", "requirements", "checklist"}
    versions = {"new", "latest", "revised", "master", "official", "register", "baseline"}
    return name.suffix.lower() == ".md" and (
        tokens[-1] in roles or bool(roles.intersection(tokens)) and
        any(t in versions or re.fullmatch(r"v?\d+", t) for t in tokens))


def evidence_links(body: str, source: Path) -> set[DocumentLink]:
    """Collect evidence destinations relative to the canonical source document.

    Include labeled evidence and the historical validation filenames used
    before explicit receipt fields were introduced.
    """
    return set(local_links(field(body, "Evidence"), source)) | {
            (path, fragment) for path, fragment in local_links(body, source)
            if any(word in path.stem.lower() for word in
                   ("validation", "evidence", "receipt", "test-results"))}


def inventory(path: Path, text: str, historical_ids: dict[str, str]) -> set[HistoryIdentity]:
    """Extract the protected identities from one canonical Git blob.

    Historical IDs reconcile legacy display names. The returned set also
    records completed parents and steps, and their evidence destinations.
    """
    text = _visible(text)
    if path == ARCHITECTURE:
        return {("section", fragment) for fragment in anchors(text)[0]}
    if path == REQUIREMENTS:
        records, _ = requirement_records(text, [])
        return {("requirement", key) for key in records} | {
            ("evidence", key, str(p), f) for key, block in records.items()
            for p, f in evidence_links(block, path)}
    entries: set[HistoryIdentity] = set()
    for key, task in checklist_tasks(text, [], historical_ids).items():
        entries.add(("task", key, task["id"]))
        if task["display_id"]:
            entries.add(("task display ID", key, task["display_id"]))
        if task["complete"]:
            entries.add(("completed", key))
        for p, f in evidence_links(task["body"], path):
            entries.add(("evidence", key, str(p), f))
        # Named steps keep their anchors; older unanchored completed steps keep their titles.
        previous = 0
        repeats: Counter[str] = Counter()
        for mark in TASK.finditer(task["body"]):
            preceding = task["body"][previous:mark.start()].rstrip().splitlines()
            previous = mark.end()
            if mark["indent"] and mark["state"].lower() == "x":
                marker = MARKER.fullmatch(preceding[-1].strip()) if preceding else None
                name = marker[1] if marker else mark["title"]
                repeats[name] += 1
                entries.add(("completed substep", key, name, repeats[name]))
    return entries


def successful_receipt(root: Path, path: Path, fragment: str, task: AcceptanceTask, prior_text: str = "") -> bool:
    """Check for a recorded pass for the specified official task.

    Markdown receipts must identify the task in the linked section. JSON
    receipts identify it by ID. When prior text is supplied, only an execution
    added since that version establishes acceptance of a revised task.
    """
    if not path.is_relative_to(FEATURES) or not (root / path).is_file():
        return False
    text = (root / path).read_text(encoding="utf-8")
    previous = recorded_outcomes(path, prior_text, fragment)
    if path.suffix == ".json":
        try:
            receipt = json.loads(text)
        except ValueError:
            return False
        return (isinstance(receipt, dict) and receipt.get("task") == task["id"] and
                isinstance(receipt.get("command"), str) and bool(receipt["command"].strip()) and
                type(receipt.get("exit_code")) is int and receipt["exit_code"] == 0 and
                receipt.get("outcome") == "passed" and bool(recorded_outcomes(path, text, fragment) - previous))
    if path.suffix != ".md" or not fragment:
        return False
    section = _evidence_section(_visible(text), fragment)
    # A receipt line records an executed command, exit status and observed result.
    # Merely naming a test, promising to run it or linking an unrelated pass is insufficient.
    if (CHECKLIST, task["anchor"]) not in set(local_links(section, path)):
        return False
    receipts = re.finditer(r"^Executed: `([^`\n]+)` +[—-] +exit 0 +[—-] +(.+)$", section, re.M)
    negative = r"\b(?:not (?:run|executed|passed)|unexecuted|[1-9]\d* (?:failed|failures)|0 tests? passed)\b"
    return any(result[0].strip() not in previous and result[1].strip() and not re.search(negative, result[2], re.I) and
               re.search(r"\b(?:passed|verified|matched|succeeded|OK)\b", result[2], re.I)
               for result in receipts)


def changed_record_errors(root: Path, before: dict[Path, str], current: dict[Path, str], historical_ids: dict[str, str]) -> list[str]:
    """Validate new and revised planning and acceptance records.

    Compare parsed canonical texts under the existing legacy ID mapping.
    Return diagnostics for missing contracts, owners, tests or evidence.
    """
    errors = []
    previous, _ = requirement_records(before[REQUIREMENTS], [])
    records, _ = requirement_records(current[REQUIREMENTS], [])
    for key, block in records.items():
        if previous.get(key) == block or lifecycle(block):
            continue
        links = set(local_links(active_fields(block), REQUIREMENTS))
        owners = [fragment for path, fragment in links if path == ARCHITECTURE and fragment]
        if not any((REQUIREMENTS, key) in set(local_links(
                _evidence_section(current[ARCHITECTURE], owner), ARCHITECTURE)) for owner in owners):
            errors.append(f"{key}: architecture section lacks a requirement backlink")
        if not any(p == CHECKLIST and f for p, f in links):
            errors.append(f"{key}: active delivery requires the official checklist")
        if key in previous and not field(block, "Revision"):
            errors.append(f"{key}: revised requirement needs revision and rationale")
    old_tasks = checklist_tasks(before[CHECKLIST], [], historical_ids)
    for key, task in checklist_tasks(current[CHECKLIST], [], historical_ids).items():
        block = task["body"]
        previous_task = old_tasks.get(key)
        newly_completed = task["complete"] and (previous_task is None or not previous_task["complete"])
        if (previous_task and previous_task["body"] == block) or (lifecycle(block) and not newly_completed):
            continue
        declared = DEPENDENCIES.search(block)
        if not declared or (not re.match(r"none\b", declared[1].strip(), re.I)
                            and not list(dependencies(block, CHECKLIST, CHECKLIST))):
            errors.append(f"{key}: declare prerequisites or Dependencies: none")
        for label in ("Implementation", "Tests"):
            value = field(block, label)
            located = any((root / p).is_file() and p not in CANONICAL for p, _ in
                          local_links(value, CHECKLIST))
            planned = (not task["complete"] and "planned" in value.casefold()
                       and re.search(r"`[\w./-]+\.[\w-]+`", value))
            if not located and not planned:
                errors.append(f"{key}: missing {label} file or planned locator")
        if not field(block, "Acceptance"):
            errors.append(f"{key}: missing acceptance criteria")
        if task["complete"]:
            receipts = local_links(field(block, "Evidence"), CHECKLIST)
            if not any(successful_receipt(root, p, f, {"id": task["id"], "anchor": key}) for p, f in receipts):
                errors.append(f"{key}: completion requires task-linked executed evidence")
    return errors


def functional_range_errors(root: Path, revision: str, historical_ids: dict[str, str]) -> list[str]:
    """Reconcile a functional change from the lead's pre-planning Git revision.

    Each changed requirement must lead to a changed architecture section and
    a changed official task. Return missing routes across the full range.
    """
    git(root, "merge-base", "--is-ancestor", revision, "HEAD")
    before = {p: _visible(git(root, "show", f"{revision}:{p}")) for p in CANONICAL}
    after = {p: _visible((root / p).read_text()) for p in CANONICAL}
    old_reqs, _ = requirement_records(before[REQUIREMENTS], [])
    new_reqs, _ = requirement_records(after[REQUIREMENTS], [])
    affected = {key for key, body in new_reqs.items() if old_reqs.get(key) != body}
    old_tasks = checklist_tasks(before[CHECKLIST], [], historical_ids)
    tasks = checklist_tasks(after[CHECKLIST], [], historical_ids)
    changed_tasks = {key for key, task in tasks.items() if key not in old_tasks or old_tasks[key]["body"] != task["body"]}
    if not affected or not changed_tasks:
        return ["Functional range lacks a changed architecture section, requirement and linked official task"]
    errors = []
    routed = set()
    for key in sorted(affected):
        links = set(local_links(new_reqs[key], REQUIREMENTS))
        changed_owner = any(p == ARCHITECTURE and f and
                            _evidence_section(before[p], f) != _evidence_section(after[p], f)
                            for p, f in links)
        paired = {f for p, f in links if p == CHECKLIST and f in changed_tasks and
                  (REQUIREMENTS, key) in set(local_links(tasks[f]["body"], CHECKLIST))}
        if not changed_owner or not paired:
            errors.append(f"{key}: functional change lacks a changed architecture section and linked official task")
        routed.update(paired)
    for key in sorted(changed_tasks - routed):
        errors.append(f"{key}: changed task lacks a revised governing requirement")
    for key in sorted(routed):
        task = tasks[key]
        if not task["complete"] or lifecycle(task["body"]):
            continue
        for path, fragment in local_links(field(task["body"], "Evidence"), CHECKLIST):
            prior = ""
            if git(root, "ls-tree", revision, "--", path):
                prior = git(root, "show", f"{revision}:{path}")
            if successful_receipt(root, path, fragment, {"id": task["id"], "anchor": key}, prior):
                break
        else:
            errors.append(f"{key}: functional acceptance lacks a new passing execution receipt")
    return errors


def recorded_outcomes(path: Path, text: str, fragment: str) -> set[str]:
    """Read explicit execution results in the historical receipt format.

    Markdown may append further executions under the same evidence anchor.
    A structured JSON result can be followed by linking a new receipt file.
    """
    if path.suffix == ".md":
        section = _evidence_section(_visible(text), fragment)
        return {line.strip() for line in section.splitlines() if line.startswith("Executed: `")}
    try:
        record = json.loads(text)
    except ValueError:
        return set()
    fields = ("task", "command", "exit_code", "outcome")
    if isinstance(record, dict) and all(key in record for key in fields):
        return {json.dumps([record[key] for key in fields] + [record.get("revision")])}
    return set()


def receipt_history_errors(root: Path, baseline: str, evidence: Iterable[HistoryIdentity]) -> list[str]:
    """Detect overwriting a recorded result behind a preserved evidence link.

    Inspect changed feature receipts and their integrated versions. Legacy
    narrative evidence stays under the existing scoped validation checks.
    """
    changed = set(git(root, "log", "--first-parent", "--format=", "--name-only",
                      f"{baseline}..HEAD", "--", FEATURES).splitlines())
    changed.update(git(root, "diff", "--name-only", baseline, "--", FEATURES).splitlines())
    receipts: dict[Path, set[str]] = {}
    for item in evidence:
        if item[0] == "evidence" and isinstance(item[2], str) and item[2] in changed:
            path = Path(item[2])
            if path.suffix in (".md", ".json") and isinstance(item[3], str):
                receipts.setdefault(path, set()).add(item[3])
    errors = []
    for path, fragments in receipts.items():
        current = (root / path).read_text(encoding="utf-8") if (root / path).is_file() else ""
        revisions = [baseline, *git(root, "log", "--first-parent", "--format=%H",
                                    f"{baseline}..HEAD", "--", path).splitlines()]
        expected: dict[str, set[str]] = {key: set() for key in fragments}
        for revision in revisions:
            if git(root, "ls-tree", revision, "--", path):
                prior = git(root, "show", f"{revision}:{path}")
                for key in fragments:
                    expected[key].update(recorded_outcomes(path, prior, key))
        for key in fragments:
            if expected[key] - recorded_outcomes(path, current, key):
                errors.append(f"{path}#{key}: removed historical execution result")
    return errors


def history_errors(root: Path, files: Iterable[str | Path], baseline: str = BASELINE, functional_base: str | None = None) -> list[str]:
    """Report lost records and unsupported new acceptance in the working tree.

    Read the adoption baseline and first-parent ARC revisions. Include
    tracked and nonignored untracked filenames. An optional functional base
    additionally verifies one declared delivery across its planning commits.
    """
    errors = []
    try:
        backfill = json.loads((root / BACKFILL).read_text()) if (root / BACKFILL).is_file() else {}
        _, historical_ids, _ = historical_routes(backfill)
        git(root, "merge-base", "--is-ancestor", baseline, "HEAD")
        if functional_base:
            errors.extend(functional_range_errors(root, functional_base, historical_ids))
        original_files = git(root, "ls-tree", "-r", "--name-only", "-z", baseline).split("\0")
        extra = set(files) - set(original_files)
        for path in sorted(extra):
            if competing_document(path):
                errors.append(f"{path}: new parallel ARC document name; use the original records")
        revisions = [baseline, *git(root, "log", "--first-parent", "--format=%H",
                                    f"{baseline}..HEAD", "--", *CANONICAL).splitlines()]

        expected: dict[Path, set[HistoryIdentity]] = {path: set() for path in CANONICAL}
        seen_blobs = set()
        for revision in revisions:
            for entry in git(root, "ls-tree", revision, "--", *CANONICAL).splitlines():
                metadata, name = entry.split("\t", 1)
                path = Path(name)
                blob = metadata.split()[-1]
                if (path, blob) not in seen_blobs:
                    expected[path].update(inventory(path, git(root, "cat-file", "blob", blob), historical_ids))
                    seen_blobs.add((path, blob))
        original = {p: _visible(git(root, "show", f"{baseline}:{p}")) for p in CANONICAL}
        working = {p: _visible((root / p).read_text()) for p in CANONICAL}
        errors.extend(changed_record_errors(root, original, working, historical_ids))
        errors.extend(receipt_history_errors(root, baseline, expected[CHECKLIST] | expected[REQUIREMENTS]))
        for path in CANONICAL:
            current = inventory(path, working[path], historical_ids)
            for lost in sorted(expected[path] - current):
                errors.append(f"{path}: removed historical {lost[0]}: " +
                              " ".join(str(part) for part in lost[1:]))
    except (OSError, subprocess.CalledProcessError) as error:
        errors.append(f"Cannot verify original ARC history from {baseline}: {error}")
    return errors
