# RAVEN Codex handoff: CMTS RxMER contract for MERLIN

This is a copyable prompt for the RAVEN Codex chat. MERLIN's source review has
not established a RAVEN decoder defect. Confirm the exact consumer contract
below and remedy demonstrated failures before integration. Existing coverage
may already satisfy it; report that rather than inventing an API or refactor.

---

Work in RAVEN only. Read its AGENTS.md and applicable parser/API/scientific
testing/Git skills. Preserve staged, unstaged and untracked work. Do not edit
MERLIN or any other repository, and do not reset branches or move tags.

The consumer is MERLIN's existing Rust/Python/Qt application. MERLIN will adopt
RAVEN's upstream PNM decoder as authoritative. It will retain its own wrappers,
synthetic generator, resource policies, saved-workbench schema and complete
measurement-association checks. Do not change RAVEN to reproduce MERLIN's old
permissive CCAP-text handling or its former FFT-specific raw decoder.

## Exact source baseline

Repository: https://github.com/PyPNMApps/raven

Published tag: v0.6.0.
Annotated tag object: 6145dd1114d4841ded2192a3ba2dd1cd0b8e3823.
Peeled commit: 40d88f4ecd0658fb921d70063af000d1bb918d99.

Inspect current status/history and verify this tag before work. If HEAD differs,
identify changes affecting the paths below and report the actual reviewed SHA.
Never amend or replace v0.6.0. Refresh its CI/release status without treating a
tag, configured workflow or earlier local pass as current installed evidence.

## Exact Rust consumer and ownership

MERLIN intends to call the existing public interface:

```rust
use pnm::pnm::parser::{
    cmts_us_ofdma_rxmer::CmtsUsOfdmaRxMer,
    parse_limits::ParseLimits,
    pnm_header::HasPnmHeader,
};

let observation = CmtsUsOfdmaRxMer::parse(bytes, ParseLimits { max_samples: 4096 })?;
let header = observation.pnm_header();
let metadata = observation.metadata();
let raw = observation.raw_values();
let readings: Vec<Option<f64>> = observation.values_db().collect();
```

The literal sample limit in this example is MERLIN's existing adapter budget,
not a DOCSIS limit and not a request to change RAVEN's default. Production
MERLIN will use its named constant. The parse view borrows the original bytes;
MERLIN will copy needed metadata/readings into its existing owned snapshot.
No self-referential owner, unsafe code, Python parsing or shared mutable source
is required. No new public operation is requested unless these existing methods
cannot expose an actual required field losslessly.

## Files and symbols to inspect

- crates/core/src/pnm/parser/cmts_us_ofdma_rxmer.rs:
  CmtsUsOfdmaRxMer::parse/from_header, metadata, raw_values, values_db,
  frequencies_hz, samples, to_json; CmtsRxMerMetadata and RxMerSample.
- crates/core/src/pnm/parser/pnm_header.rs:
  PnmHeader::from_bytes, HasPnmHeader and upstream vendor-minor handling.
- crates/core/src/pnm/parser/pnm_file_type.rs and pnm_file.rs:
  distinct upstream identity and central dispatch.
- crates/core/src/diagnostic.rs: ErrorCode and ParseError.
- crates/core/src/pnm/analysis/cmts_upstream_rxmer.rs: statistics.
- crates/core/tests/test_cmts_us_ofdma_rxmer.rs and
  tests/fixtures/synthetic/cmts-upstream-rxmer/: independent vectors/manifests.
- bindings/python/src/lib.rs,
  bindings/python/python/raven_pnm/__init__.py,
  bindings/python/python/raven_pnm/_native.pyi and
  bindings/python/tests/test_rxmer.py: NativeCapture and public CmtsUsOfdmaRxMer.
- docs/reference/cmts-upstream-rxmer/{format,api,validation}.md:
  pinned wire authority, supported revisions, limitations and acceptance.

## Required contract and targeted acceptance

1. Preserve the existing supported PNN105 identity 0x504E4E69, header major 2,
   opaque vendor minor and 297-byte header. Legacy PNM105 0x504E4D69 and unsupported
   majors remain explicit unsupported layouts/versions; do not infer them from
   the major-2 layout. File version must not become a guessed DOCSIS generation.

2. Preserve raw CCAP padding, RPD identity/port, CM MAC, full u32 ifIndex,
   original epoch including zero, raw u16 averages and raw Pre-Eq octet. The
   parser must not execute averaging or invent Boolean wire coding. Valid text
   before NUL and arbitrary padding after NUL must not change raw bytes.
   Invalid UTF-8/control characters before NUL must retain RAVEN's current
   InvalidField behavior, including field and offset. This is intentional
   RAVEN validation; MERLIN will adapt its previous acceptance behavior.

