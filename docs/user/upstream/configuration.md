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

## Edit an existing upstream configuration

After **Apply** or **File → Open**, select **Upstream → Configure WorkBench**.
Choose a tab and use the edit button above it. For a Basic recipe, the editor
opens at the corresponding wizard page with your current values.

| Tab | Action | Settings |
|---|---|---|
| Overview | Edit operating region or Edit symbol timing | Split, cyclic prefix, roll-off and symbols per frame |
| Frequency plan | Edit frequency plan | Carrier bounds, spacing, bandwidth and bands |
| Burst profiles | Edit IUC / QAM | Advertised IUCs, default modulation and minislot overrides |
| Pilot pattern | Edit pilot pattern | Default and range-specific pilot patterns for the inspected IUC |
| Grant map | Edit assignments and grants | Assigned IUCs, scheduled IUC, frames and grants |
| Advanced | UCD / channel, Burst profiles or MAP / grants | Existing numeric editors for the accepted configuration |

To change one QAM range, select **Inspect IUC** on **Burst profiles**, then
**Edit IUC / QAM**. Edit **Default modulation** for the profile or use
**Minislot overrides** to add or change a range. **First** includes the
first carrier center and **End** excludes the upper bound. Choose the
modulation and pilot pattern for whole eligible minislots.

![Burst profiles showing IUC 5 while IUC 13 stays scheduled. Edit IUC / QAM is at the top right.](../../images/workbench/upstream-edit-iuc.png)

Use **Check → Review → Apply** to accept a change, or **Cancel** to discard it.
For an operating region change, use **Next** to check the channel plan first.
Inspecting or editing an IUC leaves the scheduled IUC unchanged. To transmit
with it, edit **Grant map** and explicitly select the scheduled IUC.
Save the workbench to keep your changes on disk.

Canonical inputs, measured inputs without a Basic recipe and projects with
independent Advanced settings use the available numeric editors. The plots
remain read-only. Wait until the workbench is idle before editing.

## Upstream CMTS wizard

Open **Upstream → Configure WorkBench**. Select **Create New** if prompted,
then **Upstream CMTS Wizard**. Choose the
current Basic recipe or a new synthetic channel. Choose Low-, Mid- or High-Split
on page 1, then 25 or 50 kHz on page 2. The contiguous defaults occupy 36.8,
79.6 and 94.8 MHz respectively. The first carrier is the lowest on-raster
center whose lower edge fits the split. Existing files without an explicit
region open as unspecified. FDD ultra-high splits are unavailable. Use **Load
configuration** in the parent workspace to bring in a different source.
The Advanced workspace retains independent canonical settings and measured
inputs that cannot be represented by a Basic recipe.

