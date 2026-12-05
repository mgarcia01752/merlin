# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Check structural routes between the current canonical requirements and checklist."""
from __future__ import annotations
from collections.abc import Callable, Iterable, Iterator, Sequence
from audit_types import ChecklistTask, DocumentLink, JsonRecord, JsonValue
from functools import lru_cache
import json
from pathlib import Path
import posixpath
import re
from urllib.parse import unquote, urlsplit

from feature_documentation import LINK, _slug, _visible, anchors, dependency_errors
from integration_traceability import ARCHITECTURE as ARCHITECTURE, CHECKLIST as CHECKLIST, REQUIREMENTS as REQUIREMENTS

BACKFILL = Path("docs/development/features/downstream-requirements/traceability.json")
REVIEW = Path("docs/development/checklist-review.md")
UI = Path("docs/development/ui-checklist.md")
# Match whole checkbox lines. “  - [x] Verify” yields indent, state and visible title.
TASK = re.compile(r"^(?P<indent> *)- \[(?P<state>[ xX])\] (?P<title>.+)$", re.MULTILINE)

# Extract the exact quoted ID from an empty HTML anchor such as <a id="task-a"></a>.
MARKER = re.compile(r"""<a\s+(?:id|name)=["']([^"']+)["']></a>""")

# Extract the title of an ATX heading line, e.g. “### Signal” yields “Signal”.
HEADING = re.compile(r"^#{1,6}\s+(.+)$", re.MULTILINE)

# Read stable uppercase names, e.g. REQ-A-01. Lowercase prose cannot supply a definition.
IDENTIFIER = re.compile(r"[A-Z][A-Z0-9]+(?:-[A-Z0-9]+)+")

# Find a whole disposition or next-action word, e.g. “Pending install verification”.
OPEN_WORD = re.compile(
    r"\b(?:open|pending|partial|blocked|deferred|unvalidated|superseded|historical|"
    r"implemented|awaiting|remaining|planned|finish|verify|reconcile|capture)\b", re.I
)

# Find an outcome verb such as “verified” in the cited local evidence, ignoring case.
OBSERVED = re.compile(
    r"\b(?:passed|passes|passing|tested|accepted|verified|validated|reopened|observed|recorded|"
    r"matched|executed|reviewed)\b", re.I
)

# Recognize a documented disposition, e.g. “historical reference” or “evidence gap”.
GAP_WORD = re.compile(
    r"\b(?:evidence gap|coverage gap|traceability gap|historical references?|"
    r"design[ -]only|retired|superseded)\b", re.I
)
FEATURES = Path("docs/development/features")


def local_links(text: str, source: Path) -> Iterator[DocumentLink]:
    """Yield repository-relative paths and fragments without accepting external URLs."""
    for match in LINK.finditer(text):
        if match[0].startswith("!"):
            continue
        url = urlsplit(match[2].strip("<>"))
        target = unquote(url.path)
        if url.scheme or url.netloc or target.startswith("/"):
            continue
        path = source
        if target:
            path = Path(posixpath.normpath(source.parent / target))
            if path.is_relative_to(".."):
                continue
        yield path, unquote(url.fragment)