3. Verify the independently authored golden vector already in
   test_cmts_us_ofdma_rxmer.rs. Payload [0, 1, 95, 254, 255] must produce
   [0.0, 0.25, 23.75, 63.5, None] dB. With first index 16, zero frequency
   20,000,000 Hz and 25 kHz spacing, frequencies must be
   [20,400,000, 20,425,000, 20,450,000, 20,475,000, 20,500,000] Hz.
   Verify all 256 octets independently: 0..254 are raw/4; only 255 is unavailable.
   Missing samples must retain their physical position and frequency.

4. Verify 25/50 kHz, empty/all-unavailable captures, the last representable
   physical index and checked frequency arithmetic. Do not constrain raw parsing
   to MERLIN's 4096/2048 FFT grid: that belongs to MERLIN association. Explicit
   ParseLimits { max_samples: 4096 } must accept a valid 4096-sample file and
   reject 4097 before any full decoded-output allocation. Cover every golden
   truncation, trailing bytes, declared length mismatch and configured limit.
   Frequency overflow must return the existing structured diagnostic, never
   wrap, panic, clamp or fabricate a frequency.

5. Preserve lazy borrowed Rust decoding and bounded JSON serialization. Structured
   ParseError fields/code/byte offset are authoritative; never parse an error's
   display string or rewrite input bytes to make validation pass. RAVEN JSON
   remains its own contract; MERLIN will adapt it rather than require RAVEN to
   emit merlin.upstream.rxmer-capture or saved-workbench envelopes.

6. Verify statistics exclude unavailable samples. The golden arithmetic dB mean
   is 21.875. Empty/all-unavailable data must have absent extrema/mean, not zero.
   This is not a linear-power average, BER, decoder result or health threshold.
   Keep the existing independent 36 dB / 0.75 dB population-deviation fixture
   assertions and quantization semantics unchanged.

7. Confirm optional installed Python raven_pnm.CmtsUsOfdmaRxMer and NativeCapture
   expose the same raw values, metadata/nulls, original bytes and typed errors as
   Rust. Python must not recalculate MER, frequency or statistics. Preserve existing
   import paths and owned lifetimes. Reuse existing independently generated Rust
   references and manifests; do not replace them with Python-vs-Python comparison.

## Known consumer issues: do not fix these in RAVEN

- MERLIN's Pre-Eq adapter has an exhaustive match missing RAVEN's newly added
  ErrorCode::InvalidField. MERLIN must update that mapping.
- MERLIN must put checked FFT extent validation before copying a RAVEN-decoded
  RxMER into an FFT-sized grid. A RAVEN-valid observation is not automatically
  simulation-ready. Do not add MERLIN-specific grid restrictions to RAVEN.
- MERLIN must retain its own original-byte/hash/source-JSON/provenance contracts
  and synthetic Designer. Do not add a MERLIN, Qt or Python dependency to pnm.
- No real CMTS capture was established by the reviewed feature. Keep that
  limitation, the byte-order interpretation and unsupported historical layouts
  explicit; synthetic parity is not vendor interoperability evidence.

## Validation and completion

Review existing tests first. Add a focused regression only for a demonstrated
defect or a missing consumer boundary above; retain independent expectations.
Use RAVEN's existing toolchain/cache/profile and bounded test workflow.
Start with the core upstream RxMER test target and relevant formatting/Clippy.
Broaden to the complete core/affected consumers when changing common headers,
dispatch, diagnostics or serialization. Do not rebuild Qt/desktop packages or
Python wheels for an unchanged Rust contract review. Rebuild/install Python
once if binding/core changes require fresh native parity. Do not delete caches.

If the existing implementation satisfies the contract, return **Ready for
MERLIN integration; no RAVEN source change required**, with the exact reviewed
SHA, existing test cases and newly executed checks. Do not make a gratuitous commit.

If a failure is confirmed, report the exact input/vector, expected and observed
result, file/symbol/root cause and consumer impact. Fix the owning Rust operation,
add the independent regression, preserve existing public contracts and update
RAVEN's architecture/requirements/checklist/validation under its own workflow.
Use its Git helper only within existing authorization; do not push, release,
move v0.6.0 or change unrelated features without separate authorization.

Finish with exact changed paths, commit SHA if one was authorized, executed and
unexecuted checks with reasons, remaining limitations and any new immutable
revision MERLIN should pin. Keep source confirmation, local tests, installed
Python, hosted native checks and release publication distinct.

## Pre-Eq minor versions

2026-12-19 follow-up for RAVEN 0.8.8. The earlier PNN105 parser request is
historical. Please establish whether PNN6 and PNN7 major 1 may carry opaque
nonzero minor versions. The current registry requires 1.0. If supported by
evidence, expose lossless typed parsing and reconstruction retaining the original
minor and signed s2.13 or s1.14 words, with unsupported major and malformed
extent tests. Otherwise document the explicit limitation. MERLIN currently
retains its existing compatibility reader for these minors. See the
[consumer report](validation.md#execution).
