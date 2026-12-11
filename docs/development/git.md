# Git and versioning

The helpers resolve paths from their own locations, not the calling directory.
They do not publish GitHub Releases or configure an origin remote.

VERSION is the source of truth. `python3 tools/release/versions.py` checks the
three local Cargo manifests and Cargo.lock. Versions are MAJOR.MINOR.PATCH;
release tags are vMAJOR.MINOR.PATCH. The initial version is0.1.0.

## Save

Review tracked, staged and untracked content first. The helper stages all
non-ignored changes, including new files. Private development evidence, PDFs,
local toolchains and target/ remain ignored.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/git/git-save.sh --commit-msg "Feature: Describe the complete change
- Describe the implementation
- Tests: Record actual validation"
```

A plain save skips tests and lint. Add `--test` to run applicable tests, `--lint-checker` for applicable static checks, or both flags for the complete focused SW-QA. Core Rust changes select the workspace suite when tests are requested. A requested check failure stops the save before staging.

Save creates a local commit only. It does not push or bump a version. Initial
commits work in a new repository once Git author identity is configured.

## Push

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/git/git-push.sh
```

Plain push requires clean main/master, a configured origin and a local branch
that is not behind or diverged. It classifies every outgoing commit against the
fetched remote HEAD, rechecks that branch/commit/tree are unchanged and pushes
only the captured branch object. Documentation-only ranges skip the local
build/test gate automatically; all other ranges run `scripts/check-before-push.sh`.
Feature branches must be reviewed and merged locally before using this helper.

The push helper ends with `Push command total time (--tag-patch): HHh MMm SSs
(exit N)` using the selected mode (or `branch`). This includes local validation,
builds, version/tag work and the network push, including failed commands. Dry-run
and no-op commands report their own elapsed time too. Hosted CI runs separately
and is not included. Nested unit tests also print their selected-phase total.
See [command timing](features/command-timing/design.md).

The validation gate includes version consistency, Python helper tests, Bash
syntax/ShellCheck, rustfmt, Clippy, all workspace tests, analysis-only tests,
a release CLI build and an actual seeded simulation smoke run. It installs
nothing. Python3, ShellCheck, and the pinned Rust toolchain are prerequisites.
The push gate prefers `local/qa/bin/python3` and exposes it to child tools. Without that environment, the gate checks the Python on PATH against the repository platform policy before running checks. A retired interpreter requires a supported Python or the MERLIN development environment.
Local Rust test phases use `scripts/test-local.sh all`, with four nextest workers
by default; `MERLIN_TEST_THREADS` sets the process budget. Doctests, preparation
example and analysis-only coverage remain. First use fetches a checksum-pinned
runner into ignored local storage; no system installation is performed.
Hosted workflows retain their commands. See [parallel local validation](features/parallel-local-tests/design.md).
For automatic documentation-only pushes, the allowed paths are root `README.md`,
Markdown files under `docs/`, and PNG/JPG/JPEG/SVG/WebP/GIF images under
`docs/images/`. Changes to skills, AGENTS.md, fixtures, source, manifests, tools
or workflows default to the full gate. Every outgoing commit is inspected,
including merge-parent differences and both paths of renames; reverting code
later does not make a range documentation-only. Initial pushes and release/tag
modes default to the full gate. Git inspection errors stop the push.

Use the same ordinary push command for documentation changes. Explicit
`--skip-test` is available for branch, bump and existing-tag pushes when the
user chooses to omit local Rust test suites and simulation smoke runs. It retains
version consistency, Python tooling tests, shell/style checks, Clippy and the
release CLI build; all clean-tree, ancestry, immutable-tag and atomic-push guards
remain. Output explicitly reports omitted checks. GitHub CI, CodeQL, audits and
installed-package release gates remain unchanged. Default behavior runs everything.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/git/git-push.sh --tag-patch --skip-test
```

This option does not claim skipped tests passed. Clean-tree, ancestry, unchanged-HEAD and non-force guards
still apply. This shortcut affects local validation only; GitHub CI is unchanged.
For full-gate pushes, missing checks remain failures.

## Local bump preview

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/bump-version.sh --bump patch --dry-run
```

Without --dry-run, only VERSION and local Cargo version metadata change. No
Git commit, tag or push occurs. Major resets minor/patch; minor resets patch.

## Combined release push

After saving and merging reviewed work to master:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/git/git-push.sh --tag-patch
```

Use --tag-minor or --tag-major for those components. Release modes require clean
master and consistent committed metadata. They inspect origin, reject collisions,
bump, validate the candidate with the selected local checks, commit version files and the generated Python integration guide, annotate the tag and
atomically push master plus that tag. They never force-push or overwrite a tag.
Add --dry-run to preview without a bump/build/commit/tag/push; it still reads origin.

For every newly created release commit, the first line is `Release MERLIN <tag>`.
Use the exact tag including its lowercase `v`. A blank line separates the subject
from the change details and final local validation line. Example for a patch:

```text
Release MERLIN v1.2.3