def requirement_records(text: str, errors: list[str]) -> tuple[dict[str, str], dict[str, tuple[str, ...]]]:
    """Read definitions, grouped aliases and supplemental routing rows from canonical Markdown."""
    records, aliases, supplemental = {}, {}, []
    lines = text.splitlines()
    start = None
    active: list[str] = []
    retired_group = ""
    for index, line in enumerate(lines + ["# End"]):
        markers = MARKER.findall(line)
        heading = HEADING.fullmatch(line)
        if markers or heading:
            if active:
                block = "\n".join(lines[start:index])
                for identifier in active:
                    records[identifier] = block
            active = []
            if heading:
                retired_group = ""
            start = index
        if markers:

            # Navigation anchors are not requirements. Stable IDs are named in the definition.
            names = IDENTIFIER.findall(MARKER.sub("", line))
            if not names and index + 1 < len(lines):
                names = IDENTIFIER.findall(lines[index + 1])
            identifiers = {name.lower() for name in names}
            identifiers.update(f"ds-{name.lower()}" for name in names)
            active = [marker for marker in markers if marker in identifiers]
            for marker in set(markers) - set(active):
                if marker.startswith(("ds-", "req-")):
                    errors.append(f"{marker}: canonical anchor has no matching requirement ID")
            for marker in active:
                if marker in records:
                    errors.append(f"{marker}: duplicate canonical requirement definition")
                aliases[marker] = tuple(active)
            if not active and index + 1 < len(lines):
                note = lines[index + 1]
                if GAP_WORD.search(note) and list(local_links(note, REQUIREMENTS)):
                    retired_group = note
            if active and retired_group:

                # The retired IUC IDs form one contiguous list beneath their source/disposition.
                if re.fullmatch(r"(?:[A-Z0-9-]+[ .·]*)+", MARKER.sub("", line)):
                    records.update((marker, line + "\n" + retired_group) for marker in active)
                    active = []
                else:
                    retired_group = ""
            if line.startswith("|"):
                records.update((marker, line) for marker in active)
                active = []
        elif heading and IDENTIFIER.fullmatch(heading[1]):
            identifier = heading[1].lower()
            if identifier in records:
                errors.append(f"{identifier}: duplicate canonical requirement definition")
            active = [identifier]

        # Detect an unanchored row or list definition, e.g. “- REQ-A: missing owner”.
        elif re.match(r"^(?:\|\s*|- )(?:(?:\*\*)?REQ-[A-Z0-9-]+(?:\*\*)?)\s*[:|]", line):
            if index == 0 or not MARKER.fullmatch(lines[index - 1].strip()):
                errors.append(f"Requirement definition lacks a stable anchor: {line[:75]}")
        if line.startswith("| ["):
            first_column = line.split("|", 2)[1]
            for path, fragment in local_links(first_column, REQUIREMENTS):
                if path == REQUIREMENTS and fragment:
                    supplemental.append((fragment, line))
    for fragment, row in supplemental:
        for alias in aliases.get(fragment, (fragment,)):
            if alias in records:
                records[alias] += "\n" + row
    return records, aliases


def checklist_tasks(text: str, errors: list[str], historical_ids: dict[str, str]) -> dict[str, ChecklistTask]:
    """Separate official parent blocks and nested steps; reject dangling steps or reused identities."""
    parents: dict[str, ChecklistTask] = {}
    starts: dict[str, int] = {}
    displayed = {}
    owner = None
    previous_end = 0
    for match in TASK.finditer(text):
        preceding = text[previous_end:match.start()]
        prior_lines = preceding.rstrip().splitlines()
        adjacent = MARKER.fullmatch(prior_lines[-1].strip()) if prior_lines else None
        previous_end = match.end()
        if HEADING.search(preceding):
            owner = None
        if match["indent"]:
            if owner is None:
                errors.append(f"Nested checklist step lacks a parent: {match['title'][:60]}")
            elif match["state"] == " ":
                if parents[owner]["complete"]:
                    errors.append(f"{owner}: completed parent has an unchecked nested step")
                child_anchor = adjacent[1] if adjacent else ""
                parents[owner]["open_children"].append((child_anchor, match["title"]))
            continue
        owner = None
        if not adjacent:
            errors.append(f"Official checklist lacks an adjacent stable anchor: {match['title'][:60]}")
            continue
        anchor = adjacent[1]
        title = match["title"].removeprefix("**")
        identity = IDENTIFIER.match(title)

        # A handful of old tasks reused a display label. The frozen mapping gives
        # them distinct canonical identities without renaming accepted history.
        identifier = historical_ids.get(anchor, identity[0] if identity else anchor)
        if not identity and anchor not in historical_ids:
            errors.append(f"{anchor}: official task lacks a stable identifier")
        if anchor in parents or identifier in displayed:
            errors.append(f"{anchor}: duplicate official task {identifier}")
        displayed[identifier] = anchor
        owner = anchor
        starts[anchor] = match.start()
        parents[anchor] = {
            "complete": match["state"].lower() == "x",
            "body": "",
            "id": identifier,
            "display_id": identity[0] if identity else None,
            "open_children": [],
        }
    next_start = len(text)
    for anchor, task in reversed(parents.items()):
        start = starts[anchor]

        # Evidence and requirements under a subsequent section belong to that section.
        heading = HEADING.search(text, start, next_start)
        end = heading.start() if heading else next_start
        lines = text[start:end].rstrip().splitlines()
        while lines and (not lines[-1].strip() or MARKER.fullmatch(lines[-1].strip())):
            lines.pop()
        task["body"] = "\n".join(lines)
        next_start = start
    return parents


