#!/usr/bin/env python3
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Exercise destructive behavior only in disposable Git/cache fixtures."""
from __future__ import annotations
from typing import NoReturn
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from disk_cleanup import DirectoryIdentity, Processes
from contextlib import redirect_stdout, redirect_stderr
import importlib.util
import io
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest.mock import patch

from cleanup_proc_fixture import owner_processes

# Existing development test discovery owns this suite; the tool remains standalone.
SCRIPT = Path(__file__).resolve().parents[2] / 'maintenance/disk_cleanup.py'
SPEC = importlib.util.spec_from_file_location('disk_cleanup_test_owner', SCRIPT)
CLEANUP = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = CLEANUP
SPEC.loader.exec_module(CLEANUP)
EMPTY_PROCESSES = CLEANUP.Processes(frozenset(), frozenset())


@unittest.skipUnless(sys.platform == 'linux' and os.geteuid() != 0,
                     'Apply acceptance runs on Linux as an ordinary user')
class CleanupTests(unittest.TestCase):
    """Prove cache removal and refusal boundaries through real temporary files."""

    def setUp(self) -> None:
        """Create an isolated repository and regenerable caches for each cleanup case."""
        self.area = tempfile.TemporaryDirectory()
        self.addCleanup(self.area.cleanup)
        self.base = Path(self.area.name).resolve()
        self.repository = self.base / 'project'
        self.repository.mkdir()
        subprocess.run(['git', 'init', '-q', str(self.repository)], check=True)
        (self.repository / '.gitignore').write_text('target/\nlocal/\n')
        (self.repository / 'Cargo.toml').write_text('[package]\nname="fixture"\nversion="0.1.0"\n')
        self.source = self.repository / 'source.txt'
        self.source.write_text('staged source\n')
        subprocess.run(['git', '-C', str(self.repository), 'add', '.'], check=True)
        self.source.write_text('unstaged source\n')
        self.untracked = self.repository / 'unfinished.txt'
        self.untracked.write_text('independent unfinished work\n')
        (self.repository / 'local').mkdir()

    def cache(self, profile: str = 'debug', name: str = 'deps') -> Path:
        """Create a recognized Cargo cache while keeping a real executable peer."""
        target = self.repository / 'target'
        target.mkdir(exist_ok=True)
        (target / 'CACHEDIR.TAG').write_bytes(CLEANUP.CARGO_CACHE_SIGNATURE)
        folder = target / profile
        folder.mkdir(exist_ok=True)
        (folder / '.cargo-lock').touch()
        (folder / 'application').write_bytes(b'preserved executable')
        candidate = folder / name
        candidate.mkdir(exist_ok=True)
        (candidate / 'compiled.o').write_bytes(b'regenerated object')
        return candidate

    def invoke(self, *arguments: str | Path, processes: Processes = EMPTY_PROCESSES) -> int:
        """Run the actual CLI with deterministic process visibility in unit cases."""
        with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()), \
                patch.object(CLEANUP, '_processes', return_value=processes):
            return CLEANUP.main(['--repo', str(self.repository), *map(str, arguments)])

    def test_preview_has_no_filesystem_or_index_writes(self) -> None:
        """Preserve both filesystem and Git index during a cleanup preview."""
        candidate = self.cache()
        before = {str(path.relative_to(self.repository)): (path.stat().st_mtime_ns, path.stat().st_size)
                  for path in self.repository.rglob('*') if path.is_file()}
        self.assertEqual(self.invoke(), 0)
        after = {str(path.relative_to(self.repository)): (path.stat().st_mtime_ns, path.stat().st_size)
                 for path in self.repository.rglob('*') if path.is_file()}
        self.assertEqual(before, after)
        self.assertTrue(candidate.exists())

    def test_apply_keeps_dirty_git_work_executable_and_records_removal(self) -> None:
        """Preserve executable source edits while recording removed generated files."""
        candidate = self.cache()
        before = CLEANUP._git_fingerprint(self.repository)
        report = self.repository / 'local/audit.json'
        self.assertEqual(self.invoke('--apply', '--report', report), 0)
        self.assertFalse(candidate.exists())
        self.assertEqual((candidate.parent / 'application').read_bytes(), b'preserved executable')
        self.assertEqual(CLEANUP._git_fingerprint(self.repository), before)
        result = json.loads(report.read_text())
        self.assertEqual(result['status'], 'completed')
        self.assertEqual(result['removed'], [str(candidate)])
        self.assertGreater(result['retained_file_hashes_verified'], 0)
        self.assertEqual(self.invoke('--apply'), 0)

    def test_release_cleanup_is_opt_in(self) -> None:
        """Retain release outputs unless their cleanup was explicitly selected."""
        candidate = self.cache('release')
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertTrue(candidate.exists())
        self.assertEqual(self.invoke('--apply', '--include-release'), 0)
        self.assertFalse(candidate.exists())
        self.assertTrue((candidate.parent / 'application').exists())

    def test_missing_cargo_lock_refuses_removal(self) -> None:
        """Refuse removal without the expected Cargo lock evidence."""
        candidate = self.cache()
        (candidate.parent / '.cargo-lock').unlink()
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertTrue(candidate.exists())

    def test_tracked_output_is_preserved_even_when_ignored(self) -> None:
        """Protect a tracked build artifact even when its path matches an ignore rule."""
        candidate = self.cache()
        subprocess.run(['git', '-C', str(self.repository), 'add', '-f',
                        str(candidate / 'compiled.o')], check=True)
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertTrue(candidate.exists())

    def test_nested_git_file_or_directory_is_preserved(self) -> None:
        """Protect nested repositories represented by either a Git file or directory."""
        for is_directory in (True, False):
            with self.subTest(directory=is_directory):
                candidate = self.cache()
                git = candidate / '.git'
                if is_directory:
                    git.mkdir()
                else:
                    git.write_text('gitdir: elsewhere\n')
                self.assertEqual(self.invoke('--apply'), 0)
                self.assertTrue(candidate.exists())
                if is_directory:
                    git.rmdir()
                else:
                    git.unlink()

    def test_protected_packages_captures_and_evidence_are_preserved(self) -> None:
        """Keep packages, captures and validation evidence outside disposable caches."""
        candidate = self.cache()
        for name in ('release.whl', 'capture.bin', 'validation.json', 'screenshot.png', 'evidence.log'):
            with self.subTest(name=name):
                artifact = candidate / name
                artifact.write_bytes(b'unique retained artifact')
                self.assertEqual(self.invoke('--apply'), 0)
                self.assertEqual(artifact.read_bytes(), b'unique retained artifact')
                artifact.unlink()

    def test_fingerprint_json_is_disposable_cargo_metadata(self) -> None:
        """Recognize a generated Cargo fingerprint without classifying arbitrary JSON as cache."""
        candidate = self.cache(name='.fingerprint')
        (candidate / 'lib-package.json').write_text('{"compiler":"metadata"}')
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertFalse(candidate.exists())

    def test_explicit_keep_and_report_overlap_protect_candidates(self) -> None:
        """Protect cache entries overlapping explicit keep paths or the audit report."""
        candidate = self.cache()
        retained = candidate / 'compiled.o'
        self.assertEqual(self.invoke('--apply', '--keep', retained), 0)
        report = candidate / 'audit.json'
        self.assertEqual(self.invoke('--apply', '--report', report), 0)
        self.assertTrue(retained.exists())
        self.assertEqual(json.loads(report.read_text())['removed'], [])

    def test_keep_alias_protects_its_real_cache_target(self) -> None:
        """Resolve a keep-path alias before deciding whether to delete its target."""
        candidate = self.cache()
        alias = self.repository / 'local/retained-alias'
        alias.symlink_to(candidate / 'compiled.o')
        self.assertEqual(self.invoke('--apply', '--keep', alias), 0)
        self.assertTrue(alias.exists())
        self.assertTrue(candidate.exists())

    def test_symlink_candidate_or_parent_cannot_redirect_deletion(self) -> None:
        """Refuse redirection through a symlink at or above a cleanup candidate."""
        outside = self.base / 'outside'
        outside.mkdir()
        (outside / 'unique.txt').write_text('retain')
        candidate = self.cache()
        shutil.rmtree(candidate)
        candidate.symlink_to(outside, target_is_directory=True)
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertEqual((outside / 'unique.txt').read_text(), 'retain')
        candidate.unlink()
        shutil.rmtree(candidate.parent)
        candidate.parent.symlink_to(outside, target_is_directory=True)
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertTrue((outside / 'unique.txt').exists())

    def test_internal_symlink_is_unlinked_without_following_its_target(self) -> None:
        """Unlink an internal symlink without deleting its destination."""
        candidate = self.cache()
        outside = self.base / 'unique.txt'
        outside.write_text('retain')
        (candidate / 'reference').symlink_to(outside)
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertFalse(candidate.exists())
        self.assertEqual(outside.read_text(), 'retain')

    def test_active_path_and_compiler_repository_are_preserved(self) -> None:
        """Preserve outputs in use by a compiler or another active process."""
        candidate = self.cache()
        snapshots = [CLEANUP.Processes(frozenset({candidate / 'compiled.o'}), frozenset()),
                     CLEANUP.Processes(frozenset(), frozenset({self.repository}))]
        for processes in snapshots:
            with self.subTest(processes=processes):
                self.assertEqual(self.invoke('--apply', processes=processes), 0)
                self.assertTrue(candidate.exists())

    def test_real_open_file_is_detected_in_owner_processes(self) -> None:
        """Detect an open file through the owning process during preflight."""
        candidate = self.cache()
        executable = self.base / 'temporary-shell'
        shutil.copy2("/bin/sh", executable)
        process = subprocess.Popen([str(executable), '-c',
            'exec 3<"$1"; echo ready; read -r line', 'fixture',
            str(candidate / 'compiled.o')], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        try:
            self.assertEqual(process.stdout.readline().strip(), 'ready')
            executable.unlink()  # Unlinked running executables must not hide their open files.
            with owner_processes(process.pid):
                live = CLEANUP._processes()
            with self.assertRaisesRegex(CLEANUP.CleanupError, 'active process'):
                CLEANUP._inspect(CLEANUP.Candidate(candidate, 'cargo', self.repository,
                                 candidate.parent / '.cargo-lock'), [], live)
        finally:
            process.communicate(timeout=5)

    def test_held_real_cargo_lock_stops_apply(self) -> None:
        """Block removal when another process holds the Cargo lock."""
        import fcntl
        candidate = self.cache()
        with (candidate.parent / '.cargo-lock').open('rb') as lock:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assertEqual(self.invoke('--apply'), 1)
            self.assertTrue(candidate.exists())

    def test_candidate_replacement_after_preflight_is_refused(self) -> None:
        """Refuse a different filesystem object substituted after preflight."""
        candidate = self.cache()
        remove = CLEANUP._remove
        def replace(path: Path, identity: DirectoryIdentity) -> None:
            """Substitute another directory after preflight to exercise identity rechecking."""
            path.rename(path.with_name('old-output'))
            path.mkdir()
            (path / 'new-user-work').write_text('retain')
            remove(path, identity)
        with patch.object(CLEANUP, '_remove', side_effect=replace):
            self.assertEqual(self.invoke('--apply'), 1)
        self.assertEqual((candidate / 'new-user-work').read_text(), 'retain')

    def test_changed_untracked_work_reports_partial_failure(self) -> None:
        """Record a partial failure if untracked work changes during cleanup."""
        candidate = self.cache()
        remove = CLEANUP._remove
        def mutate(path: Path, identity: DirectoryIdentity) -> None:
            """Modify retained work after preflight to exercise fingerprint verification."""
            remove(path, identity)
            self.untracked.write_text('concurrent user change')
        report = self.repository / 'local/partial.json'
        with patch.object(CLEANUP, '_remove', side_effect=mutate):
            self.assertEqual(self.invoke('--apply', '--report', report), 1)
        result = json.loads(report.read_text())
        self.assertEqual(result['status'], 'failed')
        self.assertEqual(result['removed'], [str(candidate)])
        self.assertIn('Git/source state changed', result['error'])

    def test_partial_directory_failure_is_recorded_as_attempted_not_removed(self) -> None:
        """Report a partially removed directory as attempted rather than fully removed."""
        candidate = self.cache()
        report = self.repository / 'local/partial-directory.json'
        def partial(path: Path, identity: DirectoryIdentity) -> NoReturn:
            """Inject an error after a directory removal has partially completed."""
            (path / 'compiled.o').unlink()
            raise OSError('simulated failure after one unlink')
        with patch.object(CLEANUP, '_remove', side_effect=partial):
            self.assertEqual(self.invoke('--apply', '--report', report), 1)
        result = json.loads(report.read_text())
        self.assertEqual(result['status'], 'failed')
        self.assertEqual(result['attempted'], [str(candidate)])
        self.assertEqual(result['removed'], [])
        self.assertTrue(candidate.exists())

    def test_audit_write_failure_prevents_deletion(self) -> None:
        """Prevent removal when the audit record cannot be written."""
        candidate = self.cache()
        report = self.repository / 'local/failed-audit.json'
        with patch.object(CLEANUP, '_write_report', side_effect=OSError('audit storage failed')):
            self.assertEqual(self.invoke('--apply', '--report', report), 1)
        self.assertTrue((candidate / 'compiled.o').exists())

    def test_interruption_retains_an_explicit_incomplete_audit(self) -> None:
        """Preserve an incomplete audit when cleanup is interrupted."""
        candidate = self.cache()
        report = self.repository / 'local/interrupted.json'
        with patch.object(CLEANUP, '_remove', side_effect=KeyboardInterrupt):
            self.assertEqual(self.invoke('--apply', '--report', report), CLEANUP.INTERRUPTED_EXIT_STATUS)
        result = json.loads(report.read_text())
        self.assertEqual(result['status'], 'interrupted')
        self.assertEqual(result['attempted'], [str(candidate)])
        self.assertEqual(result['removed'], [])
        self.assertTrue((candidate / 'compiled.o').exists())

    def test_report_refuses_existing_files_and_source_destinations(self) -> None:
        """Refuse existing reports and paths that would overwrite source."""
        candidate = self.cache()
        report = self.base / 'existing.json'
        report.write_text('retained report')
        self.assertEqual(self.invoke('--apply', '--report', report), 1)
        self.assertEqual(report.read_text(), 'retained report')
        self.assertEqual(self.invoke('--apply', '--report', self.repository / 'untracked-report.json'), 1)
        self.assertTrue(candidate.exists())

    def test_outside_target_scope_is_refused(self) -> None:
        """Reject targets outside the requested cleanup scope."""
        candidate = self.cache()
        self.assertEqual(self.invoke('--apply', '--target-dir', self.base), 1)
        self.assertTrue(candidate.exists())

    def test_virtualenv_search_is_explicit_and_respects_keep(self) -> None:
        """Discover virtual environments only on request and honor protected paths."""
        root = self.repository / 'local/environments'
        for name in ('old', 'current'):
            folder = root / name
            folder.mkdir(parents=True)
            (folder / 'pyvenv.cfg').write_text('home = /explicit/test/python\n')
        self.assertEqual(self.invoke('--apply'), 0)
        self.assertTrue((root / 'old').exists())
        self.assertEqual(self.invoke('--apply', '--venv-root', root, '--keep', root / 'current'), 0)
        self.assertFalse((root / 'old').exists())
        self.assertTrue((root / 'current/pyvenv.cfg').exists())

    def test_virtualenv_package_metadata_is_disposable_but_results_are_not(self) -> None:
        """Distinguish regenerable environment metadata from retained results."""
        root = self.repository / 'local/environments'
        environment = root / 'old'
        package = environment / 'lib/python3.10/site-packages/fixture'
        package.mkdir(parents=True)
        (environment / 'pyvenv.cfg').write_text('home = /explicit/test/python\n')
        (package / 'direct_url.json').write_text('{"installed":"metadata"}')
        (package / 'packaged-icon.png').write_bytes(b'regenerable package resource')
        evidence = environment / 'validation.json'
        evidence.write_text('{"retained":"evidence"}')
        self.assertEqual(self.invoke('--apply', '--venv-root', root), 0)
        self.assertTrue(evidence.exists())
        evidence.unlink()
        self.assertEqual(self.invoke('--apply', '--venv-root', root), 0)
        self.assertFalse(environment.exists())

    def test_root_apply_is_refused_before_inspection(self) -> None:
        """Reject privileged apply mode before inspecting candidates."""
        candidate = self.cache()
        with patch.object(CLEANUP.os, 'geteuid', return_value=CLEANUP.SUPERUSER_UID):
            self.assertEqual(self.invoke('--apply'), 1)
        self.assertTrue(candidate.exists())

    def test_user_cache_preset_is_opt_in_and_does_not_wipe_home(self) -> None:
        """Require explicit user-cache selection and preserve unrelated home contents."""
        home = self.base / 'home'
        cache = home / '.cache/pip'
        other = home / '.cache/unrelated'
        cache.mkdir(parents=True)
        other.mkdir()
        (cache / 'download').write_bytes(b'regenerable download')
        (other / 'user-file').write_text('retain')
        with patch.object(Path, 'home', return_value=home):
            self.assertEqual(self.invoke('--apply'), 0)
            self.assertTrue(cache.exists())
            self.assertEqual(self.invoke('--apply', '--user-caches'), 0)
        self.assertFalse(cache.exists())
        self.assertEqual((other / 'user-file').read_text(), 'retain')

    def test_tree_resource_budget_refuses_incomplete_inspection(self) -> None:
        """Stop when a bounded directory walk cannot inspect the entire candidate."""
        candidate = self.cache()
        (candidate / 'another.o').write_bytes(b'other object')
        with patch.object(CLEANUP, 'MAX_SCAN_ENTRIES', 1):
            with self.assertRaisesRegex(CLEANUP.CleanupError, 'File-count policy'):
                CLEANUP._inspect(CLEANUP.Candidate(candidate, 'cargo', self.repository,
                                 candidate.parent / '.cargo-lock'), [], EMPTY_PROCESSES)
        self.assertTrue(candidate.exists())

    def test_editor_keeps_active_and_newest_server(self) -> None:
        """Preserve both the active editor server and the newest installed version."""
        root = self.base / 'editor'
        versions = []
        # Distinct, ordered artificial mtimes are independent test anchors.
        for letter, modified in (('a', 100), ('b', 200), ('c', 300)):
            version = root / 'bin' / (letter * CLEANUP.GIT_COMMIT_HEX_LENGTH)
            version.mkdir(parents=True)
            (version / 'node').write_bytes(b'editor runtime')
            os.utime(version, (modified, modified))
            versions.append(version)
        live = CLEANUP.Processes(frozenset({versions[0] / 'node'}), frozenset())
        self.assertEqual(self.invoke('--apply', '--editor-caches', '--editor-root', root, processes=live), 0)
        self.assertTrue(versions[0].exists())
        self.assertFalse(versions[1].exists())
        self.assertTrue(versions[2].exists())

    def test_editor_option_cannot_bypass_other_repository_source_checks(self) -> None:
        """Apply source protection to other repositories during editor cleanup."""
        other = self.base / 'other-project'
        subprocess.run(['git', 'init', '-q', str(other)], check=True)
        old = other / 'bin' / ('a' * CLEANUP.GIT_COMMIT_HEX_LENGTH)
        newest = other / 'bin' / ('b' * CLEANUP.GIT_COMMIT_HEX_LENGTH)
        for folder in (old, newest):
            folder.mkdir(parents=True)
            (folder / 'node').write_text('tracked user source')
        os.utime(old, (100, 100))  # Ordered artificial old/new fixture times.
        os.utime(newest, (200, 200))
        subprocess.run(['git', '-C', str(other), 'add', '.'], check=True)
        self.assertEqual(self.invoke('--apply', '--editor-caches', '--editor-root', other), 0)
        self.assertTrue((old / 'node').exists())

    def test_process_inspection_failure_refuses_apply(self) -> None:
        """Refuse cleanup if active-process inspection fails."""
        candidate = self.cache()
        errors = io.StringIO()
        readlink = os.readlink
        with subprocess.Popen([sys.executable, '-c', 'import sys; sys.stdin.read()'],
                              stdin=subprocess.PIPE) as child:
            executable = Path('/proc') / str(child.pid) / 'exe'

            def deny_executable(path: Path | str, *args: int, **kwargs: int | None) -> str:
                """Deny access to the process executable to exercise conservative cleanup behavior."""
                if path == executable:
                    raise PermissionError(str(path))
                return readlink(path, *args, **kwargs)

            try:
                with owner_processes(child.pid), patch.object(os, 'readlink', deny_executable), \
                        redirect_stdout(io.StringIO()), redirect_stderr(errors):
                    self.assertEqual(CLEANUP.main(['--repo', str(self.repository), '--apply']), 1)
            finally:
                child.communicate(timeout=5)
            self.assertIn(f'Cannot inspect owner process {child.pid}', errors.getvalue())
        self.assertTrue(candidate.exists())

    def test_pam_exception_requires_root_owned_metadata_and_trusted_parent(self) -> None:
        """Require trusted ownership and parentage for the PAM helper exception."""
        process = self.base / 'proc/10'
        parent = process.parent / '11'
        process.mkdir(parents=True)
        parent.mkdir()
        (process / 'comm').write_text('(sd-pam)\n')
        (process / 'cmdline').write_bytes(b'(sd-pam)\0')
        (process / 'status').write_text('PPid:\t11\n')
        (process / 'exe').symlink_to('/usr/lib/systemd/systemd')
        (parent / 'exe').symlink_to('/usr/lib/systemd/systemd')
        (parent / 'cmdline').write_bytes(b'/lib/systemd/systemd\0--user\0')
        self.assertFalse(CLEANUP._systemd_pam_helper(process))
        original = Path.lstat
        def metadata(path: Path) -> os.stat_result | SimpleNamespace:
            """Supply fixture metadata for a privileged process during process inspection."""
            if path == process / 'exe':
                return SimpleNamespace(st_uid=0)
            return original(path)
        with patch.object(Path, 'lstat', metadata):
            self.assertTrue(CLEANUP._systemd_pam_helper(process))
            (parent / 'exe').unlink()
            (parent / 'exe').symlink_to(sys.executable)
            self.assertFalse(CLEANUP._systemd_pam_helper(process))

    def test_standalone_copy_needs_no_project_python_imports(self) -> None:
        """Exercise the standalone cleanup script without project-specific imports."""
        candidate = self.cache()
        copied = self.base / 'cleanup.py'
        shutil.copy2(SCRIPT, copied)
        fixture = Path(__file__).with_name('cleanup_proc_fixture.py')
        result = subprocess.run([sys.executable, '-I', '-B', str(fixture), str(copied),
                                 '--repo', str(self.repository)], cwd=self.base,
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('Preview: completed', result.stdout)
        self.assertIn(str(candidate), result.stdout)
        self.assertTrue(candidate.exists())

    def test_ssh_exception_requires_a_root_owned_monitor(self) -> None:
        """Require a trusted privileged monitor for the SSH helper exception."""
        process = self.base / 'proc/10'
        parent = process.parent / '11'
        process.mkdir(parents=True)
        parent.mkdir()
        (process / 'comm').write_text('sshd\n')
        (process / 'cmdline').write_bytes(b'sshd: fixture@notty\0')
        (process / 'status').write_text('PPid:\t11\n')
        (process / 'exe').symlink_to(sys.executable)
        (parent / 'comm').write_text('sshd\n')
        self.assertFalse(CLEANUP._privileged_ssh_helper(process))
        original_lstat, original_stat = Path.lstat, Path.stat
        def link_metadata(path: Path) -> os.stat_result | SimpleNamespace:
            """Supply fixture link metadata when resolving the process executable."""
            if path == process / 'exe':
                return SimpleNamespace(st_uid=0)
            return original_lstat(path)
        def parent_metadata(path: Path, **kwargs: bool) -> os.stat_result | SimpleNamespace:
            """Simulate the parent's process metadata for the trusted-helper check."""
            if path == parent:
                return SimpleNamespace(st_uid=0)
            return original_stat(path, **kwargs)
        with patch.object(Path, 'lstat', link_metadata), patch.object(Path, 'stat', parent_metadata):
            self.assertTrue(CLEANUP._privileged_ssh_helper(process))
            (parent / 'comm').write_text('ordinary-application\n')
            self.assertFalse(CLEANUP._privileged_ssh_helper(process))


