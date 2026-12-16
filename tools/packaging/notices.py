#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Collect complete Cargo dependency notices from pinned local source metadata."""
import hashlib
import json
import platform
import shutil
import subprocess
from pathlib import Path
from typing import TypeAlias

# Cargo package identifiers and resolution records returned by the locked metadata command.
CargoGraph: TypeAlias = dict[str, object]
SHARED_NOTICE_SOURCES = {"termination_attrib": ("termination", "0.1.2")}
NOTICE_PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT", "UNLICENSE")


def component_notices(component: Path) -> list[Path]:
    """Select the upstream component's legal files and pinned provenance for redistribution.

    Args:
        component: Directory owning the vendored package and its file inventory.
    Returns:
        Verified legal files, including notices belonging to nested resources.
    Raises:
        ValueError: An inventoried notice escapes its component or fails its checksum.
    """
    provenance = component / "provenance.json"
    if provenance.is_symlink():
        raise ValueError(f"Redirected component provenance: {provenance}")
    inventory = json.loads(provenance.read_bytes())
    files = set(notice_files(component))
    for entry in inventory["files"]:
        path = component / entry["path"]
        if path.name.upper().startswith(NOTICE_PREFIXES) or "LICENSES" in Path(entry["path"]).parts:
            if not path.is_relative_to(component) or path.resolve() != path:
                raise ValueError(f"Redirected component notice: {path}")
            if hashlib.sha256(path.read_bytes()).hexdigest() != entry["sha256"]:
                raise ValueError(f"Component notice checksum changed: {path}")
            files.add(path)
    if not any(path.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "UNLICENSE"))
               or "LICENSES" in path.relative_to(component).parts for path in files):
        raise ValueError(f"Missing component license: {component}")
    return sorted(files | {provenance})


def collect_notices(root: Path, destination: Path, manifest: Path | None = None) -> None:
    """Collect full notices for the locked Cargo graph selected by manifest.

    Args:
        root: MERLIN checkout owning the Cargo helper.
        destination: Fresh notices directory.
        manifest: Optional desktop manifest; None selects the CLI workspace.
    Returns:
        None after copying licensed sources and writing their inventory.
    Raises:
        ValueError for missing or unsafe notices; Cargo/copy errors propagate.
    """
    copy_notices(root, destination, cargo_graph(root, manifest))


def cargo_graph(root: Path, manifest: Path | None, *, all_targets: bool = False) -> CargoGraph:
    """Read locked offline metadata for a host package or the all-target source inventory.

    Args:
        root: MERLIN source checkout.
        manifest: Cargo workspace selection.
        all_targets: Include dependencies for targets other than the packaging host.
    Returns:
        Cargo graph for use by the two notice consumers.
    """
    cargo = ["cargo", "+1.100.1"] if platform.system() == "Windows" else ["bash", (root / "scripts/cargo-local.sh").as_posix()]
    information = subprocess.run([*cargo, "-vV"], cwd=root, check=True,
                                 capture_output=True, text=True).stdout
    host = next(line.removeprefix("host: ") for line in information.splitlines() if line.startswith("host: "))
    result = subprocess.run([*cargo, "metadata", "--locked", "--offline", "--format-version", "1",
                             *([] if all_targets else ["--filter-platform", host]), *(["--manifest-path", str(manifest)] if manifest else [])], cwd=root, check=True,
                            capture_output=True, text=True)
    return json.loads(result.stdout)