def current_rows(text: str) -> list[str]:
    """Return only current review rows; previous audits and reference lists cannot close a gap."""

    # Select the current H2 section; older audits use the same task links.
    current = re.search(r"^## Current checklist reconciliation\s*$", text, re.M)
    if not current:
        return []

    # Stop at the next H2 while preserving the current section’s H3 subsections.
    following = re.search(r"^##\s", text[current.end():], re.M)
    end = current.end() + following.start() if following else len(text)
    return text[current.end():end].splitlines()


def recorded_gap(block: str, links: Iterable[DocumentLink], root: Path) -> bool:
    """Require a named gap and its resolving local record, or explicit missing evidence details."""
    if not GAP_WORD.search(block):
        return False
    for path, _ in links:
        if path.suffix == ".md" and path not in (ARCHITECTURE, REQUIREMENTS, CHECKLIST):
            if (root / path).is_file():
                return True

    # Permit “evidence gap: missing target log” when a record is unavailable.
    return bool(re.search(r"(?:evidence|coverage|traceability) gap:\s+[A-Za-z].*?\S", block, re.I))


def historical_routes(backfill: JsonRecord) -> tuple[dict[str, JsonRecord], dict[str, str], dict[str, set[str]]]:
    """Resolve original requirement routes and the official tasks they actually own."""
    historic: dict[str, JsonRecord] = {}
    identities: dict[str, str] = {}
    task_routes: dict[str, set[str]] = {}
    routes = backfill.get("routes", {})
    if not isinstance(routes, dict):
        raise ValueError("Historical routes must be a mapping")
    for rows in backfill.values():
        if not isinstance(rows, list):
            continue
        for row in rows:
            if not isinstance(row, dict) or "anchor" not in row or "route" not in row:
                continue
            anchor, route_key = row["anchor"], row["route"]
            if not isinstance(anchor, str) or not isinstance(route_key, str):
                raise ValueError("Historical requirement and route identifiers must be strings")
            route = routes.get(route_key, {})
            if not isinstance(route, dict):
                raise ValueError(f"Historical route {route_key} must be a mapping")
            historic[anchor] = route
            details = row.get("tasks", [])
            if not isinstance(details, list):
                raise ValueError(f"Historical tasks for {anchor} must be a list")
            for detail in details:
                if isinstance(detail, dict) and detail.get("path") == str(CHECKLIST):
                    task_anchor, requirement_id = detail["anchor"], row["id"]
                    if not isinstance(task_anchor, str) or not isinstance(requirement_id, str):
                        raise ValueError(f"Invalid checklist identity for {anchor}")
                    identities[task_anchor] = requirement_id
                    task_routes.setdefault(task_anchor, set()).add(anchor)
    return historic, identities, task_routes


def historical_evidence(route: JsonRecord) -> bool:
    """Admit an existing evidence gap or the retained owner/test/record route."""
    if route.get("gap"):
        return True
    owners = route.get("owners")
    if not isinstance(owners, list) or not owners or not route.get("records"):
        return False
    design_only = all(isinstance(owner, str) and Path(owner).suffix == ".md" for owner in owners)
    return bool(route.get("tests")) or design_only


def _evidence_section(text: str, fragment: str) -> str:
    """Extract an explicitly linked table row, anchor block or full heading subtree."""
    if not fragment:
        return text
    lines = text.splitlines()
    seen: dict[str, int] = {}
    for index, line in enumerate(lines):
        heading = HEADING.fullmatch(line)
        if heading:
            slug = _slug(heading[1])
            count = seen.get(slug, 0)
            seen[slug] = count + 1
            if count:
                slug = f"{slug}-{count}"
            if slug == fragment:
                break
        if fragment in MARKER.findall(line):
            if line.lstrip().startswith("|"):
                return line
            # A bare <a id="receipt"></a> may label the heading on the next line.
            if MARKER.fullmatch(line.strip()):
                while index + 1 < len(lines) and not lines[index + 1].strip():
                    index += 1
                if index + 1 < len(lines) and HEADING.fullmatch(lines[index + 1]):
                    index += 1
            break
    else:
        return ""
    heading = HEADING.fullmatch(lines[index])
    depth = len(lines[index].split()[0]) if heading else None
    for end in range(index + 1, len(lines)):
        line = lines[end]
        if HEADING.fullmatch(line) and (depth is None or len(line.split()[0]) <= depth):
            return "\n".join(lines[index:end])
        if depth is None and MARKER.search(line):
            return "\n".join(lines[index:end])
    return "\n".join(lines[index:])


