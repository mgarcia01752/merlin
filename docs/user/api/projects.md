# Direction-specific saved projects

Rust's `merlin::common::Project` and Python's `merlin.common.Project` admit one
independently owned downstream OFDM or upstream OFDMA project. Enable the Rust
facade's `native-input` feature. Both languages use the same native Rust input,
integrity, configuration and resource owners. Loading stays idle.

```mermaid
flowchart LR
    Original[Original saved project bytes] --> Admission[Bounded Rust admission]
    Admission --> Project[Immutable direction-tagged project]
    Project --> DS[Owned downstream sweep and requests]
    Project --> US[Owned upstream session]
    DS --> Run[Explicit direction-specific run]
    US --> Run
    Project --> Export[Bounded schema 3 serialization]
```

Schema 1 and 2 retain downstream interpretation and their original bytes.
Schema 3 has `schema_version`, `application`, `direction` and `contents` fields.
Downstream contents retain the complete original workbench string and an optional
public observation policy. Upstream contents retain accepted configuration or
measured-plan text, explicit run options and receiver/soft observation budgets.
For upstream configuration inputs, `document` holds current accepted values.
Optional `original_document` preserves the exact prior source text when editing
changes those values. Loading validates both and restores current fields while
retaining the original bytes/hash for provenance. The field is omitted from old
single-document projects and is unavailable for measured inputs. Both Rust and
the Basic Python API use this same contract. Neither original text nor an original
hash can replace accepted edited settings.

