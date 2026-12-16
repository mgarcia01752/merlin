#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Publish the locked source inventory and verify its offline distribution copies."""
from __future__ import annotations

import argparse
import hashlib
from html import escape
import json
from pathlib import Path
import tempfile
import tomllib
from typing import Iterable

from common import ROOT
from license_graph import WORKSPACES, PackageKey, assemble, locked
from notices import component_notices, reviewed_files
from qt_notices import qt, qt_notices

RESOURCES = ROOT / "tools/packaging/resources/inventory"
RECEIPT = RESOURCES / "publication.json"
INDEX = "THIRD_PARTY_NOTICES.md"
TEXTS = "THIRD_PARTY_LICENSES.md"
QT_TEXTS = "THIRD_PARTY_QT.md"
SOURCES = ("NOTICE", "LICENSE", "apps/qt/NOTICE", "apps/qt/LICENSE", "apps/qt/third-party/pnm-NOTICE",
           "apps/qt/third-party/pnm-LICENSE", "crates/fec-codec/LICENSE-MIT", "crates/fec-codec/LICENSE-APACHE",
           "crates/ofdm/resources/qam-table/LICENSE", "crates/ofdm/resources/qam-table/NOTICE",
           "packaging/windows/runtime-NOTICE.txt", "packaging/windows/wix-ui-LICENSE.txt",
           "tools/packaging/resources/icu-73.2-LICENSE")
PINS = ("tools/python/typing-requirements.txt", "tools/python/api-docs-requirements.txt")
# Preserve Cargo's legacy slash spelling and compound expressions exactly as published.
CARGO_TERMS = frozenset(("MIT OR Apache-2.0", "MIT", "Apache-2.0 OR MIT", "MIT/Apache-2.0", "Unicode-3.0",
    "Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT", "Unlicense OR MIT", "ISC", "Apache-2.0",
    "0BSD", "MIT OR Apache-2.0 OR LGPL-2.1-or-later", "CDLA-Permissive-2.0", "BSD-2-Clause OR Apache-2.0 OR MIT",
    "Zlib OR Apache-2.0 OR MIT", "Zlib", "Apache-2.0 AND ISC", "Apache-2.0 OR ISC OR MIT", "BSD-3-Clause",
    "Apache-2.0 WITH LLVM-exception", "(MIT OR Apache-2.0) AND Unicode-3.0"))


def clean(value: str) -> str:
    """Keep upstream prose in a single Markdown table cell."""
    return escape(" ".join(value.split()), quote=False).replace("|", "&#124;").replace("[", "&#91;").replace("]", "&#93;")


def digest(data: bytes) -> str:
    """Return the exact content identity used in the review receipt."""
    return hashlib.sha256(data).hexdigest()


class Appendix:
    """Deduplicate identical texts and retain separate anchors for every differing notice."""
    def __init__(self, filename: str) -> None:
        """Start a fresh in-memory text archive."""
        self.filename = filename
        self.texts: dict[str, str] = {}

    def link(self, path: Path, name: str = "") -> str:
        """Read a legal file and return a stable direct link to its full text."""
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Invalid license source: {path}")
        text = path.read_text(encoding="utf-8")
        if not text.strip():
            raise ValueError(f"Missing license text: {path}")
        key = digest(text.encode())[:16]
        if self.texts.setdefault(key, text) != text:
            raise ValueError("Conflicting legal text identifiers")
        return f"[{clean(name or path.name)}]({self.filename}#text-{key})"

    def render(self) -> str:
        """Use fences longer than any contained Markdown example."""
        title = "Qt source notices" if self.filename == QT_TEXTS else "License texts and notices"
        rows = [f"# {title}", f"Generated with the [component index]({INDEX}). Identical texts share one entry."]
        for key, text in sorted(self.texts.items()):
            fence = "~~~" if "```" in text else "```"
            if fence in text:
                raise ValueError(f"Unsafe legal text fence: {key}")
            rows.append(f"## Text {key}\n\n{fence}text\n{text.rstrip(chr(10))}\n{fence}")
        return "\n\n".join(rows) + "\n"


