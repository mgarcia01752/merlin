#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Preview or remove inactive regenerable caches in explicitly scoped locations.

Standalone Python/Git tool. Deletion requires Linux, --apply, visible owner
processes and symlink-resistant removal. No installation, network or elevation.
"""
from __future__ import annotations

from collections.abc import Iterable, Iterator, Sequence
from typing import Literal, NoReturn, TextIO, TypeAlias, TypedDict
import argparse
from contextlib import ExitStack, contextmanager
from dataclasses import dataclass
import hashlib
import json
import os
import re
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import time


# Linux device and inode captured before removal to detect a replaced directory.
DirectoryIdentity: TypeAlias = tuple[int, int]


class FilesystemUsage(TypedDict):
    """Byte counts returned by disk_usage for a single filesystem."""

    total: int
    used: int
    free: int


class CleanupCandidate(TypedDict):
    """An admitted cache and the allocated bytes reclaimable from it."""

    path: str
    kind: str
    allocated_bytes: int


class SkippedCache(TypedDict):
    """Cache path and the safety check that excluded it."""

    path: str
    reason: str


class _CleanupRecord(TypedDict):
    """Fields present even if inspection fails before cache discovery."""

    schema_version: int
    mode: Literal["apply", "preview"]
    status: Literal["starting", "applying", "completed", "interrupted", "failed"]
    attempted: list[str]
    removed: list[str]
    candidates: list[CleanupCandidate]
    skipped: list[SkippedCache]


class CleanupReport(_CleanupRecord, total=False):
    """Optional measurements and verification evidence collected as cleanup proceeds."""

    protected_session_helpers_excluded: list[int]
    planned_allocated_bytes: int
    disk_before: dict[int, FilesystemUsage]
    disk_after: dict[int, FilesystemUsage]
    free_space_change_bytes_by_device: dict[int, int]
    repository_fingerprints: dict[str, str]
    retained_file_hashes_verified: int
    finished_utc: str
    error: str


REPORT_SCHEMA_VERSION = 1
INTERRUPTED_EXIT_STATUS = 130  # Conventional shell status for an interrupted command.
SUPERUSER_UID = 0  # Unix root identity; the cleaner never elevates.
HASH_CHUNK_BYTES = 1024 * 1024
ALLOCATION_BLOCK_BYTES = 512  # POSIX st_blocks units, independent of filesystem block size.
GIB_BYTES = 1024 ** 3
MAX_SCAN_ENTRIES = 200_000  # Per-tree resource policy; excess refuses that candidate.
GIT_COMMIT_HEX_LENGTH = 40
PROC_MAPS_FIXED_COLUMNS = 5  # Optional mapped pathname follows five fixed fields.
CARGO_CACHE_SIGNATURE = b'Signature: 8a477f597d28d172789f06886806bc55'
CARGO_CHILDREN = ('deps', 'build', 'incremental', '.fingerprint', 'examples')
PROTECTED_SUFFIXES = (
    '.whl', '.deb', '.msi', '.dmg', '.appimage', '.tar', '.tar.gz', '.tgz',
    '.tar.xz', '.tar.zst', '.zip', '.bin', '.hex', '.pcap', '.pcapng', '.pdf',
    '.png', '.jpg', '.jpeg', '.csv', '.log', '.json', '.jsonl',
)
CARGO_UNIT_HASH = re.compile(r'[0-9a-f]{16}')  # Cargo unit directory and binary suffix.
CARGO_FINGERPRINT_NAME = re.compile(
    r'(?:dep-|output-)?(?:lib|bin|example|test-(?:lib|bin|integration-test|example|bench)|'
    r'build-script|run-build-script)-[\w-]+(?:\.json)?'
)
INCREMENTAL_RECORDS = frozenset({'dep-graph.bin', 'query-cache.bin', 'work-products.bin'})
MAX_TEST_OUTPUT_FILES = 2  # Test executable plus optional Cargo dep-info.
ELF_MAGIC = b'\x7fELF'  # Linux Executable and Linkable Format signature.
BUILD_PROGRAMS = frozenset({
    'cargo', 'cargo-nextest', 'rustc', 'rustdoc', 'maturin', 'cmake', 'ninja', 'make', 'cc1',
    'cc1plus', 'qmltestrunner',
})
USER_CACHE_PARTS = (('.cache', 'pip'), ('.npm', '_cacache'), ('.cache', 'vscode-cpptools'))
SYSTEMD_EXECUTABLES = frozenset({Path('/usr/lib/systemd/systemd'), Path('/lib/systemd/systemd')})


class CleanupError(Exception):
    """A failed safety check; no speculative fallback authorizes deletion."""


@dataclass(frozen=True)
class Candidate:
    """One scoped cache directory and its optional Cargo profile lock."""

    path: Path
    kind: str
    repository: Path | None = None
    lock: Path | None = None


@dataclass(frozen=True)
class Processes:
    """Visible same-owner process paths and active compiler working directories."""

    paths: frozenset[Path]
    builders: frozenset[Path]
    system_helpers: tuple[int, ...] = ()


def _absolute(value: str | Path) -> Path:
    """Normalize relative spelling without following symlinks."""
    return Path(os.path.abspath(os.path.expanduser(str(value))))


def _ordinary_directory(path: Path) -> None:
    """Reject redirected, mounted-through-symlink and foreign-owned roots."""
    if path.is_symlink() or path.resolve() != path or not path.is_dir():
        raise CleanupError(f'Not an ordinary directory: {path}')
    if path.stat().st_uid != os.getuid():
        raise CleanupError(f'Directory is not owned by this user: {path}')


def _git(repository: Path, *arguments: str, allow_failure: bool = False) -> subprocess.CompletedProcess[bytes]:
    """Read Git without optional index writes, external diffs or fsmonitor hooks."""
    environment = dict(os.environ, GIT_OPTIONAL_LOCKS='0')
    command = ['git', '-C', str(repository), '-c', 'core.fsmonitor=false',
               '-c', 'core.untrackedCache=false', *arguments]
    result = subprocess.run(command, capture_output=True, env=environment)
    if result.returncode and not allow_failure:
        raise CleanupError(f'Git inspection failed in {repository}: '
                           f'{result.stderr.decode(errors="replace").strip()}')
    return result


def _ignored(repository: Path, path: Path) -> bool:
    """Ask Git whether this candidate is ignored by its owning repository."""
    return _git(repository, 'check-ignore', '-q', '--', str(path.relative_to(repository)),
                allow_failure=True).returncode == 0


def _hash_file(path: Path) -> str:
    """Hash regular bytes or a link's spelling; never follow source symlinks."""
    value = hashlib.sha256()
    if path.is_symlink():
        value.update(os.fsencode(os.readlink(path)))
    elif stat.S_ISREG(path.stat().st_mode):
        with path.open('rb') as stream:
            for chunk in iter(lambda: stream.read(HASH_CHUNK_BYTES), b''):
                value.update(chunk)
    else:
        raise CleanupError(f'Cannot fingerprint non-regular working file: {path}')
    return value.hexdigest()


