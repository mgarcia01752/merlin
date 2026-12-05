#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Inventory missing annotations, declaration docstrings and imprecise annotations in authored Python."""
from __future__ import annotations

import argparse
import ast
from collections import Counter
from collections.abc import Iterator
from dataclasses import dataclass
import os
from pathlib import Path
import subprocess
from typing import Literal, TypeAlias

# Built-in container names and their typing-module spellings.
COLLECTIONS = frozenset({"dict", "list", "tuple", "set", "Dict", "List", "Tuple", "Set"})
# Supported declarations with signatures, including async coroutines and async generators.
Function: TypeAlias = ast.FunctionDef | ast.AsyncFunctionDef
# Categories emitted by the inventory for subsequent semantic review.
FindingKind: TypeAlias = Literal[
    "docstring", "type definition", "parameter", "return",
    "bare collection", "anonymous nested list", "Any", "export layout",
]
ROOT = Path(__file__).resolve().parents[2]


@dataclass(frozen=True)
class Finding:
    """One source-level typing or documentation gap at an original line number."""

    line: int
    name: str
    kind: FindingKind


def spelling(node: ast.expr) -> str | None:
    """Return a local or module-qualified annotation's final name."""
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return node.attr
    return None


def annotation_gaps(annotation: ast.expr, name: str, *, list_depth: int = 0) -> Iterator[Finding]:
    """Find imprecise annotations, keeping list depth through unions and quoted types."""
    if isinstance(annotation, ast.Subscript):
        base = spelling(annotation.value)
        if base == "Literal":
            return
        if base == "Annotated" and isinstance(annotation.slice, ast.Tuple):
            yield from annotation_gaps(annotation.slice.elts[0], name, list_depth=list_depth)
            return
        if base in {"list", "List"}:
            if list_depth == 1:
                yield Finding(annotation.lineno, name, "anonymous nested list")
            list_depth += 1
        elif base not in {"Optional", "Union"}:
            list_depth = 0
        yield from annotation_gaps(annotation.slice, name, list_depth=list_depth)
        return
    if isinstance(annotation, ast.Constant) and isinstance(annotation.value, str):
        forward = ast.parse(annotation.value, mode="eval").body
        ast.increment_lineno(forward, annotation.lineno - 1)
        yield from annotation_gaps(forward, name, list_depth=list_depth)
        return
    if isinstance(annotation, (ast.Name, ast.Attribute)):
        identifier = spelling(annotation)
        if identifier in COLLECTIONS:
            yield Finding(annotation.lineno, name, "bare collection")
        elif identifier == "Any":
            yield Finding(annotation.lineno, name, "Any")
        return
    for child in ast.iter_child_nodes(annotation):
        if isinstance(child, ast.expr):
            yield from annotation_gaps(child, name, list_depth=list_depth)


def inspect_function(node: Function, name: str, receiver: ast.arg | None) -> Iterator[Finding]:
    """Inspect every parameter and return annotation, excluding the inferred method receiver."""
    arguments = node.args
    for arg in (*arguments.posonlyargs, *arguments.args, *arguments.kwonlyargs, arguments.vararg, arguments.kwarg):
        if arg is None or arg is receiver:
            continue
        if arg.annotation is None:
            yield Finding(arg.lineno, f"{name}.{arg.arg}", "parameter")
        else:
            yield from annotation_gaps(arg.annotation, f"{name}.{arg.arg}")
    if node.returns is None:
        yield Finding(node.lineno, name, "return")
    else:
        yield from annotation_gaps(node.returns, name)


def export_layout(module: ast.Module) -> Iterator[Finding]:
    """Identify crowded literal export lists without importing a native extension."""
    for node in module.body:
        if (isinstance(node, ast.Assign) and isinstance(node.value, (ast.List, ast.Tuple))
                and any(isinstance(target, ast.Name) and target.id == "__all__" for target in node.targets)):
            literal_lines = (element.lineno for element in node.value.elts if isinstance(element, ast.Constant))
            for line, count in Counter(literal_lines).items():
                if count > 2:
                    yield Finding(line, "__all__", "export layout")