def legal_sources() -> list[Path]:
    """Include the original licenses for nested fixtures as well as their parent components."""
    files = [ROOT / path for path in SOURCES]
    for folder in ("third-party/raven/pnm", "third-party/cxx-qt/cxx-qt-build"):
        files.extend(component_notices(ROOT / folder))
    for kind in ("LICENSE", "NOTICE"):
        files.extend((ROOT / "examples").rglob(kind))
    return sorted(set(files))


def terms(appendix: Appendix, files: Iterable[Path]) -> str:
    """Require a nonempty selection of authoritative texts for a record."""
    links = [appendix.link(path) for path in files]
    if not links:
        raise ValueError("Missing license text")
    return " · ".join(links)


def registry(folder: Path, appendix: Appendix) -> list[str]:
    """Render all locked Rust packages and their actual dependency-edge classifications."""
    records = assemble(ROOT, folder)
    origins = json.loads((RESOURCES / "origins.json").read_bytes())
    direct = sum("direct" in item.roles for item in records.values())
    rows = [f"{len(records)} registry versions. {direct} have at least one direct edge from a local package. "
            f"The other {len(records)-direct} are transitive only. Core includes the libraries and CLI. "
            "Desktop, Wheel, Example and PNM identify additional lockfiles. Roles describe incoming Cargo "
            "edges across these graphs. Normal edges can also be below a build tool. A target or optional "
            "edge need not be active on a particular system. The disabled cfg(any()) tool is lock-only. "
            "Registry sources are unmodified. Each source link opens the exact published version.",
            "", "| Package and source | Role and author | Workspace and edges | Declared license and full texts |",
            "| --- | --- | --- | --- |"]
    for (name, version), item in sorted(records.items()):
        package = item.package
        label = f"{name}-{version}"
        repo = package.get("repository") or f"https://crates.io/crates/{name}/{version}"
        if not repo.startswith("https://") or package["license"] not in CARGO_TERMS:
            raise ValueError(f"Unreviewed repository or license: {label} {repo} {package['license']}")
        files = sorted(p for p in (folder / label).rglob("*") if p.is_file() and p.name != "provenance.json")
        if name == "r-efi":
            files.extend([ROOT / "LICENSE", RESOURCES / "LGPL-2.1-or-later.txt"])
        if label in origins and "objc2" in repo:
            files.append(RESOURCES / "MIT.txt")
            if name == "dispatch2":
                files.extend([ROOT / "LICENSE", RESOURCES / "Zlib.txt"])
        author = ", ".join(package.get("authors", [])) or "See retained credits"
        access = ", ".join(sorted(item.scopes)) + " · " + ", ".join(sorted(item.roles))
        rows.append(f"| [{name} {version}]({repo}) · [source](https://docs.rs/crate/{name}/{version}/source/) | {clean(package['description'])} "
                    f"· {clean(author)} | {access} | `{package['license']}` · {terms(appendix, files)} |")
    return rows


def python_records(appendix: Appendix) -> list[str]:
    """Check pinned Python tooling independently from the wheel's runtime metadata."""
    pins = {"aqtinstall": qt.AQT_VERSION, "matplotlib": "3.10.8"}
    for path in PINS:
        for line in (ROOT / path).read_text(encoding="utf-8").splitlines():
            if line and not line.startswith("#"):
                name, version = line.split("==")
                pins[name] = version
    package = tomllib.loads((ROOT / "bindings/python/pyproject.toml").read_text(encoding="utf-8"))
    if package["project"].get("dependencies") or package["build-system"]["requires"] != ["maturin==" + pins["maturin"]]:
        raise ValueError("Reconcile Python runtime or build dependencies")
    metadata = json.loads((RESOURCES / "python.json").read_bytes())
    if pins != {k: v["version"] for k, v in metadata.items()}:
        raise ValueError("Python tool versions differ from retained notices")
    rows = ["| Pinned tool | Author and purpose | License and retained files |", "| --- | --- | --- |"]
    for name, data in sorted(metadata.items(), key=lambda pair: pair[0].lower()):
        files = reviewed_files(RESOURCES, data["files"])
        if not data["author"] or not data["license"]:
            raise ValueError(f"Missing Python attribution for {name}")
        link = data.get("source", f"https://pypi.org/project/{name}/{pins[name]}/")
        rows.append(f"| [{name} {pins[name]}]({link}) | {clean(data['author'])} · {clean(data['summary'])} "
                    f"| {clean(data['license'])} · {terms(appendix, files)} |")
    return rows


