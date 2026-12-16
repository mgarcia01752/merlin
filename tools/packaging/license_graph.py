# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Join source and product roles using the same locked graphs as native package staging."""
from __future__ import annotations

from dataclasses import dataclass, field
import hashlib
from pathlib import Path
import tomllib
from typing import TypeAlias

from notices import cargo_graph, copy_notices

# Stable display keys for the five independently locked build roots.
WORKSPACES = {"Core": ".", "Desktop": "apps/qt", "Wheel": "bindings/python",
              "Example": "examples/api/third-party-upstream-rust", "PNM": "third-party/raven/pnm"}
# Registry name and exact version disambiguate packages across lockfiles.
PackageKey: TypeAlias = tuple[str, str]
# Metadata of a package in Cargo's format-version 1 response.
Package: TypeAlias = dict[str, object]


@dataclass
class Component:
    """A versioned Cargo source and the union of its incoming dependency roles."""
    package: Package
    scopes: set[str] = field(default_factory=set)
    roles: set[str] = field(default_factory=set)


def locked(root: Path) -> dict[PackageKey, str]:
    """Check source identities across all five locks, including never-enabled target edges."""
    result = {}
    for folder in WORKSPACES.values():
        for record in tomllib.loads((root / folder / "Cargo.lock").read_text(encoding="utf-8"))["package"]:
            if "source" in record:
                key = record["name"], record["version"]
                if result.setdefault(key, record["checksum"]) != record["checksum"]:
                    raise ValueError(f"Conflicting registry checksums: {key}")
    return result


def classify(packages: dict[str, Package], nodes: list[Package], scope: str,
             records: dict[PackageKey, Component]) -> None:
    """Distinguish direct and transitive edges from where their source may be consumed."""
    for node in nodes:
        parent = packages[node["id"]]
        for edge in node["deps"]:
            child = packages[edge["pkg"]]
            if not child["source"]:
                continue
            key = child["name"], child["version"]
            item = records.setdefault(key, Component(child))
            item.scopes.add(scope)
            item.roles.add("transitive" if parent["source"] else "direct")
            if any(dep["optional"] and dep["name"] == child["name"] for dep in parent["dependencies"]):
                item.roles.add("optional")
            for kind in edge["dep_kinds"]:
                item.roles.add(kind["kind"] or "normal")
                if kind["target"]:
                    item.roles.add("target")


def include_inactive_tool(records: dict[PackageKey, Component], expected: dict[PackageKey, str]) -> None:
    """Recover only the explicitly reviewed, disabled cxx tool from the source cache."""
    # Cargo omits the permanently false cfg(any()) build edge in cxx from metadata.
    for name, version in expected.keys() - records.keys():
        if name != "cxxbridge-cmd":
            raise ValueError(f"Unresolved lock entry: {name} {version}")
        directory = Path(records["cxx", version].package["manifest_path"]).parents[1]
        manifest = directory / f"{name}-{version}/Cargo.toml"
        info = tomllib.loads(manifest.read_text(encoding="utf-8"))["package"]
        if (info["name"], info["version"]) != (name, version):
            raise ValueError(f"Incorrect source version: {manifest}")
        package = dict(info, manifest_path=str(manifest), source="registry", id=name)
        records[name, version] = Component(package, {"Desktop"}, {"transitive", "build", "cfg(any())"})


def assemble(root: Path, stage: Path) -> dict[PackageKey, Component]:
    """Read the complete source graph and collect retained license bytes once per version."""
    records: dict[PackageKey, Component] = {}
    for scope, folder in WORKSPACES.items():
        graph = cargo_graph(root, root / folder / "Cargo.toml", all_targets=True)
        packages = {p["id"]: p for p in graph["packages"]}
        classify(packages, graph["resolve"]["nodes"], scope, records)
    expected = locked(root)
    include_inactive_tool(records, expected)
    if records.keys() != expected.keys():
        raise ValueError("Metadata and lockfile versions differ")
    for key, item in records.items():
        path = Path(item.package["manifest_path"])
        cache = path.parents[3] / "cache" / path.parents[1].name / (path.parent.name + ".crate")
        if hashlib.sha256(cache.read_bytes()).hexdigest() != expected[key]:
            raise ValueError(f"Upstream crate digest mismatch: {key}")
    packages = [item.package for item in records.values()]
    copy_notices(root, stage, {"packages": packages, "resolve": {"nodes": [{"id": p["id"]} for p in packages]}})
    return records