- Update version metadata and the Python integration guide
- Tests: Local checks passed; Rust tests and smokes skipped
```

The helper records full, quick or skipped local test scope after the gate runs.
Existing tag retries reuse their original commit.

A clean HEAD already published under its current tag is a no-op. Explicit --force
with a bump mode permits another release for a rebuild/test, while retaining all
checks. It is not Git force-push and does not bypass unpublished release recovery.

If a release upload fails, local state is retained. Inspect it and retry the same
tag with `tools/git/git-push.sh --tag vMAJOR.MINOR.PATCH`; do not bump again blindly.
Version edits or commits made before a failed check are never reset automatically.

Tag workflows validate Ubuntu 22.04, 24.04 and 26.04 plus the Windows x64
desktop before publishing Linux CLI, Ubuntu desktop and Windows UI MSI assets
and checksums. Windows CLI/macOS delivery is excluded. Remote execution remains
unverified until the first push. See [native delivery](native-delivery.md).

Select the local checkout through `MERLIN_PROJECT_ROOT`, with `master` as the
integration/release branch. The original implementation branch is retained.
Configure origin only after the actual repository URL is supplied; the GitHub
owner profile alone is not a repository URL.

## Resume an interrupted version bump

Use `--resume` with the same bump mode when validation stopped before the
release commit was created:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/git/git-push.sh --tag-patch --resume
```

The helper reconstructs the candidate from committed metadata and accepts only
the exact complete unstaged version bump. It reruns the selected checks and
pushes that same version, never a second bump. It rejects unrelated edits,
staged work, partial/mismatched metadata, redirects and tag collisions without
restoring or discarding files. Commit helper/source changes separately before
resuming; the only pending edits must be the original version bump and generated guide. `--dry-run`
previews without writes or validation execution; explicit `--skip-test` retains
its existing meaning. After a release commit/tag exists, use `--tag vX.Y.Z`
instead. Ordinary push and `--force` retain their existing clean-tree guards.

## Optional debug cleanup on Linux

Add `--clean-debug` to a branch or tag push to reclaim verified inactive Cargo
debug test outputs in this checkout before validation. Cleanup runs after Git
preflight, before any version bump. The cleaner lists protected or active
outputs it skips. An inspection or deletion failure stops the push. A release
dry run leaves files in place. Each retry requires its own opt-in.
Two wider alternatives are `--clean-debug-build` for complete recognized debug
build trees and `--force-clean-all` for eligible debug, release, editor and user
caches. Pick one cleanup flag. Choose the standalone command to name extra
target or environment paths. See [the preview and patch commands](commands.md#disk-cleanup).

## Quick local tests

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
tools/git/git-push.sh --tag-patch --test-quick
```

`--test-quick` runs the reviewed local subset, omitting 21 named parameter-sweep
cases. It retains 64/16384-QAM waveform recovery at both spacings, CLI recovery
at 24 MHz/profile 0 and 90 MHz/profile 3, all other tests, doctests, preparation
examples, analysis-only checks and release simulation smokes. Static/tooling
checks, release compilation and all Git guards remain. Full is the default and
hosted CI is unchanged. Quick success does not establish omitted-case coverage.

The exact package/binary/test exclusions and reasons live in
[quick-tests.json](../../tools/testing/quick-tests.json). Newly added tests run
unless explicitly reviewed into that manifest. The launcher prints omissions;
`--skip-test` and `--test-quick` cannot be combined. Local-only use:

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
scripts/test-local.sh all --test-quick
```

For an exact interrupted bump, use `--tag-patch --resume --test-quick`. On a
recognized pending candidate, errors now print the appropriate copyable resume
command, preserving quick/skip-test/preview selections. Other edits receive
read-only status/diff commands. No error handler changes the checkout.

## Required Python installation-guide refresh

`tools/python/update_integration_doc.py` owns generation of the
[downstream installation guide](../user/python/integration.md) from
`tools/python/templates/integration.md.in` and matching VERSION/Python metadata.
Edit the template, not generated Markdown. Its version pins and expected source
release reference are refreshed without claiming that any asset is published.

The save helper runs `--write` before staging, so a normal saved change includes
its guide refresh. Plain push also runs `--write`, including docs-only and
`--skip-test` pushes; if that creates a change, push stops for review and save.
It never creates an extra branch commit on your behalf. Version-bump releases
refresh the guide after changing versions and include it in the validated
release commit. Exact `--resume` recovery now includes that generated guide.
Existing-tag retries and release dry runs use read-only checks and reject stale
committed instructions. The full validation gate checks the guide and runs its
unit tests even when Rust tests are explicitly omitted.

Manual refresh/check commands, which do not commit or push:

```bash
python3 tools/python/update_integration_doc.py --write
python3 tools/python/update_integration_doc.py --check
```

Unchanged inputs produce no new diff or timestamp churn. Invalid metadata,
redirected inputs/outputs and generation failures block the operation. Release
publication, platform wheels and artifact checksums remain separate verified
work; no wheel upload is implied by this documentation step.

Generated/downloaded archives and wheels are ignored globally. Required source
fixtures need an explicit narrow exception; no archive files were tracked when
this policy was introduced.