def inspect_source(source: str, *, stub: bool) -> Iterator[Finding]:
    """Inspect source without importing it. Stubs share runtime documentation with their owner."""
    tree = ast.parse(source)
    yield from export_layout(tree)
    lines = source.splitlines()
    parents = {child: parent for parent in ast.walk(tree) for child in ast.iter_child_nodes(parent)}
    def qualified(node: ast.AST) -> str:
        """Identify a declaration by its enclosing functions and classes."""
        names = []
        current: ast.AST | None = node
        while current is not None:
            if isinstance(current, (ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
                names.append(current.name)
            current = parents.get(current)
        return ".".join(reversed(names)) or "<module>"

    for node in ast.walk(tree):
        if isinstance(node, (ast.Assign, ast.AnnAssign)):
            named_type = isinstance(node.value, ast.Call) and spelling(node.value.func) == "NewType"
            alias = isinstance(node, ast.AnnAssign) and spelling(node.annotation) == "TypeAlias"
            if named_type or alias:
                preceding = lines[node.lineno - 2].strip() if node.lineno > 1 else ""
                if not preceding.startswith("#") or not preceding.lstrip("#: ").strip():
                    target_node = node.target if isinstance(node, ast.AnnAssign) else node.targets[0]
                    yield Finding(node.lineno, ast.unparse(target_node), "type definition")
        if isinstance(node, (ast.Module, ast.ClassDef, ast.FunctionDef, ast.AsyncFunctionDef)):
            if not stub and not (ast.get_docstring(node) or "").strip():
                yield Finding(getattr(node, "lineno", 1), qualified(node), "docstring")
        if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
            positional = [*node.args.posonlyargs, *node.args.args]
            is_method = isinstance(parents.get(node), ast.ClassDef)
            is_static = any(isinstance(decorator, ast.Name) and decorator.id == "staticmethod"
                            for decorator in node.decorator_list)
            receiver = positional[0] if positional and is_method and not is_static else None
            yield from inspect_function(node, qualified(node), receiver)
        elif isinstance(node, ast.AnnAssign):
            target = ast.unparse(node.target)
            owner = qualified(node)
            name = target if owner == "<module>" else f"{owner}.{target}"
            yield from annotation_gaps(node.annotation, name)
            if spelling(node.annotation) == "TypeAlias" and node.value is not None:
                yield from annotation_gaps(node.value, name)


def python_sources(root: Path) -> list[Path]:
    """Discover first-party Python and stub files, including new files permitted by Git ignores."""
    output = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--",
         "*.py", "*.pyi", ":(exclude)third-party/**"], cwd=root,
    )
    paths = {root / os.fsdecode(name) for name in output.split(b"\0") if name}
    return sorted(path for path in paths if path.is_file())


def introduced_findings(path: Path, previous: str | None) -> Iterator[Finding]:
    """Return new findings by owner and category while allowing source lines to move."""
    stub = path.suffix == ".pyi"
    known: Counter[tuple[str, FindingKind]] = Counter()
    if previous is not None:
        known.update((item.name, item.kind) for item in inspect_source(previous, stub=stub))
    for item in inspect_source(path.read_text(encoding="utf-8"), stub=stub):
        key = item.name, item.kind
        if known[key]:
            known[key] -= 1
        else:
            yield item


def main() -> int:
    """List findings and totals. Exit nonzero for outstanding gaps unless requesting an inventory."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("files", nargs="*", type=Path, help="Limit checks to the specified files.")
    parser.add_argument("--summary", action="store_true", help="Print totals without individual locations.")
    parser.add_argument("--inventory", action="store_true", help="Report counts without enforcing a clean result.")
    parser.add_argument("--since", metavar="REVISION", help="Check newly introduced findings against this Git revision.")
    parser.add_argument("--docstrings-only", action="store_true", help="Check every authored implementation docstring.")
    args = parser.parse_args()
    originals: set[bytes] = set()
    revision = None
    if args.since:
        revision = subprocess.check_output(
            ["git", "rev-parse", "--verify", "--end-of-options", args.since + "^{commit}"], cwd=ROOT, text=True,
        ).strip()
        tree = subprocess.check_output(["git", "ls-tree", "-r", "--name-only", "-z", revision], cwd=ROOT)
        originals = set(tree.split(b"\0"))
    paths = args.files or python_sources(ROOT)
    counts: Counter[FindingKind] = Counter()
    for path in paths:
        previous = None
        if revision is not None:
            relative = path.resolve().relative_to(ROOT).as_posix()
            if os.fsencode(relative) in originals:
                previous = subprocess.check_output(["git", "show", f"{revision}:{relative}"], cwd=ROOT).decode("utf-8")
        for finding in introduced_findings(path, previous):
            if args.docstrings_only and finding.kind != "docstring":
                continue
            counts[finding.kind] += 1
            if not args.summary:
                print(f"{path}:{finding.line}: {finding.kind}: {finding.name}")
    print(f"{len(paths)} files, {counts.total()} findings", dict(sorted(counts.items())))
    return int(bool(counts) and not args.inventory)


if __name__ == "__main__":
    raise SystemExit(main())