def _git_fingerprint(repository: Path) -> str:
    """Include dirty/index state and all ordinary untracked working content."""
    value = hashlib.sha256()
    commands = [('rev-parse', '--verify', 'HEAD'),
                ('status', '--porcelain=v1', '-z', '--untracked-files=all'),
                ('diff', '--no-ext-diff', '--no-textconv', '--binary'),
                ('diff', '--cached', '--no-ext-diff', '--no-textconv', '--binary')]
    for arguments in commands:
        result = _git(repository, *arguments, allow_failure=arguments == commands[0])
        value.update(result.stdout)
        value.update(b'\0')
    names = list(filter(None, _git(repository, 'ls-files', '--others', '--exclude-standard', '-z').stdout.split(b'\0')))
    if len(names) > MAX_SCAN_ENTRIES:
        raise CleanupError('Untracked-file fingerprint budget exceeded')
    for name in sorted(names):
        path = repository / os.fsdecode(name)
        value.update(name)
        value.update(_hash_file(path).encode())
    return value.hexdigest()


def _systemd_pam_helper(process: Path) -> bool:
    """Recognize only the protected PAM child of a trusted systemd user manager.

    systemd v249 src/core/execute.c setup_pam forks this wait/close-session
    helper before executing user applications. Name alone is never sufficient.
    https://github.com/systemd/systemd/blob/v249/src/core/execute.c#L1165
    """
    try:
        if (process / 'comm').read_text().strip() != '(sd-pam)':
            return False
        if (process / 'cmdline').read_bytes().rstrip(b'\0') != b'(sd-pam)':
            return False
        if (process / 'exe').lstat().st_uid != SUPERUSER_UID:
            return False
        parent_id = next(line.split()[1] for line in (process / 'status').read_text().splitlines()
                         if line.startswith('PPid:'))
        parent = process.parent / parent_id
        program = (parent / 'exe').resolve(strict=True)
        if program not in SYSTEMD_EXECUTABLES:
            return False
        metadata = program.stat()
        if metadata.st_uid != SUPERUSER_UID or metadata.st_mode & (stat.S_IWGRP | stat.S_IWOTH):
            return False
        return (parent.stat().st_uid == os.getuid()
                and b'--user' in (parent / 'cmdline').read_bytes().split(b'\0'))
    except (OSError, ValueError, StopIteration):
        return False


def _privileged_ssh_helper(process: Path) -> bool:
    """Recognize a protected sshd transport child of a root-owned sshd monitor.

    User commands run as separate processes and remain subject to inspection.
    Neither a process name alone nor an ordinary user's forged parent qualifies.
    """
    try:
        if (process / 'comm').read_text().strip() != 'sshd':
            return False
        if not (process / 'cmdline').read_bytes().startswith(b'sshd: '):
            return False
        if (process / 'exe').lstat().st_uid != SUPERUSER_UID:
            return False
        parent_id = next(line.split()[1] for line in (process / 'status').read_text().splitlines()
                         if line.startswith('PPid:'))
        parent = process.parent / parent_id
        return parent.stat().st_uid == SUPERUSER_UID and (parent / 'comm').read_text().strip() == 'sshd'
    except (OSError, ValueError, StopIteration):
        return False


