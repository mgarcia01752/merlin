# Vendored source

MERLIN keeps source that it redistributes in `<upstream-project>/<component>/`.
Each component’s provenance record identifies the exact upstream revision,
version, file hashes and local adaptations.

| Upstream project | Component | Used by MERLIN for | License and provenance |
| --- | --- | --- | --- |
| [RAVEN](https://github.com/PyPNMApps/raven) | [PNM](raven/pnm/README.md) | Decoding and encoding measurements and compiling QAM decision boundaries | [Apache-2.0](raven/pnm/LICENSES/Apache-2.0.txt) · [NOTICE](raven/pnm/NOTICE) · [Pinned source and version](raven/pnm/provenance.json) |
| [CXX-Qt](https://github.com/KDAB/cxx-qt) | [cxx-qt-build](cxx-qt/cxx-qt-build/README.md) | Native Workbench build and QML registration | [Licenses, revision and adaptations](cxx-qt/cxx-qt-build/provenance.json) |

## Adding or migrating a component

Identify the authoritative upstream project and compare its revision to any
existing local copy. Move a flat import into its own project directory before
updating its version. Keep upstream modules, fixtures and licenses together.
Keep consumer-specific adapters in MERLIN and generated outputs in ignored
build directories. Retain local changes as reviewed diffs or documented
adaptations. A shared maintainer does not transfer licensing between projects.

Use the existing component provenance format. Record the project, repository,
package, version or revision, import date, license, copyright, file hashes,
local changes, purpose, compatibility and update procedure. Add a row linking
the component, its authoritative provenance and applicable legal files. Registry
packages remain tracked by their native lockfiles. A direct import can be
maintained without a Git submodule or a separate checkout.

| Provenance entry | What to record for a new import |
| --- | --- |
| Origin | `upstream_project`, repository URL, package, version or revision, import date |
| Distribution | License, original copyright, paths and SHA-256 digests of distributed files, including applicable notices |
| Adaptations | Local modifications, original copies and their hashes where retained, and `local_files` for integration-only files inside the component |
| Maintenance | Integration purpose, compatibility constraints and a procedure for reviewing and testing updates |

On refresh, compare upstream and local changes before replacing files.
Review adapter and schema compatibility, run the component and its consumers’
regressions, and inspect the packaged notices and audit lockfile. Review
handwritten adaptations under the appropriate local standards and preserve
the upstream formatting of untouched code.

Repositories adopting this guidance can retain their established `vendor/` or
`external/` root. Preserve public module names when moving files. Register the
source-integrity check and language-specific consumer tests with the local QA runner.