On page 3, [Symbol timing](#symbol-timing-and-echo-protection) shows the effect of changing the cyclic prefix and roll-off. **Symbols per frame** counts consecutive OFDMA symbols in one upstream frame. For example, 6 makes each frame six symbol periods long. Select the circled **?** beside the field to see your checked subcarrier spacing, encompassed bandwidth and allowed range. Enter any whole number in that range, including either endpoint.

Enter the first included and exclusive upper carrier centers in the channel
plan. Each exclusion, unused interval or per-IUC override has its own row. You can also [exclude the FM broadcast band](#exclude-the-fm-broadcast-band) automatically.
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

### Lock bandwidth and enter either bound

On **Channel plan** (step 2), select **Lock bandwidth (OBW)** to keep the
current distance between carrier bounds. Edit **Locked span before exclusions**
to request a different width. MERLIN fills in the opposite bound as you type.

| Locked span | Enter this value | MERLIN fills in |
|---|---|---|
| 94.8 MHz | Lower carrier center of 5.05 MHz | Upper bound of 99.85 MHz |
| 94.8 MHz | Upper bound of 110.25 MHz | Lower carrier center of 15.45 MHz |

The upper bound is exclusive. When you change the width, the last bound you
edited stays fixed. Use **When resizing, keep** to choose the other bound.
You can set units independently in Hz, kHz or MHz. Clear the lock to edit
bounds independently. Opening another source resets the lock.

Select **Check** to validate the grid, split and allocation. The FM preview
follows both bounds. In the example below, the requested span stays at
94.8 MHz while the exclusion at the upper edge reduces **Checked bandwidth**
to 82.8 MHz. Moving the channel keeps the full 94.8 MHz request.

![High-Split channel with a locked 94.8 MHz span and 82.8 MHz checked after FM exclusion](../../images/workbench/upstream-bandwidth-lock.png)

**Excluded bands** and **Unused bands** ignore completely blank rows. If you
start a row, fill in both **First** and **End** or remove it. **End** must
be greater than **First**.

#### Use closest settings

Select **Check**. If a contiguous channel needs to be rounded inward to fit
the split, carrier grid or whole minislots, the pop-up shows the closest
contained settings. **Use closest settings** fills in the bounds, updates
the locked span and runs **Check** again. **Cancel** keeps your entries.
You still choose **Apply** on the final page.

For example, a 95 MHz request from 80 to 175 MHz at 50 kHz leaves half a
minislot. The largest whole-minislot span inside those bounds is 94.8 MHz.

| When resizing, keep | Lower carrier center | Exclusive upper bound |
|---|---:|---:|
| Lower carrier center | 80 MHz | 174.8 MHz |
| Upper bound | 80.2 MHz | 175 MHz |

![Closest channel settings dialog offering 80–174.8 MHz and the Use closest settings button](../../images/workbench/upstream-closest-settings.png)

The suggestion stays inside the requested interval. If there is too little
room for the minimum bandwidth, adjust the bounds yourself. Channels with
manual exclusions, unused bands or an explicit subcarrier-zero frequency
keep their own placement rules. The wizard does not shift those allocations.
When FM protection already splits the channel into valid runs, **Check**
uses that plan directly.

### Exclude the FM broadcast band

On **Channel plan** (step 2), select **Exclude FM broadcast band (88–108 MHz)**
under **Excluded bands**. The preset starts off. It checks the entire channel
against the [US FM allocation](https://www.law.cornell.edu/cfr/text/47/73.201),
including channels that start inside the band.

1. Enter a **Guard per edge** in MHz, kHz or Hz. The default is zero. A guard of
   100 kHz protects 87.9–108.1 MHz. At 50 kHz spacing that adds two bins per
   edge before alignment. At 25 kHz it adds four.
2. Review **Excluded edges** and **Remaining minislots**. MERLIN covers each
   overlapping carrier and rounds the exclusion outward to leave whole
   minislots on either side. **Auto FM** shows the first excluded carrier
   center and the exclusive upper bound. The physical edges lie half a
   subcarrier spacing below those two values.
3. Select **Check** to validate the channel, profiles and grants together.
   After review, select **Apply** to use the checked plan.

![High-Split channel plan with a 100 kHz FM guard, 240 excluded carriers and 207 remaining minislots](../../images/workbench/upstream-fm-exclusion.png)

In this 50 kHz example, the original channel spans 5.025–99.825 MHz at its
physical edges. The exclusion stops at the channel edge. To retain complete
400 kHz minislots, the last usable edge moves to 87.825 MHz. That leaves
82.8 MHz and gives 175 kHz of protection below 88 MHz. When the exclusion
falls entirely inside the channel, the outer bandwidth stays the same while
the number of usable minislots drops.

Changes to frequency, spacing or guard update the preview. No overlap adds
no row. If a manual exclusion or unused band conflicts, edit that row or
clear the preset. If no whole minislot remains, reduce the guard or move the
channel. Clearing the checkbox removes only the automatic exclusion.

**Save and reopen.** The saved project contains the calculated band as an
ordinary editable exclusion. The checkbox and guard are specific to the open
draft. To recalculate after reopening, remove the saved FM row and enable the
preset again.

### Symbol timing and echo protection

Open **Symbol timing** (step 3) after checking the channel plan. Change
**Cyclic prefix** or **Roll-off** to preview the next two OFDMA symbols.
The charts show the weights the cable modem applies to the transmitted samples.
They use the upstream clock of 102.4 million samples per second.

![Upstream symbol timing showing two consecutive windows and the enlarged overlap, flat guard and FFT start](../../images/workbench/upstream-symbol-timing.png)

- **Top chart** shows both windows on a common time axis. The useful FFT lasts
  20 µs at 50 kHz or 40 µs at 25 kHz. Adding the prefix gives the symbol
  period. Changing the number of symbols per frame changes frame duration.
- **Bottom chart** enlarges the start of the second prefix. The first window
  tapers down as the next rises. Their weights sum to one during overlap.
  The flat section between the end of overlap and the FFT start is available
  for delayed echoes. Set roll-off to zero to see the entire prefix become
  available. Hover over a boundary to read its time.
- **Echo protection** shows the flat guard and estimates the extra cable path
  an echo can travel in that time. A reflection makes a round trip, so the
  estimated distance to the reflector is half that path.

For example, keep a **192-sample** prefix and vary the roll-off.

| Roll-off | Flat guard | Ideal delay budget | Reflector distance at VF 0.82 |
|---:|---:|---:|---:|
| 0 samples | 192 samples | 1.875 µs | 756.1 ft |
| 64 samples | 128 samples | 1.25 µs | 504.1 ft |
| 128 samples | 64 samples | 0.625 µs | 252.0 ft |

**Velocity factor** is the speed of propagation in the cable divided by the
speed of light. Replace the example value of 0.82 with the cable's value
above zero and at most one. Clear it if unknown. Only the distance estimates
depend on this field. It stays local to the wizard. The estimates assume
uniform cable and zero reserved timing margin. Actual reception also depends
on echo strength, receiver timing and channel conditions.

A **Draft** chart previews an edit. If roll-off reaches or exceeds the prefix,
the page explains the error and shows the last **Checked** timing. Correct
the edit and select **Check** to continue. **Apply** on the final page
installs the checked configuration. **Cancel** leaves the active project intact.
