#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Build local Basic Rust API and Basic Python API HTML, without publication."""
from __future__ import annotations
from collections.abc import Iterable, Sequence
from types import ModuleType, BuiltinFunctionType, SimpleNamespace
from api_reference_support import NativeClass, NativeFunction, NativeInventory, ReferenceEntry
import argparse
import hashlib
import html
import importlib.machinery
from importlib.metadata import version
import inspect
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

from api_reference_support import public_exports, public_members, public_operations

ROOT = Path(__file__).resolve().parents[2]
OUTPUT = ROOT / "local/api-reference"


def native_inventory(module: ModuleType | SimpleNamespace, expected_version: str) -> NativeInventory:
    """Validate a real native extension and enumerate its exported API metadata.

    Args:
        module: Imported merlin extension; no object construction is performed.
        expected_version: Checkout VERSION string required for matching references.
    Returns:
        JSON-compatible class/member/signature inventory.
    Raises:
        ValueError for a mocked/non-native module, version drift or export omission.
    """
    # Mixed wheels use one private extension; older wheels used merlin.merlin.
    # Read actual native objects rather than the import-only compatibility shim.
    native = getattr(module, "_native", getattr(module, "merlin", module))
    artifact_name = getattr(native, "__file__", None)
    if not isinstance(artifact_name, str):
        raise ValueError("Documentation requires a native module with a file path")
    artifact = Path(artifact_name).resolve()
    if not any(str(artifact).endswith(suffix)
               for suffix in importlib.machinery.EXTENSION_SUFFIXES):
        raise ValueError("Documentation requires the real native merlin extension")
    if module.__version__ != expected_version:
        raise ValueError("Installed merlin version differs from checkout VERSION; rebuild/install the wheel")

    def class_records(exports: Iterable[tuple[str, type]]) -> list[NativeClass]:
        """Describe native class signatures and members without constructing instances."""
        records: list[NativeClass] = []
        for name, value in exports:
            try:
                signature = str(inspect.signature(value))
            except (TypeError, ValueError):
                signature = None
            records.append({"name": name, "canonical_name": value.__name__,
                            "module": value.__module__, "signature": signature,
                            "constructible": "__new__" in vars(value),
                            "members": public_members(value), "operations": public_operations(value)})
        return records

    native_classes, native_functions = public_exports(native)
    functions: list[NativeFunction] = []
    seen = set()

    def add_functions(namespace: str, exports: Iterable[tuple[str, BuiltinFunctionType]]) -> None:
        """Collect native function signatures under their actual public namespace."""
        for name, value in exports:
            functions.append({"namespace": namespace, "name": name, "kind": "function",
                              "canonical_name": value.__name__, "module": value.__module__,
                              "signature": str(inspect.signature(value))})
            seen.add(value)

    # A mixed wheel may expose a native function only through a direction or common.
    # Enumerate the public root itself to retain actual aliases and avoid private imports.
    add_functions("merlin", sorted((name, value) for name, value in vars(module).items()
                                   if not name.startswith("_") and inspect.isbuiltin(value)))
    namespaces = {}
    for name in ("downstream", "upstream", "common"):
        direction = getattr(module, name, None)
        if direction is None:
            continue
        exported, callables = public_exports(direction)
        namespaces[name] = class_records(exported)
        add_functions("merlin." + name, callables)
    for name, value in native_functions:
        if value not in seen:
            raise ValueError(f"Native function has no public import: {name}")
    root_classes = [name for name, value in native_classes if getattr(module, name, None) is value]
    return {"version": expected_version, "native_artifact": str(artifact),
            "classes": class_records(native_classes), "root_class_names": root_classes,
            "namespaces": namespaces, "functions": functions}


def reference_entries(inventory: NativeInventory) -> list[ReferenceEntry]:
    """Resolve actual public class and module-function imports for searchable pages.

    Args:
        inventory: Root and directional class metadata from the installed wheel.
    Returns:
        Entries with full import names, page paths and canonical member targets.
        Aliases retain their own class anchor and link to the owning class page.
    """
    root_names = inventory.get("root_class_names")
    root_classes = inventory["classes"]
    if root_names is not None:
        root_classes = [item for item in root_classes if item["name"] in root_names]
    groups: list[tuple[str, Sequence[NativeClass | NativeFunction]]] = [("merlin", root_classes)]
    groups.extend(("merlin." + name, items)
                  for name, items in inventory.get("namespaces", {}).items())
    for function in inventory.get("functions", []):
        groups.append((function["namespace"], [function]))
    entries: dict[str, ReferenceEntry] = {}
    for module, items in groups:
        for item in items:
            name = item["name"]
            full_name = module + "." + name
            if full_name in entries:
                raise ValueError(f"Duplicate documented import: {full_name}")
            prefix = module.removeprefix("merlin").lstrip(".").replace(".", "/")
            page = (Path(prefix) / name).as_posix()
            entries[full_name] = {"full_name": full_name, "page": page,
                                  "item": item, "module": module,
                                  "target_name": full_name, "target_page": page}
    for entry in entries.values():
        item = entry["item"]
        canonical = item.get("module", entry["module"]) + "." + item.get("canonical_name", item["name"])
        target = entries.get(canonical, entry)
        entry["target_name"] = target["full_name"]
        entry["target_page"] = target["page"]
    return list(entries.values())


