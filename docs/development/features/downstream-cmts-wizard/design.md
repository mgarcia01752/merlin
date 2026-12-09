# Downstream CMTS configuration wizard

## Step validation and transmitter admission

The wizard checks the original input selection, channel identity and geometry,
PLC placement, symbol timing, pilot/exclusion plan, all profiles and final
project in order. Checks use a detached draft. The final gate exercises the
same descriptor construction as a transmitter preview and retains the existing
file compatibility rules. The [file reference](../../../user/api/projects.md#downstream-cmts-wizard-fields)
documents the persisted representation. [Wizard acceptance](../../checklist.md#task-ds-cmts-wiz-02) · [file documentation acceptance](../../checklist.md#task-wb-json-doc-01).

[DS-CMTS-WIZ-02](../../checklist.md#task-ds-cmts-wiz-02) validates Existing inputs on Next. Unchanged pages need no separate check. Editing a later page requires Check and the pending state follows that page across Back. Success enables navigation in place. Failed checks open the existing diagnostic. On step 5 the Rust bridge groups admitted DPD roles for both the strip and the count grid. Add, edits, removal and failed checks retain the checked plot and totals until a successful Check replaces both. Frequency units belong to each displayed exclusion interval and do not alter its stored Hz bounds.

Executed: `apps/qt/target/release/merlin-qt --execution-review cmts-wizard-dark-bands local/exclusions-qa/dark-bands.png` — exit 0 — the 25 kHz native review passed. The corresponding light review passed at 50 kHz. An inverted interval retained the previous plot and counts and kept Next disabled after Check. For [425, 450) MHz, the Rust-backed grid reported 1,000 excluded carriers at 25 kHz and 500 at 50 kHz. In both cases the data, PLC, continuous pilot and excluded counts summed to the admitted envelope. A valid Check enabled Next. The full review applied and reopened the multi-profile design. [Exclusion bands and carrier counts](../../../images/workbench/cmts-wizard-pilot-allocation.png).

A default manual draft previously used an all-zero MAC. The transmitter rejected it when building the single-part PLC management frames. Changing only that address to a nonzero unicast address admitted the same profile. The wizard now initializes this identity once, retains an explicit or measured identity, and checks the same Rust descriptor construction for every profile before acceptance.

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test cmts_wizard` — exit 0 — seven tests passed, including parsing the published JSON example, admitting it to the transmitter and reproducing every serialized field.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test plc_descriptors` — exit 0 — five tests passed, including diagnostic checks for zero/group addresses and both sides of the single-part descriptor size limit.

Executed: `scripts/cargo-local.sh test --locked --manifest-path apps/qt/Cargo.toml workbench_file::cmts::tests` — exit 0 — three tests passed for all seven checks, rejected drafts, preserved measured inputs and project reopening.

Executed: `local/cmts-latency-python/test-env/bin/python -m unittest discover -s bindings/python/tests -p test_namespaces.py` — exit 0 — seven tests passed against the rebuilt, installed Linux cp312-abi3 wheel. Both Python check operations use the Rust owners.

Executed: `local/qa/bin/python apps/qt/tests/cmts_wizard_review.py apps/qt/target/release/merlin-qt docs/development/local/ui-review/downstream-cmts-wizard/checks-native` — exit 0 — the Ubuntu Qt window checked every page, cancelled and completed the native PNM export, applied eight profiles, saved the Workbench, opened it in a blank session and retained its original MAC. The exported binary matched the saved bytes and timestamp. A separate check matched the saved byte length and SHA-256.

The optimized application rendered the [channel plan](../../../images/workbench/cmts-wizard-channel-plan.png), [timing page](../../../images/workbench/cmts-wizard-symbol-timing.png), [dark review](../../../images/workbench/cmts-wizard-review-dark.png) and [compact light review](../../../images/workbench/cmts-wizard-review-light.png). Nine renders were inspected, including the narrow timing page and the PLC correction popup. Native Windows execution was outside this local check.

Executed: `python3 tools/validation/feature_documentation.py --arc-base afe825fb` — exit 0 — the functional range audit reported zero errors across 14,682 Markdown links. Integration traceability also passed.

[Architecture](../../../architecture.md#downstream-cmts-configuration-wizard) · [REQ-DS-CMTS-WIZ-01](../../../requirements.md#req-ds-cmts-wiz-01) · [DS-CMTS-WIZ-01](../../checklist.md#task-ds-cmts-wiz-01)

## Engineer workflow

Choose **Downstream → File → Downstream CMTS configuration** to begin on a
blank or populated Workbench. The existing New, Open and capture drop operations
remain available. The seven pages cover original inputs, RF plan, PLC, OCD
timing, exclusions and pilots, DPD assignments and final review. Apply only
publishes to the current downstream session. Use the normal File → Save action
to persist the project. Opening the wizard again reads the accepted transmission
settings and saved profile design. Source, channel and receiver readiness still
determine whether Start is available.

The physical origin is RF bin zero. Frequency controls offer Hz, kHz and MHz,
including exact sub-kHz PLC group-center offsets. A change of display unit preserves
the saved integer Hz. Hover over a parameter label or focus its editor for help. With manual geometry the active
envelope begins at the mandatory low FFT guard and leaves a nominal 1 MHz taper
at each end of the occupied bandwidth. Selecting **Use measured grid** uses the
observed identity, epoch and exact carrier interval. Explicit occupied bandwidth
and symbol settings still require engineer review. An imported DPD requires its
own removal confirmation before a newly generated profile can replace it.

Frequency intervals use inclusive first and exclusive end carrier centers.
A 25 kHz PLC group center lies 187,500 Hz above its first carrier. The 50 kHz
offset is 175,000 Hz. Stored profile bytes identify the physical bin. Blank PLC
frequency requests a suggested placement. The OFDM carrier-layout owner enforces
the 6 MHz clearance and continuous-pilot geometry. Additional pilots use the
existing deterministic placement algorithm. Static data eligibility precedes
scattered pilot and NCP assignment.

The timing page provides one readout for the interval between the symbol
containing the final source-side codeword cell and the corresponding deinterleaved
symbol. The branch-pair delay and the symbol clock come from the same Rust owners
as the running simulation. Queued-codeword packing precedes this interval and
decoder processing follows it.

## Persistence and export

The optional `sections.profile.cmts_design` object records design inputs and
span labels alongside the embedded synthetic binary. Timing and bandwidth come
from the existing `transmission` section. The native loader compares the rebuilt
complete binary catalog and selected profile ID with their saved counterparts.
The selected profile owns the top-level ID, base loading and spans. Optional
`other_profiles` stores up to seven other profiles with their own IDs, loadings,
spans and field provenance. All share one channel, capture header and physical
grid. A selection change retains the whole catalog. An eight-profile limit on
manual creation leaves the existing capture reader's admission rules intact. Older files omit
the recipe. An exported binary can also be imported as an ordinary profile.
Export requires a new filename. A new manual draft takes its timestamp from the
workstation clock at creation. A measured grid keeps its capture timestamp, and a
reopened manual design keeps its saved timestamp. The file format has no place for design labels, source provenance, CP,
roll-off or interleaver depth.

The Apache native input adapter writes range schemes in ascending physical
carrier order. It uses the existing role/code table. MERLIN loads exported bytes
through its vendored RAVEN decoder. Wire fields follow CM-OSSI 3.1 I27 Table 80
and §D.2.1.7. Carrier placement and regional limits follow PHY I20 §§7.2.5.2,
7.5.9, 7.5.13 and 7.5.15. [CableLabs CM-OSSI](https://account.cablelabs.com/server/alfresco/1519efdc-d9ae-4d0b-a017-9a1e457bcbcb#page=194)

## Native API

Rust callers use `CmtsDesign::build` with `TransmissionSettings`, then
`merlin::downstream::inputs::profile_export::{encode,save}`. Python uses
`TransmissionConfiguration.design_cmts(recipe)` and
`DPD.to_pnm_bytes(CaptureTime(epoch))`. The Python design is UTF-8 JSON
with integer-Hz frequencies and the same field names as the saved recipe.
For multiple IDs, Rust uses `CmtsDesign::build_profiles` followed by
`profile_export::encode_profiles` or `save_profiles`. Python uses
`TransmissionConfiguration.profile_pnm(recipe)` to produce one binary for all
IDs. Both APIs provide nearest PLC placement and the selected profile's
bandwidth breakdown through `nearest_plc` and `profile_bandwidth`.
The bandwidth is the mean number of payload-eligible cells per OFDM symbol
times carrier spacing across the 128-symbol pilot cycle. The pre-FEC gross
rate weights cells by their modulation and uses the FFT-plus-prefix duration.
Alternate profiles reuse the same spectrum.
The resulting `DesignedChannel.ocd` and `DesignedChannel.dpd` properties expose the existing native classes.

## Verification

[DS-CMTS-WIZ-01](../../checklist.md#task-ds-cmts-wiz-01) tracks acceptance.

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test cmts_wizard` — exit 0 — both geometry and binary round-trip tests passed. The fixtures cover 29 occupied bandwidths at each spacing, independently specified PLC centers, flat and mixed loading, full decoded assignments and no-clobber export.

Executed: `local/qa/bin/python tools/validation/sw_qa.py ci` — exit 0 — 23 preflight checks passed on Ubuntu, including a freshly installed Linux cp312-abi3 wheel, Python namespace tests and typed consumers, downstream and upstream example runs, tooling tests and workspace Clippy.

The native UI review uses the shipped controls and the OS file selectors. On a
development X11 desktop, run the following with a new output directory.

```bash
cd "${MERLIN_PROJECT_ROOT:?Load the project environment first}" &&
python3 apps/qt/tests/cmts_wizard_review.py apps/qt/target/release/merlin-qt \
  docs/development/local/ui-review/downstream-cmts-wizard/native-review
```

The driver focuses only windows owned by the launched process. It sends a real
keyboard activation, cancels one export, chooses a new destination, saves the
Workbench, opens a blank session and reloads the saved file. It compares the
exported PNM byte-for-byte with the embedded original in the saved Workbench.

Executed on the Ubuntu development VM with Qt 6.8.3:

- The native X11 file review passed keyboard Next, Back, export cancellation,
  actual PNM creation, Apply, project Save As, replacement with a blank
  downstream session, native Open and draft reconstruction. The separate
  file and the embedded base64 payload contained the same 500 bytes.
- The 25 kHz capture shows a 490–520 MHz 1024-QAM span over a 256-QAM base.
  The 50 kHz capture shows uniform loading and an explicitly entered PLC group
  center. Both rendered images were inspected for text, layout and reachable
  actions. [Dark, 1600×900](../../../images/workbench/cmts-wizard-review-dark.png) ·
  [Compact light, 960×640](../../../images/workbench/cmts-wizard-review-light.png)
- Desktop Rust regression tests reported 723 passed and two existing ignored
  tests. The real-project cases exercised the four RxMER/channel-estimate
  retention combinations, stale or incompatible input rejection, cancellation,
  and fresh admission of the binary. Qt Quick Test reported 621 passed.
- The installed Linux wheel exposed both native OCD and DPD from the design
  operation. Six namespace tests, typed consumers and the three API examples
  passed. Both downstream examples reported 82 clean words. The upstream
  example compared 1,976 recovered bits with zero errors.
- `scripts/test-local.sh all` exited 0. The locked workspace passed 1,054
  executed tests with four skipped. All 140 analysis-only tests, four capture
  preparation tests, workspace doctests and 14 Rust API example runs passed.
  Existing BCH, LDPC, BER, QAM, protected-carrier and saved-project assertions
  ran with their existing tolerances.
- `scripts/qt-desktop.sh check` exited 0. Desktop formatting, Clippy, Rust
  tests, native build and the QML suite ran through the repository helper.
- Both screenshots and the native file sequence were repeated with the
  optimized executable built by `scripts/qt-desktop.sh build`. The exported
  mixed profile in the earlier fixed-epoch test had SHA-256
  `36371cdfc602cb2b1c0966bd8fdba253bcd65d095424f75d36e949353ba5e7e4`.
  X11 window discovery tolerates a window disappearing between polls.
  Ruff and byte-compilation passed for both native review drivers.
  Native visual and file-dialog evidence is for Linux.
- The functional change-range audit passed from the pre-planning revision
  `93bf87820da41b8ad7821ddd4ea894fc3d95b636` with zero errors after checklist
  acceptance. Reproduce with `python3 tools/validation/feature_documentation.py
  --arc-base 93bf87820da41b8ad7821ddd4ea894fc3d95b636`.
- Configure Workbench → Create New opens Run with **CMTS Wizard** on the
  lower left. The same action opens the wizard on Profiles. The Qt entry and
  footer layout tests passed both click paths and verified alignment with
  Apply and Cancel. The native desktop file review then traversed the new
  entry, exported the binary and reopened the project. The three current
  screenshots were inspected. [Workbench Configuration entry, 1600×900](../../../images/workbench/cmts-wizard-entry.png).
- The native wizard verified its first and last pages have a 10-logical-pixel
  left, right and bottom inset. The scaled review repeated both checks at
  150%. Footer and configuration-entry QML tests also passed at that scale.
  The current dark and compact light images show the inset. The scaled image
  is retained locally under `docs/development/local/ui-review/downstream-cmts-wizard/inset-light-scaled.png`.

### Wizard usability and staged review

The final page uses the available width for the carrier chart, then aligns the
Channel, PLC placement, Symbol timing and Modulation profile values in two columns.
At narrow widths the groups stack above a pinned footer. **Details** shows FFT
geometry, frequency intervals and provenance, including the workstation or capture
timestamp. Staged input decisions and removal confirmation stay on the review page.

Executed: the native Qt wizard on Ubuntu traversed both grids, switched each
channel frequency control between Hz, kHz and MHz and opened and closed Details.
The 25 kHz mixed profile and 50 kHz uniform profile kept their distinct PLC centers.
Changing the draft roll-off updated the two live timing plots. With a 512-sample
prefix and 128-sample roll-off the backend reported 1.875 µs of usable guard.
The actual review was inspected in a 1600×900 dark window, a 960×640 light window
and a 610-pixel-wide wizard. The narrower view scrolled the groups and kept
all footer actions visible. At 150% scaling the compact light review kept all
four groups and the complete footer in view. The X11 file test matched the saved design timestamp
to the timestamp in the exported binary and the workstation clock during creation.
The same keyboard, file chooser, save and reopen sequence passed with the rebuilt
optimized executable and its embedded QML on the development VM.

Executed: the Qt Quick tooltip suite reported six passes, including mouse dwell
and cancellation on a parameter label, exact frequency conversions and rejection
of sub-Hz input. The functional ARC range check reported zero errors.
[Timing and guard](../../../images/workbench/cmts-wizard-symbol-timing.png) ·
[Pilots and PLC](../../../images/workbench/cmts-wizard-pilot-allocation.png) ·
[Dark review](../../../images/workbench/cmts-wizard-review-dark.png) ·
[Compact light review](../../../images/workbench/cmts-wizard-review-light.png)

### Multiple profiles on one downstream channel

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test cmts_wizard` — exit 0 — six tests passed on Ubuntu. One synthetic CM-OSSI file recovered eight IDs with their original carrier loadings. Duplicate IDs and a ninth profile were rejected. Both spacings matched independent per-symbol counts for uniform and mixed loading. The nearest-placement checks covered both references, a lower-frequency tie, the channel edge and an exclusion.

Executed: `python3 apps/qt/tests/cmts_wizard_review.py` with the development VM's X11 desktop and checkout QML — exit 0 — the wizard saved and reopened eight profiles. Its exported 3,741-byte PNM matched the embedded Workbench file byte-for-byte. The original timestamp, eight IDs and selected mixed-loading span survived reopening. A separate native review opened Workbench Configuration after Apply and found all eight profile IDs available for execution.

Inspected the [live channel grid](../../../images/workbench/cmts-wizard-channel-plan.png), [PLC placement](../../../images/workbench/cmts-wizard-plc-placement.png), [nearest-placement warning](../../../images/workbench/cmts-wizard-plc-warning.png), [profile bandwidth](../../../images/workbench/cmts-wizard-profile-bandwidth.png) and [run selection](../../../images/workbench/workbench-configuration-profiles-dark.png). The dark 1600×900 and light 960×640 reviews covered both spacings. The profile page retained the editable controls, readouts and full footer at 150% display scaling.

The README and desktop, DPD, and public API guides link to the same wizard walkthrough. Documentation review checked all 64 local PNG targets in the changed Markdown for readable PNG structure and verified both README screenshot links resolve to the intended guide sections. The new screenshots were captured on Ubuntu.

### Interleaver latency on the Symbol timing page

[DS-CMTS-WIZ-01](../../checklist.md#task-ds-cmts-wiz-01) uses the matched branch delay from the receiver's complementary delay lines. Multiply the depth minus one by the complete FFT-plus-prefix symbol period. The taper overlaps the next symbol and adds no extra period. The same count gives the active-stream drain after queued words have finished packing. Depth one gives zero.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test waveform_timing --test payload_waveform` — exit 0 — three timing tests and three waveform tests passed. Explicit clock references covered depths 1, 2, 16 and 32, both carrier spacings and two roll-offs. At 25 kHz, depth 16 and a 512-sample prefix gave 637.5 µs. At 50 kHz the same depth and prefix gave 337.5 µs.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --features high-level-api,pnm-input --test api_transmitter_preview` — exit 0 — all five public API tests passed.

Executed: `python -I -m unittest discover -s bindings/python/tests -p test_transmitter_preview.py` — exit 0 — five installed-wheel tests passed with a fresh native Rust reference, including comparison of the complete symbol timing report.

Executed: `apps/qt/target/release/merlin-qt --execution-review cmts-wizard-dark-timing PNG` — exit 0 — the optimized native application updated the displayed delay after depth and prefix edits, retained it after a roll-off change, and rendered the three editors beside the timing measurements. The same probe passed in a 960×640 light window and in a 610-pixel-wide dialog. The latter stacked the panels above both plots. Both desktop captures show the complete plots, while the narrow dialog scrolls the lower plot above a fixed footer. The compact units stayed on one line. [Current timing capture](../../../images/workbench/cmts-wizard-symbol-timing.png).

Executed: `apps/qt/target/release/merlin-qt --execution-review cmts-wizard-dark PNG` — exit 0 — the final review displayed **Export PNM**. Both the [dark](../../../images/workbench/cmts-wizard-review-dark.png) and [compact light](../../../images/workbench/cmts-wizard-review-light.png) review captures were refreshed and inspected.

### Skip modulation

[DS-CMTS-SKIP-01](../../checklist.md#task-ds-cmts-skip-01) implements
[REQ-DS-CMTS-SKIP-01](../../../requirements.md#req-ds-cmts-skip-01) through
the [downstream profile and DPD owners](../../../architecture.md#downstream-skip-modulation).

The two QAM selectors follow the CCAP-OSSI configuration object
`DsOfdmSubcarrierCfg`. With **Skip** enabled, **MainModulation** starts at
the first physical subcarrier in the range and **SkipModulation** starts at the
second. For a range starting at carrier 101, the main order applies at 101,
103 and 105. A pilot at 103 retains its role and 104 still uses the skip
order. PNM exports the resolved loading on each carrier. A PLC DPD can encode
alternate physical positions as **range, skip by 1**. The fixed management
packet size and receiver duplicate-assignment checks still apply.
[CCAP-OSSI I18 §6.5.6.9.9](https://account.cablelabs.com/server/alfresco/8a23d1b7-fbd5-4da0-b128-6da766fc9737#page=179) ·
[MULPI I25 §6.4.41.1](https://account.cablelabs.com/server/alfresco/79935977-877b-4027-8f6f-7d739945e1d1#page=200).

Executed: `scripts/cargo-local.sh test --locked -p pnm-input --test cmts_wizard skip_modulation` — exit 0 — the test passed at both 25 and 50 kHz. It checked each exported carrier against an independent alternating pattern after a recipe round trip.

Executed: `scripts/cargo-local.sh test --locked -p docsis-ofdm-fec --test receiver_configuration --test plc_descriptors` — exit 0 — five descriptor and seven receiver cases passed. The receiver independently decoded a fixed skip-by-one byte vector and the transmitter's serialized 64/1024-QAM and 256/4096-QAM pairs at both spacings.

Executed: `python -I -m unittest discover -s bindings/python/tests -p test_namespaces.py` — exit 0 — eight tests passed using a fresh Linux cp312-abi3 wheel installed in an isolated Python 3.12 environment. The test checked that both QAM orders were present and matched their physical positions in the decoded PNM.

Executed: `python apps/qt/tests/cmts_wizard_review.py BINARY OUTPUT --source-qml` — exit 0 — the native Linux wizard saved and reopened eight profiles. The exported PNM matched the embedded bytes. The saved 490–520 MHz span retained MainModulation of 1024-QAM and SkipModulation of 64-QAM. A separate native run exercised Cancel and Apply on the channel-wide assignment. The [1600×900 capture](../../../images/workbench/cmts-wizard-skip-modulation.png) shows the actual two-field editor. These runs used the debug executable and checkout QML on X11.

Executed: `apps/qt/target/release/merlin-qt --execution-review cmts-wizard-dark-skip PNG` — exit 0 — the rebuilt optimized application rendered the pictured popup with the checked-page navigation changes integrated. The full cmts-wizard-dark-apply run passed through Apply and reopened the accepted design.

### Advanced pilot controls

[DS-CMTS-WIZ-02](../../checklist.md#task-ds-cmts-wiz-02) covers the advanced editor on step 5 under [REQ-DS-CMTS-WIZ-02](../../../requirements.md#req-ds-cmts-wiz-02). Each added individual carrier has its own display-unit selector alongside its frequency. Changing that unit preserves the stored integer Hz. Both the continuous pilot density label and editor expose the same help, including the reference bandwidth, permitted range and treatment of the eight predefined pilots. Rust owns placement and the checked totals. [User guide](../../../user/workbench-configuration.md)

Executed: `qmltestrunner -input apps/qt/tests/tst_tooltips.qml` — exit 0 — all seven checks passed in Qt 6.8.3. Two individual entries had separate inline unit controls and retained exact Hz. Real pointer hover exercised the shared parameter-label tooltip.

Executed: `merlin-qt --execution-review cmts-wizard-dark-bands PNG --review-source-qml` and the light equivalent — exit 0 — the native wizard checked a 425–450 MHz exclusion plus the 450 MHz carrier on the 25 and 50 kHz grids. It verified exact frequency through Hz, kHz and MHz, both tooltip bindings and the Rust allocation counts (1,001 and 501 excluded carriers). The [1600×900 dark capture](../../../images/workbench/cmts-wizard-pilot-allocation.png) and 960×640 light capture showed the carrier center, value, unit and Remove action on one row.

Executed: `scripts/qt-desktop.sh build` and both wizard probes against the embedded release QML — exit 0 — the optimized Linux desktop build passed the same dark and light scenarios.