def _processes() -> Processes:
    """Inspect owner processes; disappearing processes are benign, denied ones are not."""
    if sys.platform != 'linux' or not Path('/proc').is_dir():
        raise CleanupError('Active-use checks require Linux /proc')
    paths: set[Path] = set()
    builders: set[Path] = set()
    system_helpers: list[int] = []
    for process in Path('/proc').iterdir():
        if not process.name.isdigit() or int(process.name) == os.getpid():
            continue
        try:
            if process.stat().st_uid != os.getuid():
                continue
            # A running executable/cwd may already be unlinked. Its other open
            # files still matter; existence checks must not discard the process.
            executable = Path(os.readlink(process / 'exe').removesuffix(' (deleted)'))
            working = Path(os.readlink(process / 'cwd').removesuffix(' (deleted)'))
            paths.update((executable, working))
            if executable.name in BUILD_PROGRAMS:
                builders.add(working)
            for descriptor in (process / 'fd').iterdir():
                try:
                    destination = os.readlink(descriptor).removesuffix(' (deleted)')
                    if destination.startswith('/'):
                        paths.add(Path(destination))
                except FileNotFoundError:
                    continue
            for line in (process / 'maps').read_text().splitlines():
                fields = line.split(maxsplit=PROC_MAPS_FIXED_COLUMNS)
                if len(fields) > PROC_MAPS_FIXED_COLUMNS and fields[PROC_MAPS_FIXED_COLUMNS].startswith('/'):
                    paths.add(Path(fields[PROC_MAPS_FIXED_COLUMNS].removesuffix(' (deleted)')))
            for argument in (process / 'cmdline').read_bytes().split(b'\0'):
                if argument.startswith(b'/') and b'\n' not in argument:
                    paths.add(Path(os.fsdecode(argument)))
        except (FileNotFoundError, ProcessLookupError):
            continue
        except PermissionError as error:
            if _systemd_pam_helper(process) or _privileged_ssh_helper(process):
                system_helpers.append(int(process.name))
                continue
            raise CleanupError(f'Cannot inspect owner process {process.name}') from error
    return Processes(frozenset(paths), frozenset(builders), tuple(sorted(system_helpers)))


def _overlap(first: Path, second: Path) -> bool:
    """Check whether either path contains the other."""
    return first.is_relative_to(second) or second.is_relative_to(first)


def _keep_paths(values: Iterable[str | Path]) -> list[Path]:
    """Protect both an explicitly kept alias and its actual destination."""
    result: set[Path] = set()
    for value in values:
        path = _absolute(value)
        try:
            result.update((path, path.resolve()))
        except (OSError, RuntimeError) as error:
            raise CleanupError(f'Cannot resolve keep path: {path}') from error
    return sorted(result)


def _walk_failure(error: OSError) -> NoReturn:
    """Reject an incomplete traversal instead of silently missing retained files."""
    raise error


def _walk(path: Path) -> Iterator[tuple[Path, os.stat_result]]:
    """Bound traversal, reject nested Git/mounts and never follow directory links."""
    device = path.stat().st_dev
    count = 0
    for current, directories, files in os.walk(path, followlinks=False, onerror=_walk_failure):
        if '.git' in directories or '.git' in files:
            raise CleanupError(f'Nested Git metadata: {current}')
        for name in directories + files:
            count += 1
            if count > MAX_SCAN_ENTRIES:
                raise CleanupError(f'File-count policy exceeded: {path}')
            entry = Path(current) / name
            metadata = entry.lstat()
            if metadata.st_dev != device:
                raise CleanupError(f'Nested filesystem: {entry}')
            yield entry, metadata


def _installed_payload(candidate: Candidate, entry: Path) -> bool:
    """Identify regenerable package payload only inside an explicit virtualenv."""
    if candidate.kind != 'virtualenv':
        return False
    parts = entry.relative_to(candidate.path).parts
    return bool(parts and parts[0] in ('lib', 'lib64', 'Lib') and 'site-packages' in parts)


def _debug_test_outputs(target: Path, repository: Path) -> Iterator[Candidate]:
    """Find test units in Cargo's debug/build/<package>/<hash> layout."""
    build = target / 'debug/build'
    if not build.is_dir() or build.resolve() != build:
        return
    examined = 0
    for package in build.iterdir():
        examined += 1
        if examined > MAX_SCAN_ENTRIES:
            raise CleanupError(f'Cargo unit discovery budget exceeded: {build}')
        if package.is_symlink() or not package.is_dir():
            continue
        for unit in package.iterdir():
            examined += 1
            if examined > MAX_SCAN_ENTRIES:
                raise CleanupError(f'Cargo unit discovery budget exceeded: {build}')
            if unit.is_symlink() or not unit.is_dir() or not CARGO_UNIT_HASH.fullmatch(unit.name):
                continue
            output = unit / 'out'
            fingerprint = unit / 'fingerprint'
            if (not output.is_symlink() and output.is_dir()
                    and not fingerprint.is_symlink() and fingerprint.is_dir()
                    and next(output.glob(f'*-{unit.name}'), None) is not None):
                yield Candidate(output, 'debug-test-output', repository, build.parent / '.cargo-lock')