def copy_notices(root: Path, destination: Path, metadata: CargoGraph) -> None:
    """Stage the supplied locked graph for product or cross-target inventory review.

    Args:
        root: Checkout containing retained licenses.
        destination: New directory for legal files.
        metadata: Complete Cargo package and resolution records for this selection.
    Raises:
        ValueError: Required attribution, license or provenance unavailable.
    """
    included = {node["id"] for node in metadata["resolve"]["nodes"]}
    third_party = (root / "third-party").resolve()
    packages = [package for package in metadata["packages"]
                if package["id"] in included and (package["source"]
                    or Path(package["manifest_path"]).resolve().is_relative_to(third_party))]
    destination.mkdir(parents=True)
    records = []
    for package in sorted(packages, key=lambda package: (package["name"], package["version"])):
        source_package, source_directory, files, reviewed = select_sources(root, package, packages)
        target = destination / f"{package['name']}-{package['version']}"
        target.mkdir()
        for path in files:
            if path.is_symlink() or path.stat().st_size > 1024 * 1024:
                raise ValueError("Invalid dependency notice source")
            copied = target / path.relative_to(source_directory)
            copied.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, copied)
        if reviewed or (Path(package["manifest_path"]).parent / "LICENSES").is_dir():
            retain_authors(Path(package["manifest_path"]).parent, target, package)
        records.append({"name": package["name"], "version": package["version"],
                        "license": package["license"], "repository": package["repository"],
                        "notice_source": f"{source_package['name']}-{source_package['version']}",
                        "files": [str(path.relative_to(source_directory)) for path in files]})
    (destination / "manifest.json").write_text(json.dumps(records, indent=2) + "\n", encoding="utf-8")


def retain_authors(directory: Path, target: Path, package: CargoGraph) -> None:
    """Retain REUSE credits from source headers alongside the package declarations."""
    authors = set(package.get("authors", []))
    for source in directory.rglob("*"):
        if source.is_file() and source.suffix in (".rs", ".h", ".cpp"):
            with source.open("rb") as stream:
                header = stream.read(8192).decode("utf-8", errors="replace")
            for line in header.splitlines():
                if "SPDX-FileCopyrightText:" in line:
                    authors.add(line.partition("SPDX-FileCopyrightText:")[2].strip())
    (target / "AUTHOR-NOTICES").write_text("\n".join(sorted(authors)) + "\n", encoding="utf-8")


def reviewed_bundle(root: Path, package: CargoGraph, directory: Path) -> tuple[Path, list[Path], bool]:
    """Resolve missing registry terms against versioned source provenance."""
    files = []
    source_directory = directory
    reviewed = None
    if package["version"] == "0.7.3" and package["name"] in {
        "cxx-qt", "cxx-qt-build", "cxx-qt-gen", "cxx-qt-lib", "cxx-qt-macro", "qt-build-utils"
    }:
        reviewed = "cxx-qt-0.7.3"
    if (package["name"], package["version"]) == ("codespan-reporting", "0.11.1"):
        reviewed = "codespan-reporting-0.11.1"
    if reviewed:
        source_directory = root / "tools/packaging/resources" / reviewed
        origin = json.loads((source_directory / "provenance.json").read_text())
        vcs = json.loads((directory / ".cargo_vcs_info.json").read_text())
        if vcs["git"]["sha1"] != origin["commit"] or package["repository"].rstrip("/") != origin["repository"]:
            raise ValueError("Reviewed dependency license origin changed")
        for name, digest in origin["files"].items():
            actual = hashlib.sha256((source_directory / name).read_bytes()).hexdigest()
            if actual != digest:
                raise ValueError(
                    f"Reviewed dependency license checksum changed: {reviewed}/{name} "
                    f"(expected {digest}, got {actual})")
        files = notice_files(source_directory) + [source_directory / "provenance.json"]
        return source_directory, files, True
    resources = root / "tools/packaging/resources/inventory"
    key = f"{package['name']}-{package['version']}"
    origins = json.loads((resources / "origins.json").read_bytes())
    if key in origins:
        origin = origins[key]
        vcs = json.loads((directory / ".cargo_vcs_info.json").read_bytes())
        if vcs["git"]["sha1"] != origin["commit"] or package["repository"] != origin["repository"]:
            raise ValueError(f"Changed license source for {key}")
        source_directory = resources
        files = reviewed_files(resources, origin["files"])
    return source_directory, files, False


