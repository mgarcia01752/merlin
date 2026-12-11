---
name: disk-cleanup
description: Preview or reclaim development disk space with guarded cache cleanup while preserving source, active builds, toolchains and artifacts. Use for repository cache maintenance, not OS packages or containers.
---

# Guarded development disk cleanup

Use the repository-local [standalone tool](../../tools/maintenance/disk_cleanup.py)
and [cleanup guide](../../docs/user/disk-cleanup.md). Read the guide for supported cache families,
keep paths, audit options and visibility limits before applying removal.

Start with Git status, disk usage and active-build inspection. Honor the user's
named repositories and retained outputs. Existing cleanup authorization applies;
adding a skill or script alone does not authorize deletion. Do not add sibling
checkouts, user/editor caches, old environments or release caches implicitly.

From the selected checkout root, preview first:

```bash
python3 -B tools/maintenance/disk_cleanup.py --repo .
```

For per-unit Cargo debug test binaries, use `--debug-test-outputs-only` in
both preview and apply. Adjacent fingerprints and other outputs stay in place.

Use `--clean-debug-build` for a whole recognized debug build tree. When asked
for all supported cache families, preview `--force-clean-all` and identify its
release, editor and user cache scopes. Additional target and environment roots
still require explicit paths. Only a standalone `--apply` or an opted-in real
push removes eligible outputs.

Use explicit `--keep PATH` for current environments, runtime data and required
cache-dependent outputs. Additional scopes require explicit options from the
guide. Only use `--apply` within authorized scope after reviewing the preview;
it rechecks active use, ignore/source/artifact guards, locks and path identities.
Never substitute a broad recursive deletion, Git clean, Cargo-wide clean or home
wipe when the guarded tool skips a candidate. Preserve the repository's separate
automatic build-maintenance policy.

Apply as the ordinary owner on Linux without elevation. Stop on incomplete
inspection, live use or unexpected retained content; skips are not reclaimed
space. Audit files require a new destination under an existing ignored directory.
Reports and partial failures must distinguish attempts from completed removals.

After apply, verify Git/source state and retained artifacts, then report actual
free-space changes, skipped paths and rebuild costs. Do not count an estimate or
preview as recovered bytes. Tool changes require isolated temporary-fixture
safety tests and relevant documentation checks; do not delete live outputs to
validate the implementation or rebuild unrelated scientific consumers.