def _check_test_binary(path: Path, repository: Path) -> None:
    """Require one matching executable, optional dep-info, and a Cargo test fingerprint."""
    unit = path.parent
    fingerprint = unit / 'fingerprint'
    for ancestor in path.parents:
        if ancestor == repository:
            break
        if os.path.lexists(ancestor / '.git'):
            raise CleanupError(f'Nested Git metadata: {ancestor}')
    _ordinary_directory(fingerprint)
    executable = None
    names = set()
    for entry in path.iterdir():
        mode = entry.lstat()
        if len(names) >= MAX_TEST_OUTPUT_FILES or not stat.S_ISREG(mode.st_mode) or mode.st_uid != os.getuid():
            raise CleanupError('Unexpected file in test output')
        names.add(entry.name)
        if entry.name.endswith('-' + unit.name) and os.access(entry, os.X_OK):
            executable = entry
    if executable is None or names - {executable.name, executable.name + '.d'}:
        raise CleanupError('Expected one hashed test executable and optional dep-info')
    stem = executable.name.removesuffix('-' + unit.name)
    # Cargo preserves target hyphens in fingerprints and uses underscores in binary names.
    for marker in fingerprint.glob('test-*.json'):
        if (not marker.is_symlink() and marker.is_file()
                and any(marker.name.startswith(f'test-{kind}-')
                        and marker.stem.removeprefix(f'test-{kind}-').replace('-', '_') == stem
                        for kind in ('lib', 'bin', 'integration-test', 'example', 'bench'))):
            break
    else:
        raise CleanupError('Missing matching Cargo test fingerprint')
    with executable.open('rb') as stream:
        if stream.read(len(ELF_MAGIC)) != ELF_MAGIC:
            raise CleanupError('Expected a compiled ELF test executable')


def _check_source_scope(candidate: Candidate) -> None:
    """Reject tracked work and check per-unit outputs against their test owner."""
    path = candidate.path
    if candidate.repository:
        if candidate.kind == 'debug-test-output':
            _check_test_binary(path, candidate.repository)
        relative = str(path.relative_to(candidate.repository))
        if not _ignored(candidate.repository, path):
            raise CleanupError('Candidate is not ignored by its repository')
        if _git(candidate.repository, 'ls-files', '-z', '--', relative).stdout:
            raise CleanupError('Candidate contains tracked files')
        if _git(candidate.repository, 'ls-files', '--others', '--exclude-standard',
                '-z', '--', relative).stdout:
            raise CleanupError('Candidate contains non-ignored untracked work')
    elif _git(path, 'rev-parse', '--show-toplevel', allow_failure=True).returncode == 0:
        raise CleanupError('Editor/user cache is inside a Git checkout; refusing source scope')


def _check_profile(candidate: Candidate, processes: Processes) -> None:
    """Require a marked Cargo target and check for active builders."""
    if candidate.lock:
        _ordinary_directory(candidate.lock.parent)
        if candidate.lock.is_symlink() or not candidate.lock.is_file():
            raise CleanupError('Cargo profile has no ordinary existing .cargo-lock')
        target = candidate.lock.parent.parent
        marker = target / 'CACHEDIR.TAG'
        marked = (not marker.is_symlink() and marker.is_file()
                  and marker.read_bytes().startswith(CARGO_CACHE_SIGNATURE))
        if not marked and not (target.parent / 'Cargo.toml').is_file():
            raise CleanupError('Cargo target has no cache marker or adjacent manifest')
        repository = candidate.repository
        if repository is None:
            raise CleanupError('Cargo profile is missing its repository root')
        if any(working.is_relative_to(repository) for working in processes.builders):
            raise CleanupError('Compiler/build activity in this repository')


def _check_build_entry(build: Path, entry: Path, metadata: os.stat_result) -> None:
    """Admit recognized regular Cargo unit files and structural directories only."""
    parts = entry.relative_to(build).parts
    if len(parts) > 1 and not CARGO_UNIT_HASH.fullmatch(parts[1]):
        raise CleanupError(f'Unrecognized Cargo unit: {entry}')
    if len(parts) > 2 and parts[2] not in ('fingerprint', 'out', 'run'):
        raise CleanupError(f'Unrecognized Cargo unit directory: {entry}')
    if stat.S_ISDIR(metadata.st_mode) and len(parts) <= 3:
        return
    if len(parts) != 4 or not stat.S_ISREG(metadata.st_mode) or metadata.st_uid != os.getuid():
        raise CleanupError(f'Unrecognized Cargo build entry: {entry}')
    if parts[2] == 'fingerprint':
        if entry.name == 'invoked.timestamp' or CARGO_FINGERPRINT_NAME.fullmatch(entry.name):
            return
    elif parts[2] == 'run':
        if entry.name in ('invoked.timestamp', 'stdout', 'stderr', 'root-output'):
            return
    elif _compiler_output(entry, parts[1]):
        return
    raise CleanupError(f'Unrecognized Cargo build output: {entry}')