def select_sources(root: Path, package: CargoGraph, packages: list[CargoGraph]) -> tuple[CargoGraph, Path, list[Path], bool]:
    """Find original, peer, reviewed or vendored legal texts for one package."""
    third_party = (root / "third-party").resolve()
    source_package = package
    directory = Path(package["manifest_path"]).parent
    source_directory = directory
    files = notice_files(directory)
    if not files and package["name"] == "r-efi" and (directory / "AUTHORS").is_file():
        files = [directory / "AUTHORS"]
    if not files and package["name"] in SHARED_NOTICE_SOURCES:
        # The proc-macro's crate archive omits its repository-wide MIT file.
        # Preserve the same repository/author's full notice from the pinned peer.
        name, release = SHARED_NOTICE_SOURCES[package["name"]]
        source_package = next(candidate for candidate in packages if candidate["name"] == name and candidate["version"] == release)
        if source_package["repository"] != package["repository"] or source_package["license"] != package["license"]:
            raise ValueError("Shared dependency notice source changed")
        source_directory = Path(source_package["manifest_path"]).parent
        files = notice_files(source_directory)
    reviewed = False
    if not files and package["source"]:
        source_directory, files, reviewed = reviewed_bundle(root, package, directory)
    if package["source"] is None and directory.is_relative_to(third_party):
        owner = directory.relative_to(third_party).parts
        if len(owner) < 2:
            raise ValueError(f"Vendored package has no project and component owner: {directory}")
        source_directory = third_party.joinpath(*owner[:2])
        files = component_notices(source_directory)
    if not files:
        raise ValueError(f"Dependency needs a reviewed full license notice: {package['name']}")
    return source_package, source_directory, files, reviewed


def notice_files(directory: Path) -> list[Path]:
    """Find full root notices and REUSE license texts with author attribution.

    Args:
        directory: One pinned Cargo source root.
    Returns:
        Sorted notice paths, preserving LICENSES subdirectory identity.
    Raises:
        ValueError for a redirected license directory.
    """
    selected = [path for path in directory.iterdir() if path.is_file() and
                path.name.upper().startswith(NOTICE_PREFIXES)]
    licenses = directory / "LICENSES"
    if licenses.is_symlink():
        raise ValueError("License directory cannot be a symlink")
    if licenses.is_dir():
        selected.extend(path for path in licenses.rglob("*") if path.is_file())
        # REUSE's generic texts keep their actual author notices in source/README.
        readme = directory / "README.md"
        if readme.is_file():
            selected.append(readme)
    return sorted(set(selected))


def reviewed_files(folder: Path, expected: dict[str, str]) -> list[Path]:
    """Validate byte-pinned flat legal resources before use.

    Args:
        folder: Reviewed resource root.
        expected: Notice basenames and their SHA-256 digests.
    Returns:
        Verified paths in stable order.
    Raises:
        ValueError: Absent, empty, redirected or mismatched legal material.
    """
    if not expected:
        raise ValueError(f"Missing license text in {folder}")
    files = []
    for name, checksum in sorted(expected.items()):
        path = folder / name
        if Path(name).name != name or path.is_symlink() or not path.is_file() or not path.stat().st_size:
            raise ValueError(f"Invalid license source: {path}")
        if hashlib.sha256(path.read_bytes()).hexdigest() != checksum:
            raise ValueError(f"License checksum changed: {path}")
        files.append(path)
    return files


# These documents share relative links and always travel together.
NOTICE_DOCUMENTS = ("THIRD_PARTY_NOTICES.md", "THIRD_PARTY_LICENSES.md", "THIRD_PARTY_QT.md")


def stage_inventory(root: Path, destination: Path) -> None:
    """Ship verified notices beside the product-specific dependency manifest.

    Args:
        root: Repository containing the reviewed publication.
        destination: Product notice directory.
    Raises:
        ValueError: A reviewed document is unavailable or changed.
    """
    receipt = root / "tools/packaging/resources/inventory/publication.json"
    hashes = json.loads(receipt.read_bytes())["outputs"]
    for path in reviewed_files(root, {name: hashes[name] for name in NOTICE_DOCUMENTS}):
        shutil.copy2(path, destination / path.name)
