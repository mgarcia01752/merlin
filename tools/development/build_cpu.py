#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Launch a build with half the available logical CPUs and its existing arguments."""
import os
import subprocess
import sys


CPU_SHARE_DIVISOR = 2
INHERITED_BUILD_CPUSET = "MERLIN_BUILD_CPUSET"


def _cpu_budget() -> tuple[int, int]:
    """Choose the build CPU subset and return the original and effective counts."""
    if not hasattr(os, "sched_getaffinity"):
        available = getattr(os, "process_cpu_count", os.cpu_count)() or 1
        return available, max(1, available // CPU_SHARE_DIVISOR)

    available = sorted(os.sched_getaffinity(0))
    current = ",".join(map(str, available))
    if os.environ.get(INHERITED_BUILD_CPUSET) == current:
        return len(available), len(available)

    # Independent invocations from the same shell share a CPU set, including
    # rustc code generation, native build scripts and linkers.
    selected = available[:max(1, len(available) // CPU_SHARE_DIVISOR)]
    os.sched_setaffinity(0, selected)
    os.environ[INHERITED_BUILD_CPUSET] = ",".join(map(str, selected))
    return len(available), len(selected)


def _cargo_jobs(setting: str | None, available: int, budget: int) -> str:
    """Limit the Cargo job setting to the available build CPU budget."""
    if setting is None or setting == "default":
        return str(budget)
    try:
        requested = int(setting)
    except ValueError:
        return setting  # Let Cargo diagnose its own configuration.
    if requested < 0:
        requested = max(1, available + requested)
    return str(min(requested, budget))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit("Usage: build_cpu.py COMMAND [ARG ...]")
    available_cpus, build_cpus = _cpu_budget()
    os.environ["CARGO_BUILD_JOBS"] = _cargo_jobs(
        os.environ.get("CARGO_BUILD_JOBS"), available_cpus, build_cpus)
    command = sys.argv[1:]
    if os.name == "nt":
        sys.exit(subprocess.call(command))
    os.execvp(command[0], command)
