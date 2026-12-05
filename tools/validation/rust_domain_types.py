#!/usr/bin/env python3
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Check for a definition on each project-owned Rust type declaration."""
from collections.abc import Iterator
from bisect import bisect
from pathlib import Path
import os
import re
import subprocess

ROOT = Path(__file__).resolve().parents[2]
# Tokenize strings before identifiers so fixture programs and quoted JSON are opaque.
# Rust raw strings end at a quote followed by their opening number of hashes.
TOKENS = re.compile(
    r'(?P<raw>(?:br|cr|r)(?P<hashes>\#*)"(?s:.*?)"(?P=hashes))'
    r'|(?P<quoted>(?:b|c)?"(?:\\[\s\S]|[^"\\])*"|b?\'(?:\\[^\n]|[^\'\\\n])\')'
    r'|(?P<line>//[^\n]*)|(?P<block>/\*)|(?P<ident>(?:r\#)?[\w]+)|(?P<symbol>[^\s])'
)
# Block comments nest in Rust, including comments between attributes and declarations.
COMMENT_EDGES = re.compile(r'/\*|\*/')
KINDS = {'type', 'struct', 'enum', 'union'}


def tokens(source: str) -> Iterator[tuple[int, str]]:
    """Tokenize the Rust text supplied in `source` without interpreting fixture strings.

    Yields:
        Source offset and token text, including outer documentation.
    Raises:
        ValueError if a nested block comment is unterminated.
    """
    start = 0
    while match := TOKENS.search(source, start):
        start = match.end()
        value = match[0]
        if match.lastgroup == 'block':
            depth = 1
            for edge in COMMENT_EDGES.finditer(source, start):
                depth += 1 if edge[0] == '/*' else -1
                if depth == 0:
                    start = edge.end()
                    break
            else:
                raise ValueError('Unterminated Rust block comment')
            value = source[match.start():start]
            if not value.startswith('/**') or value.startswith('/***'):
                continue
        if match.lastgroup == 'line' and (not value.startswith('///') or value.startswith('////')):
            continue
        yield match.start(), value


def declarations(source: str) -> Iterator[tuple[int, str, bool]]:
    """Yield (line, name, has_definition) for authored declarations and macro templates.

    String contents, trivia and inner module documentation cannot supply an item's
    definition. A doc attribute can carry the caller-supplied text in a macro.
    """
    pieces = list(tokens(source))
    values = [value for _, value in pieces]
    newlines = [match.start() for match in re.finditer('\n', source)]
    starts = []
    groups = {}
    for i, value in enumerate(values):
        if value in ('(', '['):
            starts.append(i)
        elif value in (')', ']') and starts:
            groups[i] = starts.pop()
        if value not in KINDS or i + 1 >= len(values):
            continue
        name_at = i + 1 + int(values[i + 1] == '$')
        if name_at >= len(values) or not values[name_at].removeprefix('r#').isidentifier():
            continue
        j = i
        if j and values[j - 1] == ')' and j - 1 in groups:
            opening = groups[j - 1]
            if opening and values[opening - 1] == 'pub':
                j = opening
        if j and values[j - 1] == 'pub':
            j -= 1
        documented = False
        while j:
            prev = values[j - 1]
            if prev.startswith(('///', '/**')):
                if prev.strip('/* \t\r\n'):
                    documented = True
                j -= 1
            elif prev == ']' and j - 1 in groups:
                opening = groups[j - 1]
                if not opening or values[opening - 1] != '#':
                    break
                if values[opening + 1:opening + 3] == ['doc', '=']:
                    arguments = values[opening + 3:j - 1]
                    if len(arguments) == 1 and arguments[0].startswith('"'):
                        documented |= bool(arguments[0][1:-1].strip())
                    else:
                        documented |= bool(arguments)
                j = opening - 1
            else:
                break
        yield bisect(newlines, pieces[i][0]) + 1, values[name_at], documented


def rust_sources(root: Path = ROOT) -> list[Path]:
    """Inventory project-owned Rust files with Git's checkout ignore rules.

    Args:
        root: Development checkout or disposable Git fixture.
    Returns:
        Sorted paths of existing first-party Rust source files.
    """
    result = subprocess.check_output(
        ['git', 'ls-files', '-z', '--cached', '--others', '--exclude-standard', '--',
         '*.rs', ':(exclude)third-party/**'], cwd=root,
    )
    paths = (root / os.fsdecode(entry) for entry in result.split(b'\0') if entry)
    return sorted({path for path in paths if path.is_file()})


def audit(root: Path = ROOT) -> tuple[int, int, list[str]]:
    """Check each Rust source owned by the supplied Git checkout.

    Args:
        root: Repository in which paths should be discovered and reported.
    Returns:
        File and declaration counts and diagnostics identifying missing definitions.
    """
    paths = rust_sources(root)
    total = 0
    missing = []
    for path in paths:
        for line, name, documented in declarations(path.read_text(encoding='utf-8')):
            total += 1
            if not documented:
                missing.append(f'{path.relative_to(root)}:{line}: define {name}')
    return len(paths), total, missing


if __name__ == '__main__':
    files, count, errors = audit()
    print(f'{files} project-owned Rust files, {count} declarations, {len(errors)} missing definitions')
    for error in errors:
        print(error)
    raise SystemExit(bool(errors))
