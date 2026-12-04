# Upstream OFDMA pilot patterns

A data IUC identifies a burst profile. Within that profile, each group of consecutive minislots has its own modulation order and pilot pattern. The modulation order tells you how much ordinary data a cell carries. The pilot pattern tells you where the CM places known references and complementary pilots. Two groups can use the same pattern at different modulation orders.

## A six-minislot example from MULPI

CableLabs gives a worked example for **data IUC 5** in a Type 51 UCD. Read the six minislots in order of increasing frequency. The numbers below use MERLIN’s zero-based minislot indices. [DOCSIS 3.1 MULPI I25, §6.4.3.4.1, Table 31, p. 121](https://account.cablelabs.com/server/alfresco/79935977-877b-4027-8f6f-7d739945e1d1#page=121)

| Minislot indices | Ordinary data | Pilot pattern | Profile bytes (hex) |
| --- | --- | --- | --- |
| 0–1 | 64-QAM | 2 | `62 01` |
| 2 | 256-QAM | 1 | `81 00` |
| 3–5 | 1024-QAM | 2 | `A2 02` |

For example, in `62 01`, the high nibble `6` selects 64-QAM and the low nibble `2` selects pattern 2. The second byte counts **additional** identical minislots, so `01` describes two minislots in total. Indices 0 and 5 therefore use the same pilot pattern with different ordinary data loading. The UCD advertises this profile. A MAP grant determines which minislots a particular burst actually uses. [MULPI I25, §6.4.3, Table 29, type 23.21, pp. 116–117, and §6.4.4, p. 121](https://account.cablelabs.com/server/alfresco/79935977-877b-4027-8f6f-7d739945e1d1#page=116)

## How to read the diagrams

Each square is one **carrier at one symbol time**. Read symbols 0–5 from left to right. The vertical axis is the carrier offset within a single minislot, increasing upward. Each pair shows the same pattern in an **edge** minislot and a **body** minislot.

| Mark | What the CM transmits |
| --- | --- |
| **P** | A known BPSK reference. This cell carries zero coded data bits. |
| **C** | A complementary pilot carrying data at reduced loading. For example, a 64-QAM group carries 6 bits in an ordinary cell and 2 bits in a complementary cell. |
| **·** | Ordinary data at the group’s configured loading. |

The first minislot in a burst uses the edge pattern. The first nonzero minislot of a frame and the first loaded minislot after an exclusion, skipped carriers, or a zero-valued minislot also use it. A contiguous run then uses body minislots. A change of modulation or pattern ID alone does not restart the edge pattern. [DOCSIS 3.1 PHY I20, §7.4.16, Fig. 38, pp. 101–102](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd#page=101)

These theoretical examples use a **six-symbol frame** so the complete minislot fits on the page. Each diagram was drawn from the public Rust planner’s cell assignments for two adjacent loaded minislots. Longer frames have their own complementary-pilot positions. MERLIN assigns offset 0 to the top printed row of the PHY figures. Those figures leave their rows unnumbered, so the absolute RF orientation of asymmetric masks remains qualified. [Numerical evidence and orientation notes on GitHub](https://github.com/mgarcia01752/merlin/blob/3a170d80cae680a59186b2d80e607401326c3b66/docs/development/features/simplified-ofdma/pilot-pattern-evidence.md#independent-expectations)

## 50 kHz spacing · 8 carriers per minislot

**Patterns 1–4 use unboosted pilots.** To see what changes in the MULPI example, compare the two *body* grids at carrier offset 4, symbol 2. Pattern 1 carries ordinary data there. Pattern 2 places a known pilot at that coordinate. Pattern 4 dedicates every carrier of symbols 0 and 2 to known pilots. [PHY I20, §7.4.16.1, Fig. 39, p. 103](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd#page=103)

![Patterns 1–4 with edge and body minislots. Known pilots occupy progressively more carriers in symbols 0 and 2.](../../images/upstream/pilot-patterns-1-4.png)

**Patterns 5–7 use boosted pilots.** Follow the known pilots in the body grids. Pattern 5 has one at offset 0, symbol 0. Pattern 6 adds another at offset 4, symbol 3. Pattern 7 spreads four known pilots across four different symbols. [PHY I20, §7.4.16.1, Fig. 40, p. 103](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd#page=103)

![Patterns 5–7 with edge and body minislots. Their body grids contain one, two and four known pilots, respectively.](../../images/upstream/pilot-patterns-5-7.png)

## 25 kHz spacing · 16 carriers per minislot

**Patterns 8–11 use unboosted pilots.** In the body grids, read symbol 0 upward. Pattern 8 has a known pilot only at offset 0. Pattern 9 uses offsets 0 and 8. Pattern 10 uses 0, 4, 8 and 12. Pattern 11 uses every even offset. [PHY I20, §7.4.16.2, Fig. 41, p. 104](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd#page=104)

![Patterns 8–11 across sixteen carriers. The edge grids include an additional known pilot at offset 15 in symbols 0 and 2.](../../images/upstream/pilot-patterns-8-11.png)

**Patterns 12–14 use boosted pilots.** In pattern 14, look at symbol 3 of the body minislot. The cell at offset 8 is a known pilot and the cell at offset 0 is complementary. When both occur in the same minislot and symbol, only the known pilot gets the threefold power boost. A DOCSIS 3.1 channel uses one boost family throughout its profiles. [PHY I20, §§7.4.16.2–3, Fig. 42, pp. 104–105](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd#page=105)

![Patterns 12–14 across sixteen carriers. The body pilot positions spread over progressively more symbols, with separate complementary cells.](../../images/upstream/pilot-patterns-12-14.png)

**Pattern 0** is reserved for a zero-valued minislot. It carries neither data nor pilots. The 14 diagrams cover ordinary data minislots. Request subslots have separate pilot structures. [MULPI I25, Table 29, p. 117](https://account.cablelabs.com/server/alfresco/79935977-877b-4027-8f6f-7d739945e1d1#page=117) · [PHY I20, §§7.4.16.4–5](https://account.cablelabs.com/server/alfresco/4eb470eb-aca3-4e64-af88-773b8c594fbd#page=105)

To inspect a particular configuration, open **Upstream → Configure → Pilot pattern**. Choose **Configured** to examine an advertised IUC or **Scheduled** to examine the admitted grant. [Upstream workbench guide](../upstream-workbench.md#inspect-an-iucs-pilot-pattern)
