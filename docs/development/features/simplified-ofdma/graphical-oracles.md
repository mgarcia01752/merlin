# Upstream OFDMA graphical acceptance oracles

Use the following native readings to check what the UCD, IUC and MAP views display.
The reviewed Linux CPython 3.10 wheel inspected all five saved upstream workbenches
and the four Basic recipe examples using the public API. Its SHA-256 was
`1325fe2d0303e9adc46e02ccff6e87430df75cc76fa080a7e61912ffafe1aa88`.
The original physical spans and the literal resource-grid test supply independent
expectations. The [configuration vectors](vectors/expectations.json),
[scientific references](compliance.md), [example inventory](examples.json) and
[API operation receipt](operation-test-results.json) identify their sources and scope.

## Read an accepted session

Rust opens saved projects with `merlin::common::Project::from_bytes` and
`Project::upstream_simulation`. Query `merlin::upstream::Simulation::inspect_profile(iuc)`
for the effective geometry and profile. Query `Simulation::resource_grid(ResourceGridRequest)`
for physical visits in the scheduled grant. Both operations are passive. Raw
Basic input goes through `BasicOfdmaConfiguration::from_json` and `Simulation::configure_basic`.

From the repository root, the equivalent installed Python operations below
produce the one-cell M8 check.

```python
import json
from pathlib import Path
from merlin.common import Project

path = Path("examples/workbench/upstream/ideal-25khz/workbench.merlin.json")
session = Project.from_bytes(path.read_bytes()).upstream_simulation()
profile = json.loads(session.inspect_profile(5).to_json())
snapshot = session.resource_grid(
    frame_index=1, first_symbol=3, symbol_count=1,
    first_carrier=256, carrier_count=1, max_cells=1,
)
grid = json.loads(snapshot.to_json())["grid"]
assert profile["carrier_centers_hz"][256] == 6_400_000
assert grid["cells"][0]["role"] == "complementary"
assert (grid["frame_bits"], grid["grant_bits"]) == (2558, 5116)
```

## M6 · Frequency plan

Open the [mixed 50 kHz saved project](../../../../examples/workbench/upstream/basic-mixed-50khz/workbench.merlin.json).
Its requested carrier-center interval is [58, 82) MHz. Rust reports physical
bin zero at 54.300 MHz, included centers from 58.000 through 81.950 MHz and
outer edges at 57.975 and 81.975 MHz. Fit spans all 2,048 original bins.

| Role | Inclusive physical bins |
| --- | --- |
| Fixed FFT guard | 0–73 and 1974–2047 |
| Eligible | 74–153, 170–369 and 386–553 |
| User exclusion | 154–169 |
| Unused | 370–385 |
| Outside requested span, within the permitted FFT region | 554–1973 |

At 25 kHz, the [mixed Basic recipe](../../../../examples/cli/upstream/basic-mixed-25khz.json)
has 4,096 bins and the same requested interval. Its highest included center
is 81.975 MHz and its edges are 57.9875 and 81.9875 MHz. Check a hole boundary
after pan and zoom. The tooltip must still return the original carrier index.

The [typed configuration test](../../../../crates/ofdma/tests/effective_profile.rs)
exercises unavailable alignment through `Simulation::configure`. Its accepted
configuration supplies physical bin indices but no UCD origin. The inspection
returns null for `origin_hz`, `carrier_centers_hz` and `physical_edges_hz`.
Use that real facade result for a component test of index-only rendering. The
reviewed saved projects all supply RF alignment. The ideal 25 kHz project's
explicit zero-hertz origin is valid. For canonical exclusion spans with source
`unknown_exclusion_provenance`, display the exclusion and preserve its unknown cause.

## M7 · IUC loading and pilots

On the mixed 50 kHz project, inspect IUC 13 while IUC 5 remains scheduled.
IUC 13 uses QPSK with pilot pattern 1 across 56 minislots. A single logical
group has three physical spans, split by the two holes in the M6 table. Keep
the holes visible. The grant snapshot still identifies IUC 5, so reserve its
cell overlay for that IUC. Inspecting 13 leaves the accepted CM assignment [5]
and the scheduled IUC unchanged.

For zero loading, open the [ideal 25 kHz project](../../../../examples/workbench/upstream/ideal-25khz/workbench.merlin.json)
on IUC 5. The [synthetic RxMER project at 25 kHz](../../../../examples/workbench/upstream/synthetic-rxmer-25khz/workbench.merlin.json)
also exercises this profile. Its three groups cover bins 256–319 (16-QAM,
pattern 8), 320–351 (zero loading, pattern 0) and 352–383 (64-QAM, pattern 8).
Read the role and actual coded bits from the scheduled grid.

| Frame symbol | Physical bin | Grid role | Coded bits in this cell |
| --- | --- | --- | --- |
| 0 | 256 | Known pilot | 0 |
| 0 | 257 | Data | 4 |
| 0 | 320 | Zero-loaded | 0 |
| 0 | 384 | Unallocated, inside a UCD unused band | null |
| 3 | 256 | Complementary | 1 |

## M8 · Grant extent and viewport

On the ideal 25 kHz project the example query above selects one cell from
grant 1, absolute frame 1, grant symbol 9. Its prefix starts at sample 38,592
and its useful symbol at 38,784. The local counts give one complementary
cell. The full frame has 576 visits and 2,558 coded bits. The two-frame
base grant has 5,116 coded bits. Preserve those scopes when the viewport moves.

With `Simulation::set_options` and `ExperimentOptions.grants` increased from
one to two repetitions, `Simulation::preview` reports 4,216 → 8,432 source
bits and 51,520 → 103,040 scheduled samples. The grid of the base grant,
including its epoch and capacity, stays identical. Frame index 2 is outside
that grant in both cases. The [literal grid test](../../../../crates/ofdma/tests/api_resource_grid.rs)
independently pins an offset frame with 204 cells and all six roles.

## Graphical acceptance record

For [M6](../../checklist.md#task-ofcfg-m6), [M7](../../checklist.md#task-ofcfg-m7)
and [M8](../../checklist.md#task-ofcfg-m8), record the actual project, inspected
and scheduled IUCs, viewport, display size, theme and observed interactions
with the rendered PNGs. Check labels, clipping, legibility, hit testing and
consistency after zoom or selection. Store native screenshots under
`docs/development/local/ui-review/` and link their evidence in the
[milestone validation record](validation.md). Apply the
[official M9 gate](../../checklist.md#task-ofcfg-m9) for integrated acceptance.
