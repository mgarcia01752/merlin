# MAINT-CLEAN-01: reusable guarded disk cleanup

The user requests a generic reusable version of the successful manual cleanup.
The implementation is a standalone Python 3.10+ standard-library tool for Linux Git checkouts;
no hardcoded project roots, workstation paths, sibling-checkout dependency, installation or privilege
escalation. Unrelated existing planning and implementation work remains preserved.

## Architecture and reuse

| Existing path / contract | Gap | Decision / owner |
| --- | --- | --- |
| Ignored manual cleanup tool in the 2026-12-01 local evidence directory | Hard-coded projects, one-run inventory, destructive default | ADAPT the checks into `tools/maintenance/disk_cleanup.py`; do not depend on the ignored tool or its evidence. |
| Cargo cache markers and profile locks | Need portable discovery and build exclusion | REUSE known Cargo layout from tracked manifests or explicit target paths; clean only generated child directories and preserve profile-root executables. |
| Git status/diffs/index and untracked files | Need to preserve existing dirty work | REUSE read-only Git inspection and content fingerprints before/after apply; never stage, reset, stash or commit. |
| Linux `/proc`, standard-library file descriptors and symlink-safe removal | Need active-use and path checks | REUSE owner-process inspection; fail closed on unreadable ordinary owner processes or unavailable safe removal. Revalidate immediately before deletion. |
| Existing local package/executable preservation | Need generic protected-file policy | RETAIN deliverable/evidence suffix guards, explicit keep paths and checksums for retained Git work/profile-root files. No SDK, toolchain, source-cache, Docker or system cleanup. |

One portable script owns discovery, preflight, state verification and the CLI.
It may be copied to another checkout without other MERLIN files. Default discovery
is limited to Cargo targets associated with tracked manifests in explicit Git
roots (current Git root if omitted). Explicit target paths must remain in a named
repository. Extra Python-environment roots must also be explicitly named and ignored.

Preview is read-only, including import/help: no directories, locks or reports are
created implicitly. `--report` explicitly permits a new JSON audit file; existing
destinations are refused. `--apply` recomputes/revalidates candidates and performs
deletion. Candidate paths must be ordinary owned directories, ignored/untracked
when in a repository, free of nested Git metadata and protected artifacts, and
outside every keep path. Installed package payloads in explicitly selected
virtualenvs and Cargo fingerprint JSON are generated-data exceptions. Internal symlinks are never followed.

