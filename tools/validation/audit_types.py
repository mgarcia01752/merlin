# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Shared data contracts for MERLIN's repository and evidence validators."""
from pathlib import Path
from typing import TYPE_CHECKING, TypeAlias, TypedDict

if TYPE_CHECKING:
    from merlin.types import ExecutionPlan, ExecutionProgress, IucFecStatistics, IucPerformanceSnapshot, VerificationSnapshot

# Values accepted from heterogeneous JSON documents before a validator checks their schema.
JsonValue: TypeAlias = str | int | float | bool | None | list["JsonValue"] | dict[str, "JsonValue"]
# Named members in a decoded JSON object, including malformed inputs exercised by validators.
JsonRecord: TypeAlias = dict[str, JsonValue]
# Repository-relative destination and fragment extracted from an internal Markdown link.
DocumentLink: TypeAlias = tuple[Path, str]
# Git-protected record labels, identifiers and optional completed-step occurrence count.
HistoryIdentity: TypeAlias = tuple[str | int, ...]


class ChecklistTask(TypedDict):
    """One parsed official task with its preserved identity, open child steps and source text."""

    id: str
    display_id: str | None
    complete: bool
    open_children: list[tuple[str, str]]
    body: str


class AcceptanceTask(TypedDict):
    """A task and its canonical anchor used to match a task-linked validation receipt."""

    anchor: str
    id: str


class ScientificSite(TypedDict):
    """A referenced scientific crate and its one-based line number in a Qt source file."""

    line: int
    root: str


class BoundaryAudit(TypedDict):
    """Qt dependency and legacy-source counts together with any boundary violations."""

    errors: list[str]
    scientific_dependencies: int
    frozen_legacy_files: int
    final: bool


class FeatureAudit(TypedDict):
    """Diagnostics and validation coverage of one pass over the canonical development records."""

    errors: list[str]
    mode: str
    feature_files: int
    markdown_links: int
    canonical_requirement_ids: int
    source_requirements: int
    downstream_routes: int
    downstream_task_mappings: int
    functional_records: int
    functional_requirement_mappings: int
    functional_unique_requirements: int
    functional_task_mappings: int
    dependency_nodes: int
    skills: int
    discovery_links: int
    protected_original_records: int
    historical_archives: int


class FeatureContract(TypedDict):
    """Paths and canonical owners that a feature design must link in both directions."""

    proposed_path: str
    architecture_references: list[str]
    requirement_ids: list[str]
    checklist_ids: list[str]
    implementation_and_test_owners: list[dict[str, str]]


class PromptClause(TypedDict):
    """Original prompt heading, source identity and the tasks delivering its requirements."""

    id: str
    heading: str
    line: int
    sha256: str
    requirements: list[str]
    tasks: list[str]


class PromptReview(TypedDict):
    """Paths and immutable source evidence used to reconcile the retained master prompt."""

    source: str
    review: str
    api_matrix: str
    sha256: str
    clauses: list[PromptClause]


class IntegrationTask(TypedDict):
    """Canonical task identity, architecture anchor and covered requirements."""

    id: str
    architecture: str
    requirements: list[str]


class _OptionalReview(TypedDict, total=False):
    """Master review carried by inventories that include the backend planning phase."""

    master_prompt_review: PromptReview


class IntegrationInventory(_OptionalReview):
    """The integration task register consumed by the master prompt audit."""

    integration_tasks: list[IntegrationTask]


class _RustMethodOrigin(TypedDict, total=False):
    """Compiler source identity available when resolving methods through facade re-exports."""

    rustdoc: str
    reexport_origin: str
    reexport_canonical_signature: str


class RustMethod(_RustMethodOrigin):
    """A rustdoc operation and its exact declared signature and implementation source."""

    operation: str
    signature: str
    source_file: str | None


class RustExport(TypedDict):
    """One exported Rust item with the methods found on its compiler-generated page."""

    export: str
    kind: str
    methods: list[RustMethod]


# Rust exports indexed by the public namespace in which rustdoc discovered them.
RustInventory: TypeAlias = dict[str, list[RustExport]]


