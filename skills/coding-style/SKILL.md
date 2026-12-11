---
name: coding-style
description: Apply MERLIN coding conventions when writing or reviewing project-owned code, including strict Python typing, Rust domain types, public-function documentation, multiline branches and SPDX headers.
---

# MERLIN coding style

For architecture/requirements/task links and a path/symbol-level semantic reuse
audit, apply [development-workflow](../development-workflow/SKILL.md). Existing
module responsibilities and all conventions below remain authoritative.

Use documented public Rust APIs, meaningful domain types and pinned local PHY evidence.
All signal processing and FEC algorithms are Rust. Do not introduce native DSP
or codec libraries through FFI. The native Qt layer only presents results.

## Source responsibility boundaries

Follow docs/architecture.md: codec modules own encoding/decoding; scenario owns
observations and association; profile owns candidate evaluation; signal_processing
owns numerical algorithms; simulation owns source, lifecycle and results. Keep
CLI startup, argument parsing, commands and JSON I/O separate. Keep root modules
focused on wiring and exports. Preserve established imports through re-exports
when moving an API; do not keep duplicate implementations or empty placeholders.

## Ongoing development workspace

Use `docs/development/features/<feature>/` for tracked plans, implementation
notes and validation summaries. Link new feature records from
`docs/development/features/README.md`. Keep private specs/captures and generated
results/logs under ignored `docs/development/local/<feature>/`. Do not recreate
a separate root `development/` folder. Link public documentation only to tracked
files; describe local-only evidence as paths rather than broken GitHub links.
Historical notes must distinguish their original stage status from the current
architecture and checklist. Maintained user guides stay under `docs/user/`.

## Per-task design records

For every implementation task, create or update a tracked
`docs/development/features/<feature>/design.md` before implementation and maintain
it as the work changes. Identify the checklist task ID, purpose, chosen approach
and reasons, owning modules, inputs/outputs, state/lifecycle, test points and
validation. Include a Mermaid flow where it clarifies the component, plus math
and pinned specification evidence when applicable. Keep small tasks concise.

Closely related tasks may share one design document, but each task needs its own
ID-labeled section so the user can see what was done. Link the design from the
feature index and relevant checklist items; link user guides and implementation
results rather than duplicating them. At completion, reconcile the design with
the actual code and tests and clearly label deferred/unimplemented behavior.
Review these links and the final design before supplying a commit message.
Existing records named architecture.md or plan.md can remain linked historical
references; do not rename or duplicate the entire archive to satisfy this rule.

In MERLIN-authored documentation, use “simulation” for engine state, runs and
results, “signal processing” for DSP stages/core ownership, and “numerical” for
calculations, accuracy and quantitative checks. Preserve code identifiers,
canonical skill paths and quoted specification titles.

## Per-model and module user guides

Each substantive simulation model or processing module must have its own user
page explaining its design under `docs/user/<feature>/`. Keep a feature index
linking those pages; do not grow one undifferentiated guide for every component.
For simulation components, use `docs/user/simulation/` as the starting example.

Explain purpose, responsibility, inputs/outputs in plain language, state and
lifecycle, links to adjacent stages, current support and remaining gaps. Include
a Mermaid data-flow or state diagram for each component, distinguishing existing
paths from planned integration. Add equations where they clarify the model.

Keep these user guides focused on how the component works. Do not turn them into
API catalogs or duplicate method signatures/parameter lists. Source rustdoc and
`docs/reference/public-api.md` own API details. Link to existing stage math and
examples rather than copying them. Update the relevant page/index alongside model
changes and verify links/diagrams against the actual code and architecture.

### Equations in GitHub Markdown