def _compiler_output(entry: Path, unit_hash: str) -> bool:
    """Identify compiler outputs from their names, producer records and binary headers."""
    fingerprints = entry.parent.parent / 'fingerprint'
    if entry.suffix in ('.rmeta', '.rlib', '.d', '.o') and f'-{unit_hash}' in entry.name:
        return True
    if entry.suffix == '.d':
        producers = {f'{kind}_{entry.stem}' for kind in ('lib', 'bin', 'example')}
        if entry.stem == 'build_script_build':
            producers.add('build_script_build_script_build')
        return any(record.stem.replace('-', '_') in producers for record in fingerprints.glob('*.json'))
    if entry.suffix == '.rs':
        return (entry.name in ('private.rs', 'private_test.rs', 'qam_tables.rs', 'qam_references.rs')
                and (fingerprints / 'run-build-script-build-script-build.json').is_file())
    return _compiled_binary(entry, fingerprints, unit_hash)


def _compiled_binary(entry: Path, fingerprints: Path, unit_hash: str) -> bool:
    """Check an archive, link output or interrupted codegen object against its Cargo producer."""
    if entry.suffix in ('.a', '.rlib'):
        if not (fingerprints / f'lib-{entry.stem.removeprefix("lib")}.json').is_file():
            return False
        with entry.open('rb') as stream:
            return stream.read(8) == b'!<arch>\n'
    stem = entry.name.split('.')[0].removesuffix('-' + unit_hash)
    if entry.suffix == '.so':
        stem = stem.removeprefix('lib')
    elif entry.suffix and not (entry.name.endswith('.rcgu.o') or entry.suffix.startswith('.tmp')):
        return False
    produced = any(record.stem.replace('-', '_').endswith('_' + stem.replace('-', '_'))
                   for record in fingerprints.glob('*.json'))
    if not produced:
        return False
    with entry.open('rb') as stream:
        header = stream.read(len(ELF_MAGIC))
    return header == ELF_MAGIC or (not header and entry.name.endswith('.rcgu.o'))


def _protected_entry(candidate: Candidate, entry: Path, metadata: os.stat_result) -> bool:
    """Distinguish compiler-owned data from retained files during every inspection."""
    if candidate.kind == 'cargo-build-tree':
        _check_build_entry(candidate.path, entry, metadata)
        return False
    if candidate.kind == 'cargo-incremental' and entry.name in INCREMENTAL_RECORDS:
        parts = entry.relative_to(candidate.path).parts
        if len(parts) == 3 and parts[1].startswith('s-') and stat.S_ISREG(metadata.st_mode):
            return False
    fingerprint = candidate.kind == 'cargo' and candidate.path.name == '.fingerprint' and entry.suffix.lower() == '.json'
    return (candidate.repository is not None and not fingerprint and not _installed_payload(candidate, entry)
            and entry.name.lower().endswith(PROTECTED_SUFFIXES))


def _inspect(candidate: Candidate, keep: Sequence[Path], processes: Processes) -> tuple[int, DirectoryIdentity]:
    """Validate one complete candidate; return allocation estimate and inode identity."""
    path = candidate.path
    _ordinary_directory(path)
    if any(_overlap(path, retained) for retained in keep):
        raise CleanupError('Explicit keep path overlaps this candidate')
    _check_source_scope(candidate)
    _check_profile(candidate, processes)
    if any(live.is_relative_to(path) for live in processes.paths):
        raise CleanupError('Candidate is used by an active process')
    allocated = path.stat().st_blocks * ALLOCATION_BLOCK_BYTES
    seen = set()
    for entry, metadata in _walk(path):
        if _protected_entry(candidate, entry, metadata):
            raise CleanupError(f'Protected artifact/evidence: {entry}')
        identity = (metadata.st_dev, metadata.st_ino)
        if identity not in seen:
            allocated += metadata.st_blocks * ALLOCATION_BLOCK_BYTES
            seen.add(identity)
    metadata = path.stat()
    return allocated, (metadata.st_dev, metadata.st_ino)


def _repository(value: str | Path) -> Path:
    """Resolve and verify a checkout root before discovering its caches."""
    path = _absolute(value)
    _ordinary_directory(path)
    actual = Path(os.fsdecode(_git(path, 'rev-parse', '--show-toplevel').stdout).strip())
    if actual != path:
        raise CleanupError(f'Use the actual Git root: {actual}')
    return path


def _owner(path: Path, repositories: Sequence[Path]) -> Path:
    """Find the most specific requested repository containing the path."""
    owners = [root for root in repositories if path.is_relative_to(root) and path != root]
    if not owners:
        raise CleanupError(f'Path must be inside a named repository: {path}')
    return max(owners, key=lambda root: len(root.parts))


def _server_version(path: Path, prefix: str) -> bool:
    """Recognize an installed server directory by its prefix and hexadecimal revision."""
    suffix = path.name.removeprefix(prefix)
    return (path.name == prefix + suffix and len(suffix) == GIT_COMMIT_HEX_LENGTH
            and all(character in '0123456789abcdef' for character in suffix))


