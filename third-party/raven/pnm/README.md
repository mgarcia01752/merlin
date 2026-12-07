# Local PNM decoder source

MERLIN builds its PNM adapter and Qt application against
`crates/core/Cargo.toml` in this directory. No other repository, checkout,
repository credential or Git source cache is required. Normal locked registry
dependencies and development toolchain downloads remain supported.

This is RAVEN's reusable Apache-2.0 library from source revision
`5fbd5561f3e06b73486546b5ffa520279080a5eb`, package `pnm` 0.3.6.
`provenance.json` records the pinned upstream Git blob and distributed SHA-256
for each file. Source headers and the component license guide use RAVEN’s current
contributor name. Their `upstream_sha256` records the original file digest.
The scientific and parser code, test bodies, resource data and nine licensed
MAC-sanitized fixtures match the pinned revision.
Three readmes have local links/commands adapted, with their original bytes retained
as `README.upstream.txt` and independently hash-verified. The local workspace
pins serde_json 1.0.157 for the two advisories documented in the inventory and
includes the original logging and fixture development dependencies so the
original tests and examples remain independently usable. Its package versions
remain upstream versions and are excluded from MERLIN version synchronization.

Contributor attribution, SPDX license identifiers, the full Apache license,
NOTICE and fixture/table provenance are preserved. No Qt/viewer application
code was imported. Original example/resource documentation is retained as source
reference material; MERLIN's maintained guides remain under `docs/`.

Run the original decoder tests from MERLIN's root:

```bash
scripts/cargo-local.sh test --manifest-path third-party/raven/pnm/Cargo.toml --workspace --locked
```

The local source verifier and packaging notice collector include this dependency.
Fresh-checkout acceptance must use an empty Cargo source cache with Git repository
fetching unavailable; warm caches are not independence evidence.

## Updating the decoder

Review the proposed upstream release against the revision and local modifications
in [provenance.json](provenance.json). Compare changed files, licenses and APIs,
then reapply the documented README, attribution and dependency-pin changes. Preserve original and
distributed hashes where files differ. Record the new import date and version,
update the pinned Cargo dependency and lockfiles, and run the source verifier,
decoder tests, native input tests and notice collection for CLI, Python and Qt.