class _CargoDependencyOptions(TypedDict, total=False):
    """Optional dependency attributes reported by Cargo or omitted in minimal fixtures."""

    rename: str | None
    kind: str | None
    path: str | None
    target: str | None
    source: str | None
    req: str
    features: list[str]
    uses_default_features: bool
    optional: bool


class CargoDependency(_CargoDependencyOptions):
    """Cargo dependency as declared by a manifest before normalizing local aliases."""

    name: str


class CargoPackage(TypedDict):
    """The package fields consumed by the Qt dependency boundary audit."""

    name: str
    manifest_path: str
    dependencies: list[CargoDependency]


class CargoMetadata(TypedDict):
    """Packages discovered by the locked Cargo metadata command."""

    packages: list[CargoPackage]


class ScientificDependency(TypedDict):
    """Resolved identity and build features of a scientific dependency used by Qt."""

    package: str
    declared_package: str
    rename: str | None
    kind: str | None
    target: str | None
    path: str | None
    source: str | None
    requirement: str | None
    features: list[str]
    default_features: bool
    optional: bool


class _LegacySunset(TypedDict, total=False):
    """The migration task must be present for a legacy exception to pass review."""

    sunset_task: str


class FrozenSource(_LegacySunset):
    """Legacy source locations admitted until their named migration task completes."""

    path: str
    sha256: str
    sites: list[ScientificSite]


class BoundaryBaseline(TypedDict):
    """Reviewed inputs defining the only scientific dependencies and legacy files allowed."""

    schema_version: int
    dependencies: list[ScientificDependency]
    files: list[FrozenSource]


class HistoricalAcceptance(TypedDict):
    """The prior revision and linked evidence that preserve an accepted task."""

    task: str
    revision: str
    evidence: str
    reason: str


class AcceptanceCatalog(TypedDict):
    """Files and authorities used to verify an implementation acceptance claim."""

    completion_authority: str
    historical_tasks: list[HistoricalAcceptance]
    operation_matrix: str
    evidence_files: list[str]
    execution_files: list[str]


class _AcceptanceOption(TypedDict, total=False):
    """Implementation catalog supplied by inventories that include acceptance evidence."""

    implementation_acceptance: AcceptanceCatalog


class AcceptanceInventory(_AcceptanceOption):
    """Integration task owners against which implementation evidence is reconciled."""

    integration_tasks: list[IntegrationTask]


class CargoTarget(TypedDict):
    """Cargo target identity used to match a compiled test to its source path."""

    name: str
    kind: list[str]
    src_path: str


class CompiledPackage(TypedDict):
    """Cargo package identity and its declared compilation targets."""

    id: str
    name: str
    targets: list[CargoTarget]


class BuildMetadata(TypedDict):
    """Workspace location and Cargo packages used to compile the discovered tests."""

    workspace_root: str
    packages: list[CompiledPackage]


class FilterMatch(TypedDict):
    """Nextest selection status reported for a compiled case."""

    status: str


# Compiled test discovery flags controlling whether the case counts as selected.
NextestCase = TypedDict("NextestCase", {"ignored": bool, "filter-match": FilterMatch})

# Nextest binary identity with all test cases discovered for that binary.
NextestSuite = TypedDict("NextestSuite", {
    "package-id": str, "package-name": str, "binary-name": str,
    "kind": str, "testcases": dict[str, NextestCase],
})

# Compiled Rust suites indexed by the identifier generated by nextest.
NextestCatalog = TypedDict("NextestCatalog", {"rust-suites": dict[str, NextestSuite]})


class OperationOwner(TypedDict):
    """The source file and signature that implement a matrix operation."""

    source_file: str
    signature: str


class DelegatedOperation(OperationOwner):
    """A Rust operation invoked by a native binding during composition."""

    operation: str


class _Delegation(TypedDict, total=False):
    """Rust delegation details present only on binding projection rows."""

    delegated_operation: str | None
    delegated_operations: list[DelegatedOperation]


class NativeOwner(OperationOwner, _Delegation):
    """The exported Rust type and adapter symbol that provide a Python operation."""

    export: str
    symbol: str