Upstream schema 6 stores an inspection inventory under `contents.originals`. Each entry carries its delivered basename, SHA-256 and base64-encoded original bytes. The optional `contents.base_project` contains the existing schema 3 or 4 upstream project as UTF-8 text. A passive inventory can be saved and reopened in Rust and Python. Calling `upstream_simulation()` requires an executable base. Admission rechecks the original hashes, mutual compatibility and the supplied base on every load. Older readers without schema 6 support require a project saved in their supported schema. [Desktop measurement import](../workbench.md#drop-measurement-files).

Unknown fields, duplicate fields, unsupported versions and wrong-direction
contents fail before an accepted project is returned.

Rust loads and dispatches through the facade:

```rust,ignore
use merlin::common::{Project, ProjectDirection};
use merlin::downstream::FullLoopControl;

let project = Project::from_file(project_path)?;
match project.direction() {
    ProjectDirection::Downstream => {
        let plan = project.downstream_plan()?;
        let request = plan.request(0)?;
        let result = request.run(&FullLoopControl::new())?;
    }
    ProjectDirection::Upstream => {
        let mut session = project.upstream_simulation()?;
        let result = session.run()?;
    }
}
let serialized = project.to_json()?;
```

Python uses the same admitted requests and sessions:

```python
from merlin.common import Project

project = Project.from_file("saved.merlin.json")
if project.direction == "downstream":
    plan = project.downstream_plan()
    result = plan.request(0).run()
else:
    session = project.upstream_simulation()
    result = session.run()
serialized = project.to_json()
```

Inspect the downstream plan's selected profile inventory before dispatching
additional requests. Each returned request or upstream session owns its accepted
inputs independently of the project. Separate calls create separate sessions.
Project loading and serialization do not advance source, noise, playback or FEC
state. Wrong-direction access raises the shared `InvalidInput` category; other
failures retain their original Rust categories and available diagnostics.

Downstream file/fill, Designer, temporal playback, receiver/channel configuration
and independent response/RxMER timestamp policies use the
[saved full-loop admission owner](saved-full-loop.md). Upstream configuration,
captured bytes and measured associations retain their original source lineage.
Saved run overrides are applied explicitly after source admission; normal
upstream receiver operations use channel observations through the existing engine.

`original_document` returns exact complete original bytes. `to_json()` emits
schema 3 without changing embedded original document strings, inputs or settings.
It returns an owned string and opens no destination. Callers own safe file writes,
destination selection and dirty-state changes. Live controls, RNG state and
simulation results are not saved into a project.

The complete document limit is 144 MiB. Downstream embedded originals are limited
to 16 MiB each and 96 MiB together; the upstream configuration/measured input has
its own 16 MiB admission limit. A configuration’s optional original document
separately obeys that same input-owner limit; original-input totals count the
actual original text, while the outer serialized limit covers both strings. `Project.collection_info` checks at most two
distinct directions, 288 MiB of original serialized project bytes and 96 MiB of
combined original input storage. Downstream accounting includes dormant and
unselected originals. Upstream accounting includes its original input document
plus every embedded captured source once. Runtime and retained results have their
own direction-specific budgets. Collection admission does not start simulations.

A legacy document near the complete-file ceiling remains readable even if adding
the schema-3 wrapper would exceed the export ceiling. Export fails without
truncating or modifying that original.

Qt opens a direction-specific file in its owning tab. See the
[schema and ownership design](../../development/features/unified-qt-workbench/design.md#uiu-api-05-direction-aware-public-project-admission),
[operation matrix](../../development/features/high-level-api/compatibility-matrix.md)
and [standalone Rust reference](../../../examples/api/rust/run_project.rs).

[Run the full-width upstream experiment from a standalone Rust or installed Python application](third-party-upstream.md) covers both programmatic configuration and loading a saved workbench.

## Upstream checked IUCs

Executable upstream projects can carry an optional `contents.iuc_run_selection`.
`checked_mask` is a 16-bit mask indexed by IUC code. For example, 8704 selects
IUC 9 and IUC 13. `payload_scope` is `per_iuc` or `shared_total`. `policy`
stores the original allocation or exact payload request. The ordinary
`options.execution_policy` remains the single-run policy for the saved transmitting IUC.
An absent selection opens with every available IUC checked and per-IUC payload.
For example, this saved selection requests 51 bits for IUC 9 and 50 bits for IUC 13.

```json
{
  "checked_mask": 8704,
  "payload_scope": "shared_total",
  "policy": { "mode": "payload", "requested_bits": 101 }
}
```

The desktop sequences the checked IUCs. Rust and Python
`Project.upstream_simulation` consumers open the saved scheduled IUC as one session.

## Combined Workbench

Open the [paired example](../../../examples/workbench/combined/ds-us-full-workbench.merlin.json) with **File → Open**. Both tabs receive a configured session. Start either direction from its tab. Downstream verification is in PRBS-RX. Upstream results are in CMTS Receiver → IUC Performance. Change the transmitting IUC in upstream Simulation Setup.

Use **File → Save Combined Workbench As…** to create a pair from two configured tabs. While a pair is attached, **Save** and **Save As** write both directions. **Export Active Direction As…** writes a standalone copy and leaves the pair's edit status intact. An edit in either tab makes the pair dirty. Opening an individual file while attached replaces that member. File → New creates a blank project in the selected tab and restores independent Save behavior. Opening a combined file prepares both members before asking whether to replace edited sessions. Cancel preserves the current sessions. Opening the saved pair starts with fresh receiver and comparison history.

Schema 5 has four required keys. `application` is `MERLIN`, `project_type` is `combined`, and `schema_version` is the integer 5. The `projects` object has exactly two keys, `downstream` and `upstream`. Each value is the complete original UTF-8 JSON document encoded as a JSON string. This preserves the member's whitespace, embedded measurements, and provenance. Each member uses its own project schema. Unchanged members retain their exact bytes on Save. The pair's content identity is the lower-case hex SHA-256 of the downstream and upstream binary SHA-256 digests concatenated in that order.

The complete combined file, including JSON escaping, is limited to 288 MiB. The per-project and aggregate original-input limits above also apply. Duplicate directions, malformed members, or insufficient resources reject the pair. Private updater recovery also preserves the attached combined destination and dirty state. Execution still uses one shared active slot.

### Installed Python

```python
from merlin.common import CombinedProject

pair = CombinedProject.from_file("examples/workbench/combined/ds-us-full-workbench.merlin.json")
downstream = pair.downstream.downstream_plan().request(0).run().report()
upstream = pair.upstream.upstream_simulation().run().iuc_performance(0, 1)
assert CombinedProject.from_bytes(pair.to_json().encode()).identity == pair.identity
```

### Rust

```rust
use merlin::common::{CombinedProject, ProjectDirection};

let pair = CombinedProject::from_file("examples/workbench/combined/ds-us-full-workbench.merlin.json")?;
let downstream = pair.component(ProjectDirection::Downstream).downstream_plan()?;
let upstream = pair.component(ProjectDirection::Upstream).upstream_simulation()?;
let serialized = pair.to_json()?;
```

## Downstream CMTS wizard fields

In a downstream editor document, `transmission` holds channel timing and numerology.
`sections.profile` holds the selected `profile_id`, the embedded modulation-profile
PNM in `file`, and an optional `cmts_design` recipe for editing synthetic profiles.
For a runnable schema-3 project, first parse the JSON **string** at
`contents.workbench`. For a schema-5 pair, open the `projects.downstream`
member first. A captured profile or an older file may omit the recipe entirely.
Open preserves the original capture and identity.

The sibling `transmission` object stores `occupied_bandwidth_hz` as integer Hz,
`subcarrier_spacing` as the JSON string `"25000"` or `"50000"`,
`cyclic_prefix_samples` and `roll_off_samples` as integer sample counts, and
`time_interleaver_depth` as an integer branch count. Display units such as MHz
affect only the editor. `sections.profile.file` contains `name`, `byte_length`, `sha256` and `base64`. On Open, Rust verifies the
embedded PNM against the saved design and selected profile.

Here is a complete example of the **value of** `sections.profile.cmts_design`
for one synthetic 256-QAM profile. The address and timestamp illustrate one
assigned identity. Save/Open reuses the exact saved values.

```json
{
  "zero_hz": 400000000,
  "channel_id": 1,
  "mac_address": [2, 0, 0, 0, 0, 1],
  "epoch": 1796774400,
  "profile_id": 0,
  "plc_reference": "first_carrier",
  "plc_hz": null,
  "coverage": null,
  "exclusions": [],
  "excluded_centers_hz": [],
  "base": "Qam256",
  "spans": [],
  "pilot_density": null,
  "origins": {"mac_address": "Derived", "epoch": "Derived"}
}
```

| Recipe fields | Wire representation and meaning |
| --- | --- |
| `zero_hz`, `channel_id` | Integer physical bin-zero frequency in Hz and integer downstream channel ID. |
| `mac_address`, `epoch` | Six integer octets in transmission order and unsigned Unix seconds. A new manual wizard draft generates a locally administered unicast MAC and reads the workstation clock once. Using a measured grid copies both values from that capture. |
| `plc_reference`, `plc_hz` | `first_carrier` or `group_center`, and an integer frequency in Hz. An absent or null frequency uses Rust's placement suggestion. |
| `coverage` | Absent or null derives the grid from the channel. A measured grid records `zero_frequency_hz`, `first_subcarrier_index`, `spacing_hz` and `sample_count`. |
| `exclusions`, `excluded_centers_hz` | Arrays of half-open `{start_hz, end_hz}` carrier-center bands and individual integer carrier centers in Hz. Empty arrays add no exclusions. |
| `profile_id`, `base`, `spans` | Selected integer profile ID, modulation enum such as `Qam256`, and an array of overrides. Each override contains `band` with the same half-open bounds, `modulation` and `label`. Optional `skip_modulation` is the second QAM enum (for example `Qam1024`). When present, `modulation` is MainModulation at the first range center and every second physical position thereafter. SkipModulation occupies the intervening data positions. Omitted or null preserves continuous loading. An empty array uses the base modulation throughout eligible data carriers. |
| `other_profiles` | Optional array of up to seven additional profiles on this channel, each with `profile_id`, `base`, `spans` and optional `origins`. Absence means only the selected profile. IDs must be distinct. |
| `pilot_density`, `origins` | Absent or null density selects the pilot generator default. The optional origins map records `Explicit`, `Derived` or `Defaulted` by snake-case setting name. Missing entries use the application default origin. |

Existing recipes retain their address, including a historical all-zero value.
The wizard's transmitter check explains how to correct such a synthetic draft.
An imported measurement keeps its delivered identity and bytes. Checks and
calculated timing, bandwidth and readiness are transient. Apply accepts the
draft and File → Save writes it. The [wizard walkthrough](../workbench-configuration.md#build-a-downstream-profile-without-a-capture)
shows the corresponding controls.


For a headless check, Rust exposes `CmtsDesign::check_channel_plan` and
`CmtsDesign::check_transmitter`. In Python, pass the UTF-8 recipe bytes to
`TransmissionConfiguration.check_cmts_channel` or `check_cmts_transmitter`.
These operations validate the draft without advancing the source.