def _observed_json(value: JsonValue) -> bool:
    """Recognize recorded outcomes in structured receipts, including nested test results."""
    if isinstance(value, list):
        return any(_observed_json(item) for item in value)
    if not isinstance(value, dict):
        return False
    for key, item in value.items():
        if key in ("passed", "success") and item is True:
            return True
        if key in ("observed_result", "outcome", "result", "status") and isinstance(item, str):
            if item.lower() in ("pass", "ok", "success") or OBSERVED.search(item):
                return True
        if isinstance(item, (dict, list)) and _observed_json(item):
            return True
    return False


def task_evidence(root: Path, task: ChecklistTask, links: Iterable[DocumentLink], read: Callable[[Path], str]) -> bool:
    """Find an observed local feature record or an inline receipt with its real artifact."""
    inline = OBSERVED.search(task["body"])
    for path, fragment in links:
        if not (root / path).is_file():
            continue
        if path.is_relative_to(FEATURES):
            if path.suffix == ".md" and OBSERVED.search(_evidence_section(read(path), fragment)):
                return True
            receipt_name = any(word in path.stem.lower() for word in ("evidence", "validation", "receipt"))
            if path.suffix == ".json" and receipt_name:
                try:
                    receipt = json.loads(read(path))
                except ValueError:
                    continue
                if _observed_json(receipt):
                    return True
        source_or_artifact = path.suffix in (".png", ".rs", ".qml", ".py")
        if inline and (source_or_artifact or path.is_relative_to(Path("skills"))):
            return True
    return False


def disposition_errors(anchor: str, task: ChecklistTask, rows: Sequence[tuple[str, set[DocumentLink]]]) -> list[str]:
    """Require an outstanding parent or child to have an identified current disposition."""
    dispositions = [row for row, links in rows if (CHECKLIST, anchor) in links]
    errors = []
    if not dispositions:
        errors.append(f"{anchor}: open task has no current disposition")
    for child_anchor, title in task["open_children"]:

        # A single unnumbered legacy step can be addressed as the parent's substep.
        if len(task["open_children"]) == 1 and any(
            re.search(r"\b(?:substep|nested step|child)\b", row, re.I) for row in dispositions
        ):
            continue
        named = any(title.casefold().rstrip(".") in row.casefold() for row in dispositions)
        linked = child_anchor and any((CHECKLIST, child_anchor) in links for _, links in rows)
        if not named and not linked:
            errors.append(f"{anchor}: unchecked nested step lacks a current disposition: {title[:60]}")
    return errors


# Match dependency clauses in old task prose as well as labeled fields.
DEPENDENCIES = re.compile(r"\b(?:dependencies:|prerequisites:|depends on:?)\**[ \t]*([^\n]+(?:(?<=,)\n[ \t]+[^\n]+)*)", re.I)
LIFECYCLE = re.compile(r"\b(?:lifecycle|status):\**[ \t]*\**(deprecated|superseded|removed from active implementation|deferred)\b", re.I)
RETIRED = {"deprecated", "superseded", "removed from active implementation"}


def field(block: str, name: str) -> str:
    """Read a field from a Markdown table cell or a single checklist line.

    A blank field or an unresolved placeholder yields an empty string.
    """
    # In 'Reason: replaced; Change: review', group 1 ends before the semicolon.
    match = re.search(rf"\b{re.escape(name)}:\**[ \t]*([^|;\n]+)", block, re.I)
    value = match[1].strip().rstrip(".") if match else ""
    return "" if value.casefold() in ("tbd", "todo", "n/a", "none") else value


def active_fields(body: str) -> str:
    """Return the fields that establish current delivery and ownership.

    A Historical: or Historical references: field retains its links in
    Markdown and the preservation audit without creating active dependencies.
    """
    return re.sub(r"\bHistorical(?: references?)?:\**[^|;\n]*", "", body, flags=re.I)


def lifecycle(block: str) -> str:
    """Read lifecycle metadata from a canonical Markdown record.

    An empty result indicates an ordinary record. The pre-existing IUC
    retirement convention supplies its shared historical disposition.
    """
    match = LIFECYCLE.search(block)
    if match:
        return match[1].casefold()
    if "They remain historical references." in block and "retired-baseline.md" in block:
        return "superseded"
    return ""


