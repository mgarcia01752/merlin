#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Provision and inspect the checkout-local Python QA tools used by git-save."""
from __future__ import annotations

import argparse
from importlib import metadata
from pathlib import Path
import subprocess
import sys
import venv

ROOT = Path(__file__).resolve().parents[2]
REQUIREMENTS = ROOT / "tools/python/typing-requirements.txt"
ENVIRONMENT = ROOT / "local/qa"
INTERPRETER = ENVIRONMENT / "bin/python"


def verify_pins() -> bool:
    """Verify every exact development pin in this interpreter and exercise its CLI."""
    ready = True
    for line in REQUIREMENTS.read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        package, version = line.split("==")
        try:
            installed = metadata.version(package)
        except metadata.PackageNotFoundError:
            installed = "missing"
        print(f"{package} {installed} (required {version})", flush=True)
        if installed != version or subprocess.run(
            [sys.executable, "-IB", "-m", package, "--version"], check=False
        ).returncode:
            ready = False
    return ready


def ready_environment() -> bool:
    """Check installed versions in the private interpreter without writing bytecode."""
    return subprocess.run(
        [str(INTERPRETER), "-IB", __file__, "verify"], check=False
    ).returncode == 0


def main() -> int:
    """Plan, inspect or install the pinned tools without modifying global Python."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("plan", "check", "install", "verify"))
    action = parser.parse_args().action
    if action in {"install", "verify"}:
        result = subprocess.run([sys.executable, "-IB", str(Path(__file__).with_name("platform_policy.py")),
                                 "python"], check=False)
        if result.returncode:
            return result.returncode
    if action == "verify":
        return int(not verify_pins())
    if action == "plan":
        print(f"Python QA tools in {ENVIRONMENT.relative_to(ROOT)}:")
        print(REQUIREMENTS.read_text(encoding="utf-8").strip())
        return 0
    if ENVIRONMENT.resolve() != ENVIRONMENT:
        raise ValueError("The Python QA environment must remain under this checkout")
    if (ENVIRONMENT / "pyvenv.cfg").is_file() and INTERPRETER.is_file() and ready_environment():
        return 0
    if action == "check":
        print("Python QA tools need setup. Run ./install.sh --development.")
        return 1
    if not (ENVIRONMENT / "pyvenv.cfg").is_file() or not INTERPRETER.is_file():
        venv.EnvBuilder(with_pip=True, symlinks=True).create(ENVIRONMENT)
    elif subprocess.run([str(INTERPRETER), "-IB", str(Path(__file__).with_name("platform_policy.py")),
                         "python"], check=False).returncode:
        raise ValueError("Move the retired local/qa environment aside, then repeat development setup.")
    subprocess.run([str(INTERPRETER), "-I", "-m", "pip", "--isolated", "install",
                    "-r", str(REQUIREMENTS)], check=True)
    return int(not ready_environment())


if __name__ == "__main__":
    sys.exit(main())