def _discover(options: argparse.Namespace, repositories: Sequence[Path], processes: Processes) -> list[Candidate]:
    """Discover only declared cache families; no arbitrary home or temporary wipe."""
    candidates = []
    targets = set()
    for repository in repositories:
        names = list(filter(None, _git(repository, 'ls-files', '-z').stdout.split(b'\0')))
        if len(names) > MAX_SCAN_ENTRIES:
            raise CleanupError('Tracked-file discovery budget exceeded')
        for raw_name in names:
            manifest = repository / os.fsdecode(raw_name)
            if manifest.name == 'Cargo.toml':
                targets.add((manifest.parent / 'target', repository))
    for value in options.target_dir:
        path = _absolute(value)
        targets.add((path, _owner(path, repositories)))
    profiles = ['debug']
    if options.include_release:
        profiles.append('release')
    for target, repository in sorted(targets):
        for profile in profiles:
            for name in CARGO_CHILDREN:
                path = target / profile / name
                if path.exists() or path.is_symlink():
                    candidates.append(Candidate(path, 'cargo', repository, target / profile / '.cargo-lock'))
    for value in options.venv_root:
        root = _absolute(value)
        repository = _owner(root, repositories)
        _ordinary_directory(root)
        if not _ignored(repository, root):
            raise CleanupError(f'Virtualenv search root must be ignored: {root}')
        examined = 0
        for current, directories, files in os.walk(root, followlinks=False):
            examined += len(directories) + len(files)
            if examined > MAX_SCAN_ENTRIES:
                raise CleanupError(f'Virtualenv discovery budget exceeded: {root}')
            if '.git' in directories or '.git' in files:
                directories.clear()
            elif 'pyvenv.cfg' in files:
                candidates.append(Candidate(Path(current), 'virtualenv', repository))
                directories.clear()
    if options.editor_caches:
        root = _absolute(options.editor_root)
        for base, prefix in ((root / 'bin', ''), (root / 'cli/servers', 'Stable-')):
            if not base.is_dir():
                continue
            versions = [path for path in base.iterdir() if path.is_dir() and _server_version(path, prefix)]
            if versions:
                newest = max(versions, key=lambda path: path.stat().st_mtime_ns)
                for path in versions:
                    if path != newest and not any(live.is_relative_to(path) for live in processes.paths):
                        candidates.append(Candidate(path, 'editor'))
        downloads = root / 'data/CachedExtensionVSIXs'
        if downloads.exists():
            candidates.append(Candidate(downloads, 'editor-cache'))
    if options.user_caches:
        for parts in USER_CACHE_PARTS:
            path = Path.home().joinpath(*parts)
            if path.exists():
                candidates.append(Candidate(path, 'user-cache'))
    # Nested declarations must not remove a directory twice.
    result: list[Candidate] = []
    for candidate in sorted(candidates, key=lambda entry: (len(entry.path.parts), str(entry.path))):
        if not any(candidate.path.is_relative_to(previous.path) for previous in result):
            result.append(candidate)
    return result