class OperationTests(TypedDict):
    """Exact Rust and Python case locators that cover one public operation."""

    rust: list[str]
    python: "PythonCases"


class _CaseLocators(TypedDict, total=False):
    """Python cases listed when the operation is available to Python."""

    cases: list[str]


class PythonCases(_CaseLocators):
    """Availability and named tests for the Python projection of an operation."""

    status: str


class OperationContract(TypedDict):
    """Columns shared by Rust operations and their native Python projections."""

    operation: str
    direction: str
    rust_namespace: str
    python_namespace: str
    python_type_method: dict[str, str | None]
    tests: OperationTests
    requirement: list[str]
    checklist: list[str]
    report_contract: dict[str, str]
    input_ownership: str
    units: str
    error_behavior: str
    lifecycle_behavior: str
    compatibility: str
    evidence: str
    status: str


class RustContract(OperationContract):
    """A declared Rust method and the source that owns its implementation."""

    rust_type_method: OperationOwner


class NativeContract(OperationContract):
    """A declared Python operation and the Rust symbol that supplies its result."""

    rust_type_method: NativeOwner


class ExportName(TypedDict):
    """The qualified name of an exported Rust type in the operation matrix."""

    export: str


class _MatrixNativeColumns(TypedDict, total=False):
    """Native projections present in matrices that include installed-wheel evidence."""

    native_type_exports: dict[str, list[dict[str, str | bool | None]]]
    type_exports: dict[str, list[ExportName]]
    python_operations: list[NativeContract]


class OperationMatrix(_MatrixNativeColumns):
    """Public operation rows and the shared named contracts referenced by their cells."""

    contracts: dict[str, str]
    operations: list[RustContract]

class SavedInput(TypedDict):
    """Original UTF-8 configuration document embedded in a saved workbench."""

    document: str


class SavedReceiverInputs(TypedDict):
    """Inputs from the upstream project envelope used in independent client comparisons."""

    input: SavedInput
    options: JsonRecord
    receiver_observations: JsonRecord


class SavedReceiverProject(TypedDict):
    """The upstream project envelope as loaded from an original or reopened fixture."""

    contents: SavedReceiverInputs


class ReviewViewport(TypedDict):
    """Physical carrier window actually displayed by the native receiver instrument."""

    total: int
    start: int
    count: int
    frequencies: list[int]
    reference: list[float | None]
    points: list[float | None]
    spans: list["ReviewSpan"]


class ReviewSpan(TypedDict):
    """Inclusive run of physical carriers sharing the recorded allocation and receiver state."""

    first: int
    last: int
    allocation: str
    loading: int | None
    group_index: int | None
    pilot_pattern: int | None
    data_pairs: int
    complementary_pairs: int
    role_first_symbol: str
    mer_state: str


class ReviewPolicy(TypedDict):
    """Execution mode and exact requested bit count serialized by the desktop."""

    mode: str
    requested_bits: str


class ReviewPlan(TypedDict):
    """Decimal strings preserving the upstream planner's exact counts in Qt."""

    capacity_bits: str
    symbols: str
    frames: str
    grants: str
    codewords: str
    duration_ns: str
    coding_padding_bits: str
    transport_padding_bits: str
    policy: ReviewPolicy


# Two Qt JSON values in order: the decimal source ID and its playback weight.
ReviewPlaybackContribution: TypeAlias = list[str | float]


class ReviewReference(TypedDict):
    """Configured receiver inputs with decimal source identities in the Qt receipt."""

    source_ids: list[str]
    contributors: list[ReviewPlaybackContribution]
    policy: str
    provenance: str
    playback_symbol: int
    time_varying: bool


class ReviewMer(TypedDict):
    """Summary of finite per-carrier receiver MER in decibels."""

    finite_carriers: int
    minimum: float | None
    mean: float | None
    maximum: float | None


