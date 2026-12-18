#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Evaluate the checkout's platform policy before provisioning or packaging."""
from __future__ import annotations

import argparse
from datetime import date
import hashlib
import json
from pathlib import Path
import platform
import sys
import sysconfig


def local_development_exception() -> list[dict[str, str]]:
    """Read this account's approval only on its original development machine."""
    path = Path.home() / ".config/merlin/development-host.json"
    if not path.is_file():
        return []
    try:
        machine = Path("/etc/machine-id").read_bytes().strip()
        approval = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return []
    if len(machine) != 32 or not isinstance(approval, dict):
        return []
    host = hashlib.sha256(b"merlin:" + machine).hexdigest()
    if approval.get("host") != host or approval.get("version") != "22.04":
        return []
    return [approval]


def require_version(family: str, version: str, *, release_build: bool = False, development: bool = False) -> None:
    """Reject unlisted versions and builds outside the minimum release baseline."""
    policy = json.loads(Path(__file__).with_name("platform-support.json").read_text(encoding="utf-8"))
    entry = policy[family]
    if version in entry["supported"]:
        if not release_build or version == entry["minimum"]:
            return
        raise ValueError(f"Build release artifacts on {family} {entry['minimum']}.")
    if development and not release_build and family == "ubuntu" and version == "22.04":
        for exception in local_development_exception():
            if (exception.get("project", "") == "merlin" and exception.get("scope", "") == "development"
                    and exception.get("family", "") == family and exception.get("version", "") == version
                    and date.fromisoformat(exception.get("effective", "")) <= date.today() <= date.fromisoformat(exception.get("review", ""))):
                return
    parts = version.split(".")
    retired = (len(parts) == 2 and all(part.isdecimal() for part in parts)
               and tuple(map(int, parts)) <= tuple(map(int, entry["retired_through"].split("."))))
    status = "retired" if retired else "not validated"
    raise ValueError(f"{family} {version} is {status} for MERLIN. "
                     f"Use {entry['minimum']} (minimum) or another listed version.")


def main() -> int:
    """Validate this interpreter or the active Ubuntu development or release host."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=("python", "development", "release"))
    target = parser.parse_args().target
    try:
        if target != "python":
            identity = platform.freedesktop_os_release()
            if platform.machine() != "x86_64" or identity.get("ID") != "ubuntu":
                raise ValueError("MERLIN Linux installation requires Ubuntu x86_64.")
            require_version("ubuntu", identity.get("VERSION_ID", "unknown"),
                            release_build=target == "release", development=target == "development")
        if (platform.python_implementation() != "CPython" or sys.maxsize <= 2**32
                or platform.machine().lower() not in ("x86_64", "amd64")
                or sysconfig.get_config_var("Py_GIL_DISABLED")):
            raise ValueError("MERLIN requires standard GIL-enabled x64 CPython.")
        require_version("cpython", f"{sys.version_info.major}.{sys.version_info.minor}")
    except (ValueError, OSError) as error:
        print(error, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