def dependencies(block: str, source: Path, destination: Path) -> Iterator[str]:
    """Yield declared prerequisites from labeled fields in a canonical record.

    Resolve local fragments relative to source. Expose incorrect destinations
    and unknown IDs to the same graph validator as valid prerequisites.
    """
    for match in DEPENDENCIES.finditer(block):
        # Stop before the next prose sentence, preserving full Markdown link destinations.
        clause = re.split(r"\.\s+|[;|]|\s+·\s+", match[1], maxsplit=1)[0]
        for link in LINK.finditer(clause):
            refs = list(local_links(link[0], source))
            if refs and refs[0][0] == destination and refs[0][1]:
                yield refs[0][1]
            else:
                yield link[2]
        yield from IDENTIFIER.findall(LINK.sub("", clause))


def governance_errors(records: dict[str, str], tasks: dict[str, ChecklistTask], architecture: str) -> list[str]:
    """Return diagnostics for the lifecycle and dependencies of canonical records.

    Requirements and tasks are parsed mappings. The architecture text supplies
    section owners and lifecycle entries for checking active references.
    """
    errors = []
    blocks = {CHECKLIST: {k: t["body"] for k, t in tasks.items()}, REQUIREMENTS: records}
    arch_sections = anchors(architecture)[0]
    arch_records = {}
    # An architecture disposition belongs to its own heading, never to a parent subtree.
    headings = list(HEADING.finditer(architecture))
    slug_counts: dict[str, int] = {}
    for index, heading in enumerate(headings):
        slug = _slug(heading[1])
        occurrence = slug_counts.get(slug, 0)
        slug_counts[slug] = occurrence + 1
        key = f"{slug}-{occurrence}" if occurrence else slug
        end = headings[index + 1].start() if index + 1 < len(headings) else len(architecture)
        section = architecture[heading.start():end]
        if LIFECYCLE.search(section):
            arch_records[key] = section
            preceding = architecture[:heading.start()].rstrip().splitlines()
            marker = MARKER.fullmatch(preceding[-1].strip()) if preceding else None
            if marker:
                arch_records[marker[1]] = section
    blocks[ARCHITECTURE] = arch_records
    destinations = {CHECKLIST: tasks.keys(), REQUIREMENTS: records.keys(), ARCHITECTURE: arch_sections}
    states = {path: {k: lifecycle(body) for k, body in mapping.items()}
              for path, mapping in blocks.items()}
    for path, mapping in blocks.items():
        successors: dict[str, set[str]] = {key: set() for key in destinations[path]}
        for key, body in mapping.items():
            if not LIFECYCLE.search(body):
                continue
            status = states[path][key]
            if not field(body, "Reason") or not field(body, "Change"):
                errors.append(f"{key}: {status} requires a reason and change reference")
            successor = field(body, "Successor")
            if successor:
                targets = list(local_links(successor, path))
                if len(targets) != 1 or targets[0][0] != path or targets[0][1] == key or targets[0][1] not in destinations[path]:
                    errors.append(f"{key}: invalid successor")
                else:
                    successors[key].add(targets[0][1])
            elif status == "superseded" or not field(body, "Disposition"):
                errors.append(f"{key}: {status} needs a successor or explicit disposition")
        errors.extend(f"{path}: successor {error}" for error in dependency_errors(successors))

    graph = {}
    by_id = {task["id"]: key for key, task in tasks.items()}
    for key, task in tasks.items():
        body = active_fields(task["body"])
        refs = dependencies(body, CHECKLIST, CHECKLIST)
        graph[key] = {by_id.get(ref, ref) for ref in refs}
        if states[CHECKLIST][key] in RETIRED:
            continue
        for target in graph[key]:
            if states[CHECKLIST].get(target) in RETIRED:
                errors.append(f"{key}: active dependency on retired task {target}")
        for path, target in local_links(body, CHECKLIST):
            if path in (REQUIREMENTS, ARCHITECTURE) and states[path].get(target) in RETIRED:
                errors.append(f"{key}: active task uses retired owner {target}")
    errors.extend(dependency_errors(graph))
    for key, body in records.items():
        if states[REQUIREMENTS][key] in RETIRED:
            continue
        body = active_fields(body)
        for ref in dependencies(body, REQUIREMENTS, REQUIREMENTS):
            target = ref if ref in records else ref.lower()
            if target not in records or states[REQUIREMENTS][target] in RETIRED:
                errors.append(f"{key}: invalid or retired requirement dependency {ref}")
        for path, target in local_links(body, REQUIREMENTS):
            if path in (CHECKLIST, ARCHITECTURE) and states[path].get(target) in RETIRED:
                errors.append(f"{key}: active requirement uses retired owner {target}")
    return errors


