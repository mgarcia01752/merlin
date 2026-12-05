# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise Python source inventory without importing application or test modules."""
import subprocess
import tempfile
import unittest
from pathlib import Path
from textwrap import dedent

from python_style import FindingKind, inspect_source, introduced_findings, python_sources


class PythonStyleTests(unittest.TestCase):
    """Verify source ownership, blank documentation and nested type diagnostics."""

    def test_authored_bodies_need_real_docstrings(self) -> None:
        """A leading comment and an empty string both leave the declaration undocumented."""
        source = dedent('''
            """Module purpose."""
            class Tool:
                """Collect an original reading."""
                @property
                def reading(self) -> int:
                    # No docstring
                    return 1
                async def _private(self, source):
                    """ """
                    return source
            def test_result() -> None:
                """Verify the original reading."""
        ''')
        findings = {(item.name, item.kind) for item in inspect_source(source, stub=False)}
        self.assertEqual(findings, {("Tool.reading", "docstring"), ("Tool._private", "docstring"),
                                    ("Tool._private.source", "parameter"), ("Tool._private", "return")})

    def test_signature_only_stub_and_nested_containers(self) -> None:
        """Stubs may omit duplicate runtime help but must parameterize nested collections."""
        source = "class History:\n def entry(self, key: tuple[int, int]) -> list[dict]: ..."
        kinds: list[FindingKind] = [item.kind for item in inspect_source(source, stub=True)]
        self.assertEqual(kinds, ["bare collection"])

    def test_staticmethod_and_standalone_first_parameters(self) -> None:
        """Only an instance or class method receives an inferred bound first argument."""
        source = "def outer(self) -> None: ...\nclass C:\n @staticmethod\n def f(cls) -> None: ..."
        self.assertEqual([item.name for item in inspect_source(source, stub=True)], ["outer.self", "C.f.cls"])

    def test_declared_forward_references_and_literal_values(self) -> None:
        """Check quoted annotations and type aliases, treating literal strings as data."""
        source = '# Nested test containers.\nTMP: TypeAlias = list["dict"]\ndef read(a: "tuple[int, Any]") -> Annotated[Literal["dict"], "Any"]: ...'
        findings = {(item.name, item.kind) for item in inspect_source(source, stub=True)}
        self.assertEqual(findings, {("TMP", "bare collection"), ("read.a", "Any")})

    def test_named_quantities_and_aliases_require_a_definition(self) -> None:
        """Check one-line definitions separately from class and callable docstrings."""
        source = dedent('''
            #: Number of samples acquired in one second.
            SampleRateHz = NewType("SampleRateHz", int)
            Missing = typing.NewType("Missing", int)
            #:
            Unexplained: TypeAlias = tuple[int, int]
        ''')
        self.assertEqual([(item.name, item.kind) for item in inspect_source(source, stub=True)],
                         [("Missing", "type definition"), ("Unexplained", "type definition")])

    def test_nested_primitive_lists_require_named_items(self) -> None:
        """Catch anonymous list axes through aliases, quoted types and optional elements."""
        source = dedent('''
            #: A documented outer name cannot explain anonymous inner dimensions.
            Grid: TypeAlias = list[list[list[float]]]
            def samples() -> "typing.List[Optional[list[int]]]": ...
            class Snapshot:
                cells: list[list[str] | None]
                rows: list[list[Point]]
            #: Real and imaginary coordinates in serialization order.
            Point: TypeAlias = list[float]
            #: Endpoints of one line.
            Segment: TypeAlias = list[Point]
            def segments() -> list[Segment] | None: ...
        ''')
        self.assertEqual({(f.name, f.kind) for f in inspect_source(source, stub=True)},
                         {("Grid", "anonymous nested list"), ("samples", "anonymous nested list"),
                          ("Snapshot.cells", "anonymous nested list"),
                          ("Snapshot.rows", "anonymous nested list")})

    def test_regressions_belong_to_their_original_declarations(self) -> None:
        """An annotation fixed on one class cannot hide a new gap on another."""
        original = "class A:\n def size(self): ...\nclass B:\n def size(self) -> int: ..."
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "api.pyi"
            path.write_text("\n" + original)
            self.assertEqual(list(introduced_findings(path, original)), [])
            path.write_text(original.replace("class A", "class C"))
            self.assertEqual([item.name for item in introduced_findings(path, original)], ["C.size"])

    def test_inventory_includes_new_authored_files(self) -> None:
        """Include tracked and untracked first-party files while excluding ignored and vendored code."""
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            subprocess.run(["git", "init", "-q"], cwd=root, check=True)
            (root / ".gitignore").write_text("local/\n")
            for name in ["tracked.py", "new.pyi", "local/tool.py", "third-party/pkg/vendor.py"]:
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.touch()
            subprocess.run(["git", "add", "tracked.py"], cwd=root, check=True)
            self.assertEqual([path.name for path in python_sources(root)], ["new.pyi", "tracked.py"])