@unittest.skipUnless(sys.platform == 'linux' and os.geteuid() != 0, 'Requires ordinary Linux owner')
class DebugTestOutputTests(unittest.TestCase):
    """Exercise per-unit debug-test selection with disposable test binaries."""

    def setUp(self) -> None:
        """Reuse the existing disposable Git repository and process-control fixture."""
        self.fixture = CleanupTests()
        self.addCleanup(self.fixture.doCleanups)
        self.fixture.setUp()

    def make_test_unit(self, profile: str = 'debug') -> Path:
        """Build a disposable Cargo per-unit test directory."""
        unit = self.fixture.cache(profile, 'build') / 'fixture' / '0123456789abcdef'
        marker = unit / 'fingerprint/test-integration-test-file-picker.json'
        marker.parent.mkdir(parents=True)
        marker.write_text('{}')
        output = unit / 'out'
        output.mkdir()
        binary = output / f'file_picker-{unit.name}'
        binary.write_bytes(b'\x7fELFfixture')
        binary.chmod(0o755)
        (output / (binary.name + '.d')).touch()
        return output

    def test_debug_test_output_scope(self) -> None:
        """Preview/apply preserve other profiles, build outputs, metadata and Git work."""
        output = self.make_test_unit()
        release = self.make_test_unit('release')
        option = '--debug-test-outputs-only'
        self.assertEqual(self.fixture.invoke(option), 0)
        self.assertTrue(output.exists())
        self.assertEqual(self.fixture.invoke(option, '--keep', output, '--apply'), 0)
        self.assertTrue(output.exists())
        live = CLEANUP.Processes(frozenset({next(output.iterdir())}), frozenset())
        self.assertEqual(self.fixture.invoke(option, '--apply', processes=live), 0)
        self.assertTrue(output.exists())
        self.assertEqual(self.fixture.invoke(option, '--apply'), 0)
        self.assertFalse(output.exists())
        self.assertTrue(release.exists())
        self.assertTrue((output.parent / 'fingerprint/test-integration-test-file-picker.json').exists())
        self.assertTrue((self.fixture.repository / 'target/debug/build/compiled.o').exists())

    def test_nextest_preserves_queued_binaries(self) -> None:
        """Protect waiting tests while nextest is active in this checkout."""
        output = self.make_test_unit()
        runner = self.fixture.base / 'cargo-nextest'
        shutil.copy2('/bin/cat', runner)
        with subprocess.Popen([runner], cwd=self.fixture.repository, stdin=subprocess.PIPE) as process:
            try:
                with owner_processes(process.pid):
                    with redirect_stdout(io.StringIO()):
                        result = CLEANUP.main(['--repo', str(self.fixture.repository),
                                               '--debug-test-outputs-only', '--apply'])
                self.assertEqual(result, 0)
                self.assertTrue(output.exists())
            finally:
                process.communicate(timeout=5)

    def test_build_only_requires_recognized_outputs(self) -> None:
        """Clean a complete Cargo unit only after checking its contents and keep paths."""
        output = self.make_test_unit()
        build = output.parents[2]
        (build / 'compiled.o').unlink()
        other = self.fixture.cache(name='incremental')
        args = ('--clean-debug-build',)
        self.assertEqual(self.fixture.invoke(*args), 0)
        self.assertTrue(output.exists())
        self.assertEqual(self.fixture.invoke(*args, '--apply', '--keep', output), 0)
        retained = output / 'notes.txt'
        retained.write_text('retained work')
        self.assertEqual(self.fixture.invoke(*args, '--apply'), 0)
        self.assertTrue(retained.exists())
        retained.unlink()
        self.assertEqual(self.fixture.invoke(*args, '--apply'), 0)
        self.assertFalse(build.exists())
        self.assertTrue(other.exists())

    def test_force_all_avoids_overlap_and_honors_held_lock(self) -> None:
        """A complete build tree wins over its tests and removal needs every available Cargo lock."""
        output = self.make_test_unit()
        build = output.parents[2]
        (build / 'compiled.o').unlink()
        report = self.fixture.repository / 'local/all-scopes.json'
        with patch.object(Path, 'home', return_value=self.fixture.base / 'isolated-home'):
            self.assertEqual(self.fixture.invoke('--force-clean-all', '--report', report), 0)
            self.assertEqual([item['path'] for item in json.loads(report.read_text())['candidates']], [str(build)])
            fcntl = importlib.import_module('fcntl')
            with (build.parent / '.cargo-artifact-lock').open('wb') as lock:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
                self.assertEqual(self.fixture.invoke('--force-clean-all', '--apply'), 1)
            self.assertTrue(output.exists())
            self.assertEqual(self.fixture.invoke('--force-clean-all', '--apply'), 0)
        self.assertFalse(build.exists())

    def test_combined_scopes_preview_and_apply(self) -> None:
        """Select all declared families once and preserve evidence beside test outputs."""
        output = self.make_test_unit()
        evidence = output.parents[2] / 'review.json'
        evidence.write_text('{}')
        release = self.fixture.cache('release')
        home = self.fixture.base / 'home'
        pip = home / '.cache/pip'
        editor = home / '.vscode-server/data/CachedExtensionVSIXs'
        venv = self.fixture.repository / 'local/old-env'
        for directory in (pip, editor, venv):
            directory.mkdir(parents=True)
        (venv / 'pyvenv.cfg').touch()
        report = self.fixture.repository / 'local/preview.json'
        args = ('--force-clean-all', '--venv-root', venv.parent)
        with patch.object(Path, 'home', return_value=home):
            self.assertEqual(self.fixture.invoke(*args, '--report', report), 0)
            paths = [entry['path'] for entry in json.loads(report.read_text())['candidates']]
            for path in (output, release, pip, editor, venv):
                self.assertTrue(path.exists())
                self.assertEqual(paths.count(str(path)), 1)
            self.assertEqual(self.fixture.invoke(*args, '--apply'), 0)
        self.assertTrue(evidence.exists())
        for path in (output, release, pip, editor, venv):
            self.assertFalse(path.exists())

    def test_debug_test_output_refusals(self) -> None:
        """Leave ambiguous, redirected, nested Git and locked test output intact."""
        output = self.make_test_unit()
        args = ('--debug-test-outputs-only', '--apply')
        for extra in (output / 'capture.bin', output / 'extra', output.parent / '.git'):
            extra.touch()
            self.assertEqual(self.fixture.invoke(*args), 0)
            self.assertTrue(output.exists())
            extra.unlink()
        marker = next((output.parent / 'fingerprint').iterdir())
        marker.unlink()
        marker.symlink_to(self.fixture.source)
        self.assertEqual(self.fixture.invoke(*args), 0)
        self.assertTrue(output.exists())
        marker.unlink()
        marker.touch()
        binary = output / f'file_picker-{output.parent.name}'
        binary.write_text('unrecognized executable')
        self.assertEqual(self.fixture.invoke(*args), 0)
        self.assertTrue(output.exists())
        binary.write_bytes(b'\x7fELFfixture')
        fcntl = importlib.import_module('fcntl')
        lock = self.fixture.repository / 'target/debug/.cargo-build-lock'
        with lock.open('wb') as stream:
            fcntl.flock(stream, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assertEqual(self.fixture.invoke(*args), 1)
            self.assertTrue(output.exists())


if __name__ == '__main__':
    unittest.main()