Cargo uses the existing profile lock without creating it. Deletion is anchored
to a validated parent descriptor and requires symlink-resistant `shutil.rmtree`.
This prevents redirecting traversal through a substituted symlink. Same-owner
process executable/cwd/FD/maps/absolute arguments are inspected; compiler activity
in a repository blocks its Cargo cleanup. Unlinked running executables still
contribute their working directory/open files. Verified protected systemd PAM
and privileged-parent SSH transport helpers are reported separately; all other
unreadable owner processes stop the run. The PAM role is documented in
[systemd v249 setup_pam](https://github.com/systemd/systemd/blob/v249/src/core/execute.c#L1165).
This is conservative live checking,
not a transaction or a guarantee against arbitrary concurrent writers. State
changes abort further work; already removed regenerable caches cannot roll back.

Editor cleanup selects inactive old VS Code server versions, preserving active
versions and the newest version in each server layout. User cache cleanup is a
small explicit preset for pip/npm/C++ indexing downloads. Historical virtualenvs
are identified by `pyvenv.cfg` only beneath explicit roots; `--keep` protects
current environments. There is no recursive home-directory or `/tmp` wipe.

## Requirements and delivery

Requirement: [REQ-MAINT-CLEAN-01](../../../requirements.md#req-maint-clean-01).
Architecture: [cleanup owner](../../../architecture.md#guarded-development-disk-cleanup).
Task: [MAINT-CLEAN-01](../../checklist.md#task-maint-clean-01).

| File | Implemented responsibility |
| --- | --- |
| `tools/maintenance/disk_cleanup.py` | ADD standalone explicit-scope preview/apply command and JSON report. |
| `tools/development/tests/test_disk_cleanup.py` | ADD isolated safety/behavior tests, including real held files/locks. |
| `docs/user/disk-cleanup.md` | ADD copyable basic and wider-scope commands, preservation rules, rebuild costs and limits. |
| Existing `scripts/check-before-push.sh` / `.github/workflows/ci.yml` development-test discovery | REUSE unchanged registration; the new suite is automatically discovered. |
| Canonical architecture, requirements, checklist and feature indexes | EDIT additive traceability; preserve previous completed states and pending work. |

## Acceptance

Exercise default no-write preview, actual temporary-cache removal, repeated runs,
scope/path/marker rejection, tracked and untracked source preservation, nested
Git metadata, symlink redirects/internal symlinks, artifacts, keep paths, live
files, compiler activity/profile locks, changed Git state, report no-overwrite,
release opt-in, virtualenv/editor selection and standalone use. Use real temporary
Git repositories and subprocesses; mocks cover process enumeration failures.

Run only the maintenance test suite, Python syntax/style checks and applicable
documentation/traceability checks. Preview real existing repositories without
deletion to verify discovery. Rust/Qt/Python scientific builds, wheels, packaging,
hosted jobs and additional live cleanup are not needed for this tooling change.

## Validation

Local acceptance passed on Ubuntu 22.04 / CPython 3.10 as the ordinary owner.
All **33 isolated maintenance tests** pass, including actual deletion in temporary
repositories, a real open file held by an unlinked running executable, real Cargo
flock exclusion, dirty/index/untracked preservation, symlink replacement, kept
aliases, other-repository editor refusal, virtualenv package-versus-evidence
handling, audit write failure, partial removal and explicit interruption status.
A copied standalone script also previews a temporary repository without project
Python imports. [Named cases, source hashes and executed scope](validation.json).

The real three-repository expanded preview passed with 14 eligible cache
subdirectories, three conservative skips and **zero removals**. Both current
Python environments were explicitly kept; generated Qt build JSON was retained
by the evidence guard. No live apply was performed by this task. The preceding
48.3 GiB manual cleanup is separate evidence, not a claim that this new tool ran
that deletion. The final 33-case suite follows the earlier protected-process
failures and subsequent exact handling; no failed run is reported as passed.

Python syntax/standalone-path checks, whitespace, feature-documentation links
and requirement/task/architecture traceability pass. Existing unrelated planning
files and all prior completed checklist lines remain preserved. No Rust/Qt
scientific suites, Clippy, wheels, packaging or hosted jobs were required or run:
the change affects only standalone maintenance tooling and documentation.

## MAINT-CLEAN-02: discoverable cleanup skill and local guidance

Add `skills/disk-cleanup/SKILL.md`, its catalog entry and relative discovery
links under `.agents/skills/` and `.claude/skills/`. The skill routes maintenance
requests to the existing standalone tool and user guide; it does not grant
permission to delete unrelated repositories or change automatic build policy.
Keep examples local to the current checkout. Preserve the existing technical
decoder plan and its identifiers, evidence and status without modification.

Acceptance requires skill metadata and relative-link validation, the existing
33-case maintenance suite, a project-local read-only preview and documentation/
traceability checks. No scientific code, API, persistence or packaging changes
are involved. Acceptance passed on 2026-12-01: 33 existing safety tests, skill
metadata and all relative discovery links, 23 focused links, Python syntax and
source preservation, project-local preview (zero candidates/removals), feature
navigation and requirement traceability. The generated Python guide is current.
The [validation record](validation.json) distinguishes these checks from the
original expanded preview. No live apply or unrelated rebuild was performed.

## Shared-runner process visibility

The [Master preflight](https://github.com/mgarcia01752/merlin/actions/runs/47262250590)
encountered a same-user process whose executable the runner could not inspect.
The live-file test now enumerates its own child and reads the real kernel
descriptors after unlinking its executable. The standalone preview uses an
isolated interpreter and a test-owned process inventory. The apply-refusal
case injects a denied executable read and verifies the candidate survives.
The production tool continues to check the host process inventory before deletion.

Executed: `python3 -m unittest discover -s tools/development/tests -p 'test_*.py'` — exit 0 — 57 tests passed.
See [REQ-MAINT-CLEAN-01](../../../requirements.md#req-maint-clean-01) and
[MAINT-CLEAN-01](../../checklist.md#task-maint-clean-01).

Executed: `python3 tools/maintenance/disk_cleanup.py --help` — exit 0 — verified that the standalone command loads and displays its options.

## Per-unit debug test outputs

[MAINT-CLEAN-01](../../checklist.md#task-maint-clean-01) identifies individual Linux
test executables using the Cargo unit hash and matching test fingerprint. Apply
rechecks eligibility while holding the profile and available build/artifact locks.

Executed: `python3 -B -m unittest discover -s tools/development/tests -p test_disk_cleanup.py` — exit 0 — all 35 isolated cleanup tests passed.

## Optional pre-push debug cleanup

Under [REQ-MAINT-CLEAN-01](../../../requirements.md#req-maint-clean-01) and
[MAINT-CLEAN-01](../../checklist.md#task-maint-clean-01), the push wrappers
delegate to the existing per-unit debug test output cleaner. The flag applies
only to the current invocation. It runs after Git admission and before version
edits or build validation. Release previews and already-published release
no-ops leave the checkout's build outputs intact.

The build-only selection checks the Cargo unit layout before admitting a whole
debug build tree. In all-cache mode the same inspection falls back to verified
test outputs if the tree is protected. The all-cache selection enables release,
editor and user caches. Paths supplied for custom targets and virtual
environments retain their original scope.

Executed: `local/qa/bin/python -B -m unittest discover -s tools/development/tests -p test_disk_cleanup.py` — exit 0 — 36 Linux cleanup tests passed, including queued test protection during nextest.

Executed: `local/qa/bin/python -B -m unittest discover -s tools/git/tests` — exit 0 — 57 tests passed, including branch and release cleanup, failure before validation or version edits, dry-run preservation and published release retry.

Executed: `local/qa/bin/python -B -m unittest discover -s tools/development/tests -p test_disk_cleanup.py` — exit 0 — 39 tests passed. The build-only and all-cache fixtures covered preview, apply, keep paths, unknown files, Cargo locks, selective fallback and overlapping test units.

Executed: `local/qa/bin/python -B -m unittest discover -s tools/git/tests` — exit 0 — 57 tests passed with both wider scopes on branch pushes and an all-cache patch release against a disposable bare repository.
