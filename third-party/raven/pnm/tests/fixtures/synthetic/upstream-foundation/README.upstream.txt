# Aligned synthetic upstream captures

These are project-owned synthetic development fixtures (Apache-2.0), generated
by the Rust [fixture example](../../../../apps/viewer/examples/upstream_fixtures.rs)
through the existing lossless PNM codec. They contain no customer data. Keep the
[manifest](manifest.json) beside the files: it pins identities, timestamps, binary
hashes, specification evidence and exact expectations.

| File | Meaning | Capture epoch |
| --- | --- | ---: |
| `rxmer-baseline.bin` | PNN105 major 2, 3800 quarter-dB samples | 1800000000 |
| `pre-eq-a-current.bin` | PNN6, exact unity S2.13 correction | 1800000000 |
| `pre-eq-b-current.bin` | PNN6, controlled varied S2.13 correction | 1800000008 |
| `pre-eq-b-last-update.bin` | Separate PNN7 S1.14 absolute Set example | 1800000008 |

The upstream FFT has **4096 points at 25 kHz spacing**, with **3800 active
carriers**, physical indices 148–3947. Carrier centers are 13.700–108.675 MHz;
3800 bins occupy 95 MHz. The difference between endpoint centers is 94.975 MHz.
FFT length and active count are different quantities (PHYv3.1 I20 §§7.2.5.3,
7.3.2 Table 7, pages 47–48). A 2048-point upstream FFT uses 50 kHz spacing.
The reviewed numerology source is a clear local text extract; no new rendered-PDF
verification or general device interoperability is claimed.

RxMER has exactly **36.0 dB arithmetic mean** and **0.75 dB population standard
deviation** after quarter-dB encoding. A symmetric normal-like integer histogram
is shuffled using a fixed seed; no tilt or notch is intentionally added. These
are variations across reported MER readings, not generated I/Q noise samples.
Raw offsets from 144 have squared sum 34200:

```math
\overline{M}=36\ \mathrm{dB},\qquad
\sigma_M=\sqrt{\frac{34200}{3800\times16}}=0.75\ \mathrm{dB}.
```

Pre-EQ A is unity. B represents a controlled correction for a small delayed tap:

```math
C_B[k]=\frac{1}{1+0.08e^{-j2\pi 3k/4096}},\qquad 148\leq k\leq3947.
```

I/Q coefficients are rounded directly to S2.13 (current) or S1.14 (last update).
No coefficients are padded or interpolated. B's average coefficient power remains
near unity. The files describe correction coefficients, not measured TX power or
received constellations. The PNN7 example can be paired with A using **Set** in
Pre-EQ Comparison; the mode is user-supplied and is not encoded in the PNM file.
A second PNN6 current capture is correctly rejected as a last-update attachment.

CM and CMTS MAC fields use `00:ca:00:00:00:01`. CM channel ID 5 and CMTS ifIndex
16909060 are distinct identifiers: only this synthetic manifest associates them.
Likewise, `synthetic-ccap.invalid` does not encode a CMTS MAC. The raw PreEq code
is retained without an unverified Boolean or measurement-plane interpretation.

To reproduce without overwriting these reviewed files, choose a new ignored path:

```bash
cd "${RAVEN_PROJECT_ROOT:?Load the project environment first}" &&
./scripts/cargo-local.sh run --locked -p viewer --example upstream_fixtures -- \
  local/upstream-foundation-review
```

Use [Single Capture](../../../../docs/ui/direction-workspaces.md) for the RxMER
and current/last-update plots. See [examples](../../../../docs/ui/examples.md#aligned-upstream-foundation)
and the [engineering design](../../../../docs/development/features/direction-workspaces/design.md).
The canonical [Phase 2 task](../../../../development/checklist.md#arc-raven-p2)
owns acceptance; this README is not a second status record.
