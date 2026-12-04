# Channel 6 packed Pre-Eq snapshots

Open [the measured Workbench](workbench.merlin.json). **CM Pre-Eq** lists
bank 1 at symbol zero and five replacements at symbols 1–5. Press **Start**
to run the grant. In Upstream Response, select **Configured transmit correction C**
and use **Correction bank** to inspect each activation. Bank 2 changes the correction. Banks 3–6 contain the same
coefficients as bank 2. Each poll retains its own identity and timestamp.

The November CM PNM headers supply UCID 6, 104.800 MHz bin zero, 50 kHz
spacing, first bin 74 and 1,867 signed s2.13 pairs. The spacing implies a
2,048-bin FFT. The active span is 74–1973. All 66 same-channel full-grid
comparison banks agree on 33 interior zero positions, first at bin 122
and last at bin 1938. All 150 packed applied banks have the packed count.
The embedded physical-index list maps all 1,867 words in source order.
Index 47 maps to bin 121, index 48 to bin 123, and index 1866 to bin 1973.
The encompassed width from that span is 95 MHz.

No matching UCD or MAP accompanied these polls. The example chooses the
interior holes and outer guards as exclusions, a 192-sample prefix, 64-sample
rolloff, 16 symbols/frame, profile 13 and pilot pattern 1. The 233 complete
eight-carrier minislots and three trailing unused carriers fit the fixture mask.
The registered assignment, SID, grant (first eight minislots over two frames),
PRBS seed, application statuses and symbol offsets are simulator settings.
Capture times are 600 seconds apart. Neither those intervals nor the held
LastUpdate observations establish the actual physical update symbol. No RxMER
is supplied.

The [snap02 LastUpdate](inspection-last-update.bin) is inspection-only.
Its 1,867 s1.14 words are contiguous over bins 74–1940. Its 33 zero words
match the comparison holes. Bins 1941–1973 are absent. For the archive's
observed snap01→02 transition, 1,834 common bins give positive real gain
8.0092839208 and relative RMS residual 0.000228475297 for old × LastUpdate
against the next applied bank. Exact whole-bank update playback rejects that
file. The Workbench uses the six reported full banks.

All six files retain their coefficient bytes and original relative timing.
The headers and assignment use matching local unicast aliases distinct from
the July group. [SHA-256 inventory](sha256.json) covers every embedded source
and distributed capture. [Validation and source handling](../../../../docs/development/features/pnm-measurement-inputs/upstream.md#measured-channel-6-playback).
