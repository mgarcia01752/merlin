#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Select and execute mandatory MERLIN development and CI preflight checks."""
from __future__ import annotations

import argparse
from collections.abc import Iterable
from enum import Enum
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile
from typing import TypeAlias

from python_style import ROOT, python_sources

# Each command is an argument vector executed directly in the checkout.
Command: TypeAlias = list[str]
PYTHON = sys.executable
RUFF_POLICY = "tools/python/ruff.toml"
COVERAGE_POLICY = "tools/python/coverage.ini"
COVERAGE_ROOT = Path("local/qa-coverage")
QA_POLICIES = {RUFF_POLICY, COVERAGE_POLICY, "tools/python/pylintrc", "tools/python/pylint-baseline.json",
               "tools/python/typing-requirements.txt", "tools/python/mypy-public.ini",
               "tools/validation/pylint_gate.py", "tools/validation/sw_qa.py",
               "tools/validation/qa_tool_contracts.py",
               "tools/development/python_qa_env.py", "scripts/install-development.sh",
               ".github/workflows/ci.yml", "tools/git/git-save.sh"}
TEST_DIRS = ("tools/release", "tools/python", "tools/git/tests", "tools/packaging",
             "tools/validation", "tools/development/tests", "tools/testing")


class CheckScope(Enum):
    """Select which local QA families run for one save."""
    BOTH = "check"
    TEST = "test"
    LINT = "lint"


def changed_paths() -> set[Path]:
    """Include staged, unstaged, removed, renamed and untracked inputs to git-save."""
    paths: set[Path] = set()
    for arguments in (["diff", "--name-only", "--no-renames", "-z", "HEAD", "--"],
                      ["ls-files", "-z", "--others", "--exclude-standard"]):
        output = subprocess.check_output(["git", *arguments], cwd=ROOT)
        paths.update(Path(os.fsdecode(name)) for name in output.split(b"\0") if name)
    return paths


def compile_sources() -> None:
    """Compile authored Python and stub syntax without generating or importing artifacts."""
    sources = python_sources(ROOT)
    for source in sources:
        compile(source.read_bytes(), str(source), "exec", dont_inherit=True)
    print(f"Compiled {len(sources)} Python source and stub files")


def unittest_checks(changed: set[Path], all_groups: bool, report_directory: Path) -> Iterable[Command]:
    """Run selected test owners once and measure tooling lines during full policy checks."""
    data = ["--rcfile", COVERAGE_POLICY, "--data-file", str(report_directory / ".coverage")]
    for directory in TEST_DIRS:
        owner = Path(directory.removesuffix("/tests"))
        if all_groups or any(path.is_relative_to(owner) for path in changed):
            discovery = ["-m", "unittest", "discover", "-s", directory, "-p", "test_*.py"]
            if all_groups:
                yield [PYTHON, "-I", "-m", "coverage", "run", "--append", *data, *discovery]
            else:
                yield [PYTHON, *discovery]
    if all_groups:
        yield [PYTHON, "-m", "unittest", "discover", "-s", "tools/validation", "-p", "qa_tool_contracts.py"]
        yield [PYTHON, "-I", "-m", "coverage", "report", *data]
        yield [PYTHON, "-I", "-m", "coverage", "json", *data, "-o", str(report_directory / "coverage.json")]


def python_checks(changed: set[Path], comprehensive: bool, report_directory: Path,
                  scope: CheckScope) -> Iterable[Command]:
    """Select the applicable Python checks within the requested families."""
    sources = [path for path in changed if path.suffix in {".py", ".pyi"}
               and not path.is_relative_to("third-party")]
    all_groups = comprehensive or bool(QA_POLICIES.intersection(map(str, changed)))
    binding_change = any(
        (path.is_relative_to("bindings/python") or path.is_relative_to("examples/api/python"))
        and (path.suffix in {".rs", ".py", ".pyi", ".toml", ".lock"} or path.name == "py.typed")
        for path in changed)
    binding_change |= bool({"tools/python/check_binding.py", "tools/python/smoke_wheel.py"}
                           .intersection(map(str, changed)))
    if not sources and not all_groups and not binding_change:
        if scope != CheckScope.LINT:
            shell_changes = {path for path in changed if path.suffix == ".sh"}
            yield from unittest_checks(shell_changes, False, report_directory)
        return
    yield [PYTHON, "-IB", "tools/development/python_qa_env.py", "verify"]
    if scope != CheckScope.TEST:
        yield from python_lint(sources, all_groups)
    if scope != CheckScope.LINT:
        if comprehensive or binding_change:
            yield [PYTHON, "tools/python/check_binding.py"]
        yield from unittest_checks(changed, all_groups, report_directory)


