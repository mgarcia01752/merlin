# Channel 6 multipart ranging playback

Open [the measured Workbench](workbench.merlin.json), then press **Start**.
In **CM Pre-Eq**, the schedule starts at unity. The six-part SET replaces it
at physical symbol 1. The six-part ADJUST multiplies that bank at symbol 2.
**Channel Simulator → Transmit correction C** displays the configured response
at the selected symbol. Use **Correction bank** to select an activation. This example supplies no measured physical channel H.

The July Type 51 UCD supplies UCID 6, downstream channel ID 26, bin zero
104.800 MHz, 50 kHz spacing, a 2,048-bin FFT, 256-sample prefix, 96-sample
rolloff, 16 symbols/frame, and descriptors for IUCs 3, 4 and 9–13. Bins
0–73 and 1974–2047 are excluded. Bins 1970–1973 are unused for grants but
are present in the coefficient commands. There are 237 complete minislots.
The selected UCD precedes the first SET on the same CMTS and channel.
The 95 MHz encompassed width follows from 1,900 bin intervals. The IUC 13
assignment, eight-minislot two-frame data grant, PRBS seed, bank and probe
IDs, successful application flags and symbol offsets are fixture settings.
The addressed ranging SID comes from the messages.

Each event embeds one bounded UTF-8 JSON acquisition envelope in its source
bytes. Its nonzero transaction label groups records from the same observed
operation. Each part repeats that label and retains an ordered packet key
and the addressed management PDU, from DA through the declared MAC-management
payload. The PDU contains the wire multipart sequence, operation, SID, channel,
status and inclusive physical range. The capture wrapper, HCS and FCS are
omitted. Packet keys share one acquisition order across the two transactions. Ranging status is continue for SET and
success for ADJUST. Relative PNM and ranging timestamps retain their original
offset, including the difference between acquisition clocks. The PNM witnesses
are independent coefficient references. Their timestamps do not establish
application time.

For both TLV 16 and TLV 15, the six wire ranges are 74–439, 440–811,
812–1183, 1184–1555, 1556–1927 and 1928–1973. Each signed I/Q pair in
the sanitized PDUs matches the independent per-bin export. All 1,900 ADJUST
words match [reported LastUpdate](reported-last-update.bin). Comparing
the unnormalized SET × ADJUST product with the [reported applied bank](reported-applied.bin)
gives positive real least-squares gain 39.2716933253 and relative RMS residual
0.000243690655. TLVs and LastUpdate are s1.14. Applied PNM is s2.13.
The small measured residual includes independent scaling and quantization. The
regression records this capture's result, separately from MERLIN normalization.

The CM and CMTS use distinct local unicast aliases. The UCD retains its protocol
group destination and its relative hardware clock fields. PNM and envelope
epochs share a shifted origin. [SHA-256 inventory](sha256.json) covers the
distributed files and each embedded source. [Validation and source handling](../../../../docs/development/features/pnm-measurement-inputs/upstream.md#measured-channel-6-playback).
