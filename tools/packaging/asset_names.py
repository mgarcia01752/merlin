#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Canonical component/version/platform/architecture release filenames."""
import re

FORMATS = {
    ('desktop', 'ubuntu24.04'): {'deb'},
    ('desktop', 'windows'): {'msi'},
    ('cli', 'ubuntu24.04'): {'deb'},
    ('cli', 'linux'): {'tar.gz'},
    ('cli', 'macos'): {'tar.gz', 'pkg'},
    ('cli', 'windows'): {'zip', 'msi'},
}


def asset_name(component: str, version: str, target: str, machine: str, extension: str) -> str:
    """Return a validated canonical filename without changing package identity.

    component is desktop/cli; version is numeric MAJOR.MINOR.PATCH; target and
    extension must be a prepared delivery combination. machine accepts build
    x64 or canonical amd64/arm64. Return a filename only, never a path.
    Raise ValueError for unsupported or unsafe fields; no files are accessed.
    """
    if not re.fullmatch(r'(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)', version):
        raise ValueError('Asset version must be MAJOR.MINOR.PATCH')
    arch = {'x64': 'amd64', 'amd64': 'amd64', 'arm64': 'arm64'}.get(machine)
    if arch is None or extension not in FORMATS.get((component, target), set()):
        raise ValueError('Unsupported release asset identity')
    return f'merlin-{component}_{version}_{target}_{arch}.{extension}'
