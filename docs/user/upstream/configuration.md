# OFDMA configuration and continuous source

The independent `docsis_ofdma` library accepts one channel/profile inventory and
one explicit synthetic grant. Select a retained profile by its identifier;
selection alone does not choose one fixed QAM order or code family.

```mermaid
flowchart LR
  settings[Typed waveform, profiles and grant] --> admission[Immutable configuration]
  admission --> resources[Physical roles and address visits]
  resources --> capacity[Coded capacity and FEC plan]
  seed[Nonzero PRBS15 seed] --> source[Continuous meaningful source]
  source --> verifier[Independent expected-stream comparison]
```

Supported numerologies are 2K at 50 kHz and 4K at 25 kHz, both at
102.4 million complex samples per second. Configuration validates prefix,
rolloff, physical exclusions, profile/IUC identity, pilot family and finite
resource limits before publishing an immutable snapshot. A rejected replacement
leaves the old configuration intact. Represented ranging and probing settings
have explicit execution restrictions.

Resource planning preserves physical holes and distinguishes ordinary data,
complementary cells and known pilots. Grant selection chooses among three
upstream LDPC families and accounts separately for meaningful source bits,
information-fill ones, shortened zeros, parity and grant pad. These roles are
not interchangeable.

The source uses a nonzero 15-bit seed and emits the low bit first, with recurrence
`s[n+15] = s[n+14] XOR s[n]`. Source position continues across chunks and grants.
Rejected identity/count/range requests consume no bits. PHY randomization is a
separate stage. The independent verifier compares recovered bits at their
original absolute positions; it rejects gaps/reordering without searching for
a better phase. Zero compared bits have no BER value.

Load the [mixed 50 kHz Basic recipe](../../../examples/workbench/upstream/basic-mixed-50khz/basic.json)
to inspect its channel, advertised profiles and scheduled IUC. Use its
[saved workbench](../../../examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json)
for an idle session ready to run. The [native Workbench](../upstream-workbench.md)
and the [Rust and Python sessions](session.md#basic-ofdma-projects) use the same
validated configuration. [Configuration and source architecture](../../architecture.md#unified-upstream-configuration-and-source)

## Upstream CMTS wizard

Open **Upstream → Configure WorkBench → Upstream CMTS Wizard**. Choose the
current Basic recipe or a new synthetic channel. Choose Low-, Mid- or High-Split
on page 1, then 25 or 50 kHz on page 2. The contiguous defaults occupy 36.8,
79.6 and 94.8 MHz respectively. The first carrier is the lowest on-raster
center whose lower edge fits the split. Existing files without an explicit
region open as unspecified. FDD ultra-high splits are unavailable. Use **Load
configuration** in the parent workspace to bring in a different source.
The Advanced workspace retains independent canonical settings and measured
inputs that cannot be represented by a Basic recipe.

On page 3, **Symbols per frame** counts consecutive OFDMA symbols in one upstream frame. For example, 6 makes each frame six symbol periods long. Select the circled **?** beside the field to see your checked subcarrier spacing, encompassed bandwidth and allowed range. Enter any whole number in that range, including either endpoint.

Enter the first included and exclusive upper carrier centers in the channel
plan. Each exclusion, unused interval or per-IUC override has its own row.
On **IUC burst profiles**, hover over **Minislot overrides** or select the circled **?**. An override changes the modulation and pilot pattern for whole eligible minislots of the IUC being edited. **First** is included and **End** is excluded. Each range must cover at least one whole eligible minislot and must not overlap another override for that IUC. Other eligible minislots keep the profile defaults.

On **CM assignment and grants**, **Frames per synthetic grant** sets how many consecutive OFDMA frames the CM can transmit in one scheduled opportunity. **Number of grants** sets how many such opportunities the simulator schedules using the selected IUC. For example, 1 grant of 2 frames gives 2 total frames.

Check the timing, advertised IUCs and whole-minislot assignments before
selecting the transmitting IUC and the number of synthetic grants. Inspecting
another advertised profile leaves the transmitting IUC unchanged. At **IUC burst profiles**,
choose a predefined pilot pattern for the current spacing. The grid shows the last
checked configured minislot. Known pilots, complementary cells and ordinary data
have distinct colors. A zero-loaded minislot uses pattern 0. An unused or excluded
frequency band is a separate channel setting.

At **CM assignment and grants**, Check returns the scheduled IUC, frame and grant
counts, LDPC word count and available meaningful bits. The final review shows the
channel inside the selected split, profile loadings, grant timeline and resource
grid. The channel, frequency ranges, estimated rates and grant schedule are grouped into labelled cells. Payload rate and gross coded rate have separate entries, alongside planned source bits, available capacity, LDPC codewords and scheduled duration. The IUC table has one row per advertised profile and shows its scheduling status, modulation orders and pilot patterns. **Advanced details** includes exact source identity and sample counts.
Estimated PHY payload throughput divides the planned meaningful bits by the
duration of the emitted samples. Pre-execution estimates and recovered BER are
reported separately. Where the receiver drains between grants, the schedule rate
includes those gaps up to the final transmitted sample. Joint time-frequency
interleaving follows the upstream allocation.

**Check** prepares the draft in Rust. A failed check identifies the offending
field and leaves the previous checked plot available. **Apply** installs the
exact checked candidate. **Cancel** leaves the current project intact.
Use **File → Save As** to keep the recipe and generated configuration together.
The installed [50 kHz mixed recipe](../../../examples/workbench/upstream/basic-mixed-50khz/basic.json)
shows the editable source fields. The desktop installer excludes standalone CLI requests. Browse the [CLI example collection online](https://github.com/mgarcia01752/merlin/blob/v0.9.0/examples/cli/upstream/README.md) or open `examples/cli/upstream/README.md` in the source tree. These two online recipes are pinned to v0.8.1 for reproducibility.
[25 kHz mixed](https://github.com/mgarcia01752/merlin/blob/v0.8.1/examples/cli/upstream/basic-mixed-25khz.json)
and [50 kHz uniform](https://github.com/mgarcia01752/merlin/blob/v0.8.1/examples/cli/upstream/basic-uniform-50khz.json).
