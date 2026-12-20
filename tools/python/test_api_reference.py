#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Verify documentation-only discovery, native identity and formatting contracts."""
from __future__ import annotations
import inspect
from typing import NoReturn
import importlib.machinery
from enum import Enum
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from api_reference_support import public_exports, public_members, public_operations, sphinx_docstring
from build_api_reference import link_rust_pages, native_inventory, validate_pages, reference_entries, generate_sources


class ApiReferenceTests(unittest.TestCase):
    """Use metadata-only fixtures; never load captures or run an engine job."""

    def test_rustdoc_links_to_hidden_support_source(self) -> None:
        """Keep hidden support private and point rustdoc users at its actual source."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / "src/merlin_api/retention/support.rs.html"
            source.parent.mkdir(parents=True)
            source.write_text("source", encoding="utf-8")
            page = root / "merlin/index.html"
            page.parent.mkdir()
            page.write_text('<a href="../merlin_api/retention/support/trait.RetainedPayload.html'
                            '#tymethod.retained_children">method</a>', encoding="utf-8")
            link_rust_pages(root)
            self.assertIn('../src/merlin_api/retention/support.rs.html', page.read_text(encoding="utf-8"))
            self.assertIn('merlin/index.html', (root / "index.html").read_text(encoding="utf-8"))

    def test_discovery_preserves_aliases_without_constructing_objects(self) -> None:
        """Expose every declared class and fail explicitly for new export kinds."""
        class Controller:
            """Expose a class whose constructor must never run during metadata discovery."""
            def __init__(self) -> None:
                """Fail if documentation discovery tries to construct the sample controller."""
                raise AssertionError("Documentation must not construct controllers")
        module = SimpleNamespace(Merlin=Controller, Alias=Controller, __version__="test")
        self.assertEqual([name for name, _ in public_exports(module)[0]], ["Alias", "Merlin"])
        module.unhandled_function = lambda: None
        with self.assertRaisesRegex(ValueError, "unhandled_function"):
            public_exports(module)

    def test_declared_namespace_exports_include_enum_members_and_aliases(self) -> None:
        """Ignore implementation imports and require each declared name to exist."""
        window = Enum("Window", {"HANN": "hann", "KAISER": "kaiser"}, type=str)
        module = SimpleNamespace(Enum=Enum, Window=window, Alias=window,
                                 __all__=["Window", "Alias"])
        classes, functions = public_exports(module)
        self.assertEqual(classes, [("Alias", window), ("Window", window)])
        self.assertEqual(functions, [])
        operations = {item["name"]: item["kind"] for item in public_operations(window)}
        self.assertEqual(operations["HANN"], "constant")
        self.assertEqual(operations["KAISER"], "constant")
        module.__all__.append("Missing")
        with self.assertRaisesRegex(ValueError, "missing: Missing"):
            public_exports(module)

    def test_native_functions_keep_the_actual_namespace_and_signature(self) -> None:
        """One native module function has one actual import through common; no call is made."""
        native = SimpleNamespace(__file__="fixture" + importlib.machinery.EXTENSION_SUFFIXES[0],
                                 count=len, CommonOnly=type("CommonOnly", (), {}))
        common = SimpleNamespace(count=native.count, CommonOnly=native.CommonOnly)
        package = SimpleNamespace(__version__="1.0", _native=native, common=common)
        inventory = native_inventory(package, "1.0")
        self.assertEqual(inventory["functions"], [{"namespace": "merlin.common", "name": "count",
                         "module": "builtins", "canonical_name": "len", "kind": "function",
                         "signature": "(obj, /)"}])
        self.assertEqual([item["name"] for item in inventory["classes"]], ["CommonOnly"])
        self.assertEqual(inventory["root_class_names"], [])
        with tempfile.TemporaryDirectory() as directory:
            with patch("build_api_reference.OUTPUT", Path(directory)):
                source = generate_sources(inventory)
                self.assertIn(".. autofunction:: merlin.common.count", (source/"common/count.rst").read_text())
                self.assertFalse((source/"count.rst").exists())
                self.assertFalse((source/"CommonOnly.rst").exists())
                self.assertIn("   count", (source/"common/index.rst").read_text())
        del common.count
        with self.assertRaisesRegex(ValueError, "no public import: count"):
            native_inventory(package, "1.0")

    def test_member_discovery_does_not_evaluate_getters(self) -> None:
        """Read descriptor names statically, including the exposed collection protocol."""
        class Report:
            """Expose descriptors for checking that inventory never reads a property."""
            @property
            def fec(self) -> NoReturn:
                """Fail if documentation discovery evaluates the receiver counter property."""
                raise AssertionError("Getter evaluated during discovery")
            def __iter__(self) -> NoReturn:
                """Expose the fixture's collection protocol for static member discovery."""
                raise AssertionError("Report iterated during discovery")
        self.assertEqual(public_members(Report), ["__iter__", "fec"])

    def test_markup_conversion_preserves_semantics_and_original_lines(self) -> None:
        """Format source-owned text and inline code without altering native docs."""
        lines = ["Run explicitly.", "# Arguments", "* `control` - Shared token.",
                 "# Returns", "Owned partial results."]
        result = sphinx_docstring(lines)
        self.assertIn(".. rubric:: Parameters", result)
        self.assertIn("* ``control`` - Shared token.", result)
        self.assertIn("# Arguments", lines)
        self.assertIn("Owned partial results.", result)
        self.assertEqual(sphinx_docstring(["``existing``"]), ["``existing``"])

    def test_exact_operation_inventory_does_not_construct_or_read_properties(self) -> None:
        """Preserve constructor defaults and descriptor kinds without evaluation."""
        class Value:
            """Expose a constructor and method with defaults for signature inspection."""
            def __new__(cls, count: int = 7) -> NoReturn:
                """Prevent construction while testing inspection of a constructor's default argument."""
                raise AssertionError('Constructor evaluated')
            @property
            def quantity(self) -> NoReturn:
                """Fail if operation inventory evaluates a property."""
                raise AssertionError('Getter evaluated')
            def run(self, *, control: object | None = None) -> NoReturn:
                """Fail if operation inventory invokes this method."""
                raise AssertionError('Operation evaluated')
            ZERO = 0
        self.assertEqual(inspect.signature(Value).parameters["count"].default, 7)
        self.assertIsNone(inspect.signature(Value.run).parameters["control"].default)
        operations = {item['name']: item for item in public_operations(Value)}
        self.assertEqual(operations['__init__']['signature'], str(inspect.signature(Value)))
        self.assertEqual(operations['run']['signature'], str(inspect.signature(Value.run)))
        self.assertEqual(operations['quantity']['kind'], 'property')
        self.assertEqual(operations['ZERO']['kind'], 'constant')

    def test_native_identity_and_version_are_required(self) -> None:
        """Reject a pure Python replacement and a mismatched installed version."""
        module = SimpleNamespace(__file__="fake.py", __version__="1.0.0")
        with self.assertRaisesRegex(ValueError, "real native"):
            native_inventory(module, "1.0.0")
        module.__file__ = "fake" + importlib.machinery.EXTENSION_SUFFIXES[0]
        with self.assertRaisesRegex(ValueError, "version differs"):
            native_inventory(module, "2.0.0")

    def test_private_extension_is_selected_before_the_legacy_import_shim(self) -> None:
        """A real package's compatibility .py module is never mistaken for native."""
        native = SimpleNamespace(__file__="fake" + importlib.machinery.EXTENSION_SUFFIXES[0],
                                 __version__="1.0.0")
        wrapper = SimpleNamespace(__version__="1.0.0", _native=native,
                                  merlin=SimpleNamespace(__file__="merlin.py"))
        self.assertEqual(native_inventory(wrapper, "1.0.0")["native_artifact"], str(Path(native.__file__).resolve()))

    def test_maturin_wrapper_uses_native_exports_without_documenting_wrapper_module(self) -> None:
        """Accept the wheel's normal package wrapper and enumerate only native classes."""
        class Controller:
            """Represent the native class exported through the synthetic package wrapper."""
            pass
        native = SimpleNamespace(__file__="fake" + importlib.machinery.EXTENSION_SUFFIXES[0],
                                 Merlin=Controller)
        wrapper = SimpleNamespace(__file__="__init__.py", __version__="1.0.0", merlin=native)
        inventory = native_inventory(wrapper, "1.0.0")
        self.assertEqual([item["name"] for item in inventory["classes"]], ["Merlin"])
        self.assertFalse(inventory["classes"][0]["constructible"])

    def test_coverage_check_rejects_omitted_members_and_hidden_arguments(self) -> None:
        """A successfully rendered page must still contain every actual API anchor."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "python").mkdir()
            page = root / "python/Merlin.html"
            page.write_text('<h1 id="merlin.Merlin">Merlin</h1>')
            inventory = {"classes": [{"name": "Merlin", "members": ["run"]}]}
            with patch("build_api_reference.OUTPUT", root):
                with self.assertRaisesRegex(ValueError, "Missing generated API member"):
                    validate_pages(inventory)
                page.write_text('<a id="merlin.Merlin"></a><a id="merlin.Merlin.run">Interpreter token</a>')
                with self.assertRaisesRegex(ValueError, "Hidden interpreter"):
                    validate_pages(inventory)

    def test_alias_links_to_verified_canonical_members(self) -> None:
        """Keep compatibility names discoverable without losing member coverage."""
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "python").mkdir()
            (root / "python/Merlin.html").write_text('<a id="merlin.Merlin"></a>')
            canonical = root / "python/Simulation.html"
            canonical.write_text('<a id="merlin.Simulation"></a><a id="merlin.Simulation.run"></a>')
            for name in ("search.html", "searchindex.js", "genindex.html"):
                (root / "python" / name).write_text("")
            inventory = {"classes": [
                {"name": "Merlin", "canonical_name": "Simulation", "members": ["run"]},
                {"name": "Simulation", "canonical_name": "Simulation", "members": ["run"]}]}
            with patch("build_api_reference.OUTPUT", root):
                validate_pages(inventory)
                canonical.write_text('<a id="merlin.Simulation"></a>')
                with self.assertRaisesRegex(ValueError, "Missing generated API member"):
                    validate_pages(inventory)


    def test_namespace_resolution_keeps_same_named_direction_types_distinct(self) -> None:
        """Document real upstream classes while aliases retain their import paths."""
        root = {"name": "Simulation", "module": "merlin", "canonical_name": "Simulation",
                "constructible": True, "members": ["run"]}
        upstream = dict(root, module="merlin.upstream")
        inventory = {"classes": [root], "namespaces": {
            "downstream": [root], "upstream": [upstream], "common": []}}
        entries = {entry["full_name"]: entry for entry in reference_entries(inventory)}
        self.assertEqual(entries["merlin.downstream.Simulation"]["target_name"], "merlin.Simulation")
        self.assertEqual(entries["merlin.upstream.Simulation"]["target_name"], "merlin.upstream.Simulation")
        self.assertNotEqual(entries["merlin.upstream.Simulation"]["page"], entries["merlin.Simulation"]["page"])
        inventory["namespaces"]["upstream"].append(upstream)
        with self.assertRaisesRegex(ValueError, "Duplicate documented import"):
            reference_entries(inventory)

    def test_namespace_generation_and_coverage_reject_missing_alias_or_member(self) -> None:
        """Require directional pages and aliases, including canonical member coverage."""
        root = {"name": "Simulation", "module": "merlin", "canonical_name": "Simulation",
                "constructible": True, "members": ["run"]}
        upstream = dict(root, module="merlin.upstream")
        inventory = {"classes": [root], "namespaces": {"downstream": [root], "upstream": [upstream]}}
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            with patch("build_api_reference.OUTPUT", output):
                source = generate_sources(inventory)
                self.assertIn(".. autoclass:: merlin.upstream.Simulation", (source / "upstream/Simulation.rst").read_text())
                self.assertIn(":doc:`/Simulation`", (source / "downstream/Simulation.rst").read_text())
                self.assertIn("Simulation", (source / "upstream/index.rst").read_text())
                for entry in reference_entries(inventory):
                    page = output / "python" / (entry["page"] + ".html")
                    page.parent.mkdir(parents=True, exist_ok=True)
                    page.write_text(f'<a id="{entry["full_name"]}"></a><a id="{entry["full_name"]}.run"></a>')
                for name in ("search.html", "searchindex.js", "genindex.html"):
                    (output / "python" / name).write_text("")
                validate_pages(inventory)
                alias = output / "python/downstream/Simulation.html"
                alias.write_text("")
                with self.assertRaisesRegex(ValueError, "Missing generated API class: merlin.downstream"):
                    validate_pages(inventory)
                alias.write_text('<a id="merlin.downstream.Simulation"></a>')
                (output / "python/upstream/Simulation.html").write_text('<a id="merlin.upstream.Simulation"></a>')
                with self.assertRaisesRegex(ValueError, "Missing generated API member: merlin.upstream"):
                    validate_pages(inventory)

if __name__ == "__main__":
    unittest.main()
