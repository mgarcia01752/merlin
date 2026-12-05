#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise CPU and job limits through the same launcher as Cargo and maturin."""
from __future__ import annotations
import json
import os
from pathlib import Path
import subprocess
import sys
from typing import TypeAlias
import unittest


LAUNCH = [sys.executable, str(Path(__file__).resolve().parents[1] / "build_cpu.py")]
# Logical processor IDs in the affinity mask reported by the child process.
CpuAffinity: TypeAlias = list[int]
# The child's affinity followed by its Cargo job-limit environment string.
BuildProbeResult: TypeAlias = list[CpuAffinity | str]
PROBE = [sys.executable, "-c", """
import json, os
print(json.dumps([sorted(os.sched_getaffinity(0)), os.environ["CARGO_BUILD_JOBS"]]))
"""]


@unittest.skipUnless(hasattr(os, 'sched_getaffinity'), 'requires Linux process affinity')
class BuildCpuTests(unittest.TestCase):
    """Measure effective child affinity and Cargo concurrency under the VM build budget."""
    def _observe(
        self, available: CpuAffinity, jobs: str | None = None, nested: bool = False,
    ) -> BuildProbeResult:
        """Observe the effective CPU affinity and Cargo job limit in a child process."""
        env = os.environ.copy()
        env.pop("MERLIN_BUILD_CPUSET", None)
        env.pop("CARGO_BUILD_JOBS", None)
        if jobs is not None:
            env["CARGO_BUILD_JOBS"] = jobs
        command = LAUNCH + (LAUNCH if nested else []) + PROBE
        result = subprocess.check_output(command, env=env, text=True, timeout=10,
                                         preexec_fn=lambda: os.sched_setaffinity(0, available))
        return json.loads(result)

    def test_one_odd_even_and_noncontiguous_cpu_sets(self) -> None:
        """Check the half-CPU budget on single, odd, even and sparse affinity sets."""
        allowed = sorted(os.sched_getaffinity(0))
        for cpus in (allowed[:1], allowed[:3], allowed[:8], allowed[::2]):
            count = max(1, len(cpus) // 2)
            with self.subTest(cpus=cpus):
                self.assertEqual(self._observe(cpus), [cpus[:count], str(count)])

    def test_smaller_and_larger_settings_and_nested_launchers(self) -> None:
        """Respect a smaller caller budget and preserve the inherited limit on nested builds."""
        cpus = sorted(os.sched_getaffinity(0))
        budget = max(1, len(cpus) // 2)
        for setting, expected in (("1", 1), (str(len(cpus)), budget),
                                  ("default", budget), ("-1", min(budget, max(1, len(cpus) - 1)))):
            with self.subTest(setting=setting):
                self.assertEqual(self._observe(cpus, setting, nested=True),
                                 [cpus[:budget], str(expected)])

    def test_nonzero_child_status_propagates(self) -> None:
        """Return the original child build failure to the shell."""
        result = subprocess.run(
            LAUNCH + [sys.executable, "-c", "raise SystemExit(17)"], timeout=10, check=False,
        )
        self.assertEqual(result.returncode, 17)
