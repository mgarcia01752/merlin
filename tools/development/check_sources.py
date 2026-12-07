#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Verify repository-owned decoder source without Git access or Cargo caches."""
from datetime import date
import hashlib
import json
import os
from pathlib import Path
from typing import TypedDict
import re
from urllib.parse import urlsplit

ROOT = Path(__file__).resolve().parents[2]


class _OriginalCopy(TypedDict, total=False):
    """Optional path and digest for original upstream documentation retained beside an adaptation."""

    upstream_copy: str
    upstream_sha256: str


class ImportedFile(_OriginalCopy):
    """Reviewed path and SHA-256 digest of a single file distributed in an upstream component."""

    path: str
    sha256: str


def verify_vendored_sources(root: Path) -> None:
    """Verify project ownership, reviewed metadata and file integrity for every direct import.

    Args:
        root: MERLIN checkout containing the vendored source index.
    Raises:
        ValueError: Layout, provenance, license coverage or file identity is invalid.
        OSError: A required index, record or source file cannot be read.
    """
    directory = root / "third-party"
    index = directory / "README.md"
    if directory.resolve() != directory or index.is_symlink():
        raise ValueError("Vendored source index must be inside MERLIN")
    links = set(re.findall(r"\]\(([^)]+/provenance\.json)\)", index.read_text(encoding="utf-8")))
    records = set()
    for project in directory.iterdir():
        if project == index:
            continue
        if project.is_symlink() or not project.is_dir():
            raise ValueError(f"Expected an upstream project directory: {project.name}")
        project_guide = project / "README.md"
        if project_guide.is_symlink():
            raise ValueError(f"Redirected upstream project guide: {project}")
        components = [entry for entry in project.iterdir() if entry != project_guide or not entry.is_file()]
        if not components:
            raise ValueError(f"Empty upstream project directory: {project.name}")
        for component in components:
            if component.is_symlink() or not component.is_dir():
                raise ValueError(f"Expected a component directory: {component}")
            provenance = component / "provenance.json"
            if provenance.is_symlink():
                raise ValueError(f"Redirected provenance: {provenance}")
            verify_component(component, root)
            records.add(provenance.relative_to(directory).as_posix())
    if records != links:
        raise ValueError("Vendored source index and component provenance links differ")


def verify_component(component: Path, root: Path) -> None:
    """Validate one component's identity, local modifications and complete file inventory.

    Args:
        component: Owned component directory within the project's vendor root.
        root: MERLIN checkout or extracted source.
    Raises:
        ValueError: The source identity, file list or integration record is incomplete.
    """
    provenance = component / "provenance.json"
    record = json.loads(provenance.read_text(encoding="utf-8"))
    required = ("upstream_project", "repository", "package", "import_date", "license",
                "copyright", "purpose", "compatibility", "update_procedure")
    if not isinstance(record, dict) or not all(
            isinstance(record.get(key), str) and record[key].strip() for key in required):
        raise ValueError(f"Incomplete vendor provenance: {provenance}")
    slug = re.sub(r"[^a-z0-9]+", "-", record["upstream_project"].casefold()).strip("-")
    repository = urlsplit(record["repository"])
    if not repository.netloc or repository.scheme not in {"https", "http", "git", "ssh"}:
        raise ValueError(f"Invalid upstream repository URL: {component}")
    if (slug != component.parent.name
            or not any(isinstance(record.get(key), str) and record[key].strip()
                       for key in ("revision", "version"))):
        raise ValueError(f"Invalid upstream identity: {component}")
    modifications = record.get("modifications")
    if not isinstance(modifications, list) or not all(isinstance(entry, str) and entry.strip()
                                                      for entry in modifications):
        raise ValueError(f"Invalid local modification record: {component}")
    if not isinstance(record.get("files"), list) or not record["files"]:
        raise ValueError(f"Missing vendor file inventory: {component}")
    date.fromisoformat(record["import_date"])
    reviewed = verify_import_files(component, record["files"])
    local_files = record.get("local_files", [])
    if not isinstance(local_files, list) or not all(isinstance(name, str) for name in local_files):
        raise ValueError(f"Invalid local file inventory: {component}")
    if reviewed.intersection(local_files):
        raise ValueError(f"Ambiguous upstream and local file ownership: {component}")
    actual = component_files(component, root)
    if actual != reviewed.union(local_files, {"provenance.json"}):
        raise ValueError(f"Component files differ from the ownership inventory: {component}")
    if "README.md" not in actual:
        raise ValueError(f"Missing component guide: {component}")


def component_files(component: Path, root: Path) -> set[str]:
    """List distributable component files independently of Git and local build caches.

    Args:
        component: Upstream component directory being inventoried.
        root: MERLIN checkout or extracted source package.
    Returns:
        Relative names of the source, original copies and MERLIN-owned integration files.
    Raises:
        ValueError: A distributable file or directory is a symlink.
    """
    names = set()
    decoder_build = root / "third-party/raven/pnm/target"
    for directory, subdirectories, filenames in os.walk(component):
        parent = Path(directory)
        subdirectories[:] = [name for name in subdirectories if parent / name != decoder_build]
        if any((parent / name).is_symlink() for name in subdirectories + filenames):
            raise ValueError(f"Redirected component inventory path in {parent}")
        names.update((parent / name).relative_to(component).as_posix() for name in filenames)
    return names


