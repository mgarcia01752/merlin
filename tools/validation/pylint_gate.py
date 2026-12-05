#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Run the configured Pylint checks and identify new diagnostics against the reviewed inventory."""
from __future__ import annotations

import argparse
from collections import Counter
from hashlib import sha256
import json
from pathlib import Path
import re
import shlex
import subprocess
import sys
from typing import TypedDict

from python_style import ROOT, python_sources

POLICY = Path("tools/python/pylintrc")
BASELINE = ROOT / "tools/python/pylint-baseline.json"


class Diagnostic(TypedDict):
    """Fields consumed from Pylint's JSON reporter for a source diagnostic."""

    path: str
    obj: str
    symbol: str
    message: str
    line: int


def identity(diagnostic: Diagnostic, root: Path = ROOT) -> str:
    """Identify an existing finding across line shifts without sharing allowances between owners."""
    symbol = diagnostic["symbol"]
    message = diagnostic["message"]
    path = Path(diagnostic["path"]).as_posix()
    if symbol in {"duplicate-code", "cyclic-import"}:
        # These are reported against the last input file, independently of the owners involved.
        path = str(Path(path).parent)
    if symbol == "duplicate-code":
        # Pylint chooses a nondeterministic example excerpt. Hash the actual
        # source ranges for all participating modules in a stable order.
        matches = re.findall(r"^==([^:\n]+):\[(\d+):(\d+)\]", message, re.MULTILINE)
        if not matches:
            raise ValueError(f"Unrecognized duplicate-code diagnostic: {message}")
        fragments = []
        for module, first, last in matches:
            source = root / path / (module.rsplit(".", 1)[-1] + ".py")
            lines = source.read_text(encoding="utf-8").splitlines()[int(first):int(last)]
            digest = sha256("\n".join(lines).encode()).hexdigest()[:16]
            fragments.append(f"{module} {digest}")
        message = ", ".join(sorted(fragments))
    return " | ".join((path, diagnostic["obj"], symbol, message))


def check_directory(paths: list[Path], allowances: Counter[str]) -> bool:
    """Run a whole import group for cycle/duplicate coverage and fail closed on invalid output."""
    command = [sys.executable, "-I", "-m", "pylint", f"--rcfile={POLICY}",
               "--output-format=json", *map(str, paths)]
    print(shlex.join(command), flush=True)
    completed = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)
    if completed.stderr:
        print(completed.stderr, file=sys.stderr)
    if completed.returncode < 0 or completed.returncode >= 32:
        print(f"Pylint invocation failed ({completed.returncode})", file=sys.stderr)
        return False
    if not completed.stdout.strip():
        print("Pylint produced no diagnostic report", file=sys.stderr)
        return False
    diagnostics: list[Diagnostic] = json.loads(completed.stdout)
    if completed.returncode and not diagnostics:
        return False
    new_count = 0
    for diagnostic in diagnostics:
        signature = identity(diagnostic)
        if diagnostic["symbol"] != "fatal" and allowances[signature] > 0:
            allowances[signature] -= 1
        else:
            print(f"NEW {diagnostic['path']}:{diagnostic['line']} {signature}")
            new_count += 1
    print(f"{paths[0].parent}: {len(diagnostics) - new_count} historical, {new_count} new")
    return new_count == 0


def main() -> int:
    """Lint all authored implementations or the complete selected source directories."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directories", nargs="*", type=Path)
    selected = set(parser.parse_args().directories)
    groups: dict[Path, list[Path]] = {}
    for source in python_sources(ROOT):
        path = source.relative_to(ROOT)
        if path.suffix == ".py" and (not selected or path.parent in selected):
            groups.setdefault(path.parent, []).append(path)
    allowances: Counter[str] = Counter(json.loads(BASELINE.read_text(encoding="utf-8")))
    passed = True
    for paths in groups.values():
        if not check_directory(paths, allowances):
            passed = False
    return int(not passed)


if __name__ == "__main__":
    sys.exit(main())