@contextmanager
def _cargo_lock(path: Path | None) -> Iterator[None]:
    """Hold the existing Cargo flock without creating or changing lock-file bytes."""
    if path is None:
        yield
        return
    import fcntl
    descriptor = os.open(path, os.O_RDONLY | os.O_NOFOLLOW)
    try:
        if not stat.S_ISREG(os.fstat(descriptor).st_mode):
            raise CleanupError('Cargo lock is not a regular file')
        try:
            fcntl.flock(descriptor, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            raise CleanupError('Cargo profile lock is held') from error
        yield
    finally:
        os.close(descriptor)


def _remove(path: Path, identity: DirectoryIdentity) -> None:
    """Anchor removal to no-follow parent descriptors and the preflight inode."""
    if not shutil.rmtree.avoids_symlink_attacks:
        raise CleanupError('Symlink-resistant directory removal is unavailable')
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
    descriptor = os.open(path.anchor, flags)
    try:
        for component in path.parts[1:-1]:
            following = os.open(component, flags, dir_fd=descriptor)
            os.close(descriptor)
            descriptor = following
        metadata = os.stat(path.name, dir_fd=descriptor, follow_symlinks=False)
        if not stat.S_ISDIR(metadata.st_mode) or (metadata.st_dev, metadata.st_ino) != identity:
            raise CleanupError('Candidate changed after preflight')
        shutil.rmtree(Path('/proc/self/fd') / str(descriptor) / path.name)
    finally:
        os.close(descriptor)


def _retained_files(candidates: Sequence[Candidate], keep: Sequence[Path]) -> dict[str, str]:
    """Fingerprint kept files and ordinary files at Cargo profile roots."""
    paths = {path for path in keep if path.is_file() or path.is_symlink()}
    for parent in {candidate.lock.parent for candidate in candidates if candidate.lock}:
        paths.update(path for path in parent.iterdir() if path.is_file() and not path.is_symlink())
    return {str(path): _hash_file(path) for path in sorted(paths)}


def _verify(repositories: dict[str, str], retained: dict[str, str]) -> None:
    """Compare retained file and repository fingerprints after removal."""
    for repository, expected in repositories.items():
        if _git_fingerprint(Path(repository)) != expected:
            raise CleanupError(f'Git/source state changed: {repository}')
    for path, expected in retained.items():
        if _hash_file(Path(path)) != expected:
            raise CleanupError(f'Retained file changed: {path}')


def _disk(paths: Iterable[Path]) -> dict[int, FilesystemUsage]:
    """Collect filesystem usage figures for the requested paths."""
    result = {}
    for path in paths:
        device = path.stat().st_dev
        if device not in result:
            usage = shutil.disk_usage(path)
            result[device] = FilesystemUsage(total=usage.total, used=usage.used, free=usage.free)
    return result


def _parser() -> argparse.ArgumentParser:
    """Construct the command-line interface for the guarded cache cleanup."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', action='append', default=[], help='Git root; repeat to opt into more repositories')
    parser.add_argument('--target-dir', action='append', default=[], help='Additional Cargo target inside a named repository')
    scopes = parser.add_mutually_exclusive_group()
    scopes.add_argument('--clean-debug-build', action='store_true',
                        help='Select complete recognized Cargo debug/build trees only')
    scopes.add_argument('--force-clean-all', action='store_true',
                        help='Select debug, release, editor and user caches; deletion requires --apply')
    scopes.add_argument('--debug-test-outputs-only', action='store_true',
                        help='Select only verified Cargo debug test output directories')
    parser.add_argument('--include-release', action='store_true', help='Also remove release compiler caches, retaining executable files')
    parser.add_argument('--venv-root', action='append', default=[], help='Ignored root to search for disposable pyvenv.cfg environments')
    parser.add_argument('--keep', action='append', default=[], help='Protect a file/directory and overlapping candidates')
    parser.add_argument('--editor-caches', action='store_true', help='Include inactive old VS Code servers and VSIX downloads')
    parser.add_argument('--editor-root', default=str(Path.home() / '.vscode-server'), help='VS Code server root used only with --editor-caches')
    parser.add_argument('--user-caches', action='store_true', help='Include pip/npm download and VS Code C++ indexing caches')
    parser.add_argument('--apply', action='store_true', help='Delete eligible caches; default is a read-only preview')
    parser.add_argument('--report', type=Path, help='Explicit new JSON audit destination; existing files are refused')
    return parser


def _write_report(output: TextIO, report: CleanupReport) -> None:
    """Flush the current audit to the file created exclusively by this invocation."""
    output.seek(0)
    json.dump(report, output, indent=2)
    output.write('\n')
    output.truncate()
    output.flush()
    os.fsync(output.fileno())


def _options(arguments: Sequence[str] | None) -> argparse.Namespace:
    """Validate the requested cleanup scope before discovering any directories."""
    parser = _parser()
    options = parser.parse_args(arguments)
    if options.force_clean_all:
        options.include_release = options.editor_caches = options.user_caches = True
    wider = any((options.include_release, options.editor_caches, options.user_caches, options.venv_root))
    if wider and (options.debug_test_outputs_only or options.clean_debug_build):
        parser.error('A debug-only selection cannot be combined with other cache families')
    return options


def _selected_candidates(options: argparse.Namespace, roots: Sequence[Path], live: Processes) -> list[Candidate]:
    """Select the requested Cargo unit and cache families within the declared roots."""
    candidates = _discover(options, roots, live)
    if options.debug_test_outputs_only:
        return [output for build in candidates if build.path.name == 'build' and build.repository
                for output in _debug_test_outputs(build.path.parent.parent, build.repository)]
    selected = []
    for candidate in candidates:
        if candidate.lock and candidate.path.name == 'build' and (options.clean_debug_build or options.force_clean_all):
            selected.append(Candidate(candidate.path, 'cargo-build-tree', candidate.repository, candidate.lock))
        elif not options.clean_debug_build:
            if options.force_clean_all and candidate.lock and candidate.path.name == 'incremental':
                candidate = Candidate(candidate.path, 'cargo-incremental', candidate.repository, candidate.lock)
            selected.append(candidate)
    return selected


def _eligible_outputs(options: argparse.Namespace, candidates: list[Candidate], keep: Sequence[Path],
                      live: Processes, report: CleanupReport) -> Iterator[tuple[Candidate, DirectoryIdentity]]:
    """Inspect each candidate and fall back to eligible test units under a skipped build tree."""
    for candidate in candidates:
        try:
            allocated, identity = _inspect(candidate, keep, live)
        except (CleanupError, OSError) as error:
            report['skipped'].append({'path': str(candidate.path), 'reason': str(error)})
            print(f'Skip: {candidate.path}: {error}')
            if (options.force_clean_all and candidate.kind == 'cargo-build-tree'
                    and candidate.path.parent.name == 'debug' and candidate.repository):
                tests = list(_debug_test_outputs(candidate.path.parent.parent, candidate.repository))
                yield from _eligible_outputs(options, tests, keep, live, report)
            continue
        report['candidates'].append({'path': str(candidate.path), 'kind': candidate.kind,
                                     'allocated_bytes': allocated})
        print(f'Would remove {allocated / GIB_BYTES:.2f} GiB: {candidate.path}')
        yield candidate, identity



@contextmanager
def _candidate_lock(candidate: Candidate) -> Iterator[None]:
    """Lock the profile and any split Cargo build and artifact locks for test cleanup."""
    with ExitStack() as locks:
        locks.enter_context(_cargo_lock(candidate.lock))
        if candidate.lock:
            for name in ('.cargo-build-lock', '.cargo-artifact-lock'):
                lock = candidate.lock.with_name(name)
                if os.path.lexists(lock):
                    locks.enter_context(_cargo_lock(lock))
        yield


def main(arguments: Sequence[str] | None = None) -> int:
    """Run the standalone preview/apply CLI within explicit scopes.

    Args:
        arguments: Optional argument list; None reads normal command-line arguments.
    Returns:
        Zero for completed preview/apply (including reported safety skips), one
        for failed checks, or 130 after interruption. Argparse handles usage errors.
    Side effects:
        Only --apply deletes. Explicit --report writes a new audit; otherwise no
        report/directory is created. No Git mutation, downloads or elevation.
    """
    options = _options(arguments)
    report: CleanupReport = {'schema_version': REPORT_SCHEMA_VERSION, 'mode': 'apply' if options.apply else 'preview',
              'status': 'starting', 'attempted': [], 'removed': [], 'candidates': [], 'skipped': []}
    output = None
    repositories, retained, disk_paths = {}, {}, []
    try:
        if options.apply and (sys.platform != 'linux' or os.geteuid() == SUPERUSER_UID):
            raise CleanupError('Apply requires Linux as the ordinary owner; do not run with sudo')
        roots = options.repo
        if not roots:
            roots = [os.fsdecode(_git(Path.cwd(), 'rev-parse', '--show-toplevel').stdout).strip()]
        roots = sorted(set(_repository(value) for value in roots))
        keep = _keep_paths(options.keep)
        if options.report:
            destination = _absolute(options.report)
            _ordinary_directory(destination.parent)
            if destination.exists() or destination.is_symlink():
                raise CleanupError('Report destination already exists')
            for repository in roots:
                if destination.is_relative_to(repository) and not _ignored(repository, destination):
                    raise CleanupError('Report inside a repository must be ignored')
            keep.append(destination)
        live = _processes()
        report['protected_session_helpers_excluded'] = list(live.system_helpers)
        candidates = _selected_candidates(options, roots, live)
        eligible = list(_eligible_outputs(options, candidates, keep, live, report))
        disk_paths = roots + [candidate.path for candidate, _ in eligible]
        report['planned_allocated_bytes'] = sum(entry['allocated_bytes'] for entry in report['candidates'])
        report['disk_before'] = _disk(disk_paths)
        if options.report:
            output = destination.open('x', encoding='utf-8')
        if options.apply:
            repositories = {str(root): _git_fingerprint(root) for root in roots}
            retained = _retained_files([candidate for candidate, _ in eligible],
                                       _keep_paths(options.keep))
            report['repository_fingerprints'] = repositories
            report['status'] = 'applying'
            for candidate, identity in eligible:
                _verify(repositories, retained)
                with _candidate_lock(candidate):
                    _, current = _inspect(candidate, keep, _processes())
                    if identity != current:
                        raise CleanupError('Candidate identity changed after preflight')
                    report['attempted'].append(str(candidate.path))
                    if output:
                        _write_report(output, report)
                    _remove(candidate.path, identity)
                report['removed'].append(str(candidate.path))
                print(f'Removed: {candidate.path}', flush=True)
                if output:
                    _write_report(output, report)
            _verify(repositories, retained)
            report['retained_file_hashes_verified'] = len(retained)
        report['status'] = 'completed'
    except KeyboardInterrupt:
        report['status'] = 'interrupted'
        print('Cleanup interrupted; already removed caches cannot be rolled back.', file=sys.stderr)
    except (CleanupError, OSError, ValueError) as error:
        report['status'] = 'failed'
        report['error'] = str(error)
        print(f'Cleanup refused/stopped: {error}', file=sys.stderr)
    finally:
        # Candidate directories may now be gone; repository roots survive.
        try:
            if disk_paths:
                report['disk_after'] = _disk([path for path in disk_paths if path.exists()])
                report['free_space_change_bytes_by_device'] = {
                    device: after['free'] - report['disk_before'][device]['free']
                    for device, after in report['disk_after'].items()
                }
            report['finished_utc'] = time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())
            if output:
                _write_report(output, report)
        except OSError as error:
            report['status'] = 'failed'
            print(f'Audit/final inspection failed: {error}', file=sys.stderr)
        finally:
            if output:
                output.close()
    print(f"{report['mode'].capitalize()}: {report['status']}; "
          f"{len(report['candidates'])} eligible, {len(report['removed'])} removed, "
          f"{len(report['skipped'])} skipped")
    if report['status'] == 'interrupted':
        return INTERRUPTED_EXIT_STATUS
    return 0 if report['status'] == 'completed' else 1


if __name__ == '__main__':
    raise SystemExit(main())