def verify_import_files(component: Path, files: list[ImportedFile]) -> set[str]:
    """Check pinned file bytes, included license and preserved originals.

    Args:
        component: Canonical root of the imported component.
        files: Reviewed relative paths, digests and optional original-copy metadata.
    Returns:
        Names of all reviewed files, including retained originals.
    Raises:
        ValueError: A file is redirected, duplicated, unlicensed or fails its digest.
        OSError: A reviewed file or original copy is missing.
    """
    reviewed = set()
    for item in files:
        if not isinstance(item, dict) or not isinstance(item.get("path"), str):
            raise ValueError(f"Malformed vendor file record: {component}")
        name = item["path"]
        if not name:
            raise ValueError(f"Empty vendor file path: {component}")
        copies = [(name, item.get("sha256"))]
        if "upstream_copy" in item:
            copies.append((item["upstream_copy"], item.get("upstream_sha256")))
        for relative, digest in copies:
            if not isinstance(relative, str) or not relative or not isinstance(digest, str):
                raise ValueError(f"Invalid vendor checksum record: {name}")
            if relative in reviewed:
                raise ValueError(f"Duplicate vendor file: {relative}")
            reviewed.add(relative)
            path = component / relative
            if Path(relative).is_absolute() or path.resolve() != path or not path.is_relative_to(component):
                raise ValueError(f"Vendor path escapes or redirects: {relative}")
            if hashlib.sha256(path.read_bytes()).hexdigest() != digest:
                raise ValueError(f"Vendor source checksum changed: {relative}")
    if not any(Path(name).name.startswith(("LICENSE", "LICENCE", "COPYING"))
               or name.startswith("LICENSES/") for name in reviewed):
        raise ValueError(f"No reviewed license file for {component}")
    return reviewed


def local_source(root: Path = ROOT) -> Path:
    """Validate the complete imported source inventory and return its crate root.

    Args:
        root: MERLIN checkout containing the tracked third-party source closure.
    Returns:
        Local decoder crate directory after every recorded byte identity matches.
    Raises:
        ValueError for redirected paths, invalid provenance or changed source.
        OSError for missing source files; no downloads or writes occur.
    """
    root = root.resolve()
    source = root / "third-party/raven/pnm"
    provenance = source / "provenance.json"
    if source.resolve() != source or provenance.is_symlink():
        raise ValueError("PNM source must remain at its reviewed location inside MERLIN")
    verify_vendored_sources(root)
    origin = json.loads(provenance.read_text(encoding="utf-8"))
    if not re.fullmatch(r"[0-9a-f]{40}", origin["revision"]) or not origin["files"]:
        raise ValueError("Invalid PNM source provenance")
    manifest = source / "crates/core/Cargo.toml"
    if manifest.is_symlink() or not manifest.resolve().is_relative_to(source.resolve()):
        raise ValueError("PNM manifest must remain inside its source root")
    version = re.search(r'^version = "([^"\n]+)"$', manifest.read_text(), re.MULTILINE)
    if version is None or version[1] != origin["version"]:
        raise ValueError("PNM package version differs from its recorded source")
    for name in ("crates/pnm-input/Cargo.toml",):
        consumer = root / name
        dependency = re.search(r'^pnm = (\{[^\n]+\})$', consumer.read_text(), re.MULTILINE)
        fields = dict(re.findall(r'(path|version) = "([^"\n]+)"', dependency[1])) if dependency else {}
        if (set(fields) != {"path", "version"}
                or "git" in dependency[1]
                or (consumer.parent / fields["path"]).resolve() != manifest.parent.resolve()
                or fields["version"] != "=" + origin["version"]):
            raise ValueError(f"Consumer must use the local pinned PNM source: {name}")
    # Full-line Cargo dependency declaration, e.g. merlin = { path = "../../crates/merlin", ... }.
    # Capture the table contents only; unrelated dependencies and comments do not match.
    desktop = root / "apps/qt/Cargo.toml"
    facade = re.search(r'^merlin = (\{[^\n]+\})$', desktop.read_text(), re.MULTILINE)
    path = re.search(r'\bpath = "([^"\n]+)"', facade[1]) if facade else None
    if (path is None or (desktop.parent / path[1]).resolve() != root / "crates/merlin"
            or '"native-input"' not in facade[1]
            or re.search(r'^pnm\s*=', desktop.read_text(), re.MULTILINE)):
        raise ValueError("Qt must use MERLIN facade native-input, not a direct PNM dependency")
    return manifest.parent


if __name__ == "__main__":
    try:
        location = local_source()
    except (OSError, ValueError, KeyError) as error:
        raise SystemExit(f"Local PNM source verification failed: {error}") from None
    print(f"Local PNM source ready: {location}")