def audit(root: Path) -> list[str]:
    """Return structural diagnostics for current delivery routes, evidence and open dispositions.

    Runtime and numerical results remain with the existing acceptance gates. The original
    backfill and detailed UI checklist retain their recorded historical scopes.
    """
    errors = []

    @lru_cache(maxsize=None)
    def read(path: Path) -> str:
        """Read the required repository document for the traceability audit."""
        file = root / path
        return _visible(file.read_text(encoding="utf-8")) if file.is_file() else ""

    @lru_cache(maxsize=None)
    def fragments(path: Path) -> set[str]:
        """Index the anchors exposed by the referenced document."""
        return anchors(read(path))[0]

    for path in (ARCHITECTURE, REQUIREMENTS, CHECKLIST):
        if not (root / path).is_file():
            errors.append(f"{path}: missing canonical document")
        for identifier in anchors(read(path))[1]:
            errors.append(f"{path}: duplicate canonical anchor {identifier}")
    records, aliases = requirement_records(read(REQUIREMENTS), errors)
    if not records:
        errors.append("No canonical requirements found")

    # An anchor above a checkbox identifies a historical detailed task; a heading alone does not.
    detail_tasks = set(re.findall(MARKER.pattern + r"\s*\n *- \[[ xX]\]", read(UI)))
    review = [(row, set(local_links(row, REVIEW))) for row in current_rows(read(REVIEW))
              if OPEN_WORD.search(row)]
    backfill = json.loads(read(BACKFILL)) if (root / BACKFILL).is_file() else {}
    historic, historical_ids, task_routes = historical_routes(backfill)
    tasks = checklist_tasks(read(CHECKLIST), errors, historical_ids)
    if not tasks:
        errors.append("No official checklist tasks found")

    errors.extend(governance_errors(records, tasks, read(ARCHITECTURE)))
    requirement_links = {key: set(local_links(active_fields(block), REQUIREMENTS)) for key, block in records.items()}
    requirements_by_task = {}
    for anchor, task in tasks.items():
        links = set(local_links(active_fields(task["body"]), CHECKLIST))
        cited = {target for path, target in links if path == REQUIREMENTS and target}
        for target in sorted(cited - fragments(REQUIREMENTS)):
            errors.append(f"{anchor}: unknown canonical requirement {target}")
        references = cited & records.keys()
        requirements_by_task[anchor] = references
        if not references:
            errors.append(f"{anchor}: missing canonical requirement")
        for key in sorted(references):
            if (CHECKLIST, anchor) not in requirement_links[key]:
                errors.append(f"{anchor}: missing reverse task link from {key}")
        routes = [historic[key] for key in references & task_routes.get(anchor, set())]
        owns_architecture = any(path == ARCHITECTURE and fragment in fragments(ARCHITECTURE)
                                for path, fragment in links)
        if not owns_architecture and not any(route.get("architecture") for route in routes):
            errors.append(f"{anchor}: missing architecture owner")
        if not task["complete"] and lifecycle(task["body"]):
            continue
        if not task["complete"]:
            errors.extend(disposition_errors(anchor, task, review))
        elif not any(historical_evidence(route) for route in routes):
            if not task_evidence(root, task, local_links(task["body"], CHECKLIST), read):
                errors.append(f"{anchor}: completed task lacks linked validation evidence or a historical evidence gap")

    for key, block in records.items():
        links = requirement_links[key]
        has_architecture = any(path == ARCHITECTURE and fragment in fragments(ARCHITECTURE)
                               for path, fragment in links)
        gap = recorded_gap(block, links, root) or bool(lifecycle(block))
        if not has_architecture and not historic.get(key, {}).get("architecture") and not gap:
            errors.append(f"{key}: requirement lacks an architecture or documented gap")
        delivered = {target for path, target in links if path == CHECKLIST and target in tasks}
        detailed = any(path == UI and target in detail_tasks for path, target in links)
        if key not in historic:
            for task_anchor in sorted(delivered):
                if not requirements_by_task[task_anchor].intersection(aliases.get(key, (key,))):
                    errors.append(f"{key}: delivery task {task_anchor} lacks a reverse requirement link")
        if not delivered and not detailed and not gap:
            errors.append(f"{key}: requirement lacks a delivery task or documented disposition")
    return errors