Use `$...$` for inline math. For a displayed equation, put `$$` on its own
line before and after the expression, or use a fenced `math` block. GitHub
can display `\[...\]` as literal text even when an editor typesets it.
Prefer a fenced `math` block when Markdown consumes TeX backslashes, such
as a matrix row separator or the braces around a set.
Use supported notation that preserves the calculation. For example, GitHub
rejects `\operatorname{mean}`. Write the arithmetic mean as a sum divided by
the observation count and define which observations are included.
[Worked example](../../docs/user/receiver-estimation/mce.md#decoder-reliability) ·
[GitHub math syntax](https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/writing-mathematical-expressions).

Check each changed expression in the intended renderer. Inspect the typeset
output for the expected indices, grouping and fractions, raw LaTeX or an error
banner. GitHub can emit a math element before it checks the macros inside it.
Record which renderer you checked. If only a local preview was available,
leave GitHub rendering unverified until the published page can be checked.

## Workbench user documentation and dark visuals

Every workbench (WB) UI or graphic change must include a new or updated user
guide under `docs/user/`, linked from `docs/user/workbench.md` when separate.
Explain the changed controls, interaction and visible results; distinguish
planned behavior from implemented behavior. Update existing pages rather than
creating duplicate guides for small changes.

Keep workbench documentation screenshots, diagrams and illustrative graphics in
the dark theme. For implemented visual changes, capture the actual Qt UI on the
VM and update the affected user-guide images. Label design mockups as planned;
never present them as runtime evidence. Documentation-only planning changes do
not require a Qt rebuild or a fabricated screenshot. Preserve the application's
existing light-theme support unless the user requests a behavior change.

## Signal-processing stage modules and test points

Give each distinct processing stage a focused Rust module and a directly testable
typed input/output API. Stateful stages own explicit state; stateless algorithms
can remain functions. Keep runners as composition, not a place to hide stage math.
Expose intermediate results at stage boundaries so callers and optional observers
can inspect data without duplicating algorithms, printing inside DSP code or
accessing mutable internals. Keep test-point metadata explicit about units,
normalization, source/channel phase, shape and startup/drain validity; bound
optional snapshots and prove observation preserves simulation behavior.

When the user says "next", select the next unfinished checklist/architecture
item in dependency order. Report the active item ID and name in progress updates
when moving between steps, including resumed prerequisite work.
Name checklist IDs for their owning component/work area, such as PLC-01,
WAVE-TX-01, WAVE-RX-01 or RX-CONFIG-01, with stable local numbering. Avoid temporary NEXT
prefixes; completion or reprioritization does not rename an existing ID. Update
all maintained references when an explicit ID rename is requested.
Introduce the function as Channel Estimation (CH-EST) in the architecture,
checklist and plans; expand Receiver Channel Estimation (CH-EST-RX) or
Transmitter Channel Estimation (CH-EST-TX) at the directional work area.
For channel-estimation work, use CH-EST-RX for receiver estimation and
CH-EST-TX for transmitter-side estimation work. Include direction in checklist
IDs, plan references and progress messages; avoid an ambiguous EST prefix.
For waveform work, use WAVE-TX for transmission, WAVE-RX for reception,
WAVE-CH for the connecting channel and WAVE-QA for cross-direction validation.
Document direction, reference plane and configuration ownership in each guide
and progress update; shared numerical primitives retain one implementation.
Group checklist work under separate component headings with its relevant user
guide; avoid catch-all sections that mix unrelated models or processing stages.

Follow docs/architecture.md and update docs/development/checklist.md when adding
or completing a stage. Clearly distinguish planned common instrumentation from
existing direct outputs. Record missing boundaries in composite stages and preserve
existing APIs when exposing them; do not perform unrelated rewrites or create
empty placeholder modules to satisfy a planned directory tree.

## Member and module order

Place constants and type declarations before implementation blocks. Within an
inherent Rust impl, place constructors first, then public operations and private
helpers, keeping related operations together. Keep trait implementations cohesive
and each banner/attribute with its declaration. Do not alter visibility or behavior
just to satisfy ordering. Preserve initialization and execution order.

## Public function banners

Every explicitly declared public function, associated function, constructor-like
function and method must have a multiline documentation banner immediately above
its attributes or declaration. Include public trait methods and trait implementations,
accessors, overrides and entry points. Document public types and their fields where
needed; do not generate accessors solely to attach documentation.

For Rust, use `///` rustdoc containing:

- A clear summary and purpose.
- Caller-visible behavior: preconditions, side effects, state changes, threading,
  ownership and borrowing lifetimes where material.
- `# Arguments` describing every parameter/type parameter, units and constraints.
- `# Returns` describing results, empty values, None and borrowed data.
- `# Errors` describing intentional Result failures and triggers.
- `# Panics` only when caller-visible panics are possible; never invent guarantees.

Omit sections that do not apply. Use equivalent multiline JSDoc/TSDoc for exported
TypeScript functions, [Python docstrings](#mandatory-python-docstrings), and comment banners
for script entry points/reusable shell functions. A one-line comment, repeated
method name or bare inherited-doc reference is not a complete banner.

```rust
/// Decodes an RxMER capture while borrowing the supplied bytes.
///
/// # Arguments
/// * `bytes` - Complete capture bytes, retained by the caller for the result's lifetime.
/// * `limits` - Application sample-count policy, not a protocol limit.
///
/// # Returns
/// A typed capture exposing unchanged samples and shared header access.
///
/// # Errors
/// Returns a field/offset diagnostic for unsupported versions, truncated input,
/// inconsistent lengths or exceeded resource limits.
```

Keep banners consistent with actual signatures and behavior. In particular,
missing samples are not zeros and file-format versions are not DOCSIS versions.

## Regular-expression documentation

When adding/changing a regex, comment directly above its declaration or inline
use. Explain extraction/validation intent, a synthetic input and expected output,
consumed capture groups, whole-input versus substring behavior, flags,
preprocessing, empty values and excluded delimiters where relevant. Distinguish
extraction from validation. Update the example when behavior changes; comment-only
changes do not require new tests.

## Conditional statements

Put if/else bodies on separate lines with normal language block syntax, including
guards, returns, errors and branches inside closures. Use braces in Rust and
TypeScript. Do not replace branches with ternaries or short-circuit expressions
just to evade this rule. Keep match arms readable; do not change control flow
merely for formatting.

## Primitive representation and readable domain types

Use native Rust primitives as the underlying representation. As features are
added or APIs are modified, define meaningful domain types for values whose
purpose would otherwise be unclear, especially public fields and parameters.
Examples include MacAddress, ChannelId, FrequencyHz, SubcarrierIdx
and SimulationSeed. Type aliases, structs and enums use UpperCamelCase
(PascalCase), such as `MacAddress`, not `macAddress` or `MAC_ADDRESS`. Fields
and variables remain snake_case, such as `mac_address`. Reuse `MacAddress` for
six-octet MAC values; do not replace unrelated byte arrays merely because they
have the same length.
Do not rename primitives solely by width (such as UInt8); name their meaning.

Before adding a field, search the [shared DSP types](../../crates/dsp/src/types/mod.rs),
[shared contracts](../../crates/phy-api/src/types.rs) and the
[downstream](../../crates/ofdm/src/types/mod.rs) and [upstream](../../crates/ofdma/src/types/mod.rs)
type owners. Check the physical meaning, population, width and admission rules. Preserve consumer metadata widths without introducing a PNM
binary parser dependency into the toolkit.
FrequencyHz is u32 for stored and calculated Hz; use checked arithmetic and
report overflow rather than silently wrapping or introducing a wider public type.
Python NewType gives static identity separation; Rust aliases do not. Use a Rust
newtype if that separation is required, and document the distinction.

Choose the lightest appropriate representation:

- A type alias such as `pub type ChannelId = u8;` improves readability when
  interchangeability is intentional. It does not enforce identity or validation.
- A newtype such as `pub struct FrequencyHz(u32);` is appropriate when mixing
  units/identifiers must be prevented or construction must enforce invariants.
- A struct such as FrequencyGrid groups related metadata with named fields.

Define scientific quantities, counts, identifiers and coordinate planes in private and public Rust declarations with named domain types. Each domain alias, newtype, struct and enum requires a one-line `///` definition above its declaration (outer attributes may follow it). Explain what the value represents in plain language. Include units or reference plane where applicable. For a sum, identify the inputs and what one observation contributes. Add further Rustdoc paragraphs when necessary. A definition that repeats the name is insufficient.

Give each meaning one authoritative owner. Both PHYs use `crates/dsp/src/types/` for shared numerical vocabulary. Keep format-specific decoded types in their existing directional owners, and presentation coordinates in Qt. Import or re-export the owner's type. Choose distinct newtypes for operands whose accidental interchange changes a calculation, such as squared reference I/Q and squared I/Q error. Keep public wire widths, error states and existing Rust call sites compatible at conversion boundaries. Ordinary collection offsets, raw wire bytes and UI widget indices can use their native representation.

Run `python3 tools/validation/rust_domain_types.py` over the whole checkout.
It checks the presence of a definition on declared types and macro templates.
Reviewers check the meaning, unit, population, owner and actual reuse. Apply this
rule to public, internal, test, tool, example and binding code. Use the existing
external ABI for foreign types and preserve pinned source provenance.

## Strict Python domain types

Apply this rule to first-party Python packages, stubs, scripts, tools, examples,
tests and authored generators. Annotate parameters and return values, including
`__init__` and properties. Python infers `self` and `cls`. Use built-in generics
and `T | None` unions that work on the supported Python floor. Isolate unavoidable
`Any` at the specific dynamic boundary, explain why it is necessary, and narrow
the value before it reaches a typed caller.

- Use `T` when the value is always present. Use `T | None` only when the
  implementation accepts or produces a distinct state. Name that state in the
  owning docstring or field documentation, for example “omitting the requested
  bandwidth selects the analyzer default.” Keep `-> None` on commands and
  constructors that return no value. Model an omitted record key separately
  from a key whose value can be null.
- Keep public signatures, nested records and reusable aliases free of `Any`.
  Accept unknown input as `object` and validate it, or describe the known
  shape with a typed record or protocol. If a dependency forces a dynamic
  value, document the reason at the adapter and narrow it before returning.
- For example, annotate a complex sample clock as `sample_rate_hz: SampleRateHz`.
  Define its unit once in `merlin.types`. A carrier center and a requested
  analyzer bandwidth each have their own type even though all three use integers.

- **Limit primitive annotations throughout first-party Python.** Before using
  `int`, `float`, `str` or `bool`, check whether the value carries a unit,
  identity, count of a specific population, finite choice or distinct state.
  Reuse its named type on parameters, returns and stored fields. For example,
  use the native `FrequencyHz` where an API accepts a frequency object and
  `CarrierFrequencyHz` for a carrier center delivered as an integer.
  Use a string-backed enum for a finite selection with string wire values
  (for example `SpectrumWindow.HANN`). Preserve the existing serialized
  strings. A local loop index, ordinary free text or a true/false predicate
  can keep its primitive type when it fully describes the value.
- Apply the same rule inside collections. Name the smallest meaningful item,
  then compose named groups from it. For example, a QAM grid contains decision
  segments, each segment has two endpoints, and each endpoint carries I then Q.
  Record element order, fixed length, units or reference plane at the owning
  definition. Preserve the concrete list, tuple or dictionary the caller receives.
  A single alias around an anonymous three-level list still hides what its
  inner levels mean. The source audit checks directly nested lists, including
  a list of lists whose innermost element already has a name. Review
  heterogeneous records and other containers for the same issue.
- **Name the meaning.** Give each domain declaration a one-line definition in
  plain language. Use a comment immediately above a type assignment or a docstring
  on a class. Include units, ownership, population or the contribution of one
  observation when these determine how the value can be used.
- **Choose the type by what callers can exchange.** Use `NewType` for distinct
  identities or quantities with the same runtime representation. Use `TypeAlias`
  for reusable container shapes. Use an enum for finite API selections and
  `Literal` for the finite raw values delivered in dictionaries or on the wire.
  Use ordinary primitives where the built-in meaning is sufficient.
  Native constructors and Rust admission checks still enforce runtime bounds.
- **Reuse one owner.** Follow the [Python type ownership map](../../docs/architecture.md#python-domain-types)
  for shared package contracts. Check existing native wrappers before creating a
  type. Keep private or tool-specific definitions with their owning module.
  Re-export an existing definition when a compatibility path is needed.
- **Describe what the caller receives.** For an existing fixed-key dictionary,
  use `TypedDict` with the actual keys and nested types. Distinguish a required
  key whose value may be `None` from a key that may be absent. A genuinely
  variable-key mapping can use `dict[K, V]`. Keep tuple order, concrete accepted
  containers, mutability and available result states faithful to the native API.
  Verify property setters against the implementation. Type-check at least one
  legal write and one rejected write when a native request is mutable.
- **Verify both interfaces.** Type-check a valid consumer and a negative example
  with the expected diagnostic. For public bindings also import the advertised
  names from the installed wheel and exercise the native operation. Verify any
  existing unannotated caller that relies on ordinary integers, tuples or dicts.

For example, an IUC history key has two integer components with different owners:

```python
from typing import NewType, TypeAlias

# Identifies the application session that owns a simulation run.
SessionId = NewType("SessionId", int)
# Identifies one execution within its owning application session.
RunToken = NewType("RunToken", int)
# Selects one retained report by session first and execution second.
HistoryKey: TypeAlias = tuple[SessionId, RunToken]
```

Use the inferred pair from `history.entries()` in the positive test. Swap its
two components in the negative test. This checks a distinction that ordinary
`int` annotations cannot express. The [IUC adoption task](../../docs/development/checklist.md#task-py-types-01)
tracks its implementation.

## Mandatory Python docstrings

Give every first-party Python implementation module, class, function and method
its own docstring. This includes scripts, examples, tests, private and nested
helpers, async functions, explicit constructors and property accessors. Place a
triple-quoted string as the first statement of the relevant body. Start with one
sentence that explains its purpose. A private helper can use just that sentence.
For a test, name the behavior or invariant the case verifies.

For public callables, describe parameters, units and valid ranges, return values
(including `None`), ownership, state changes and raised exceptions when applicable.
Use `Args:`, `Returns:`, `Yields:` or `Raises:` for the sections the caller needs.
For a property, explain what its value measures. For a class, explain what an
instance represents. For example, the history entry lookup should explain which
session and execution identify the report, that the caller owns the returned
snapshot, and that an unknown key raises the upstream API error.

For PyO3 exports, write the Python-facing docstring on the Rust binding that
creates the object. Document native construction on the class when that is
where Python exposes constructor help. Keep signature-only stubs aligned with
that owner. A re-export uses the original object's docstring. An assignment
such as `HistoryKey: TypeAlias = tuple[SessionId, RunToken]` has no declaration
body. Give it the one-line source comment specified in [strict Python domain types](#strict-python-domain-types).

Check implementation owners with Pylint's `missing-module-docstring`,
`missing-class-docstring` and `missing-function-docstring` messages. These
checks apply to declarations with bodies. Review a named quantity's definition
and check public native help separately so callers can discover its units.

Run `python3 tools/validation/python_style.py --since HEAD` before saving a focused change. For a branch use the pre-change revision. The [source audit](../../tools/validation/python_style.py) compares findings by declaration, including untracked first-party files. Use `--inventory --summary` to report outstanding repository-wide work. Pre-push validation and CI check all first-party annotations and docstrings with `python3 tools/validation/python_style.py --summary`. This structural check complements strict consumer type checking and installed-wheel tests.

For public API changes, install the [checker requirements](../../tools/python/typing-requirements.txt)
in the development virtual environment and run `python -m mypy --config-file tools/python/mypy-public.ini`
from the checkout root. Also check consumer examples against the installed wheel
with the source import path cleared. Exercise the affected native result shapes
and Python-facing help through that wheel. Run strict checks for changed tools
in their own import context.

During adoption, use `ast.get_docstring` on authored implementation declarations
to check for missing or blank text. Inspect the installed public object's own
`__doc__` and how `help()` presents it. Review substance against the implemented
behavior, including units and exceptions. A repeated symbol name or inherited
generic help does not explain a MERLIN operation.

## Descriptive identifiers and lifetime names

Use meaningful names for variables, parameters, generic parameters and Rust
lifetimes. Avoid single-letter names unless they are obvious in a tiny local
operation, such as a simple loop counter `i`. The exception is not a default
for parser fields, buffers, closures, public APIs or lifetimes.

Name lifetimes for the borrow they describe: `'input` for capture bytes and
`'session` for session-owned borrows, rather than `'a` or `'b`. Keep anonymous
`'_` where no explicit relationship needs a name; it is lifetime inference,
not an opaque variable name. Prefer `BYTE_COUNT` to const generic `N`,
`formatter` to `f`, and `capture_bytes` to `b`. Keep docs and examples aligned
with renamed parameters. Do not rename identifiers in preserved upstream
fixtures/reference sources or generated files.

## Descriptive names and domain types

Name values for domain meaning, including units and bounds where relevant:
`data_length_bytes`, `subcarrier_spacing_khz`, `source_end_exclusive`, and
`captures_by_channel`. Distinguish byte offsets, subcarrier indices, capture IDs,
transaction IDs, protocol applicability and file-format versions.
Use domain types when they prevent mixing unrelated identities. Do not wrap every
counter or text string. Do not create closed enums for extensible domains without
an explicit unknown/unsupported path.

Represent a closed set of mutually exclusive domain choices with one authoritative
enum. Give each persisted variant a stable, documented wire name independent of
display text, translation and declaration order. Document the exact JSON field
path, allowed values, defaults for older files, variant-specific parameters,
validation errors and representative round trips. Test every variant, missing
fields, invalid values and the behavior of existing consumers.

## Simulation ownership and named constants

Verify protocol constants against the applicable pinned PHY or OSSI source.
Do not promote PyPNM behavior to normative requirements or change its checkout.
Keep reusable unit conversions in types::units. Format-specific offsets and
signatures belong to the consuming PNM parser, not this toolkit.

Name mode dimensions, generator parameters, permutations, decoder settings and
application limits. Keep application safety limits distinct from protocol limits.
Centralize definitions only when semantics actually match. Equal numeric values
with different purposes need separate names, owners and rationale; a retained-frame
budget and a Welch-average budget are separate policies even when both are three.
Document intentional relationships and derive from authoritative domain owners
instead of tying independent settings together. Audit changed production code,
defaults, examples and tests for unexplained literals; keep independent expected
vectors independent of implementation constants and label their fixture meaning.
Mathematical zeroes and tiny obvious loop origins need no artificial constants.

Put genuinely shared Rust definitions in a common constants module, grouped by
domain and purpose. Keep generic numerical/physical definitions in the shared
leaf and direction-specific policies in their directional owner. Re-export an
existing definition when needed; do not duplicate it or create cross-PHY/facade
dependencies. Equal-valued independent policies retain separate names.

Define domain limits at their authoritative owner before using them in range
checks. Name each endpoint with meaning and units, document inclusive/exclusive
semantics and finite-value handling, and distinguish physical/protocol constraints,
application policy and defaults. Signed or floating-point validation ranges need
explicit bounds just as byte/count limits do. Preserve existing endpoints and
errors when replacing literals; adapters reuse the same domain owner rather than
copying its bounds. Do not infer shared limits from equal numbers.

Opaque literals in decimal, hexadecimal or binary need either a purpose-specific
name or an adjacent explanation of their bits, units, origin and reason. For an
all-ones seed, distinguish register width, valid seed range, selected default and
sequence period. An isolated well-explained literal is acceptable; a repeated
shared meaning needs one authoritative definition. File-fill and noise seeds do
not inherit a continuous-source default solely because their numbers match.
Keep independent test anchors literal and explained so tests can detect an
incorrect production constant.

Use focused snake_case Rust modules and UpperCamelCase types. Signal-processing code
must not depend on Qt, a transport or application state. Simulation crates forbid
unsafe code; keep codecs and DSP in Rust and preserve upstream notices.

## JSON contracts and calculation ownership

Implement measurement JSON changes in the Rust parser serializer or a shared
Rust serialization/analysis helper. CLI and desktop exports must use that same
contract; do not add, rename or calculate measurement fields in Qt/QML
or CLI-specific post-processing. Reuse the existing analysis before adding a
second calculation. All measurement math, derived rates, unit conversions and
simulation aggregation belong in Rust; UI code presents the supplied values.
Transient selection and layout arithmetic remain UI concerns.

For JSON changes, verify both core serialization and actual CLI output, keep
unavailable values explicit, and regenerate the linked JSON examples. Expose
Rust-derived metadata to UI components rather than reading values back from
exported JSON or recomputing them for chips/tables.

## Workbench configuration persistence

Every accepted block setting that affects the simulation must be part of the
versioned WB JSON contract. Adding a UI control is not complete until Save,
Save As and Open round-trip its accepted value through the same Rust-owned model
used to prepare a run. Do not leave simulation parameters only in QML state or
maintain separate saved and execution defaults. Cancelled/unapplied drafts,
results, calculated instrument readings and transient zoom/tap selections are
not accepted configuration.

For Channel Simulator changes, persist launch-amplifier gain, receiver-side
attenuation, tilt mode/value, additional cable model/length/unit and any exposed
power calibration, level target or reference-band/unit choices. Preserve existing
RxMER/channel-estimate originals, provenance and playback options. Defaults for
new or explicitly supported older workbenches are0 dB gain,0 dB attenuation and
Tilt Off; they must not require an extra acceptance step. Do not silently reset
existing accepted tilt/cable settings during migration.

Version the affected section when its contract changes. Rust validates finite
values, units, ranges and supported versions before atomically adopting the
whole workbench; failed loads preserve current state. Never discard unknown
settings to appear compatible. Use an explicit migration for supported old
versions and reject unsupported versions. Cover nondefault round trips, legacy
defaults, malformed/versioned input rejection and restored run-request values
with scoped tests. Update architecture, task design, checklist and user guide
alongside the implementation; keep planned persistence explicitly pending.

## Main WB run configuration

Keep run-wide duration, budget, noise seed and captured profile-ID checkboxes in
Configure WB beside Start. Keep correction mode and decoder iterations in Receiver.
Enable Configure WB only after File New, a successful first Save, Open or update recovery;
keep it disabled during a simulation. Partial input setup may be configured/saved,
but Start requires all-green inputs and at least one compatible selected profile.
Preserve the other dialog's accepted fields when applying either editor. Save/Open
and recovery use the same validated profile-ID list; preserve legacy all/applied
semantics explicitly rather than silently changing an opened WB's run selection.

<a id="reusing-the-pnm-viewer-qt-framework"></a>

## Reusing the RAVEN Qt framework

Use **RAVEN** for the project name and `PyPNMApps/raven` for repository links.
Use **RAVEN contributors** for that group's attribution in maintained headers
and package notices. MERLIN and PyPNM keep their own names and credits.
Preserve upstream copyright holders, license texts and literal source identifiers
in historical evidence.

For MERLIN UI work, inspect its existing shell, theme, dialogs, navigation,
adapters and build patterns before rebuilding equivalent infrastructure.
Authorized read-only inspection of another source repository may inform a new
reuse decision; it must not become a setup, build, test or runtime prerequisite.
Adapt approved components and their required notices into MERLIN. Do not modify,
build or run services in a reference repository as part of that inspection.
Keep MERLIN standalone: no dependency on a viewer checkout, no viewer
capture workflows, and no transfer of simulation/DSP/FEC ownership out of Rust.

The user accepted GPL reuse for the Qt application. Preserve GPL-3.0-only on
copied viewer desktop/UI code, original copyrights, third-party licenses and
applicable NOTICE content; do not relabel copied code Apache-2.0. Use GPL-3.0-only
for the MERLIN Qt application incorporating it. Independent signal-processing libraries
and project-owned development tooling remain Apache-2.0. Inspect each selected
file's actual license before copying, and record source path, revision and local
adaptations in the UI design record. Reuse is planned until inspected and tested.

## Qt iteration and retained build artifacts

For UI-only iterations, build/check the Qt adapter and run relevant presentation
checks. Do not compile/test the non-Qt workspace every time; expand validation
only for affected shared/signal-processing code, dependencies or integration contracts.
This does not weaken required push/release gates. Preserve Cargo target outputs,
dependency caches and stable build settings so Cargo reuses unchanged compiled
code for linking. Avoid routine cargo clean or output deletion. Leave a built
Qt executable matching the current UI at handoff. Changed modules still require
compilation and the executable may need relinking; never reuse stale artifacts
as validation of changed code.

## Qt window and dialog organization

Apply [ui-design](../ui-design/SKILL.md) for simple labels and the shared
lower-right Apply then Cancel action row in draft editors.

Use the operating system's native file/folder picker for Open, Save and directory
selection. Do not use Qt Quick's fallback file browser, a Qt Widgets file dialog,
or a custom QML file explorer. Qt may invoke the native picker through its platform
integration, but must not silently fall back to a Qt-rendered browser. Verify the
native picker on the target VM; report unavailable platform integration clearly.
Application-owned editors such as OCD and DPD remain separate Qt dialogs.

Give each workbench window or dialog its own descriptively named QML file.
Keep the workbench responsible for composition and opening dialogs, rather than
embedding each editor implementation in it. Keep dialog-specific Rust adapters
in focused modules; share reusable controls and core models without duplication.
When adding, editing or removing a dialog, update its QML registration, callers,
tests and user guide together so it can be maintained independently.

Every MERLIN-owned popup dialog must use the shared `WorkbenchDialog` title
header with an upper-right circular X close control. Keep its existing footer
Close/Cancel/Apply buttons as well. X dismisses only that popup without applying
drafts, preserving its cancellation and cleanup behavior. Give the X an accessible
name, keyboard focus and theme-aware contrast. Native OS file pickers retain
their native controls; menus and dropdown lists are not popup dialogs.

## Qt feature and instrument folders

Keep `apps/qt/qml/Main.qml` as bootstrap; place other QML under responsibility
folders: `shell`, `shared`, `downstream` and `upstream`. Shared theme, components,
about and reusable instruments belong under `shared`; direction-specific inputs,
configuration and instruments remain under their direction. Group instruments by
spectrum, QAM, response, slicer, FEC, messages or stage inspection. Keep each window
in its own file, with its dedicated charts/controls nearby. Use `shared/components`
for controls shared across features; do not accumulate a new flat catch-all folder.

Keep Qt-facing instrument adapters under `apps/qt/src/downstream/instruments/`, with cohesive
TX/RX providers, channel TP routing and shared spectrum formatting. Align QML and Rust by feature and
responsibility where practical; do not force one-to-one directory mirroring or
split a shared provider merely to match chart names. Core algorithms remain in
the existing independent Rust libraries. Preserve established Rust module paths
with re-exports during moves, not duplicate code or empty forwarding files.
Pinned CXX-Qt0.7.3 requires all QObject bridge files for the same QML module to
share one directory: keep all QObject bridges together under `src/bridge/` and
import the relevant input models, simulation worker and instrument providers.
Do not move individual bridges into feature folders. Keep `main.rs` focused on
startup and module wiring. Group direction-specific input models, accepted state,
persistence and workers under `src/downstream/` or `src/upstream/`; shared retention,
presentation and recovery contracts under `src/shared/`; cross-direction actions
and routing under `src/shell/`; and local file/desktop integration under
`src/platform/`. Keep native interop headers with their platform implementation.
Persistence validates saved inputs through their Rust models, never through
QObject bridges. These folders organize the Qt adapter; core DSP stays separate.
Use canonical private module paths; retain compatibility re-exports only where
an established consumer requires them. Do not add one-file folders merely to
mirror QML, or split cohesive models based on line count alone.

For file moves, update build.rs registration, bridge paths, QML directory imports,
resource includes, tests and maintained source references together. Keep local
QML tests independent of Rust module registration. Leave no obsolete source copy;
verify all QML files are registered and run the scoped Qt checks/native build.
Document the source map in the Qt development guide. A folder reorganization
must preserve visible behavior and accepted state.

## UI symmetry, alignment and spacing

Apply visual symmetry, alignment and consistent spacing to MERLIN windows,
workbench diagrams, icons and mockups. Use a shared spacing scale/layout grid.
For consecutive signal-path elements of different sizes, keep equal **edge-to-edge
clearance** between visible icon/block boundaries; equal center distances alone
create uneven gaps. Size equivalent blocks and TP circles consistently, and
center the complete group within balanced outer margins.

Workbench diagrams should use the available dialog width with balanced edge
padding. Derive equal connector clearances from the remaining width after sizing
the blocks and symbols; avoid a fixed narrow drawing centered inside a much wider
window. A maximized VM window should provide more breathing room, not preserve
cramped fixed coordinates. Keep labels and controls readable at the supported
minimum size, with symmetric branch clearances as the window grows.

Align stage centers, TP centers and signal connectors on the same axis. Center
branch blocks and connectors on their owning stage; use equal branch lengths and
matching block dimensions for corresponding upper/lower inputs. Prefer straight
connections without elbows. Center captions/status text beneath their symbol's
visible bounding box, with consistent vertical separation and room for the text.
Preserve real functional differences; do not add controls or branches just to
make a diagram mirror perfectly.

Use shared layout geometry, not unrelated hand-tuned coordinates. For graphics,
calculate positions from common sizes/gaps. Inspect the rendered result for
unequal gaps, off-center lines, inconsistent padding, overlap and clipping; for
implemented Qt changes also check supported window sizes. The same rules apply
to future instrument windows and editors, not only the current channel diagram.

## Mixed QAM symbol roles

When a QAM view mixes symbol types, use contrasting role colors and a visible
legend. Data is green and NCP is red; these are role colors, not error indicators.
Use the shared theme's QAM colors so both
dark and light modes remain readable. Distinguish roles by marker shape as well
as color, and draw rare control symbols after data so overlap does not hide them.
Label filler separately; unknown/unavailable provenance must never be labeled
data or NCP. Derive roles from retained processing metadata, not I/Q coordinates,
constellation size or screen position. Preserve roles through existing Rust
transport APIs and keep role labels aligned during bounded display reduction.
Reuse these semantics in future mixed-role analyzers; separate single-role panels
do not need an artificial mixed-role legend.

## Structured binary and TLV inspectors

Present TLV breakdowns as an aligned folding tree grid rather than one full-width
button per record. Reuse `apps/qt/qml/shared/components/TlvTreeGrid.qml` for bounded tree JSON, with
Field/Value and Type/Length/Offset columns, indentation, disclosure controls,
Expand All/Collapse All and keyboard navigation. Preserve exact bytes and clear
absolute-offset semantics; decoded child fields are not automatically nested
TLVs. Packet/model changes reset selection and folding; switching to raw bytes
within the same packet can preserve them. Keep X and footer Close available.

Rust supplies names, interpretations, byte ranges and unsupported-value flags.
Keep supported-subset display metadata in `resources/registry/`; identify pinned
specification or implementation provenance and reuse core tables/types. Never
infer unknown TLV semantics in QML or label an incomplete registry comprehensive.
Use the same structured-inspection pattern in other views when their domain
models provide children; do not turn graph points into TLVs or rewrite unrelated
editors solely for visual consistency. Qt tree controls provide folding, not a
TLV decoder. On pinned Qt6.8 the shared JSON tree grid virtualizes visible rows;
a native TreeView requires a QAbstractItemModel and is not the current component.

## UI titles, navigation and About

Keep user-facing copy focused on the task. Do not mention Rust, Qt/QML, CXX-Qt,
adapters or implementation ownership in normal UI, About descriptions or
accessibility text. Preserve original legal notices and capture filenames.
Keep persistent footnotes only for actionable errors, missing/partial data,
display limits, import type/compatibility or essential measurement limitations.
Use short, conditional notes; put detailed explanations in guides or field help.
Do not show stale development status or repeat generic lifecycle assurances.

Use mouse-driven zoom for every UI feature that supports zoom: wheel/trackpad
over the plot zooms around the pointer, horizontal left-drag selects a range,
and a **Full Span** action restores the complete retained view. Do not add Zoom
In/Out or +/- buttons. Keep keyboard equivalents and hover readouts available.
Reuse `ChartNavigation.qml` for viewport gestures; Rust still owns samples,
decimation and analysis. Zoom must never start a simulation or alter accepted
inputs. Ignore empty/out-of-axes gestures and clear stale ranges on new inputs.

Use a standard top menu bar and conventional File labels Open, Save, Save As
with their standard shortcuts. Window/dialog title bars use initial capitals for
significant words; preserve acronyms and proper names (RxMER, DOCSIS, OFDM,
PRBS-TX, MERLIN). Do not apply title capitalization to ordinary descriptions.
About shows the active theme's application icon, compiled version, project link,
and matching Project on GitHub, Report Issue and Check For Updates actions.
Do not show license/acknowledgement lists or standalone wording in About.
Preserve bundled desktop/library licenses and NOTICE files in distributions.
Dropdown/menu labels never use ellipses; retain their actions and shortcuts. Light/dark icons share the same rounded
outer silhouette and transparent corners, following the approved outer border;
preserve interior artwork and use those assets consistently in desktop/side/About.

## Workbench readiness rules

Follow the canonical [block readiness rules](../../docs/architecture.md#workbench-block-readiness-rules)
when changing workbench blocks. Keep headings inside blocks, allowing a small
`CM PNM File: <OSSI type name>` footnote beneath the heading on PNM input cards.
Verify those names against the versioned OSSI reference and record provenance
in the task design. Do not reintroduce generic status subtitles. Use the shared
status stripe and palette, with tooltip/accessibility reasons. New readiness rules
belong in the architecture and owning task design/checklist, not scattered QML
conditions. Keep this skill as workflow guidance rather than a second rule table.
Numerical validation/outcomes come from Rust; selected filenames and application
defaults must not imply validated inputs or a complete block. Preserve accepted
state on rejected drafts. Update user docs and dark VM screenshots with changes.

## Development dependencies and decoder reuse

MERLIN is self-contained at the application source boundary. Setup, builds,
packaging, tests and runtime must not fetch another project repository or require
a sibling checkout, private source credential or warm Git dependency cache.
Use the reviewed decoder under `third-party/raven/pnm` through local Cargo paths.
Ordinary locked registry dependencies and pinned development toolchains remain
supported. Preserve imported source identity, original copyright/SPDX, full
licenses, notices and independent tests. Include local third-party dependencies
in package notices even when Cargo reports them as path dependencies. Validate
from an extracted clean source tree with empty caches and Git fetching disabled;
verify every shipped consumer and package independently. Reuse reference
repositories only as authorized read-only evidence, never as a delivery dependency.
New Ubuntu development prerequisites
belong in `scripts/install-development.sh` and `docs/development/setup.md`;
`install.sh --development` is the entry point. Validate safe check/dry-run modes
without installing system packages or discarding build caches.

## Consumer boundaries

Optional future presentation and Python adapters consume the same public Rust API.
The toolkit owns simulation computation and typed results. Keep library inputs independent of
QML, GUI controls, filesystem paths and HTTP. Preserve bounded work, cancellation
and partial-result semantics when refactoring.

## Rust logging and error ownership

Use the standard `log` facade in signal-processing libraries; the executable owns backend
initialization. The CLI uses `env_logger` under `src/logging/`, with stderr output,
default info and `RUST_LOG` module/level filters. Share the pinned facade through
workspace dependencies. Libraries must not install/replace a global logger, read
logging environment variables, create log files or force a consumer's log level.

- Log terminal command failures once at the application boundary using `error!`.
  Preserve returned errors and nonzero exit status even when logs are disabled.
  Log a separately suppressed failure, such as failed output cleanup, at its owner.
  Do not log-and-propagate the same error as error at every layer or log inside
  generic error constructors. Add scalar context where the operation is known.
- Use warn for degraded/partial operation such as runtime-budget exhaustion; info
  for command/run lifecycle; debug for input/CRC rejection, expected decoder
  non-convergence and optional per-codeword progress. Simulation failure counts
  stay in typed results; normal noisy-trial failures are not application errors.
- Keep messages concise with action and named scalar fields/units. Do not print
  arrays, LLRs, frame bytes, source captures, MAC addresses, credentials or full
  scenario/provenance objects. Do not add info/warn records in inner DSP loops.
- Reserve stdout for help/version or intentional data output. Do not use println
  or eprintln for diagnostics except the CLI's pre-logger initialization fallback.
  Keep progress callbacks and typed test points independent of diagnostic logs.
- Never change RNG draws, stage state, acceptance decisions or simulation results
  based on enabled log levels. Test filtering, stderr/error ownership, unchanged
  outputs and no-clobber behavior. Compare simulation values separately from
  wall-clock elapsed time; logging can affect runtime-budget completion.

See docs/development/logging.md for usage and current instrumentation scope.

## SPDX headers

Add the full copyright/SPDX file banner below to new project-owned source and
test files. A single-line SPDX comment alone does not satisfy the banner style. When modifying an existing source file without one, add the appropriate
header after checking its ownership and license context.

| Scope | Identifier |
| --- | --- |
| Reusable Rust libraries under crates/ and their tests | Apache-2.0 |
| Project-owned development tooling under scripts/ and tools/ | Apache-2.0 |
| Qt application incorporating viewer desktop/UI code under apps/qt/ | GPL-3.0-only |

Rust, JavaScript and TypeScript:

```rust
/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
```

Use **MERLIN contributors** for a MERLIN project credit. Preserve original copyrights and all third-party notices. Use the actual
creation year for new files. Place the banner before module docs,
attributes or imports. Use the file language's valid comment syntax (for example,
CSS supports the same multiline block banner).

Shell/Python executable scripts retain the shebang on the first line:

```bash
#!/usr/bin/env bash
#
# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
#
```

Preserve existing copyright statements; do not invent authors, dates or ownership.

For project-owned code and licensing notices, preserve the original copyright
start year when work continues into a later calendar year. On modification,
extend the notice through the current year: `Copyright 2026 Maurice Garcia`
becomes `Copyright 2026-2027 Maurice Garcia` for work in 2027, then
`Copyright 2026-2028 Maurice Garcia` for work in 2028. Apply the same rule to
project contributor notices. New files start with their actual creation year.
Do not replace the start year with the latest year or advance an end year before
that year arrives. Apply this when modifying the affected file or updating the
project's licensing notices; a January 1 rollover does not authorize changing
unrelated files. Preserve third-party copyright dates and notices unchanged;
record our later contributions separately where applicable.
SPDX identifiers must agree with package licenses and applicable full license texts.
A header does not replace required LICENSE/NOTICE files.

Do not relabel third-party code, copied PyPNM fixtures/tests, extracted OSSI text,
or preserved bootstrap files. Inspect their original licensing first and retain
applicable upstream headers/notices. Do not insert comments into binary files,
JSON, generated files or lockfiles; use package metadata or provenance for those.

## Applying and checking the style

For unfamiliar work from another session or tool, also apply
[external-change-review](../external-change-review/SKILL.md) before adoption;
inspect staged, unstaged and untracked content without altering the index.

Apply these conventions to new and modified code. Installing this skill alone
does not authorize repository-wide formatting or API migrations. During reviews,
report violations in the requested scope. During migrations, preserve behavior
and run appropriate existing checks.

Review full changed methods, signatures and comments, not regex matches alone.
Check banners against errors, ownership and missing-value semantics; confirm
branch reformatting preserves execution order. Run rustfmt, Clippy with warnings
denied and relevant tests for behavior changes. For header/comment-only edits,
formatting and syntax checks suffice. Follow AGENTS.md for project commands.

Verify SPDX scope and position without relabeling upstream material. Validate
this skill and both discovery links after edits. Keep one canonical copy.



## Desktop delivery and update notifications

For the current desktop delivery phase, target Ubuntu 24.04/26.04 amd64 and Windows
x64 UI. Package Qt
privately with the application; preserve LGPL/GPL and third-party source notices,
round desktop icons, user guides and every runnable workbench bundle. Keep
installer builders under `tools/packaging/`; workflows orchestrate those helpers.
Use read-only extracted-package checks locally and disposable CI runners for
install/reinstall/remove checks. Do not report configured workflows as hosted
validation or an extracted package as an installed application.

Follow OSCAR-UI's quiet background stable-release check and update indicator.
Rust owns HTTP, version/asset checks, deadlines and application-global preference
persistence; QML displays bounded state. Keep update preferences outside WB JSON.
Offline/check failures must leave editing and simulation usable. Keep the update
dialog in its own QML file, retain X and Close, and document any new controls.
Windows uses the same Update action with verified MSI download and a
normal-user ready/commit handoff. Preserve accepted WB recovery, normal UAC for
msiexec only, Internet-zone markings, install folder and shortcut choice. Never
bypass execution policy, unblock downloads or launch MERLIN elevated. Check
native cancellation/failure/restart behavior separately from Linux validation.
Put the single green Update chip on the right of the File/Settings/About row,
matching OSCAR-UI colors, padding and radius. A click starts the automatic
download/verify/authenticate/install/restart flow directly; do not route it to
a browser or require a second Update click. Keep the separate dialog for
progress, errors and startup preferences. Use normal Ubuntu authentication;
never elevate source checkouts or run the restarted UI as root. Preserve
accepted WB settings for recovery and block updates during simulation. Release assets must match the exact Ubuntu baseline, version,
project URL, size bound and SHA-256 metadata. Audit core and Qt locks without
advisory suppression before release; document and test dependency upgrades.

## Language-specific API examples

Keep each example valid for its labeled language. Python-facing guides and
examples use Python keyword arguments, `None`, enums and exceptions from the
actual bindings; never present Rust `Some(...)`, `::`, `?`, `let`, or struct-field
syntax as Python. Rust examples remain Rust. Label and separate any explicit
language comparison. Verify parameter names against the binding signatures;
do not invent a convenience parameter to simplify documentation. Keep meaningful
validated domain types and use named constants for example scientific values.
Call the interfaces **Basic Python API** and **Basic Rust API**. This is documentation
terminology, not a package, import, filename or Cargo-feature rename.

## Explanatory comment spacing

When adding a standalone explanatory remark (`//` in Rust or `#` in Python),
leave one blank line before the comment or comment block to separate it from
preceding code. Apply this to source examples and documentation code blocks,
including comments inside argument lists. If rustfmt removes spacing inside a
method chain, place the comment above the chain or split the configuration into
separate statements rather than disabling formatting. Keep consecutive
lines of one comment block together; do not insert blanks inside copyright
banners or documentation comments. Inline end-of-line comments are unchanged.

## Reused-material audit

Place vendored source under `third-party/<upstream-project>/<component>/`.
Add the component to the [source index](../../third-party/README.md) and
link its pinned provenance, license and notices. On a move or refresh, check
Cargo paths, build scripts, setup, CI and audits, plus packaged notices for
each consumer. Keep the upstream package name and review local changes against
the pinned originals. Check the import date, original copyright, local adaptations,
integration purpose, compatibility constraints and update procedure. Preserve
upstream module structure and isolate project-specific adapters and generated
outputs. Check applicable terms even when both projects have the same maintainer.
Ordinary package-manager dependencies use their native manifests and lockfiles.
Use the [migration and update procedure](../../third-party/README.md#adding-or-migrating-a-component)
when adopting a flat import. [Requirement](../../docs/requirements.md#req-ci-vendor-01).

Before copying or adapting source, tables, tests, fixtures, text, artwork or bundled
runtimes, record the exact origin/revision, affected local paths, original holders,
applicable license expressions, per-file exceptions and permission evidence.
Translation, renamed APIs and private access do not establish new ownership or
permission. Resolve missing permission or incompatible terms before that import;
continue independent work where possible.

Keep required original headers, license texts and applicable NOTICE content;
record modifications separately without replacing upstream authorship. Use
metadata/sidecars for non-commentable material rather than inserting comments in
JSON or binaries. A project SPDX banner or credits line does not replace a
component's required notices. Preserve the Apache/MIT simulation and GPL Qt
boundary already defined here.

Use the established root/component NOTICE and license locations, plus the owning
feature's provenance record; do not create a competing license inventory. Map
each reused component to the packages carrying it and the required materials
delivered in those packages. On an upgrade review license/NOTICE changes as well
as code and locks. Remove an attribution entry only after confirming the covered
material and adaptations are absent.

At packaging acceptance inspect the actual unpacked DEB, MSI, wheel or archive
for the applicable material. Repository presence or an About screen alone is not
distribution evidence. Record which notices and artifacts were checked and which
remain pending; do not claim blanket legal compliance or change existing license
terms as part of a reuse audit. Generic engineering ideas expressed in new prose
do not need historical product branding; actual reused material retains its
required attribution.

## Python software QA

Before completing a change, run `local/qa/bin/python tools/validation/sw_qa.py focused`.
Development setup installs pinned Pylint, mypy, Ruff, coverage.py and maturin into that interpreter.
CI runs `python tools/validation/sw_qa.py ci` with the same pins. Record commands,
versions, selected scope, findings and outstanding platform gates. A missing tool
or a new diagnostic fails the gate. Fix the cause. Historical diagnostic entries
may be reduced after verification. Adding an allowance requires an explicit review
of the original source and its reason. Use MERLIN's configured unittest suites.

Use the [reviewed Ruff rules](../../tools/python/ruff.toml) on changed Python
sources and stubs. QA policy changes and CI check the full first-party inventory.
Preserve explicit re-exports and the two-column export layout. Review a proposed
rule against the historical inventory before widening the gate. Full policy runs
collect [tooling line coverage](../../tools/python/coverage.ini) during unittest
discovery. Report the measured scope and the CI JSON artifact. Wheel changes
require strict consumers in a fresh installation with source overrides cleared.

Apply [PY-STYLE-01 through PY-STYLE-13](../../docs/requirements.md#req-py-swqa-01):

- Put at most two names on a line of a public export list. Check public and
  legacy consumers before retiring a symbol. Re-export the original object.
- Document private and public implementation declarations, including tests.
  Give each persistent attribute a declared meaning, type and initialization
  path. Verify optional and read-only attributes against installed objects.
- Reuse centrally owned domain types. Distinguish units, reference planes,
  source identities, missing observations and real zeros. Use precise
  containers and native-backed string enums with stable wire values.
- Name variables for the quantities or roles they carry. Review algorithmic
  growth, temporary allocations, retained references and the release path for
  captures, spectra, QAM observations and FEC reports.
- Search existing Rust and Python owners before adding a model or parser.
  Evaluate Pydantic v2 only for a distinct external validation boundary with
  round-trip evidence. Scientific validation stays with its Rust owner.

The [QA evidence and adoption scope](../../docs/development/features/high-level-api/validation.md#python-software-qa)
distinguish automated diagnostics from design decisions requiring reviewer judgment.

## Development and runtime selection

Use the [current platform policy](../../tools/development/platform-support.json) for new work. Record target changes and actual acceptance separately in the [lifecycle record](../../docs/development/features/platform-lifecycle/design.md).
