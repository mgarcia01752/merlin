# Pilot pattern source and numerical evidence

This review applies to MERLIN's ordinary, single-CM scheduled-data model and its
passive configured-profile inspection. [Architecture](../../../architecture.md#upstream-ofdma-pilot-pattern-viewer)
· [Requirement](../../../requirements.md#req-us-pilot-view-01)
· [Specification review](../../checklist.md#task-us-pilot-spec)
· [Scientific tests](../../checklist.md#task-us-pilot-sci)
· [Milestone evidence](pilot-viewer-validation.md).

## Sources and scope

The original CableLabs `CM-SP-PHYv3.1-I20-230419` PDF (SHA-256
`304c26937f5beaf7ffddc88158abacead4ead2bc29e6acaae5226898c9f716bc`)
was inspected visually, including the actual red P and green CP cells in
Figures 39–42. The specification defines the following behavior.

| Source | What is checked |
| --- | --- |
| PHY 3.1 §7.4.16, pp101–102, Fig. 38 | The CM starts a burst with an edge minislot and uses an edge at the first nonzero minislot of each frame and after an exclusion, contiguous skipped carriers or a zero-valued minislot. Remaining contiguous loaded minislots use body geometry. A change of loading or pilot ID alone does not create an edge. |
| §§7.4.16.1–2, pp102–105, Figs. 39–42 | Ordinary 50 kHz data uses 8 carriers and IDs 1–7. Ordinary 25 kHz data uses 16 carriers and IDs 8–14. The CM supports all seven for the applicable width. CMTS support is mandatory for 1–4 and 8–11 and recommended for 5–7 and 12–14. The CMTS must keep boosted and unboosted families separate on one channel. |
| §§7.4.16–7.4.16.3, pp102–105 | Known BPSK cells contribute zero coded bits. Complementary cells carry data at max(ordinary bits per cell minus four, one). Boosted pilots have three times nominal power. When a known and a complementary pilot share the same symbol in the same minislot, only the known pilot is boosted. |
| §§7.4.16.1–2, pp103–104 | For 8 carriers, beyond 16 symbols the two possible complementary columns stay at zero-based symbol indices 13 and 15. For 16 carriers the corresponding columns stay at 6 and 8 beyond nine symbols. Additional columns contain ordinary data. Which of those two columns contains a complementary cell depends on the mask and edge/body context. |
| §8.2.2, p172, §8.2.3.1, pp172–173, Table 51 | Number physical FFT bins in ascending frequency, including the excluded bins. Frame length is bandwidth-dependent. The 2K and 4K modes use 2048 and 4096 physical bins respectively. Exclusion applies channel-wide across IUCs. |
| §§8.2.3.4–9, p174, §8.2.3.11, p175 | Each minislot comprises contiguous carriers, with neither excluded nor unused carriers inside it. Pilot pattern and loading can change between minislots. §7.4.5 p59 excludes zero-valued minislots from interleaving. |
| PHY 4.0 `CM-SP-PHYv4.0-I07-250627`, §7.2.4.16 p76 (FDX) and §7.3.4.16 p134 (FDD) | Each section delegates the base upstream pilot structure to 3.1 §7.4.16. The FDX and FDD transmit-power clauses (§7.2.4.12.4 p58 and §7.3.4.12.4 p118) exclude boosted pilots in the respective bands. The viewer's ordinary 3.1 mask support does not establish support for 4.0 band operation. |

IUC/grant association belongs to the admitted UCD/profile and synthetic MAP
owners. The 3.1 MULPI I25 §6.4.3.4.1 Table 31 coding example and the
separately admitted mixed-IUC fixtures are already documented in the
[Basic configuration evidence](compliance.md#independent-conversion-checks-and-policy-decisions).
An advertised IUC can have a defined pattern without a grant. A configured
view uses the explicitly stated minislot context. Only a scheduled view can
ascribe a grant ID, absolute frame or grant-specific edge. An assigned grant
alone makes no claim that samples were transmitted. REQ subslots
(§§7.4.16.4–5), ranging, probing, RFoG exceptions, vendor scheduling and
field interoperability have separate contracts.

## Independent expectations

The [literal mask tests](../../../../crates/ofdma/tests/pilot_viewer_vectors.rs)
transcribe the marked rows at each known-pilot symbol for **all 14** ordinary
patterns. The cases include body and edge forms, the explicit six- and
seven-symbol examples for patterns 7/14, and long frames beyond the
illustrated columns. Expected complementary columns are input literals.
Counts alone would miss a translated, mirrored or transposed pattern. Known
pilot bits and complementary loading already have separate
[upstream scientific tests](../../../../crates/ofdma/tests/upstream_pilots.rs)
and [scheduled-grid tests](../../../../crates/ofdma/tests/api_resource_grid.rs).

**Orientation boundary.** Figures 39–42 specify time increasing left to right
and identify rows as subcarriers. They supply neither numerical row indices
nor an arrow indicating which printed row is the lower-frequency edge.
Figure 9 (p60) and Figure 86 (p175) illustrate frequency increasing upwards
in other diagrams. MERLIN's existing planner maps the top printed pattern
row to the lowest physical carrier of each minislot. The tests keep this
convention visible. They independently verify the marked figure rows,
symbol locations and relative spacing. The mapping of asymmetric masks to
absolute RF remains a qualification until a numerically indexed reference
vector or an authoritative clarification establishes the direction.
Symmetric cases, such as both outer carriers of the unboosted edge pattern 1
or 8, can be checked directly in physical coordinates without this ambiguity.

Use the pinned [3.1 upstream PHY](../../../../skills/docsis-phy-3-1-i20/references/sections/07-4-upstream-transmit-and-receive.md),
[3.1 convergence](../../../../skills/docsis-phy-3-1-i20/references/sections/08-phy-mac-convergence.md),
[4.0 FDX text](../../../../skills/docsis-phy-4-0-i07/references/sections/07-2-4-fdx-upstream.md)
and [4.0 full extraction](../../../../skills/docsis-phy-4-0-i07/references/phy-full.txt) for clause lookup.

## Local scientific execution

Working tree based on `8d96e63c395a4656e8decf9f604aea5f04c9cf57`, using the
pinned Rust 1.85.1 toolchain. The frame-mask test exercised the resource owner
and the actual public scheduled projection over two adjacent minislots at
each of five independent frame lengths for each of 14 masks (140 edge/body
cases). Tests also queried the public configured projection for an unscheduled
IUC and compared it to the scheduled IUC on both mixed projects.

| Independent input | Observed result |
| --- | --- |
| [Mixed 50 kHz](../../../../examples/cli/upstream/basic-mixed-50khz.json) | Edge pattern 1 has known pilots at bins 74 and 81 in symbols 0 and 2 and complementary cells at those bins in symbols 3 and 5. IUC 5 at bin 174/symbol 2 has a known pilot (pattern 2, 64-QAM group). At the same coordinate, configured IUC 13 has a data cell (pattern 1, QPSK). |
| [Mixed 25 kHz](../../../../examples/cli/upstream/basic-mixed-25khz.json) | The symmetric edge pair is 148/163. The pattern-9 IUC 5 override begins at bin 340 (62.8 MHz). Its known pilot at bin 348/symbol 2 becomes a data cell under configured IUC 13, pattern 8. |
| [Ideal 25 kHz](../../../../examples/workbench/upstream/ideal-25khz/configuration.json), with grant narrowed to slots 1, 4 and 6 | Slot 1 changes from configured body to scheduled edge. At symbol 2, bin 256 is unallocated in the schedule, 320 is zero-loaded and 367 is a known pilot after the zero-valued interval. The independently constructed typed baseband session returns no RF for an actual known pilot. |
| Full channel, IUC 13, both mixed projects | Each first-symbol aggregate covers precisely bins 0–2047 or 0–4095. There are 59 known pilots (56 loaded slots plus three edge additions). A 48-bin output budget holds for the whole frame, aggregated bins have no single-cell metadata, and invalid viewport requests are rejected. |

Executed: `scripts/cargo-local.sh test -p docsis-ofdma --locked --test pilot_viewer_vectors --test upstream_pilots --test api_resource_grid --test basic_configuration --test effective_profile` — exit 0 — 22 tests passed across five targets.

An earlier run raised an incorrect expectation from the new test fixture: a
typed configuration prepared from the canonical document correctly retained
its UCD and reported 7,175,000 Hz. The corrected test obtains the missing-RF
case from a bare synthetic `UsConfiguration`. The same command then passed.
The graphical and downstream execution records are owned by the
[integration milestone](pilot-viewer-validation.md#accept).