def generate_sources(inventory: NativeInventory) -> Path:
    """Stage searchable root and namespace pages from installed native exports.

    Args:
        inventory: Validated native class inventory, including exact aliases.
    Returns:
        Ignored generated source directory; tracked guides remain unchanged.
    """
    source = OUTPUT / "python-source"
    shutil.copytree(ROOT / "docs/reference/python-api", source, dirs_exist_ok=True)
    listings: dict[str, list[str]] = {}
    for entry in reference_entries(inventory):
        item, name = entry["item"], entry["full_name"]
        listings.setdefault(entry["module"], []).append(item["name"])
        heading = f"{name}\n{'=' * len(name)}\n\n"
        if item.get("kind") == "function":
            text = heading + f".. autofunction:: {name}\n"
        elif entry["target_name"] != name:
            text = (heading + f"Alias for :class:`{entry['target_name']}`; both imports name the same native class.\n\n"
                    f".. autoclass:: {name}\n\n"
                    f"See :doc:`/{entry['target_page']}` for all methods and properties.\n")
        else:
            notice = ""
            if not item.get("constructible", False):
                notice = "Use the documented factory methods or returned results; no public constructor is provided.\n\n"
            text = (heading + notice + f".. autoclass:: {name}\n   :members:\n   :undoc-members:\n"
                    "   :special-members: __iter__, __len__, __getitem__\n")
        path = source / (entry["page"] + ".rst")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    for module, names in listings.items():
        prefix = module.removeprefix("merlin").lstrip(".")
        title = module + (" compatibility imports" if not prefix else " namespace")
        listing = [title, "=" * len(title), "", ".. toctree::", "   :maxdepth: 1", ""]
        listing.extend("   " + name for name in names)
        path = source / prefix / "index.rst" if prefix else source / "classes.rst"
        path.write_text("\n".join(listing) + "\n", encoding="utf-8")
    return source


def validate_pages(inventory: NativeInventory) -> None:
    """Require each import anchor, canonical member and searchable index.

    Args:
        inventory: Actual native export inventory used for this Sphinx build.
    Raises:
        ValueError for missing class/member anchors or leaked interpreter tokens.
        OSError for absent generated pages or search artifacts.
    """
    for entry in reference_entries(inventory):
        name = entry["full_name"]
        page = (OUTPUT / "python" / (entry["page"] + ".html")).read_text(encoding="utf-8")
        if f'id="{name}"' not in page:
            kind = entry["item"].get("kind", "class")
            raise ValueError(f"Missing generated API {kind}: {name}")
        member_page = (OUTPUT / "python" / (entry["target_page"] + ".html")).read_text(encoding="utf-8")
        target_name = entry["target_name"]
        item = entry["item"]
        members = item.get("members", [])
        if not isinstance(members, list):
            raise ValueError(f"Invalid native member inventory for {name}")
        for member in members:
            if f'id="{target_name}.{member}"' not in member_page:
                raise ValueError(f"Missing generated API member: {name}.{member}")
        if "Interpreter token" in page or "* `py`" in page:
            raise ValueError(f"Hidden interpreter argument leaked into {name} docs")
    for name in ("search.html", "searchindex.js", "genindex.html"):
        if not (OUTPUT / "python" / name).is_file():
            raise ValueError(f"Missing searchable reference output: {name}")


def link_rust_pages(root: Path) -> None:
    """Connect the staged rustdoc pages without exposing hidden API items.

    Args:
        root: Disposable copy of the compiler output with all six crates.
    Returns:
        None. Only staged pages change, never source or cached rustdoc.
    """
    hidden = "merlin_api/retention/support/trait.RetainedPayload.html"
    source = "src/merlin_api/retention/support.rs.html"
    if not (root / source).is_file():
        raise ValueError("Missing ownership walker source in rustdoc")
    for page in root.rglob("*.html"):
        if page.is_relative_to(root / "src"):
            continue
        content = page.read_text(encoding="utf-8")
        linked = content.replace("merlin_api/control/trait.Cancellation.html",
                                 "merlin_api/trait.Cancellation.html")
        if not (root / hidden).exists():
            linked = linked.replace(hidden + '#tymethod.retained_children"', source + '"')
            linked = linked.replace(hidden + '"', source + '"')
        if linked != content:
            page.write_text(linked, encoding="utf-8")
    index = root / "index.html"
    if not index.exists():
        index.write_text('<!doctype html><html lang="en"><meta charset="utf-8">'
                         '<title>MERLIN Rust</title><a href="merlin/index.html">MERLIN Rust API</a>'
                         '</html>', encoding="utf-8")