def qt_records(folder: Path, appendix: Appendix) -> list[str]:
    """Map upstream Qt attribution entries to the exact files selected by the desktop collector."""
    qt_notices(folder)
    modules = json.loads((folder / "qt-source-provenance.json").read_bytes())
    if modules != json.loads((RESOURCES / "qt.json").read_bytes()):
        raise ValueError("Qt source version or archive digest differs from the reviewed inventory")
    rows = ["| Qt source and revision | Attribution and usage | License and full record |", "| --- | --- | --- |"]
    base = folder / "qt"
    for module in modules:
        name, version = module["module"], module["version"]
        source = f"https://github.com/qt/{name}/tree/v{version}"
        rows.append(f"| [{name} {version}]({source}) | The Qt Company and contributors | See module terms below |")
        for path in sorted((base / f"{name}-{version}").rglob("qt_attribution.json")):
            data = json.loads(path.read_bytes(), strict=False)
            for entry in data if isinstance(data, list) else [data]:
                authors = entry.get("Copyright") or (path.parent / entry["CopyrightFile"]).read_text(encoding="utf-8")
                if isinstance(authors, list):
                    authors = " ".join(authors)
                if not authors.strip() or not entry["LicenseId"]:
                    raise ValueError(f"Missing Qt attribution: {path}")
                origin = path.relative_to(base).as_posix()
                revision = entry.get("Version") or f"{name} {version}"
                rows.append(f"| {clean(entry['Name'])} · {clean(revision)} | {clean(entry['QtUsage'])} "
                            f"| {clean(entry['LicenseId'])} · {appendix.link(path, entry['Id'])} · `{origin}` |")
    rows += ["", "### Qt source license files", "", "Match a record’s LicenseFile, LicenseFiles or CopyrightFile "
             "relative to its directory. Module LICENSES folders supply the named terms.", ""]
    for path in sorted(base.rglob("*")):
        if path.is_file() and path.name != "qt_attribution.json":
            rows.append("- " + appendix.link(path, path.relative_to(base).as_posix()))
    return rows


def documents(folder: Path) -> dict[str, bytes]:
    """Generate three navigable documents from actual offline sources."""
    licensed, desktop = Appendix(TEXTS), Appendix(QT_TEXTS)
    index = (RESOURCES / "overview.md.in").read_text(encoding="utf-8")
    for token, lines in (("@CARGO@", registry(folder / "cargo", licensed)),
                         ("@QT@", qt_records(folder / "desktop", desktop)),
                         ("@PYTHON@", python_records(licensed))):
        if index.count(token) != 1:
            raise ValueError(f"Missing template section {token}")
        index = index.replace(token, "\n".join(lines))
    local = ["- " + licensed.link(path, path.relative_to(ROOT).as_posix()) for path in legal_sources()]
    for name, record in json.loads((RESOURCES / "origins.json").read_bytes()).items():
        source = record.get("source") or record["repository"] + "/tree/" + record["commit"]
        local.append(f"- [{name}]({source}) · {terms(licensed, reviewed_files(RESOURCES, record['files']))}")
    index = index.replace("@LOCAL@", "\n".join(local))
    return {INDEX: index.encode(), TEXTS: licensed.render().encode(), QT_TEXTS: desktop.render().encode()}