class ReviewReport(TypedDict):
    """Actual upstream session identity, receiver counters and measurements emitted by Qt."""

    session: str
    generation: str
    run: str
    channel: int
    profile: int
    iuc: int
    spacing_hz: int
    status: str
    execution: dict[str, str]
    verification: "VerificationSnapshot"
    fec: "IucFecStatistics"
    completed_grants: int
    started_grants: int
    observed_samples: int
    observed_progress_polls: int
    observation_duration_ns: int
    mer_method: str
    elapsed_ms: int


class ReceiverWindow(ReviewReport):
    """Window of native per-carrier measurements, plan and configured reference for a review."""

    viewport: ReviewViewport
    plans: list[ReviewPlan]
    reference: ReviewReference


class ReviewSummary(ReviewReport):
    """Receiver observations after the desktop driver aggregates the visible MER readings."""

    receiver_mer_db: ReviewMer


class RenderedReceiver(TypedDict):
    """Selected run and IUC plus the pixel size recorded during native rendering."""

    iuc: int
    run: str
    width: int
    height: int


class FullWidthReview(TypedDict):
    """Full-width workbench run receipt and its saved/reopened file identities."""

    report: ReviewSummary
    rendered: RenderedReceiver
    case: str
    pickers: list[dict[str, str]]
    success: bool
    exit_code: int
    file_sha256: str
    executable_sha256: str
    saved_sha256: str


class CaptureCheck(TypedDict):
    """Original source hash, carrier-center geometry and measured quantization statistics."""

    sha256: str
    carrier_geometry: dict[str, int]
    after_binary_decode: dict[str, float]


class InputProvenance(TypedDict):
    """Original measured plan, exact bytes and associated source digest records."""

    plan: JsonRecord
    original_plan_bytes: list[int]
    source_hashes: list[dict[str, str]]


class CompletedClientReport(TypedDict):
    """Standalone client result for an accepted, observed upstream experiment."""

    configuration: JsonRecord
    options: JsonRecord
    receiver_observations: JsonRecord
    performance: "IucPerformanceSnapshot"
    execution: "ExecutionProgress"
    execution_plan: "ExecutionPlan"
    measurement_provenance: InputProvenance
    status: str
    verification: "VerificationSnapshot"


class ReceiverIdentity(TypedDict):
    """The desktop session, configuration generation, run, channel and profile under review."""

    session: str
    generation: str
    run: str
    channel: int
    profile: int


class ReceiverScreen(TypedDict):
    """Pixel dimensions and checkout-relative PNG path from the original desktop run."""

    width: int
    height: int
    screenshot: str


class FullWidthOutcome(TypedDict):
    """Inputs, execution counters and native observations reconciled for one full-width IUC."""

    project: str
    project_sha256: str
    native_review_case: str
    desktop_sha256: str
    saved_sha256: str
    embedded_pnm_sha256: str
    case: str
    spacing_khz: int
    iuc: int
    bits_per_ordinary_cell: int
    pilot_pattern: int
    geometry: dict[str, int]
    source_seed: int
    receiver_identity: ReceiverIdentity
    execution_status: str
    actual: dict[str, int]
    verification: "VerificationSnapshot"
    observed_samples: int
    observation_duration_ns: int
    observed_progress_polls: int
    fec: "IucFecStatistics"
    receiver_mer_db: ReviewMer
    configured_reference_db: dict[str, float]
    receiver_mer_method: str
    receiver_runtime_ms: int
    native_screen: ReceiverScreen


class SelectionReceipt(TypedDict):
    """Outcome and original hashes checked before comparing a Qt run with other clients."""

    success: bool
    source_sha256: str
    executable_sha256: str


class ComparedUpstreamCase(TypedDict):
    """Cross-client hashes and numerical comparison results for one spacing and IUC."""

    spacing_khz: int
    iuc: int
    project_sha256: str
    source_pnm_sha256: str
    qt_receiver_sha256: str
    qt_executable_sha256: str
    results_sha256: dict[str, str]
    fft_bins: int
    compared_carriers: int
    max_qt_mer_delta_db: float
    execution: "ExecutionProgress"
    verification: "VerificationSnapshot"
    fec: "IucFecStatistics"
    observation_duration_ns: int