def main() -> None:
    """Build strict Rust/Python references with the current interpreter and checkout.

    Args:
        CLI --python-only skips rustdoc; it does not refresh the Rust output.
    Returns:
        None after printing the local landing path and total wall time.
    Raises:
        Import/validation/subprocess errors; no publishing or installation occurs.
    """
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--python-only", action="store_true", help="Skip rustdoc generation")
    args = parser.parse_args()
    started = time.perf_counter()
    import merlin
    if version("sphinx") != "8.1.3":
        raise ValueError("Install tools/python/api-docs-requirements.txt in this local environment")
    inventory = native_inventory(merlin, (ROOT / "VERSION").read_text().strip())
    inventory["native_sha256"] = hashlib.sha256(Path(inventory["native_artifact"]).read_bytes()).hexdigest()
    # Output ownership is fixed to ignored local/: reject redirected staging.
    for directory in (ROOT / "local", OUTPUT):
        if directory.is_symlink():
            raise ValueError("Refuse redirected API documentation output")
    if OUTPUT.exists() and any(path.is_symlink() for path in OUTPUT.rglob("*")):
        raise ValueError("Refuse redirected generated API documentation")
    marker = OUTPUT / ".merlin-api-reference"
    if OUTPUT.exists() and any(OUTPUT.iterdir()) and not marker.is_file():
        raise ValueError("Refuse unrecognized documentation output; choose a clean local/api-reference directory")
    OUTPUT.mkdir(parents=True, exist_ok=True)
    marker.write_text("MERLIN generated API documentation\n", encoding="utf-8")
    # Remove only this helper's generated documentation, never Cargo outputs.
    directories = ["python-source", "python"]
    if not args.python_only:
        directories.append("rust")
    for name in directories:
        if (OUTPUT / name).exists():
            shutil.rmtree(OUTPUT / name)
    environment = os.environ.copy()
    environment.pop("PYTHONPATH", None)
    environment["MERLIN_DOC_ROOT"] = str(ROOT)
    if not args.python_only:
        environment["RUSTDOCFLAGS"] = environment.get("RUSTDOCFLAGS", "") + " -D warnings"
        subprocess.run([str(ROOT / "scripts/cargo-local.sh"), "doc", "-p", "docsis-ofdm-fec",
                        "-p", "pnm-input", "-p", "merlin", "-p", "merlin-api",
                        "-p", "docsis-ofdma", "-p", "merlin-dsp",
                        "--features", "high-level-api,merlin/native-input", "--no-deps",
                        "--locked", "--target-dir", str(ROOT / "local/api-reference-target")],
                       cwd=ROOT, env=environment, check=True)
        shutil.copytree(ROOT / "local/api-reference-target/doc", OUTPUT / "rust", dirs_exist_ok=True)
        link_rust_pages(OUTPUT / "rust")
    source = generate_sources(inventory)
    subprocess.run([sys.executable, "-m", "sphinx", "-b", "html", "-W", "--keep-going",
                    "-E", str(source), str(OUTPUT / "python")],
                   cwd=ROOT, env=environment, check=True)
    validate_pages(inventory)
    (OUTPUT / "inventory.json").write_text(json.dumps(inventory, indent=2) + "\n", encoding="utf-8")
    links = [("python/index.html", "Basic Python API"),
             ("rust/merlin/index.html", "Unified Rust API"),
             ("rust/docsis_ofdm_fec/api/index.html", "Legacy downstream Rust API"),
             ("rust/pnm_input/index.html", "Rust PNM inputs and Workbench"),
             ("../../docs/reference/api-reference.md", "Build instructions and scope"),
             ("../../examples/api/README.md", "Matching Rust and Python examples")]
    body = "".join(f'<li><a href="{url}">{label}</a></li>' for url, label in links
                   if (OUTPUT / url).is_file())
    (OUTPUT / "index.html").write_text(
        '<!doctype html><html lang="en"><meta charset="utf-8">'
        '<title>MERLIN API references</title><h1>MERLIN API references</h1>'
        f'<p>Version {html.escape(inventory["version"])}; generated locally from Rust and the native extension.</p>'
        f'<ul>{body}</ul></html>\n', encoding="utf-8")
    print(f"API reference: {OUTPUT / 'index.html'}")
    print(f"Documented {len(reference_entries(inventory))} Python imports across root and namespaces")
    print(f"Total API reference build time: {time.perf_counter() - started:.2f}s")


if __name__ == "__main__":
    main()