def python_lint(sources: list[Path], all_groups: bool) -> Iterable[Command]:
    """Select syntax, style and typing checks for the affected Python files."""
    yield [PYTHON, __file__, "compile"]
    yield [PYTHON, "tools/validation/python_style.py", "--summary"]
    candidates = [path.relative_to(ROOT) for path in python_sources(ROOT)] if all_groups else sorted(
        path for path in sources if (ROOT / path).is_file())
    if candidates:
        yield [PYTHON, "-I", "-m", "ruff", "check", "--no-cache", "--config", RUFF_POLICY, *map(str, candidates)]
    directories = [] if all_groups else sorted({str(path.parent) for path in sources} or
                                                 {"bindings/python/python/merlin"})
    yield [PYTHON, "tools/validation/pylint_gate.py", *directories]
    yield [PYTHON, "-I", "-m", "mypy", "--config-file", "tools/python/mypy-public.ini"]
    yield [PYTHON, "-I", "-m", "mypy", "--python-version", "3.12", "--strict",
           "--no-site-packages", "--follow-imports=silent",
           *map(str, sorted((ROOT / "tools/validation").glob("*.py")))]


def rust_checks(changed: set[Path], comprehensive: bool, scope: CheckScope) -> Iterable[Command]:
    """Route Rust checks to the owning Cargo workspace, including independent manifests."""
    rust = {path for path in changed if path.suffix == ".rs" or path.name in {"Cargo.toml", "Cargo.lock"}}
    separate = (Path("bindings/python"), Path("third-party/raven/pnm"))
    core = {path for path in rust if not path.is_relative_to("third-party") and not path.is_relative_to("apps/qt") and
            not any(path.is_relative_to(owner) for owner in separate)}
    cargo = "scripts/cargo-local.sh"
    if scope != CheckScope.TEST and (comprehensive or core):
        yield [cargo, "fmt", "--all", "--", "--check"]
        yield [cargo, "clippy", "--workspace", "--all-targets", "--locked", "--", "-D", "warnings"]
    if scope != CheckScope.LINT and not comprehensive and core:
        yield ["scripts/test-local.sh", "all"]
    for owner in separate:
        if any(path.is_relative_to(owner) for path in rust):
            manifest = ["--manifest-path", str(owner / "Cargo.toml")]
            if scope != CheckScope.TEST:
                yield [cargo, "fmt", *manifest, "--all", "--", "--check"]
                yield [cargo, "clippy", *manifest, "--all-targets", "--locked", "--", "-D", "warnings"]
            if scope != CheckScope.LINT and owner == Path("third-party/raven/pnm"):
                yield [cargo, "test", *manifest, "--workspace", "--locked"]
    if any(path.is_relative_to("apps/qt") and
           (path in rust or path.suffix == ".qml") for path in changed):
        yield ["scripts/qt-desktop.sh", scope.value]
    if scope != CheckScope.TEST and any(path.name == "Cargo.lock" for path in rust):
        yield ["scripts/security-audit.sh"]


