#!/usr/bin/env python3
#
# Copyright 2026 RAVEN contributors
# SPDX-License-Identifier: Apache-2.0
#
"""Exercise release transactions against disposable local bare Git remotes."""
from __future__ import annotations
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / 'tools/release'))
from versions import LOCKS, MANIFESTS, synchronize
sys.path.insert(0, str(ROOT / 'tools/python'))
from update_integration_doc import DOCUMENT, INPUTS, update


class ReleaseTests(unittest.TestCase):
    """Verify real Git objects, failed validation, atomic uploads and recovery."""

    def setUp(self) -> None:
        """Create a normalized synthetic checkout and local-only origin."""
        temporary = tempfile.TemporaryDirectory(prefix='pnm release tests ')
        self.addCleanup(temporary.cleanup)
        self.base = Path(temporary.name)
        self.root = self.base / 'work'
        self.root.mkdir()
        self.origin = self.base / 'origin.git'
        self.trace = self.base / 'validation-trace'
        self.environment = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull,
                                GIT_CONFIG_NOSYSTEM='1', RELEASE_TEST_TRACE=str(self.trace),
                                RELEASE_TEST_MODE='pass')
        for name in (*MANIFESTS, *LOCKS, 'tools/release/versions.py',
                     'tools/git/git-push.sh', 'tools/git/push-release.py',
                     'tools/git/git-save.sh', 'tools/python/update_integration_doc.py', *INPUTS):
            target = self.root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(ROOT / name, target)

        # The release fixture isolates the commit boundary from project-wide QA.
        qa = self.root / 'tools/validation/sw_qa.py'
        qa.parent.mkdir(parents=True)
        qa.write_text("import os, sys\nfrom pathlib import Path\n"
                      "Path(os.environ['RELEASE_TEST_TRACE']).write_text(' '.join(sys.argv[1:]))\n"
                      "sys.exit(int(os.environ.get('QA_TEST_STATUS', '0')))\n",
                      encoding='utf-8')
        self.prepare_candidate('0.1.0')
        (self.root / 'skills').mkdir()
        (self.root / '.gitignore').write_text('__pycache__/\n*.pyc\n')
        (self.root / 'README.md').write_text('Synthetic release fixture\n')
        (self.root / 'scripts').mkdir()
        (self.root / 'scripts/check-before-push.sh').write_text('''#!/bin/bash
set -euo pipefail
cat VERSION >> "$RELEASE_TEST_TRACE"
if [[ $# -gt 0 ]]; then printf '%s\\n' "$@" >> "$RELEASE_TEST_TRACE"; fi
python3 tools/release/versions.py
case "$RELEASE_TEST_MODE" in
  fail) exit 17 ;;
  dirty) echo unexpected >> README.md ;;
  version-change) echo '# unexpected dependency edit' >> crates/ofdm/Cargo.toml ;;
esac
''')
        cleaner = self.root / 'tools/maintenance/disk_cleanup.py'
        cleaner.parent.mkdir()
        cleaner.write_text(
            'import os, sys\nfrom pathlib import Path\n'
            'assert sys.argv[1:] == ["--repo", str(Path.cwd()), os.environ.get("EXPECTED_CLEANUP", "--debug-test-outputs-only"), "--apply"]\n'
            'with open(os.environ["RELEASE_TEST_TRACE"], "a") as trace:\n'
            '    print("clean", Path("VERSION").read_text().strip(), file=trace)\n'
            'sys.exit(13 if os.environ["RELEASE_TEST_MODE"] == "clean-fail" else 0)\n')
        self.git('init', '--initial-branch=master')
        self.git('config', 'user.name', 'Release Test')
        self.git('config', 'user.email', 'release@example.invalid')
        self.git('add', '.')
        self.git('commit', '-m', 'Synthetic baseline')
        self.git('init', '--bare', '--initial-branch=master', str(self.origin))
        self.git('remote', 'add', 'origin', str(self.origin))
        self.git('push', 'origin', 'master')
        self.start = self.git('rev-parse', 'HEAD').stdout.strip()

    def prepare_candidate(self, version: str) -> None:
        """Prepare complete metadata and guide edits in this disposable checkout."""
        synchronize(self.root, version, write=True)
        update(self.root, write=True)

    def git(self, *arguments: str, check: bool = True, remote: bool = False) -> subprocess.CompletedProcess[str]:
        """Run real Git only in the disposable checkout or its local origin."""
        return subprocess.run(['git', '-C', str(self.origin if remote else self.root), *arguments],
                              env=self.environment, text=True, capture_output=True, check=check)

    def run_helper(self, *arguments: str) -> subprocess.CompletedProcess[str]:
        """Invoke the public shell helper from outside its checkout."""
        return subprocess.run(['bash', str(self.root / 'tools/git/git-push.sh'), *arguments],
                              cwd=self.base, env=self.environment, text=True,
                              capture_output=True, timeout=30)

    def assert_origin_unchanged(self) -> None:
        """Require no remote release commit or tag after a rejected operation."""
        self.assertEqual(self.git('rev-parse', 'master', remote=True).stdout.strip(), self.start)
        self.assertEqual(self.git('tag', '--list', remote=True).stdout.strip(), '')

    def test_patch_release_and_published_noop(self) -> None:
        """Validate cleanup admission, ordered release and published retry with real Git objects."""
        args = ('--tag-patch', '--force-clean-all')
        self.environment['EXPECTED_CLEANUP'] = '--force-clean-all'
        result = self.run_helper(*args, '--dry-run')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(self.trace.exists())
        self.environment['RELEASE_TEST_MODE'] = 'clean-fail'
        result = self.run_helper(*args)
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.trace.read_text(), 'clean 0.1.0\n')
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assert_origin_unchanged()
        self.environment['RELEASE_TEST_MODE'] = 'pass'
        result = self.run_helper(*args)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('Push command total time (--tag-patch): ', result.stderr)
        self.assertIn('(exit 0)', result.stderr)
        self.assertEqual(self.trace.read_text(), 'clean 0.1.0\nclean 0.1.0\n0.1.1\n')
        self.assertEqual((self.root / 'VERSION').read_text(), '0.1.1\n')
        self.assertEqual(synchronize(self.root, '0.1.1'), [])
        self.assertFalse(update(self.root))
        self.assertIn(DOCUMENT, self.git('diff-tree', '--no-commit-id', '--name-only', '-r', 'HEAD').stdout)
        self.assertEqual(self.git('show', '-s', '--format=%B', 'v0.1.1^{commit}').stdout.strip(),
                         'Release MERLIN v0.1.1\n\n'
                         '- Update version metadata and the Python integration guide\n'
                         '- Tests: Full local release gate passed')
        commit = self.git('rev-parse', 'HEAD').stdout.strip()
        self.assertNotEqual(commit, self.start)
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assertEqual(self.git('cat-file', '-t', 'v0.1.1').stdout.strip(), 'tag')
        self.assertEqual(self.git('tag', '-l', 'v0.1.1', '--format=%(contents:subject)').stdout.strip(),
                         'MERLIN 0.1.1')
        self.assertEqual(self.git('rev-parse', 'v0.1.1^{commit}', remote=True).stdout.strip(), commit)
        self.assertEqual(self.git('rev-parse', 'master', remote=True).stdout.strip(), commit)
        result = self.run_helper(*args)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('Nothing to release', result.stdout)
        self.assertEqual(self.trace.read_text(), 'clean 0.1.0\nclean 0.1.0\n0.1.1\n')

    def publish_baseline(self) -> None:
        """Publish the synthetic baseline so force tests start at a stable tag."""
        self.git('tag', '-a', 'v0.1.0', '-m', 'Published baseline')
        self.git('push', 'origin', 'refs/tags/v0.1.0')

    def test_skip_test_reaches_gate_and_preserves_atomic_release(self) -> None:
        """Explicit test omission still validates and pushes matching objects."""
        result = self.run_helper('--tag-patch', '--skip-test')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git('show', '-s', '--format=%B', 'v0.1.1^{commit}').stdout.strip(),
                         'Release MERLIN v0.1.1\n\n'
                         '- Update version metadata and the Python integration guide\n'
                         '- Tests: Local checks passed; Rust tests and smokes skipped')
        self.assertEqual(self.trace.read_text(), '0.1.1\n--skip-test\n')
        self.assertEqual(self.git('rev-parse', 'v0.1.1^{commit}', remote=True).stdout.strip(),
                         self.git('rev-parse', 'HEAD').stdout.strip())
        result = self.run_helper('--tag', 'v0.1.1', '--skip-test')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('Nothing to push', result.stdout)

    def test_quick_tests_reach_release_gate_and_recovery_hint(self) -> None:
        """Keep quick selection through interrupted admission and validation."""
        self.environment['RELEASE_TEST_MODE'] = 'fail'
        result = self.run_helper('--tag-patch', '--test-quick')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('--tag-patch --resume --test-quick', result.stderr)
        self.environment['RELEASE_TEST_MODE'] = 'pass'
        result = self.run_helper('--tag-patch', '--resume', '--test-quick')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git('show', '-s', '--format=%B', 'v0.1.1^{commit}').stdout.strip(),
                         'Release MERLIN v0.1.1\n\n'
                         '- Update version metadata and the Python integration guide\n'
                         '- Tests: Quick local release gate passed')
        self.assertEqual(self.trace.read_text(), '0.1.1\n--test-quick\n0.1.1\n--test-quick\n')
        self.assertEqual(self.git('rev-parse', 'v0.1.1^{commit}', remote=True).stdout.strip(),
                         self.git('rev-parse', 'HEAD').stdout.strip())

    def test_skip_test_still_blocks_failed_remaining_checks(self) -> None:
        """Omitting Rust tests cannot bypass a failing retained validation gate."""
        self.environment['RELEASE_TEST_MODE'] = 'fail'
        result = self.run_helper('--tag-patch', '--skip-test')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.trace.read_text(), '0.1.1\n--skip-test\n')
        self.assert_origin_unchanged()

    def test_force_published_release_bumps_and_validates_again(self) -> None:
        """Allow consecutive clean releases without rewriting existing tags."""
        result = self.run_helper('--tag-patch')
        self.assertEqual(result.returncode, 0, result.stderr)
        previous = self.git('rev-parse', 'v0.1.1', remote=True).stdout.strip()
        result = self.run_helper('--force', '--tag-patch')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.trace.read_text(), '0.1.1\n0.1.2\n')
        self.assertEqual((self.root / 'VERSION').read_text(), '0.1.2\n')
        self.assertEqual(self.git('rev-parse', 'v0.1.1', remote=True).stdout.strip(), previous)
        self.assertEqual(self.git('rev-parse', 'v0.1.2^{commit}', remote=True).stdout.strip(),
                         self.git('rev-parse', 'HEAD').stdout.strip())
        self.assertEqual(self.git('status', '--porcelain').stdout, '')

    def test_force_dry_run_does_not_mutate_published_checkout(self) -> None:
        """Preview an intentional fresh patch without checks or ref changes."""
        self.publish_baseline()
        result = self.run_helper('--tag-patch', '--force', '--dry-run')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('0.1.0 -> 0.1.1', result.stdout)
        self.assertIn('Push command total time (--tag-patch): ', result.stderr)
        self.assertIn('(exit 0)', result.stderr)
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assertEqual(self.git('tag', '--list', remote=True).stdout.strip(), 'v0.1.0')
        self.assertFalse(self.trace.exists())

    def test_force_still_stops_on_failed_validation(self) -> None:
        """A forced release must validate before creating or pushing a tag."""
        self.publish_baseline()
        self.environment['RELEASE_TEST_MODE'] = 'fail'
        result = self.run_helper('--tag-patch', '--force')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.trace.read_text(), '0.1.1\n')
        self.assertEqual(self.git('rev-parse', 'master', remote=True).stdout.strip(), self.start)
        self.assertEqual(self.git('tag', '--list', remote=True).stdout.strip(), 'v0.1.0')
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)

    def test_force_still_rejects_dirty_tree_and_tag_collision(self) -> None:
        """Force only overrides the published-HEAD no-op, not other guards."""
        self.publish_baseline()
        unrelated = self.root / 'user-work'
        unrelated.write_text('Uncommitted work')
        result = self.run_helper('--tag-patch', '--force')
        self.assertNotEqual(result.returncode, 0)
        unrelated.unlink()
        self.git('tag', 'v0.1.1')
        result = self.run_helper('--tag-patch', '--force')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('already exists', result.stderr)
        self.assertFalse(self.trace.exists())
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assertEqual(self.git('tag', '--list', remote=True).stdout.strip(), 'v0.1.0')

    def test_force_does_not_skip_unpublished_release_recovery(self) -> None:
        """Preserve an unpushed release tag and require explicit --tag recovery."""
        self.git('tag', '-a', 'v0.1.0', '-m', 'Pending baseline')
        result = self.run_helper('--tag-patch', '--force')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('already tagged', result.stderr)
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_minor_and_major_modes_reset_lower_components(self) -> None:
        """Exercise each public bump mode through real manifests and Git refs."""
        for option, expected in [('--tag-minor', '0.2.0'), ('--tag-major', '1.0.0')]:
            if option == '--tag-major':
                (self.root / 'README.md').write_text('Next development change\n')
                self.git('add', 'README.md')
                self.git('commit', '-m', 'Another development change')
            result = self.run_helper(option)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual((self.root / 'VERSION').read_text().strip(), expected)
            self.assertEqual(synchronize(self.root, expected), [])
            self.assertEqual(self.git('cat-file', '-t', f'v{expected}', remote=True).stdout.strip(), 'tag')

    def test_dry_run_leaves_files_refs_and_checks_untouched(self) -> None:
        """A release preview reads origin but creates no candidate or tag."""
        result = self.run_helper('--tag-patch', '--dry-run')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('0.1.0 -> 0.1.1', result.stdout)
        self.assertIn('Push command total time (--tag-patch): ', result.stderr)
        self.assertIn('(exit 0)', result.stderr)
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
        self.assertFalse(self.trace.exists())
        self.assertEqual(self.git('tag', '--list').stdout, '')
        self.assert_origin_unchanged()

    def test_failed_checks_preserve_candidate_without_commit_tag_or_push(self) -> None:
        """Validation failure retains version edits for review and stops upload."""
        self.environment['RELEASE_TEST_MODE'] = 'fail'
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Push command total time (--tag-patch): ', result.stderr)
        self.assertIn(f'(exit {result.returncode})', result.stderr)
        self.assertEqual(self.trace.read_text(), '0.1.1\n')
        self.assertEqual((self.root / 'VERSION').read_text().strip(), '0.1.1')
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
        self.assertEqual(self.git('tag', '--list').stdout, '')
        self.assert_origin_unchanged()

    def test_interrupted_retry_prints_copyable_resume_command(self) -> None:
        """Report an exact same-mode retry without changing files or origin."""
        for mode, version in [('--tag-patch', '0.1.1'), ('--tag-minor', '0.2.0'),
                              ('--tag-major', '1.0.0')]:
            with self.subTest(mode=mode):
                self.prepare_candidate(version)
                before = self.git('diff').stdout
                plain = self.run_helper(mode)
                self.assertNotEqual(plain.returncode, 0)
                self.assertIn(f'tools/git/git-push.sh {mode} --resume', plain.stderr)
                self.assertNotIn('--skip-test', plain.stderr)
                result = self.run_helper(mode, '--force', '--skip-test', '--dry-run')
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('Branch, commit or working tree changed', result.stderr)
                self.assertIn(f'cd \'{self.root}\' &&', result.stderr)
                self.assertIn(f'tools/git/git-push.sh {mode} --resume --skip-test --dry-run',
                              result.stderr)
                self.assertNotIn('--force', result.stderr)
                self.assertEqual(self.git('diff').stdout, before)
                self.assertFalse(self.trace.exists())
                self.assert_origin_unchanged()

    def test_unsafe_pending_edits_print_inspection_without_resume_advice(self) -> None:
        """Do not recommend recovery for unrelated, staged or altered candidates."""
        self.prepare_candidate('0.1.1')
        for mutation in ['unrelated', 'staged', 'metadata']:
            with self.subTest(mutation=mutation):
                if mutation == 'unrelated':
                    (self.root / 'untracked').write_text('User work')
                elif mutation == 'staged':
                    self.git('add', 'VERSION')
                else:
                    with (self.root / 'Cargo.lock').open('a') as stream:
                        stream.write('# user edit\n')
                before = self.git('diff').stdout
                staged = self.git('diff', '--cached').stdout
                result = self.run_helper('--tag-patch')
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('git status --short && git diff', result.stderr)
                self.assertNotIn(' --resume', result.stderr)
                self.assertEqual(self.git('diff').stdout, before)
                self.assertEqual(self.git('diff', '--cached').stdout, staged)
                if mutation == 'unrelated':
                    (self.root / 'untracked').unlink()
                elif mutation == 'staged':
                    self.git('reset', '--', 'VERSION')
                else:
                    synchronize(self.root, '0.1.0', write=True)
                    self.git('restore', '--', 'Cargo.lock')
                    self.prepare_candidate('0.1.1')
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_failed_validation_reports_same_version_retry(self) -> None:
        """A failed gate reports resume without pretending validation succeeded."""
        self.environment['RELEASE_TEST_MODE'] = 'fail'
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('tools/git/git-push.sh --tag-patch --resume', result.stderr)
        self.assertEqual(self.trace.read_text(), '0.1.1\n')
        self.assert_origin_unchanged()

    def test_resume_failed_candidate_reruns_checks_without_second_bump(self) -> None:
        """Recover the exact failed version and publish it only after revalidation."""
        self.environment['RELEASE_TEST_MODE'] = 'fail'
        self.assertNotEqual(self.run_helper('--tag-patch').returncode, 0)
        self.environment['RELEASE_TEST_MODE'] = 'pass'
        result = self.run_helper('--tag-patch', '--resume')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('Resuming exact v0.1.1', result.stdout)
        self.assertEqual(self.trace.read_text(), '0.1.1\n0.1.1\n')
        self.assertEqual(self.git('rev-parse', 'v0.1.1^{commit}', remote=True).stdout.strip(),
                         self.git('rev-parse', 'HEAD').stdout.strip())
        self.assertEqual(self.git('status', '--porcelain').stdout, '')

    def test_resume_published_base_keeps_exact_pending_candidate(self) -> None:
        """A pending forced bump resumes without treating the old tag as a no-op."""
        self.publish_baseline()
        self.prepare_candidate('0.1.1')
        result = self.run_helper('--tag-patch', '--resume')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn('Resuming exact v0.1.1', result.stdout)
        self.assertEqual(self.trace.read_text(), '0.1.1\n')
        self.assertEqual(self.git('rev-parse', 'v0.1.1^{commit}', remote=True).stdout.strip(),
                         self.git('rev-parse', 'HEAD').stdout.strip())

    def test_resume_dry_run_and_repeated_failure_preserve_candidate(self) -> None:
        """Preview and failed resumed validation cannot discard or publish edits."""
        self.prepare_candidate('0.1.1')
        before = self.git('diff').stdout
        result = self.run_helper('--tag-patch', '--resume', '--dry-run')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git('diff').stdout, before)
        self.assertFalse(self.trace.exists())
        self.environment['RELEASE_TEST_MODE'] = 'fail'
        result = self.run_helper('--tag-patch', '--resume', '--skip-test')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.trace.read_text(), '0.1.1\n--skip-test\n')
        self.assertEqual(self.git('diff').stdout, before)
        self.assert_origin_unchanged()

    def test_resume_rejects_unrelated_partial_and_staged_edits(self) -> None:
        """Only exact full unstaged candidate metadata may enter resumed checks."""
        self.prepare_candidate('0.1.1')
        for name in ['README.md', 'crates/ofdm/Cargo.toml', DOCUMENT, 'untracked']:
            with self.subTest(name=name):
                path = self.root / name
                original = path.read_bytes() if path.exists() else None
                with path.open('a') as stream:
                    stream.write('user edit\n')
                before = self.git('diff').stdout
                result = self.run_helper('--tag-patch', '--resume', '--force')
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(self.git('diff').stdout, before)
                if original is None:
                    path.unlink()
                else:
                    path.write_bytes(original)
        self.git('add', 'VERSION')
        self.assertNotEqual(self.run_helper('--tag-patch', '--resume').returncode, 0)
        self.git('reset', '--', 'VERSION')
        (self.root / 'VERSION').write_text('0.1.0\n')
        self.assertNotEqual(self.run_helper('--tag-patch', '--resume').returncode, 0)
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_resume_rejects_clean_wrong_mode_and_tag_collision(self) -> None:
        """Recovery cannot create a new candidate or overwrite an existing tag."""
        self.assertNotEqual(self.run_helper('--tag-patch', '--resume').returncode, 0)
        self.prepare_candidate('0.1.1')
        self.assertNotEqual(self.run_helper('--tag-minor', '--resume').returncode, 0)
        self.git('tag', 'v0.1.1')
        result = self.run_helper('--tag-patch', '--resume')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('already exists', result.stderr)
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_check_side_effects_stop_before_commit(self) -> None:
        """Reject unrelated changes and edits within expected version files."""
        self.environment['RELEASE_TEST_MODE'] = 'version-change'
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('changed during validation', result.stderr)
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
        self.assert_origin_unchanged()

    def test_unrelated_validation_changes_stop_before_commit(self) -> None:
        """Even a successful check cannot add unrelated files to a release."""
        self.environment['RELEASE_TEST_MODE'] = 'dirty'
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('working tree changed', result.stderr)
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
        self.assert_origin_unchanged()

    def test_atomic_failure_preserves_refs_and_retry_does_not_bump(self) -> None:
        """A rejected tag cannot upload only master; --tag recovers the same release."""
        hook = self.origin / 'hooks/update'
        hook.write_text('#!/bin/sh\ncase "$1" in refs/tags/*) exit 1 ;; esac\nexit 0\n')
        hook.chmod(0o755)
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('--tag v0.1.1', result.stderr)
        self.assert_origin_unchanged()
        pending = self.git('rev-parse', 'HEAD').stdout.strip()
        self.assertEqual(self.git('rev-parse', 'v0.1.1^{commit}').stdout.strip(), pending)
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('already tagged', result.stderr)
        hook.unlink()
        result = self.run_helper('--tag', 'v0.1.1')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git('rev-parse', 'master', remote=True).stdout.strip(), pending)
        self.assertEqual(self.git('rev-parse', 'v0.1.1^{commit}', remote=True).stdout.strip(), pending)
        self.assertEqual((self.root / 'VERSION').read_text().strip(), '0.1.1')
        self.assertEqual(self.trace.read_text(), '0.1.1\n0.1.1\n')

    def test_untagged_release_commit_cannot_bump_twice(self) -> None:
        """Recognize both current and historical subjects when tag creation was interrupted."""
        for subject in ('Release MERLIN v0.1.0', 'Feature: Release DOCSIS OFDM Channel Sim v0.1.0'):
            with self.subTest(subject=subject):
                self.git('commit', '--allow-empty', '-m', subject, '-m', '- Update versions\n- Tests: Local gate passed')
                result = self.run_helper('--tag-patch')
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('release commit without its tag', result.stderr)
                self.assertEqual((self.root / 'VERSION').read_text(), '0.1.0\n')

    def test_existing_first_tag_publishes_without_bump(self) -> None:
        """Support the initial v0.1.0 release and make a repeated push a no-op."""
        self.git('tag', '-a', 'v0.1.0', '-m', 'Initial release')
        result = self.run_helper('--tag', 'v0.1.0')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
        self.assertEqual(self.trace.read_text(), '0.1.0\n')
        self.assertEqual(self.git('rev-parse', 'v0.1.0^{commit}', remote=True).stdout.strip(), self.start)
        result = self.run_helper('--tag', 'v0.1.0')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.trace.read_text(), '0.1.0\n')

    def test_unrelated_tags_are_not_followed(self) -> None:
        """Explicit refspecs and no-follow-tags override ambient push settings."""
        self.git('tag', '-a', 'v9.9.9', '-m', 'Unrelated tag')
        self.git('config', 'push.followTags', 'true')
        result = self.run_helper('--tag-patch')
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.git('tag', '--list', remote=True).stdout.strip(), 'v0.1.1')

    def test_behind_origin_stops_before_version_changes(self) -> None:
        """An upstream commit must not be silently bypassed by release preparation."""
        other = self.base / 'other checkout'
        self.git('clone', str(self.origin), str(other))
        (other / 'README.md').write_text('New upstream change\n')
        self.git('-C', str(other), 'add', 'README.md')
        self.git('-C', str(other), '-c', 'user.name=Release Test',
                 '-c', 'user.email=release@example.invalid', 'commit', '-m', 'Upstream change')
        self.git('-C', str(other), 'push', 'origin', 'master')
        remote_commit = self.git('rev-parse', 'master', remote=True).stdout.strip()
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('behind or diverged', result.stderr)
        self.assertFalse(self.trace.exists())
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assertEqual(self.git('rev-parse', 'master', remote=True).stdout.strip(), remote_commit)

    def test_commit_failure_retains_staged_candidate(self) -> None:
        """A failing commit hook leaves reviewable version changes without a tag."""
        hook = self.root / '.git/hooks/pre-commit'
        hook.write_text('#!/bin/sh\nexit 1\n')
        hook.chmod(0o755)
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
        self.assertEqual(self.git('tag', '--list').stdout, '')
        self.assertEqual((self.root / 'VERSION').read_text().strip(), '0.1.1')
        self.assertTrue(self.git('diff', '--cached', '--name-only').stdout)
        self.assert_origin_unchanged()

    def test_local_and_remote_tag_collisions_are_immutable(self) -> None:
        """An occupied target version fails before changing any metadata."""
        self.git('tag', 'v0.1.1')
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('already exists', result.stderr)
        self.git('push', 'origin', 'refs/tags/v0.1.1')
        self.git('tag', '-d', 'v0.1.1')
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('already exists', result.stderr)
        self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assertFalse(self.trace.exists())

    def test_existing_tag_mismatch_is_rejected(self) -> None:
        """Never replace an origin tag even if its target commit is identical."""
        self.git('tag', '-a', 'v0.1.0', '-m', 'Origin annotation')
        self.git('push', 'origin', 'refs/tags/v0.1.0')
        original = self.git('rev-parse', 'v0.1.0', remote=True).stdout.strip()
        self.git('tag', '-d', 'v0.1.0')
        self.git('tag', '-a', 'v0.1.0', '-m', 'Different local annotation')
        result = self.run_helper('--tag', 'v0.1.0')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('Remote tag differs', result.stderr)
        self.assertEqual(self.git('rev-parse', 'v0.1.0', remote=True).stdout.strip(), original)
        self.assertFalse(self.trace.exists())

    def test_dirty_checkout_is_rejected(self) -> None:
        """Do not include tracked, staged or untracked work in version preparation."""
        (self.root / 'untracked').write_text('User work\n')
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertEqual((self.root / 'VERSION').read_text().strip(), '0.1.0')
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_non_master_release_is_rejected(self) -> None:
        """Tag workflow ancestry requires master, even though branch-only allows main."""
        self.git('switch', '-c', 'main')
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_version_drift_is_rejected_before_checks(self) -> None:
        """Consistently committed version metadata is required before bumping."""
        (self.root / 'VERSION').write_text('0.1.2\n')
        self.git('add', 'VERSION')
        self.git('commit', '-m', 'Synthetic drift')
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('consistent VERSION', result.stderr)
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_mirror_remote_is_rejected(self) -> None:
        """Prevent remote mirror configuration from widening the pushed ref set."""
        self.git('config', 'remote.origin.mirror', 'true')
        result = self.run_helper('--tag-patch')
        self.assertNotEqual(result.returncode, 0)
        self.assertIn('mirror', result.stderr)
        self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_invalid_modes_and_missing_tags_do_not_modify_checkout(self) -> None:
        """Reject conflicting/invalid modes and nonmatching or missing tag identities."""
        for arguments in [('--tag-patch', '--test-quick', '--skip-test'),
                          ('--test-quick', '--skip-test'), ('--resume',), ('--master', '--resume'),
                          ('--tag', 'v0.1.0', '--resume'), ('--tag-patch', '--tag-minor'), ('--tag',), ('--dry-run',),
                          ('--tag', 'bad'), ('--tag', 'v0.2.0'), ('--tag', 'v0.1.0'),
                          ('--force',), ('--master', '--force'), ('--tag', 'v0.1.0', '--force')]:
            with self.subTest(arguments=arguments):
                result = self.run_helper(*arguments)
                self.assertNotEqual(result.returncode, 0)
                self.assertEqual(self.git('status', '--porcelain').stdout, '')
                self.assertFalse(self.trace.exists())
        self.assert_origin_unchanged()

    def test_save_helper_refreshes_guide_in_the_saved_commit(self) -> None:
        """A normal explicit save includes guide refresh without pushing."""
        synchronize(self.root, '0.1.1', write=True)
        command = ['bash', str(self.root / 'tools/git/git-save.sh'), '--commit-msg',
                   'Feature: Save synthetic version change']
        for flags in (['--test'], ['--lint-checker'], ['--lint-checker', '--test']):
            with self.subTest(flags=flags):
                rejected = subprocess.run([*command, *flags], cwd=self.base, check=False,
                                          capture_output=True, env=dict(self.environment, QA_TEST_STATUS='7'))
                self.assertEqual(rejected.returncode, 7)
                self.assertEqual(self.trace.read_text(), ' '.join(['focused', *flags]))
                self.assertEqual(self.git('rev-parse', 'HEAD').stdout.strip(), self.start)
                self.assertEqual(self.git('diff', '--cached', '--name-only').stdout, '')
        self.trace.unlink()
        result = subprocess.run(command, cwd=self.base, env=dict(self.environment, QA_TEST_STATUS='7'),
                                text=True, capture_output=True)
        self.assertFalse(self.trace.exists())
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertFalse(update(self.root))
        self.assertEqual(self.git('show', f'HEAD:{DOCUMENT}').stdout,
                         (self.root / DOCUMENT).read_text())
        self.assert_origin_unchanged()

        self._verify_checked_save()

    def _verify_checked_save(self) -> None:
        """Run both requested families together before committing a new file."""
        (self.root / 'addition.txt').write_text('new file\n')
        result = subprocess.run(['bash', 'tools/git/git-save.sh', '--lint-checker', '--commit-msg',
                                 'Feature: Save checked fixture', '--test'], cwd=self.root,
                                env=self.environment, text=True, capture_output=True, check=False)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(self.trace.read_text(), 'focused --lint-checker --test')
        self.assertEqual(self.git('show', 'HEAD:addition.txt').stdout, 'new file\n')
        self.assert_origin_unchanged()

    def test_existing_tag_and_dry_run_reject_stale_committed_guide_without_writes(self) -> None:
        """Read-only paths reject stale guides and preserve immutable tag content."""
        with (self.root / DOCUMENT).open('a') as output:
            output.write('stale user edit\n')
        self.git('add', DOCUMENT)
        self.git('commit', '-m', 'Synthetic stale guide')
        self.git('tag', '-a', 'v0.1.0', '-m', 'Synthetic tag')
        before = self.git('rev-parse', 'HEAD').stdout
        for arguments in (('--tag', 'v0.1.0'), ('--tag-patch', '--dry-run')):
            result = self.run_helper(*arguments)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('guide is stale', result.stderr)
            self.assertEqual(self.git('rev-parse', 'HEAD').stdout, before)
            self.assertEqual(self.git('status', '--porcelain').stdout, '')
        self.assert_origin_unchanged()


if __name__ == '__main__':
    unittest.main()
