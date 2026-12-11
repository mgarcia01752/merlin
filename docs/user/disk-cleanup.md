# Reusable disk cleanup

`tools/maintenance/disk_cleanup.py` is a standalone **Linux, CPython 3.12–3.14, Git**
tool. It has no MERLIN imports, third-party Python dependencies, network access
or sibling-checkout requirement. You can copy this one file to another
machine or repository. Run it as your ordinary development user, without sudo.

## Preview and apply

From the checkout root, preview its debug compiler caches:

```bash
python3 tools/maintenance/disk_cleanup.py --repo .
```

Nothing is removed by default. To apply the same discovery policy:

```bash
python3 tools/maintenance/disk_cleanup.py --repo . --apply
```

Apply performs a fresh check rather than trusting an earlier preview. The output
lists eligible paths, safety skips and actual removals. Skips are expected for
active, protected, unmarked or non-ignored locations. A failure stops further
removal and exits nonzero; previously removed caches are not rolled back.

For a wider preview within this checkout and explicitly selected user caches:

```bash
python3 tools/maintenance/disk_cleanup.py \
  --repo . \
  --include-release --editor-caches --user-caches
```

Additional repositories require an explicit `--repo PATH` for each root; none
are selected implicitly. Add `--apply` after reviewing the selection.
`--include-release` discards optimized compiler caches too, so future builds may
take longer. Leave it out to retain them.

## Clean the debug build tree or all cache families

Use `--clean-debug-build` for whole `target/debug/build` trees with recognized
Cargo package/unit directories, fingerprints and compiler outputs. A file or
layout the cleaner cannot identify preserves that tree and appears in the skip
list. Other debug caches are outside this selection.

Use `--force-clean-all` to combine eligible debug and release compiler caches,
compiled debug tests, inactive VS Code servers, VSIX downloads and the supported
user caches. This includes pip and npm download caches and the VS Code C++ index
in your home directory. Custom Cargo targets and historical Python environments
are included when you name them with `--target-dir` or `--venv-root`.
For example, to include the platform-lifecycle test target on a VM where it exists:

```bash
python3 -B tools/maintenance/disk_cleanup.py --repo . --force-clean-all \
  --target-dir local/platform-lifecycle/cargo-target
```

The command previews eligible paths. Add `--apply` to remove them. The cleaner
rechecks active use, keep paths, Git state and Cargo locks. If a debug build tree
contains unknown files, all-cache mode still checks individual test binaries in
that tree. A later build or package download can consume the reclaimed space.

## Only compiled debug tests

Use `--debug-test-outputs-only` when a Cargo debug build tree contains protected
fingerprints or evidence alongside large test binaries. Preview, review the
listed directories, then add `--apply` to the same command. This mode selects
`target/debug/build/<package>/<unit-hash>/out` directories with a matching
test fingerprint, one hashed Linux ELF executable and optional dep-info.
Extra files disqualify the directory. Cargo rebuilds removed tests on demand.

```bash
python3 -B tools/maintenance/disk_cleanup.py --repo . --debug-test-outputs-only
```

## Historical Python environments and custom targets

Environment removal is opt-in. Search only an explicitly named ignored root and
retain current environments with `--keep`:

```bash
python3 tools/maintenance/disk_cleanup.py --repo . \
  --venv-root docs/development/local \
  --keep docs/development/local/upstream-rxmer-designer/installed \
  --keep docs/development/local/directional-workbench-examples/installed-parity/installed
```

Only directories with `pyvenv.cfg` are considered. Installed `site-packages`
metadata/resources are disposable within those explicitly selected environments.
Adjacent wheels, logs, plots, fixtures and validation reports remain protected.
Search roots must already exist and be ignored. Rebuilding an environment may
require reinstalling its retained wheel and tools.

Use repeatable `--target-dir` for an additional ignored Cargo target beneath a
named repository, such as a temporary validation target. Targets need an existing
Cargo profile lock and either the Cargo cache marker or an adjacent manifest.
No lock/marker is created by the cleaner. It does not guess custom target paths
from shell environment variables or execute Cargo metadata/build commands.

## Audit reports

To write a new audit file explicitly, use an existing ignored directory:

```bash
python3 tools/maintenance/disk_cleanup.py --repo . --apply \
  --report local/disk-cleanup-audit.json
```

Choose a new report filename on each run: existing files and symlinks are refused.
No directory or report is created implicitly. Preview is read-only unless you
explicitly request a report. A report inside a Git checkout must be ignored.

Reports contain planned allocations, attempted and completed removals, skipped
paths/reasons, repository fingerprints, preserved-file verification and filesystem
free-space changes. An interrupted/failed directory removal is an attempt, never
a successful removal. Free-space changes also reflect concurrent system writes
and hard links; planned bytes are estimates, not guaranteed reclaimed bytes.

## Selection and preservation

- Cargo discovery uses tracked manifests, standard `target/debug` directories
  and optional release profiles. Only `deps`, `build`, `incremental`,
  `.fingerprint` and compiled `examples` subdirectories are candidates.
- Files at each profile root, including executable/shared-library outputs, remain
  in place and are fingerprinted for apply verification. A binary that loads
  runtime files from a cache directory may still need rebuilding: protect that
  directory with `--keep` if it must remain runnable without a rebuild.
- `--editor-caches` considers old VS Code remote servers and downloaded VSIX files.
  Active versions and the newest version in each server layout remain. A custom
  server root is available through `--editor-root`.
- `--user-caches` considers only pip downloads, npm `_cacache` and VS Code C++
  indexing cache. It never wipes the whole user cache directory. Editor/user
  caches inside Git checkouts are refused rather than bypassing source checks.
- Source trees, Git history/index, dirty and untracked working files, nested Git
  metadata, archive/installer/wheel files, recognized captures/specifications and
  report/image/log evidence are protected. Cargo fingerprint JSON and installed
  virtualenv package payloads are the explicit generated-data exceptions. A
  conservative skip can retain harmless build metadata.
- Keep paths protect both their spelling and resolved destination. Internal
  symlinks are unlinked without following their targets; redirected candidate
  directories or parents are refused.

Recognized cache layouts must contain disposable generated output. The tool
cannot infer the significance of every custom filename: use `--keep` for any
additional retained data placed there. It does not clean Rust/Qt SDKs, toolchains,
Cargo source caches, release bundles, Docker, system packages, Downloads or
arbitrary temporary directories.

## Active use and limits

Close builds first. The tool checks visible same-owner process executables,
working directories, open files, mappings and absolute arguments, and acquires
the existing Cargo profile lock only during apply. Unreadable ordinary owner
processes stop cleanup. Two verified system-session cases are recorded separately:
systemd's protected PAM helper and an SSH transport child of a root-owned SSH
monitor. Name alone does not qualify. Other users' privileged activity cannot be
fully inspected without elevation; this tool deliberately does not elevate.

Traversal is bounded to 200,000 entries per candidate/search/fingerprint scope.
Nested filesystems, nested Git metadata and incomplete traversal are refused.
Candidate identities, path redirects, working state and retained-file hashes
are checked again during apply. This reduces accidental interference; it is not
a filesystem transaction or protection against arbitrary concurrent writers.
Any later build/cache download can grow the disk again.

Implementation, test coverage and acceptance are linked from the
[development design](../development/features/disk-cleanup/design.md).
