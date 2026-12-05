# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Isolate the process inventory for live cleanup tests on shared Linux runners."""
from __future__ import annotations
from collections.abc import Iterator
from contextlib import contextmanager
import os
from pathlib import Path
import runpy
import sys
from unittest.mock import patch


@contextmanager
def owner_processes(*pids: int) -> Iterator[None]:
    """Enumerate only test-owned PIDs, retaining real fd, cwd, exe and map reads."""
    proc = Path('/proc')
    iterdir = Path.iterdir

    def scoped_entries(directory: Path) -> Iterator[Path]:
        """Expose only the fixture's selected processes during the procfs walk."""
        if directory == proc:
            return iter(proc / str(pid) for pid in pids)
        return iterdir(directory)

    with patch.object(Path, 'iterdir', scoped_entries):
        yield


if __name__ == '__main__':
    # The copied tool sees ordinary CLI arguments and no project import path.
    # The preview runs in a clean process inventory, with no active builders.
    sys.argv = sys.argv[1:]
    with owner_processes(os.getpid()):
        runpy.run_path(sys.argv[0], run_name='__main__')