def inputs() -> dict[str, str]:
    """Fingerprint notice sources and external dependencies independently of MERLIN release bumps."""
    paths = legal_sources() + [ROOT / p for p in PINS] + [ROOT / "bindings/python/pyproject.toml",
        ROOT / "packaging/windows/wix-ui-provenance.json", ROOT / "tools/packaging/resources/icu-73.2-provenance.json"]
    paths.extend(path for path in RESOURCES.parent.rglob("*") if path.is_file() and path != RECEIPT)
    sources = {p.relative_to(ROOT).as_posix(): digest(p.read_bytes().replace(b"\r\n", b"\n")) for p in paths}
    for scope, folder in WORKSPACES.items():
        lock = tomllib.loads((ROOT / folder / "Cargo.lock").read_text(encoding="utf-8"))["package"]
        external = [dict(p) if p.get("source") else {"name": p["name"], "dependencies": p.get("dependencies", [])}
                    for p in lock]
        sources[scope] = digest(json.dumps(external, sort_keys=True).encode())
    manifests = {ROOT / folder / "Cargo.toml" for folder in WORKSPACES.values()}
    manifests.update(ROOT.glob("crates/*/Cargo.toml"))
    manifests.update(ROOT.glob("third-party/*/*/Cargo.toml"))
    manifests.update(ROOT.glob("third-party/raven/pnm/*/*/Cargo.toml"))
    for path in manifests:
        manifest = tomllib.loads(path.read_text(encoding="utf-8"))
        if not path.is_relative_to(ROOT / "third-party"):
            manifest.get("package", {}).pop("version", None)
        sources[path.relative_to(ROOT).as_posix()] = digest(json.dumps(manifest, sort_keys=True).encode())
    sources["Qt"] = qt.QT_VERSION
    sources["aqtinstall"] = qt.AQT_VERSION
    return sources


def verify_registry(index: str) -> None:
    """Compare each published package and its source scope to the independent lockfiles."""
    scopes: dict[PackageKey, set[str]] = {}
    for scope, folder in WORKSPACES.items():
        packages = tomllib.loads((ROOT / folder / "Cargo.lock").read_text(encoding="utf-8"))["package"]
        for package in packages:
            if "source" in package:
                scopes.setdefault((package["name"], package["version"]), set()).add(scope)
    for line in index.splitlines():
        if not line.startswith("| [") or "https://docs.rs/crate/" not in line:
            continue
        identity, _, access, terms_cell = line.split(" | ")
        name, version = identity[3:].split("]", 1)[0].split()
        expected = scopes.pop((name, version), None)
        if not expected or f"(https://docs.rs/crate/{name}/{version}/source/)" not in identity:
            raise ValueError(f"Incorrect or duplicate locked version: {name} {version}")
        if set(access.split(" · ")[0].split(", ")) != expected:
            raise ValueError(f"Incorrect distribution scope: {name} {version}")
        if f"({TEXTS}#text-" not in terms_cell:
            raise ValueError(f"Missing license text: {name} {version}")
    if scopes:
        raise ValueError(f"Missing locked version: {min(scopes)}")


def verify_receipt(expected: dict[str, dict[str, str]], published: dict[str, bytes]) -> None:
    """Check clean-checkout publication integrity without downloading any upstream sources."""
    actual = inputs()
    for key in sorted(actual.keys() | expected["inputs"].keys()):
        if actual.get(key) != expected["inputs"].get(key):
            raise ValueError(f"Stale notice source or dependency version: {key}")
    for name in (INDEX, TEXTS, QT_TEXTS):
        if digest(published[name]) != expected["outputs"][name]:
            raise ValueError(f"Stale generated inventory: {name}")
    index = published[INDEX].decode()
    verify_registry(index)
    for path in legal_sources():
        if path.relative_to(ROOT).as_posix() not in index:
            raise ValueError(f"Missing copyright attribution: {path}")


def main() -> None:
    """Verify a fresh checkout or rebuild the reviewed documents from locked source archives."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("verify", "check", "write"))
    mode = parser.parse_args().mode
    if mode != "verify":
        (ROOT / "local").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=ROOT / "local", prefix="notices-") as directory:
            generated = documents(Path(directory))
        if mode == "write":
            receipt = {"inputs": inputs(), "outputs": {k: digest(v) for k, v in generated.items()}}
            verify_receipt(receipt, generated)
            for name, data in generated.items():
                (ROOT / name).write_bytes(data)
            RECEIPT.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8")
        for name, data in generated.items():
            if data != (ROOT / name).read_bytes():
                raise ValueError(f"Stale inventory: {name}. Review source changes before running write.")
    verify_receipt(json.loads(RECEIPT.read_bytes()), {p: (ROOT / p).read_bytes() for p in (INDEX, TEXTS, QT_TEXTS)})
    print(f"Verified {len(locked(ROOT))} locked registry identities and all published notices")


if __name__ == "__main__":
    main()
