#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Build a focused development wheel and exercise its native API outside the source tree."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

from smoke_wheel import ROOT, WheelRunReport, test_installed_wheel


def main() -> None:
    """Reuse Cargo build artifacts and validate only the freshly built ABI-matching wheel."""
    environment = os.environ.copy()
    cargo_home = ROOT / "local/cargo"
    if (cargo_home / "bin/cargo").is_file():
        environment.setdefault("CARGO_HOME", str(cargo_home))
        environment.setdefault("RUSTUP_HOME", str(ROOT / "local/rustup"))
        environment["PATH"] = str(cargo_home / "bin") + os.pathsep + environment["PATH"]
    with tempfile.TemporaryDirectory(dir=ROOT / "local", prefix="qa-wheel-") as temporary:
        output = Path(temporary)
        compatibility = ["--compatibility", "linux"] if sys.platform.startswith("linux") else []
        command = [sys.executable, "tools/development/build_cpu.py", sys.executable, "-I", "-m",
                   "maturin", "build", "--locked", "--manifest-path", "bindings/python/Cargo.toml",
                   "--interpreter", sys.executable, "--out", str(output), *compatibility]
        subprocess.run(command, cwd=ROOT, env=environment, check=True)
        wheel, = output.glob("*.whl")
        report: WheelRunReport = {}
        test_installed_wheel(wheel, (ROOT / "VERSION").read_text(encoding="utf-8").strip(), report)


if __name__ == "__main__":
    main()
