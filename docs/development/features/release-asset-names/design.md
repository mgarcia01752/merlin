# RELEASE-ASSET-01: Consistent distributable filenames

Canonical pattern: merlin-<desktop|cli>_<MAJOR.MINOR.PATCH>_<target>_<arch>.<format>.
Use amd64 consistently in filenames (internal build/WiX x64 identifiers remain).
Ubuntu DEBs state ubuntu22.04; portable Linux archives state linux. Extend the
same component/version/platform/architecture order to prepared macOS/Windows
CLI builders without claiming those targets have been validated or released.

A shared Python name builder validates combinations and is used by CLI archive,
native installer and desktop builders. Preserve package IDs merlin/merlin-ofdm,
executable names and paths so installed upgrades keep ownership and identity.
Update docs, release skill and packaging tests. Do not modify public releases.

Compatibility: 0.1.4 and earlier updaters select only the old desktop filename.
New releases include an identical legacy desktop alias and checksum until those
clients are explicitly retired. New updater code prefers the canonical desktop
asset and permits an exact legacy fallback; retain digest/URL/size/duplicate and
package-identity checks. A malformed canonical candidate must not fall back to
legacy. CI smoke/install steps select only the canonical DEB, not both aliases.

Validate pure naming contracts across targets, a tiny native DEB without system
installation, alias byte/checksum equality, collection behavior, updater selection
and install URL checks, then the Qt checks/native build. Keep runtime/release
publication claims separate from local tests.

## Validation

14 packaging tests pass, including an actual tiny DEB build/metadata inspection
without installation, portable archive layout, alias bytes/checksums, no-clobber,
rendered release-version APT commands and generic local-file guide instructions.
The edited workflow YAML parses and its contract test passes. Full Qt check
passes rustfmt, warnings-denied Clippy, 45 adapter tests, native build and 46 QML
tests. Updater tests cover canonical preference, legacy-only fallback, invalid
canonical rejection and exact download identities. The release skill validates.

No full installer, installed upgrade, hosted workflow or new platform runtime
was executed in this task. Existing published release assets and notes were not
modified. Canonical filenames first appear in the next release after this change.

## Distribution selection

Revision: 2026-12-19. [RELEASE-ASSET-01](../../../requirements.md#ds-release-asset-01) · [Checklist](../../checklist.md#task-release-asset-01) · [Architecture](../../../architecture.md#release-asset-identity).

After native validation and collection, render the three installation choices from
the staged six-package inventory and its SHA256SUMS. Reject unexpected names,
redirects, empty files and changed contents. Compare wheel and installer bytes
on the same OS. Use decimal MB for downloads only. Link examples and guides to
the candidate tag and distinguish the source-based Rust consumer. Preserve the
existing build, validation, release authorization and publication boundaries.

Executed: `local/qa/bin/python -m unittest discover -s tools/packaging -p test_packaging.py -k ReleaseNotesTests` — exit 0 — five release-note tests passed covering staged sizes, tag selection, incomplete inventories and checksum rejection.

Executed: `local/qa/bin/python tools/validation/sw_qa.py focused` — exit 0 — all 10 checks passed including 39 packaging tests, lint, typing, traceability and documentation. The separate traceability suite passed all 55 tests.

Executed: `python3 tools/packaging/release_notes.py --repository mgarcia01752/merlin --tag v0.8.4 --assets local/notes084/release --output local/notes084/final.md` — exit 0 — all six published downloads matched SHA256SUMS. Two independent renders matched byte for byte. Ubuntu and Windows wheels measured 3.97 and 3.93 MB respectively, 94.6% and 94.8% smaller than the corresponding desktop packages.

The local GitHub Flavored Markdown preview rendered four tables and seven code blocks. Checked 45 links against the published inventory, checkout paths and rendered headings. The v0.8.4 tag predates THIRD_PARTY_NOTICES.md. Only the annotated HTML preview points that link to 40bf58c7. Future releases use the checked-out tag for every source link. Release YAML retains the version and validation dependencies, staged directory and tag check. No hosted publication, historical edit, installer rebuild or simulation change was involved.