def checks(changed: set[Path], comprehensive: bool, report_directory: Path = COVERAGE_ROOT,
           scope: CheckScope = CheckScope.BOTH) -> Iterable[Command]:
    """Compose source and governance checks with existing domain-specific entry points."""
    if scope != CheckScope.TEST and (comprehensive or any(path.is_relative_to("third-party") or path.as_posix() ==
                            "tools/development/check_sources.py" for path in changed)):
        yield [PYTHON, "tools/development/check_sources.py"]
    yield from python_checks(changed, comprehensive, report_directory, scope)
    if scope != CheckScope.TEST and (comprehensive or any(path.suffix == ".md" for path in changed)):
        yield [PYTHON, "tools/validation/integration_traceability.py"]
        yield [PYTHON, "tools/validation/feature_documentation.py"]
    shell_files = sorted(str(path) for path in changed
                         if path.suffix == ".sh" and (ROOT / path).is_file())
    if scope != CheckScope.TEST and shell_files and not comprehensive:
        yield ["shellcheck", "--version"]
        yield ["shellcheck", "-x", *shell_files]
    yield from rust_checks(changed, comprehensive, scope)


def execute(commands: Iterable[Command]) -> int:
    """Execute every selected check, report its status and return an aggregate failure."""
    failures = 0
    executed = 0
    for command in commands:
        executed += 1
        print(f"RUN {shlex.join(command)}", flush=True)
        environment = os.environ.copy()
        if "--follow-imports=silent" in command:
            environment["MYPYPATH"] = os.pathsep.join(
                ("bindings/python/python", "tools/development", "tools/validation", "tools/python"))
        try:
            status = subprocess.run(command, cwd=ROOT, env=environment, check=False).returncode
        except OSError as error:
            print(error, file=sys.stderr)
            status = 1
        print(f"{'FAIL' if status else 'PASS'} ({status}) {shlex.join(command[:4])}", flush=True)
        failures += int(status != 0)
    print(f"{executed} checks executed; {failures} failed", flush=True)
    return int(failures > 0)


def scientific_checks(executable: str, fast: bool) -> Iterable[Command]:
    """Exercise the installed wheel against measured references without launching a sweep."""
    drivers = ["controls", "replay", "sensitivity"]
    if fast:
        drivers.append("shaped_replay")
    for driver in drivers:
        yield [executable, "-B", f"tools/testing/fec_benchmark/{driver}.py"]


def main() -> int:
    """Run focused commit QA or the shared portion of the complete CI/release matrix."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("focused", "ci", "compile", "scientific-smoke", "scientific-fast"))
    parser.add_argument("--native-python", help="Interpreter with the installed MERLIN wheel for scientific checks")
    parser.add_argument("--test", action="store_true", help="Select tests in focused mode")
    parser.add_argument("--lint-checker", action="store_true", help="Select static checks in focused mode")
    args = parser.parse_args()
    mode = args.mode
    if mode != "focused" and (args.test or args.lint_checker):
        parser.error("validation selection applies to focused mode only")
    if mode in ("scientific-smoke", "scientific-fast"):
        return execute(scientific_checks(args.native_python or PYTHON, mode == "scientific-fast"))
    if args.native_python:
        parser.error("--native-python applies to scientific modes only")
    scope = CheckScope.BOTH
    if args.test != args.lint_checker:
        scope = CheckScope.TEST if args.test else CheckScope.LINT
    if mode == "compile":
        compile_sources()
        return 0
    comprehensive = mode == "ci"
    changed = set() if comprehensive else changed_paths()
    print(f"MERLIN {mode} QA · Python {sys.version.split()[0]}", flush=True)
    if comprehensive:
        print("CI preflight; native science, installed wheels, desktop, security and packaging "
              "also require their platform jobs.", flush=True)
    else:
        print("Candidate paths:", *sorted(map(str, changed)), sep="\n", flush=True)
    report_directory = ROOT / COVERAGE_ROOT
    if scope != CheckScope.LINT and (comprehensive or QA_POLICIES.intersection(map(str, changed))):
        report_directory.mkdir(parents=True, exist_ok=True)
        report_directory = Path(tempfile.mkdtemp(prefix=mode + "-", dir=report_directory))
    return execute(checks(changed, comprehensive, report_directory, scope))


if __name__ == "__main__":
    sys.exit(main())
