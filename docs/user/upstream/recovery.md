# Upstream recovery and decoder views

The Basic Rust API exposes typed recovery views on an owned upstream BatchReport.
The Basic Python API returns the same data as owned dictionaries. These passive
operations read completed science; they do not start another source, decoder or
simulation. A UI can display bounded details without exporting an entire report
or calculating scientific totals in its adapter.

```mermaid
flowchart LR
    R[Actual CMTS receiver decisions] --> W[Original completed words]
    S[Independent original PRBS15 comparison] --> C[Actual source coverage and errors]
    W --> F[Whole-report FEC summary]
    W --> P[Bounded original word page]
    C --> V[Verification snapshot]
    F --> V
    F --> U[Presentation]
    P --> U
    V --> U
```

`verification()` describes actual generated, compared and unverified source
coverage, original-source bit errors, optional BER, lifecycle and complete
recovery. It retains the continuous PRBS15 source seed, independently of the PHY
randomizer seed. The [source contract](configuration.md) owns the recurrence and
bit order. Planned source bits exclude fill and parity. When no decisions were
compared, BER remains unavailable. Completed execution can still have failed
recovery; a cancelled run can retain a valid completed prefix.

`fec_summary()` reports planned, completed and pending words. Convergence, parity,
shortened-zero consistency and information-fill consistency remain independent
flags. Actual decoder iterations and hard-decision changes come from completed
outcomes. No completed words means the maximum iteration count is absent. Neither
a parity pass nor convergence proves agreement with the original source.
Pending words have no invented decoder outcome and are not counted as failures.

For long finite payloads, the grant loop credits every observed source and decoder outcome to these whole-run summaries. Detailed word vectors cover only the retained initial grants. The JSON field `streamed_grants` records the detail limit and the exact first ID and count of grants that never started. Its omission identifies an ordinary full-detail report. See [finite payload scheduling](../simulation/execution-control.md#how-much-data-can-i-send).

`fec_words(...)` selects one retained started-grant index and a completed-word
ordinal range. Positions are separate from grant/profile identities. Each result
preserves the actual run/configuration/grant association, source-bit start,
encoded-grant offset, upstream short/medium/long code identity, normative mother
dimensions, shortening and transmitted count. Payload, retained information and
full mother decisions are exact copies of the original outcome, including failed
decisions. The upstream data path has no downstream BCH stage.

For an actual completed or partial Python report:

```python
verification = report.verification()
summary = report.fec_summary()
page = report.fec_words()
```

The default page contains at most one word. A caller can request up to 32 words,
with a separate ceiling of 262144 copied decision bits. The bit budget counts
every copied mother, information and payload vector, including repeated
representations of the same logical data. Rust checks the complete selected
page before allocating it. These are application policies, independent of PHY
code dimensions, decoder iterations and simulation-retention limits.

`next_word` gives the next completed-word ordinal when another page exists.
Starting exactly at the actual completed end returns an empty page. A grant that
never started has no page; a started grant without completed words can have an
empty page. Original full-grant completed/pending totals and whole-report scalar
summaries remain independent of page size. Invalid positions, exhausted copy
budgets and inconsistent report metadata return explicit errors.

Rust returns owned typed snapshots/pages. Python releases the GIL during Rust
query/serialization and returns ordinary copied dictionaries. Editing a returned
Python list changes no report or later query. Results survive later runs and
session/report disposal. Neither language reconstructs missing observations.

Actual QAM/PSD remain the existing [session operations](session.md).
[Received-pilot estimates](receiver-estimates.md), [configured response/impulse](response.md)
and [actual soft metrics](soft-observations.md) use their own operations and
retention contracts. Decoded decisions do not reconstruct those observations.

## Read IUC Performance

Open **Upstream → CMTS Receiver → IUC Performance** after running an accepted project. The [mixed 50 kHz workbench](../../../examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json) shows how different loading groups and a frequency hole appear on one physical axis. Use **Scheduled span** to fit the transmitted allocation and **Full FFT** to inspect the entire channel. Hover over a carrier for its index, center frequency when available, loading, pilot pattern and observation state.

**Receiver MER** compares a real equalized CMTS decision-input symbol with the independently matched ideal transmitted constellation point at the same grant, frame, symbol and physical carrier. Over the observed cells on that carrier, Rust sums ideal-symbol energy and squared complex error separately, then computes `10 log10(sum ideal energy / sum error energy)` in dB. Ordinary data and deboosted data-bearing complementary pilots count. Known reference pilots, missing equalizer coefficients and non-data resources provide no such pair. Exact zero error is shown as +∞. Missing observations and accumulated energy outside the numerical range each have a specific unavailable state. A typed baseband configuration can provide carrier indices without an absolute RF frequency.

**Configured RxMER** is an optional playback input. For single-capture or averaged playback the curve is constant over the run. For hold and interpolated playback the selectable curve is the accepted target at **playback symbol 0**. The reference identifies its policy, available sources and the contributing source IDs and linear-power weights at that coordinate. Receiver MER still uses all observed eligible cells across the run. The simulated payload MER and a CMTS RxMER probe use different reference signals. There is no upstream Shannon threshold in this display.

**Decoder details** counts completed upstream LDPC attempts. CleanCW passed convergence, parity and shortening checks with no observed change to a nonzero transmitted hard decision. CCW passed with at least one change. UFEC failed at least one of those checks. Their sum is TotalCW. The iteration histogram counts actual attempts, including those that reached the configured limit. Independent source checks can still detect errors after a decoder pass. BER uses only compared meaningful bits. A zero comparison count gives unavailable BER. The terminal state and observed coverage identify a partial run. Pre-FEC BER is unavailable because the receiver does not independently compare bits at that plane.

From an existing Python report, read a bounded carrier window and whole-run counters.

```python
if report.has_iuc_performance():
    view = report.iuc_performance(first_carrier=128, carrier_count=16)
    print(view["iuc"], view["fec"], view["verification"])
```

The Rust equivalents are `BatchReport::has_iuc_performance()` and `BatchReport::iuc_performance(first_carrier, carrier_count)`. Passing zero for the count returns the remaining physical FFT. Changing the window leaves whole-run totals intact. An owned report continues to describe its originating run after reconfiguration. The Qt workbench releases its previous result when starting a new run or replacing an accepted project. The project file contains the configuration needed to run the experiment again.
