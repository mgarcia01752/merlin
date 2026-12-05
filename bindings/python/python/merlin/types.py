# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Public Python types for MERLIN configuration, source identities and native simulation results."""
from os import PathLike
from typing import Literal, NewType, TypeAlias, TypedDict

# A text filesystem path accepted by native PathBuf arguments, including pathlib.Path.
NativePath: TypeAlias = str | PathLike[str]

# JSON scalars and nested containers used for opaque input documents at the serialization boundary.
JsonValue: TypeAlias = str | int | float | bool | None | list["JsonValue"] | dict[str, "JsonValue"]

# Identifies the application session that owns a simulation run.
SessionId = NewType("SessionId", int)

# Identifies one host-assigned execution within its owning application session.
RunToken = NewType("RunToken", int)

# Maximum number of terminal reports admitted into a history.
HistoryRunLimit = NewType("HistoryRunLimit", int)

# Maximum charge, in bytes, allowed for one native history.
HistoryByteLimit = NewType("HistoryByteLimit", int)

# Bytes currently charged for native history data, including reserved entry slots.
RetainedBytes = NewType("RetainedBytes", int)

# Selects a retained report by owning session first and host-assigned execution second.
HistoryKey: TypeAlias = tuple[SessionId, RunToken]

# Thirty-two octets in the order emitted by native SHA-256 serialization.
Sha256Octets: TypeAlias = list[int]

# Eligibility of a selected set of runs for a common physical receiver overlay.
IucCompatibility: TypeAlias = Literal["compatible", "qualified", "incompatible"]

# Terminal lifecycle of a report carrying an IUC performance snapshot.
TerminalStatus: TypeAlias = Literal["Completed", "Cancelled", "TimeLimit", "Failed"]

# Resource assigned to a physical carrier across the scheduled grant.
CarrierAllocation: TypeAlias = Literal["allocated", "zero_loaded", "excluded", "unused", "unallocated"]

# First-symbol role originally reported for a physical carrier.
PilotRole: TypeAlias = Literal["data", "complementary", "known_pilot", "zero_loaded", "excluded", "unused", "unallocated"]

# Availability of the receiver's matched-symbol MER on one carrier.
MerState: TypeAlias = Literal["finite", "zero_error", "no_observations", "tap_disabled", "no_reference_energy", "energy_overflow"]

# Ordered JSON array containing an integer source identifier followed by its floating-point weight.
PlaybackContribution: TypeAlias = list[int | float]

# Original FFT-bin number before allocation or exclusion filtering.
PhysicalCarrierIndex = NewType("PhysicalCarrierIndex", int)

# Absolute frequency of a carrier center in hertz.
CarrierFrequencyHz = NewType("CarrierFrequencyHz", int)

# Separation of adjacent carrier centers in hertz.
CarrierSpacingHz = NewType("CarrierSpacingHz", int)

#: Admitted OFDMA subcarrier spacing in kilohertz.
OfdmaSpacingKhz: TypeAlias = Literal[25, 50]

#: Frequency separation in whole hertz between adjacent crests of a modeled ripple.
RippleSpacingHz = NewType("RippleSpacingHz", int)

#: Signed frequency shift in hertz applied by the modeled channel.
FrequencyOffsetHz = NewType("FrequencyOffsetHz", float)

#: Width in hertz over which the analyzer integrates spectral power.
IntegrationBandwidthHz = NewType("IntegrationBandwidthHz", float)

#: Width of a channel or configured frequency band in whole hertz.
ChannelBandwidthHz = NewType("ChannelBandwidthHz", int)

#: Signed frequency of a complex-baseband bin relative to the waveform center, in hertz.
BasebandFrequencyHz = NewType("BasebandFrequencyHz", float)

#: Whole-hertz distance between neighboring bins on the reported analysis FFT grid.
FftBinSpacingHz = NewType("FftBinSpacingHz", int)

#: Fractional spacing in hertz derived from the sample clock and analysis length.
CalibratedBinSpacingHz = NewType("CalibratedBinSpacingHz", float)

#: Effective noise bandwidth in hertz derived from the actual analyzer window coefficients.
NoiseBandwidthHz = NewType("NoiseBandwidthHz", float)

#: Number of complex time-domain samples per second on the waveform's sample clock.
SampleRateHz = NewType("SampleRateHz", int)

#: Requested spectrum analyzer resolution bandwidth in hertz.
ResolutionBandwidthHz = NewType("ResolutionBandwidthHz", int)

# Grant usage code identifying the scheduled upstream burst profile.
IntervalUsageCode = NewType("IntervalUsageCode", int)

# Identifier of the configured modulation and coding profile selected by a grant.
BurstProfileId = NewType("BurstProfileId", int)

# Index of the upstream pilot placement table applied to a minislot.
PilotPatternId = NewType("PilotPatternId", int)

# Number of payload bits mapped into one constellation point.
BitsPerCell = NewType("BitsPerCell", int)

# Sum of squared ideal I/Q magnitudes over matched observations on one carrier.
ReferenceIqEnergy = NewType("ReferenceIqEnergy", float)

# Sum of squared complex differences between received and ideal matched symbols.
ErrorIqEnergy = NewType("ErrorIqEnergy", float)

# Logarithmic ratio of reference energy to modulation error energy in decibels.
MerDecibels = NewType("MerDecibels", float)

# Selects the multiplier for converting a positive payload amount to whole bits.
PayloadUnit: TypeAlias = Literal["bits", "bytes", "KiB", "MiB"]


class AllocationPolicy(TypedDict):
    """Run for the configured physical allocation."""

    mode: Literal["allocation"]


class PayloadPolicy(TypedDict):
    """Deliver exactly the requested number of meaningful bits before coding padding."""

    mode: Literal["payload"]
    requested_bits: int

# Execution intent admitted by both directional Rust planners.
ExecutionPolicy: TypeAlias = AllocationPolicy | PayloadPolicy


class ExecutionPlan(TypedDict):
    """Capacity and resources calculated before execution of one directional allocation."""

    policy: ExecutionPolicy
    capacity_bits: int
    symbols: int | None
    frames: int | None
    grants: int | None
    codewords: int
    duration_ns: int | None
    coding_padding_bits: int | None
    transport_padding_bits: int | None


class SoftObservationLimits(TypedDict):
    """Limits for retaining demapped cells, decoded words and their input likelihoods."""

    maximum_cells: int
    maximum_words: int
    maximum_word_llrs: int


class _FrameObservationLimits(TypedDict):
    """Always-present limits on retained estimates and their Cartesian scalar slots."""

    maximum_frames: int
    maximum_scalar_slots: int


class ReceiverObservationLimits(_FrameObservationLimits, total=False):
    """Receiver budgets with optional soft metrics present only when configured."""

    soft_metrics: SoftObservationLimits


class FrequencyGrid(TypedDict):
    """Physical centers of the original downstream capture, including missing readings."""

    zero_frequency_hz: CarrierFrequencyHz
    first_subcarrier_index: PhysicalCarrierIndex
    spacing_hz: CarrierSpacingHz
    sample_count: int


class DecoderContract(TypedDict):
    """Declared producer and contract revision of a decoded downstream capture."""

    revision: int
    producer: str
    producer_version: str


class CaptureProvenance(TypedDict):
    """Identity of the original input and the decoder representation admitted by Rust."""

    original_name: str
    original_sha256: str
    original_kind: Literal["BinaryPnm", "DecodedJson"]
    original_epoch: int
    decoded_sha256: str
    decoder_contract: DecoderContract | None


class CarrierAssignment(TypedDict):
    """Modulation and role of one original downstream carrier, including unknown loading."""

    carrier_type: Literal["data", "zero_bit_loaded", "continuous_pilot", "exclusion", "plc", "reserved", "unknown"]
    bit_loading: BitsPerCell | None
    origin: Literal["captured", "proposed"]


class ExecutionProgress(TypedDict):
    """Counts actually observed at the terminal checkpoint, with None for unavailable counters."""

    requested_bits: int | None
    generated_bits: int | None
    transmitted_bits: int | None
    recovered_bits: int | None
    compared_bits: int | None
    error_bits: int | None
    untransmitted_bits: int | None
    coding_padding_bits: int | None
    other_overhead_bits: int | None
    symbols: int | None
    frames: int | None
    grants: int | None
    codewords: int | None


class VerificationSnapshot(TypedDict):
    """Independent recovered-source comparison and terminal coverage of the upstream run."""

    status: TerminalStatus
    source_seed: int
    planned_source_bits: int
    generated_source_bits: int
    compared_source_bits: int
    unverified_source_bits: int
    bit_errors: int
    ber: float | None
    reference_recovered: bool
    planned_grants: int
    started_grants: int
    completed_grants: int
    not_started_grants: int
    missing_symbols: int
    completed_codewords: int
    pending_codewords: int


class IucCarrierPerformance(TypedDict):
    """Configured allocation and observed receiver energy at one original physical FFT bin."""

    carrier: PhysicalCarrierIndex
    frequency_hz: CarrierFrequencyHz | None
    allocation: CarrierAllocation
    group_index: int | None
    pilot_pattern: PilotPatternId | None
    loading: BitsPerCell | None
    role_first_symbol: PilotRole
    data_pairs: int
    complementary_pairs: int
    reference_energy: ReferenceIqEnergy | None
    error_energy: ErrorIqEnergy | None
    mer_db: MerDecibels | None
    mer_state: MerState
    configured_rxmer_db: MerDecibels | None


# How selected RxMER sources combine at a requested grant symbol.
RxmerPlaybackPolicy: TypeAlias = Literal["single", "average", "hold", "interpolate"]


class IucRxmerReference(TypedDict):
    """Frozen input sources and normalized-error-power weights at the reported playback symbol."""

    policy: RxmerPlaybackPolicy
    source_ids: list[int]
    playback_symbol: int
    contributors: list[PlaybackContribution]
    time_varying: bool
    provenance: Literal["accepted_playback_with_measurement_provenance", "accepted_synthetic_playback"]


class IucFecStatistics(TypedDict):
    """Decoder outcomes and iteration counts over completed words in the entire run."""

    total_cw: int
    clean_cw: int
    ccw: int
    ufec: int
    fill_invalid_words: int
    undetected_error_words: int
    iterations_histogram: list[int]
    mean_iterations: float | None
    maximum_iterations: int | None
    iteration_limit: int
    at_iteration_limit: int


class IucPerformanceSnapshot(TypedDict):
    """Original carrier observations for the scheduled IUC, with whole-run FEC and source counts."""

    run_id: int
    configuration_generation: int
    iuc: IntervalUsageCode
    profile_id: BurstProfileId
    upstream_channel_id: int | None
    spacing_hz: CarrierSpacingHz
    fft_bins: int
    first_carrier: PhysicalCarrierIndex
    first_grant_id: int
    started_grants: int
    completed_grants: int
    status: TerminalStatus
    elapsed_ms: int
    observed_samples: int
    observation_duration_ns: int
    mer_method: Literal["reference_aided_equalized_payload_and_complementary"]
    rxmer_reference: IucRxmerReference | None
    carriers: list[IucCarrierPerformance]
    fec: IucFecStatistics
    verification: VerificationSnapshot
    transmitted_source_bits: int | None


class IucHistoryEntry(TypedDict):
    """One retained report with its application key and original input fingerprints."""

    session_id: SessionId
    run_token: RunToken
    performance: IucPerformanceSnapshot
    execution: ExecutionProgress
    configuration_digest: Sha256Octets
    source_digest: Sha256Octets | None
    measurement_digest: Sha256Octets | None


class IucHistoryComparison(TypedDict):
    """Native overlay decision, explanations and eligible reports in the requested order."""

    classification: IucCompatibility
    reasons: list[str]
    runs: list[IucHistoryEntry]


class FiniteMer(TypedDict):
    """Finite native ratio of matched reference and error energies in decibels."""

    FiniteDb: MerDecibels


class LinearEstimatorSettings(TypedDict):
    """Largest permitted pilot interpolation gap in physical carriers."""

    maximum_gap: int


class LinearEstimator(TypedDict):
    """A frame-local least-squares pilot interpolation policy."""

    FramePilotLinear: LinearEstimatorSettings


# Signal-processing location at which the instrument retained its observations.
Tap: TypeAlias = Literal["TxGrid", "TxPreEq", "TxUseful", "TxOutput", "ChannelInput", "ChannelOutput", "RxInput", "RxFft", "RxEqualized"]


class MatchedMer(TypedDict):
    """Bounded aggregate of actually matched deboosted data/complementary symbols."""

    pairs: int
    reference_energy: ReferenceIqEnergy
    error_energy: ErrorIqEnergy


# A finite dB result or an explicit native status when a numeric ratio is undefined.
MerValue: TypeAlias = Literal["Unavailable", "ZeroError"] | FiniteMer


class QamMerReading(TypedDict):
    """Pooled MER at one tap, before any limit on the number of plotted points."""

    tap: Tap
    selected_cells: int
    matched: MatchedMer
    mer: MerValue
    rms_evm_percent: float | None


# Amplitude reference applied to the reported complex samples.
QamNormalization: TypeAlias = Literal["tx_role_gain_removed", "receiver_unit_reference"]


class GrantIdentity(TypedDict):
    """Immutable association of one run, accepted generation and grant."""

    run: int
    generation: int
    grant: int


# Scientific role assigned to an observed upstream cell.
CellRole: TypeAlias = Literal["Data", "Complementary", "KnownPilot"]


#: Number of possible symbol labels in the selected physical constellation (16 for 16-QAM).
ConstellationOrder = NewType("ConstellationOrder", int)

#: One real or imaginary component in the complex value's reference plane.
IqAmplitude = NewType("IqAmplitude", float)

#: Two components in a native serialized list, in-phase first and quadrature second.
IqCoordinates: TypeAlias = list[IqAmplitude]

#: Native real/imaginary tuple returned by upstream instruments and accepted for complex inputs.
IqPair: TypeAlias = tuple[IqAmplitude, IqAmplitude]

#: Physical carrier index followed by its complex CM pre-equalization update.
PreEqCoefficientUpdate: TypeAlias = tuple[PhysicalCarrierIndex, IqPair]


class ComplexIq(TypedDict):
    """Real and imaginary components of a complex amplitude at the selected signal tap."""

    re: IqAmplitude
    im: IqAmplitude


class QamPoint(TypedDict):
    """Matched physical cell observation in the selected tap's actual reference plane."""

    identity: GrantIdentity
    frame: int
    symbol: int
    carrier: PhysicalCarrierIndex
    role: CellRole
    loading: BitsPerCell
    value: ComplexIq


class QamReferenceSample(TypedDict):
    """Actual original point paired with its backend unit-reference value."""

    observation: QamPoint
    normalization_divisor: float
    unit_value: ComplexIq


class QamReferencePoint(TypedDict):
    """One original source-labelled unit-energy constellation point."""

    label: int
    value: ComplexIq


class QamConstellationSnapshot(TypedDict):
    """Bounded compatible QAM display preserving original observations and identities."""

    tap: Tap
    payload_loading: BitsPerCell
    reference_bits: BitsPerCell
    normalization: QamNormalization
    units: str
    bit_order: str
    retained_matching_points: int
    capped: bool
    points: list[QamReferenceSample]
    references: list[QamReferencePoint]


class QamPair(TypedDict):
    """Unchanged actually observed points at exactly the same original physical coordinate."""

    left: QamPoint
    right: QamPoint


class QamPairSnapshot(TypedDict):
    """Whole retained-history association counts and bounded original pairs."""

    left: Tap
    right: Tap
    loading: BitsPerCell | None
    left_selected: int
    right_selected: int
    matched_total: int
    unpaired_left: int
    unpaired_right: int
    capped: bool
    left_mer: QamMerReading
    right_mer: QamMerReading
    pairs: list[QamPair]


class SoftWordIdentity(TypedDict):
    """Original completed-word identity, distinct from its retained history index."""

    retained_index: int
    identity: GrantIdentity
    completion_frame: int
    word_ordinal: int
    coded_offset: int


class SoftObservationSummary(TypedDict):
    """Availability summary; computed cells and completed codec calls have different boundaries."""

    policy: SoftObservationLimits
    computed_cells: int
    retained_cells: int
    omitted_cells: int
    completed_words: int
    retained_words: int
    omitted_words: int
    retained_word_llrs: int
    words: list[SoftWordIdentity]


class SoftCellSnapshot(TypedDict):
    """One computed nonpilot cell at the normal equalizer/demapper/derandomizer boundary."""

    retained_index: int
    identity: GrantIdentity
    frame: int
    symbol: int
    physical_carrier: PhysicalCarrierIndex
    role: CellRole
    loading: BitsPerCell
    coded_offset: int
    corrected: ComplexIq | None
    reference_variance: float
    demapper_llrs: list[float]
    descrambled_llrs: list[float]


class SoftCellPage(TypedDict):
    """Bounded owned cell page; computed metrics do not imply completed FEC consumption."""

    first_index: int
    next_index: int | None
    retained_cells: int
    copied_llrs: int
    llr_convention: str
    bit_order: str
    reference_plane: str
    demapper_llr_limit: float
    cells: list[SoftCellSnapshot]


class SoftWordSnapshot(TypedDict):
    """Actual transmitted-position LDPC input and independently retained decoder outcomes."""

    word: SoftWordIdentity
    code_family: str
    mother_information_bits: int
    mother_codeword_bits: int
    retained_information_bits: int
    transmitted_bits: int
    shortened_bits: int
    reference_variance: float
    llr_convention: str
    input_llrs: list[float]
    iterations: int
    converged: bool
    parity_valid: bool
    shortened_zeros_valid: bool
    information_fill_valid: bool
    hard_decision_changes: int


class ReceiverEstimateIdentity(TypedDict):
    """Original retained-frame identity; positions do not change after filtering or queries."""

    retained_index: int
    identity: GrantIdentity
    frame: int


class ReceiverObservationSummary(TypedDict):
    """Bounded availability inventory, including completed frames omitted by retention policy."""

    policy: ReceiverObservationLimits
    completed_frames: int
    retained_frames: int
    dropped_frames: int
    used_scalar_slots: int
    frames: list[ReceiverEstimateIdentity]


# Receiver estimator settings carried in the native frame report.
Estimator: TypeAlias = Literal["FrameFlatLs"] | LinearEstimator


class ReceiverEstimatePoint(TypedDict):
    """One actual received-pilot estimate at an original physical carrier."""

    physical_carrier: PhysicalCarrierIndex
    frequency_hz: BasebandFrequencyHz
    value: ComplexIq | None
    amplitude_db: float | None
    phase_radians: float | None


class ReceiverEstimateSnapshot(TypedDict):
    """Owned actual effective C×H estimate, separate from configured deterministic transfers."""

    frame: ReceiverEstimateIdentity
    reference_plane: str
    units: str
    estimator: Estimator
    fft_samples: int
    sample_rate_hz: SampleRateHz
    spacing_hz: CarrierSpacingHz
    first_carrier: PhysicalCarrierIndex
    carrier_count: int
    points: list[ReceiverEstimatePoint]


# Configured transfer function queried at a synthetic grant symbol.
ConfiguredResponseSource: TypeAlias = Literal["cm_pre_eq", "physical_channel", "composite"]


class ConfiguredResponsePoint(TypedDict):
    """One original physical-frequency transfer point, with explicit zero logarithmic readings."""

    physical_carrier: PhysicalCarrierIndex
    frequency_hz: BasebandFrequencyHz
    excluded: bool
    value: ComplexIq
    amplitude_db: float | None
    phase_radians: float | None


class PeriodicImpulsePoint(TypedDict):
    """One original sample in the complete periodic impulse diagnostic."""

    sample_index: int
    time_seconds: float
    value: ComplexIq
    relative_power_db: float | None


class PeriodicImpulse(TypedDict):
    """Complete periodic response, independent of the selected frequency viewport."""

    period_samples: int
    sample_rate_hz: SampleRateHz
    normalization: str
    peak_amplitude: float
    points: list[PeriodicImpulsePoint]


class ConfiguredResponseSnapshot(TypedDict):
    """Owned configured diagnostic, explicitly separate from actual received observations."""

    source: ConfiguredResponseSource
    reference_plane: str
    units: str
    configuration_generation: int | None
    run_id: int | None
    grant_id: int
    profile_id: BurstProfileId
    iuc: IntervalUsageCode
    grant_symbol: int
    pre_eq_generation: int | None
    fft_samples: int
    sample_rate_hz: SampleRateHz
    spacing_hz: CarrierSpacingHz
    first_carrier: PhysicalCarrierIndex
    carrier_count: int
    physical_delay_samples: int
    physical_phase_radians: float
    physical_frequency_offset_hz: FrequencyOffsetHz
    configured_sample_noise_variance: float
    rxmer_residual_configured: bool
    points: list[ConfiguredResponsePoint]
    impulse: PeriodicImpulse | None


class FecSummary(TypedDict):
    """Whole-report actual decoder totals; no flag is interpreted as original-source recovery."""

    planned_words: int
    completed_words: int
    pending_words: int
    converged_words: int
    nonconverged_words: int
    parity_invalid_words: int
    shortening_invalid_words: int
    fill_invalid_words: int
    total_iterations: int
    maximum_iterations: int | None
    hard_decision_changes: int


class UpstreamDecodeResult(TypedDict):
    """Owned decoder decisions, preserving convergence independently of source truth."""

    information_bits: list[int]
    mother_codeword: list[int]
    iterations: int
    converged: bool
    parity_valid: bool
    shortened_zeros_valid: bool
    hard_decision_changes: int


class UpstreamDecodedWord(TypedDict):
    """Actual decoded word and logical payload positions, without source truth."""

    ordinal: int
    payload_offset: int
    payload: list[int]
    transport_padding_bits: int
    information_fill_valid: bool
    decoded: UpstreamDecodeResult


class FecWordSnapshot(TypedDict):
    """One owned original upstream decoder outcome and its scientific plan metadata."""

    identity: GrantIdentity
    code_family: str
    mother_information_bits: int
    mother_codeword_bits: int
    retained_information_bits: int
    transmitted_bits: int
    shortened_bits: int
    coded_offset: int
    source_start_bit: int
    word: UpstreamDecodedWord


class FecWordPage(TypedDict):
    """Bounded completed-word page; scalar totals do not depend on its display limits."""

    grant_index: int
    identity: GrantIdentity
    profile_id: BurstProfileId
    iuc: IntervalUsageCode
    total_completed_words: int
    pending_words: int
    first_word: int
    next_word: int | None
    copied_decision_bits: int
    words: list[FecWordSnapshot]


# How the selected correction bank was established.
CorrectionOperation: TypeAlias = Literal["Unity", "Initial", "Snapshot", "Set", "Adjust"]


class CorrectionActivation(TypedDict):
    """One immutable activation on the original base-grant symbol timeline."""

    symbol: int
    bank_id: int
    operation: CorrectionOperation
    base_bank: int | None
    probe: int | None


# Selects the original or the applied coefficient bank.
CorrectionPlane: TypeAlias = Literal["applied", "input"]


# Scalar reported at each original physical carrier.
PreEqMetric: TypeAlias = Literal["magnitude", "group_delay", "phase", "real", "imaginary"]


class PreEqResponse(TypedDict):
    """Bounded pre-run measurement from native playback and RAVEN channel-response analysis."""

    activations: list[CorrectionActivation]
    selected: int
    plane: CorrectionPlane
    metric: PreEqMetric
    frequencies_hz: list[CarrierFrequencyHz] | None
    readings: list[float | None]


class WindowCalibration(TypedDict):
    """Measured properties of the actual unpadded segment. FFT padding only affects bin spacing."""

    coherent_gain: float
    window_power_gain: float
    enbw_bins: float
    effective_noise_bandwidth_hz: NoiseBandwidthHz
    amplitude_correction_factor: float
    power_normalization_factor: float
    fft_bin_spacing_hz: CalibratedBinSpacingHz
    unpadded_bin_spacing_hz: CalibratedBinSpacingHz


class SpectralLevels(TypedDict):
    """Corrected representations of a two-sided complex-baseband PSD bin."""

    density_per_hz: float
    tone_amplitude: float
    tone_power: float
    integrated_bin_power: float


# Saved workbench direction used for native project admission.
ProjectDirection: TypeAlias = Literal["downstream", "upstream"]


class ProjectCollectionInfo(TypedDict):
    """Checked original input inventory, separate from execution/result memory budgets."""

    projects: int
    serialized_bytes: int
    original_input_bytes: int
    directions: list[ProjectDirection]

# Serialized window names shared by directional project storage.
SpectrumWindowName: TypeAlias = Literal[
    "hann", "hamming", "blackman", "rectangular", "blackman_harris", "flat_top", "nuttall", "kaiser",
]


#: Operator-facing window label returned in acquisition reports by Rust.
SpectrumWindowLabel: TypeAlias = Literal[
    "Hann", "Hamming", "Blackman", "Rectangular", "Blackman-Harris", "Flat Top", "Nuttall", "Kaiser",
]


class KaiserParameters(TypedDict):
    """Shape parameter of the selected periodic Kaiser window."""

    beta: float


class _SpectrumWindowSelection(TypedDict):
    """Required window choice in the saved analyzer settings."""

    window: SpectrumWindowName


class SpectrumSettings(_SpectrumWindowSelection, total=False):
    """Directional acquisition settings with default RBW omitted from native serialization."""

    rbw_hz: ResolutionBandwidthHz
    window_parameters: KaiserParameters

#: Two endpoints in start/end order, each an I/Q pair in the mapper's unit-reference plane.
DecisionSegment: TypeAlias = list[IqCoordinates]

#: Finite decision lines clipped to the selected constellation's occupied footprint.
QamDisplaySegments: TypeAlias = list[DecisionSegment]

#: Multiplier along a boundary direction, measured from its origin in the mapper plane.
BoundaryParameter = NewType("BoundaryParameter", float)


class DecisionBoundary(TypedDict):
    """One nearest-symbol edge at `origin + direction * t`. Absent bounds extend to infinity."""

    origin: IqCoordinates
    direction: IqCoordinates
    minimum: BoundaryParameter | None
    maximum: BoundaryParameter | None


#: Nearest-symbol edges in the full mapper plane; an edge may extend to infinity.
QamDecisionBoundaries: TypeAlias = list[DecisionBoundary]


class MeasurementPoint(TypedDict):
    """One min/max bucket with explicit gaps and original-frequency readout."""

    x: float
    y: float | None
    minimum_y: float | None
    gap: bool
    readout: str


class AxisTick(TypedDict):
    """Rust-formatted axis annotation; normalized position is presentation-ready."""

    x: float
    label: str


class MeasurementView(TypedDict):
    """Bounded view; counts and units refer to the original source grid."""

    points: list[MeasurementPoint]
    x_ticks: list[AxisTick]
    y_ticks: list[AxisTick]
    start: int
    count: int
    total: int
    axis_label: str
    frequency_label: str
    summary: str


class MeasurementPreview(TypedDict):
    """Owned bounded view with original identity; retaining it never runs a simulation."""

    view: MeasurementView
    grid: FrequencyGrid
    provenance: CaptureProvenance
    projection: str


class ScenarioKey(TypedDict):
    """Exact association identity. File format revisions remain source-specific."""

    mac_address: list[int]
    channel_id: int
    grid: FrequencyGrid


# Profile source classification; created/edited profiles are hypotheses.
ProfileOrigin: TypeAlias = Literal[
    "Captured",
    "Created",
    "Edited",
]


# Explicit scientific projection, separate from receiver thresholds and measured MER.
ProfileMetric: TypeAlias = Literal[
    "bits",
    "shannon_db",
]


class ReferencePoint(TypedDict):
    """One original label and its known-amplitude reference I/Q; no received sample is fitted."""

    label: int
    iq: IqCoordinates


class ReferenceView(TypedDict):
    """Bounded page of original label-ordered coordinates."""

    order: ConstellationOrder
    bits_per_symbol: int
    normalization_scale_factor: float
    reference_amplitude: float
    start: int
    total_points: int
    points: list[ReferencePoint]


class RelativeReference(TypedDict):
    """A nearby actual reference label in coordinates relative to the selected center."""

    label: int
    relative_iq: IqCoordinates


class DecisionRegion(TypedDict):
    """Closed geometric nearest-reference region intersected with an explicit finite viewport."""

    order: ConstellationOrder
    selected_label: int
    reference_amplitude: float
    center_iq: IqCoordinates
    viewport_half_extent: float
    boundary_tie_rule: str
    nearby_references: list[RelativeReference]
    vertices_relative: list[IqCoordinates]


class DurationTiming(TypedDict):
    """Acquisition, queue completion, cell drain and window tails are separate."""

    sample_rate_hz: SampleRateHz
    fft_samples: int
    symbol_period_samples: int
    windowed_symbol_samples: int
    observation_samples: int
    complete_symbols: int
    unused_samples: int


class WindowPoint(TypedDict):
    """One bounded window-coefficient display point; neither voltage nor measured IQ."""

    x: float
    coefficient: float


class SymbolTiming(TypedDict):
    """Frozen geometry and ideal timing-only echo budget with zero reserved margin."""

    prefix_samples: int
    roll_off_samples: int
    fft_samples: int
    prefix_us: float
    roll_off_us: float
    useful_us: float
    symbol_us: float
    guard_us: float
    zoom_us: float
    prefix_fraction: float
    roll_off_fraction: float
    extra_path_feet: float | None
    reflection_spacing_feet: float | None
    points: list[WindowPoint]


class SymbolWindow(TypedDict):
    """Complete finite window coefficient snapshot on the existing transmitter sample clock."""

    sample_rate_hz: SampleRateHz
    fft_samples: int
    prefix_samples: int
    roll_off_samples: int
    stride_samples: int
    coefficients: list[float]


# Physical-bin classification; NCP remains a transported cell, not a fixed bin.
PhysicalCarrierRole: TypeAlias = Literal[
    "data",
    "excluded",
    "plc",
    "continuous_pilot",
    "scattered_pilot",
]


class PhysicalLayoutCarrier(TypedDict):
    """One original increasing-frequency FFT location; Data may transport NCP or filler."""

    physical_bin: int
    frequency_hz: CarrierFrequencyHz
    role: PhysicalCarrierRole


class PhysicalRoleSpan(TypedDict):
    """Contiguous equal-role interval on the original physical grid, end exclusive."""

    first_bin: int
    end_exclusive: int
    role: PhysicalCarrierRole


class PhysicalLayoutView(TypedDict):
    """Bounded layout window; original FFT geometry is independent of capture/display extents."""

    channel_symbol_index: int
    zero_frequency_hz: CarrierFrequencyHz
    spacing_hz: CarrierSpacingHz
    fft_bins: int
    first_bin: int
    carriers: list[PhysicalLayoutCarrier]
    role_spans: list[PhysicalRoleSpan]
    omitted_role_spans: int
    plc_first_bin: int
    plc_end_exclusive: int


class SourceFileLimits(TypedDict):
    """Authoritative existing file admission/work limits, independent of capture/decoder bounds."""

    max_original_bytes: int
    max_total_bits: int


class SourceFill(TypedDict):
    """Explicit finite append policy with a separately checked PRBS15 fill seed."""

    target_bits: int
    seed: int


class SourceFileInfo(TypedDict):
    """Constant-size actual finite-file metadata, excluding bytes, generated fill and FEC padding."""

    original_bytes: int
    original_bits: int
    target_bits: int
    fill_bits: int
    fill: SourceFill | None


class ChannelPowerReference(TypedDict):
    """Configured electrical/gain reference, independent of a measured original H."""

    amplifier_gain_db: float
    cpa_attenuation_db: float
    net_amplitude: float
    millivolts_squared_per_unit: float | None
    receiver_noise_power: float


class ChannelResponsePoint(TypedDict):
    """One actual active physical carrier sampled from the configured transfer."""

    physical_carrier: int
    frequency_hz: CarrierFrequencyHz
    additional_gain_db: float
    effective_gain_db: float | None


class FilterDiagnostics(TypedDict):
    """Reproducible fit diagnostics; original captures remain unchanged."""

    taps: int
    causal_shift_samples: int
    rms_complex_error: float
    maximum_complex_error: float
    discarded_energy_fraction: float


class ChannelPreview(TypedDict):
    """Owned configured transfer before receiver correction; measured inputs stay separate."""

    reference_plane: str
    profile_id: int
    key: ScenarioKey
    sources: list[CaptureProvenance]
    effective_response: list[IqCoordinates | None]
    active_start_offset: int
    active_count: int
    active_low_frequency_hz: CarrierFrequencyHz
    active_high_frequency_hz: CarrierFrequencyHz
    gain: MeasurementView
    additional_points: list[ChannelResponsePoint]
    additional_low_gain_db: float
    additional_high_gain_db: float
    power: ChannelPowerReference
    filter_coefficients: list[IqCoordinates]
    filter_diagnostics: FilterDiagnostics | None


# Preview lifecycle, independent of the full-loop simulation controller.
TransmitterPreviewState: TypeAlias = Literal[
    "idle",
    "running",
    "completed",
    "cancelled",
    "failed",
]


class TransmitterPreviewProgress(TypedDict):
    """Bounded scalar progress; completed/total counts describe TX symbols only."""

    state: TransmitterPreviewState
    completed_symbols: int
    total_symbols: int
    cancellation_requested: bool


class TransmitterSampleView(TypedDict):
    """Contiguous actual post-overlap I/Q with absolute sample origin; no downsampling."""

    first_sample: int
    samples: list[IqCoordinates]


# Actual controlled-job lifecycle; a pause request is acknowledged only at a safe boundary.
FullLoopState: TypeAlias = Literal[
    "idle",
    "running",
    "paused",
    "completed",
    "cancelled",
    "runtime_exceeded",
    "failed",
]


# Distinct processing intervals; observation duration does not include the others.
ChannelPhase: TypeAlias = Literal[
    "acquisition",
    "observation",
    "completion",
    "interleaver_drain",
    "finished",
    "failed",
]


class ChannelProgress(TypedDict):
    """Small notification; callback latency counts toward the host-runtime budget."""

    execution: ExecutionProgress
    phase: ChannelPhase
    completed_source_symbols: int
    requested_source_symbols: int
    recovered_payloads: int
    elapsed_ms: int


class FullLoopProgress(TypedDict):
    """Constant-size last progress notification and explicit requested control flags."""

    state: FullLoopState
    pause_requested: bool
    cancellation_requested: bool
    progress: ChannelProgress | None


# Job completion status, separate from scientific BER and stepper phase.
ChannelJobStatus: TypeAlias = Literal[
    "complete",
    "cancelled",
    "runtime_exceeded",
    "failed",
]


class FullLoopObservationStats(TypedDict):
    """Owner-accounted payload/context bytes, excluding allocator/engine buffers."""

    retained_events: int
    retained_elements: int
    retained_bytes: int
    dropped_events: int
    byte_budget_exhausted: bool


# Registered observation stage; additional stages can be added without a closed API.
TestPointId: TypeAlias = Literal[
    "source.payload",
    "legacy.noise.output",
    "tx.pilots.sequence",
    "tx.pilots.continuous",
    "tx.pilots.scattered",
    "tx.pilots.power",
    "tx.plc.coded_nibbles",
    "tx.plc.interleaved",
    "tx.plc.message",
    "tx.plc.coded",
    "tx.plc.randomized",
    "tx.plc.preamble",
    "tx.plc.iq",
    "tx.frame.bins",
    "tx.ifft.samples",
    "tx.cp.samples",
    "tx.window.samples",
    "tx.overlap_add.samples",
    "channel.input",
    "channel.output",
    "rx.framed.samples",
    "rx.cp.samples",
    "rx.fft.bins",
    "rx.channel_estimation.response",
    "rx.equalized.iq",
    "rx.plc.iq",
    "rx.pilots.iq",
    "rx.reduced.iq",
    "tx.payload.ldpc",
    "tx.payload.interleaved_bits",
    "tx.payload.labels",
    "tx.cells.mapped",
    "tx.cells.interleaved",
    "rx.cells.restored",
    "rx.ncp.llrs",
    "rx.ncp.accepted",
    "rx.data.llrs",
    "rx.bits.inverse",
    "rx.payload.bits",
]


# Scalar amplifier boundary; neither choice runs the physical channel or receiver.
AmplifierBoundary: TypeAlias = Literal[
    "before",
    "after",
]


# Actual received role, independent of transport profile and display stage.
FullLoopCellStream: TypeAlias = Literal[
    "payload",
    "ncp",
    "plc_data",
    "plc_preamble",
    "continuous_pilots",
    "scattered_pilots",
]


class CellQuerySettings(TypedDict):
    """Immutable-result query; coordinate end bounds are inclusive and None means unbounded."""

    stream: FullLoopCellStream
    profile_id: int | None
    modulation_order: ConstellationOrder | None
    first_bin: PhysicalCarrierIndex | None
    last_bin: PhysicalCarrierIndex | None
    first_symbol: int | None
    last_symbol: int | None
    start: int
    count: int


class FullLoopCellBounds(TypedDict):
    """Original available-coordinate bounds, before profile/order/window filtering."""

    first_bin: PhysicalCarrierIndex
    last_bin: PhysicalCarrierIndex
    first_symbol: int
    last_symbol: int


class FullLoopCellSelection(TypedDict):
    """Original retained population, validated filters and actual display window accounting."""

    query: CellQuerySettings
    retained_cells: int
    selected_cells: int
    available_profiles: list[int]
    available_orders: list[ConstellationOrder]
    selected_order: ConstellationOrder | None
    bounds: FullLoopCellBounds | None
    display_start: int
    displayed_cells: int


# Explicit receiver correction source; pilot mode never consumes supplied H.
ReceiverModeName: TypeAlias = Literal[
    "supplied_channel",
    "pilot_estimated",
    "merlin_estimated",
]


class FullLoopCell(TypedDict):
    """One actual matched physical receiver cell; all I/Q stays in original producer coordinates."""

    physical_bin: PhysicalCarrierIndex
    frequency_hz: CarrierFrequencyHz
    channel_symbol_index: int
    source_symbol_index: int | None
    profile_id: int | None
    modulation_order: ConstellationOrder
    reference_amplitude: float
    before_equalization: IqCoordinates
    after_equalization: IqCoordinates
    reference_iq: IqCoordinates | None
    llrs: list[float]


# Availability and exceptional conditions; JSON never encodes NaN or infinity.
DownstreamMerStatus: TypeAlias = Literal[
    "available",
    "perfect_reference",
    "no_samples",
    "invalid_samples",
    "sample_count_mismatch",
    "zero_signal_power",
    "non_finite_result",
    "unsupported_modulation",
]


class MerResult(TypedDict):
    """Power sums use every received sample and its corresponding reference symbol."""

    mer_db: MerDecibels | None
    sample_count: int
    signal_power: ReferenceIqEnergy | None
    error_power: ErrorIqEnergy | None
    rms_evm_percent: float | None
    calculation_status: DownstreamMerStatus


class FullLoopQamView(TypedDict):
    """Scientific metrics over every selected retained cell, separate from display pagination."""

    selection: FullLoopCellSelection
    receiver_mode: ReceiverModeName
    raw_reference_plane: str
    equalized_reference_plane: str
    cells: list[FullLoopCell]
    raw_nearest_mer: MerResult
    equalized_nearest_mer: MerResult
    raw_tx_reference_mer: MerResult | None
    equalized_tx_reference_mer: MerResult | None


class HardDecision(TypedDict):
    """A hard decision in the reference's unit-average-energy coordinate system."""

    label: int
    reference_iq: IqCoordinates
    error_iq: IqCoordinates
    distance_squared: float


class ScaledDecision(TypedDict):
    """Original-coordinate nearest decision plus its explicit unit-energy reference coordinates."""

    normalized_iq: IqCoordinates
    normalized: HardDecision
    reference_iq: IqCoordinates
    error_iq: IqCoordinates
    distance_squared: float


class FullLoopCellDecisionRow(TypedDict):
    """A diagnostic physical decision; production FEC continues to use its original soft values."""

    cell: FullLoopCell
    decision: ScaledDecision


class LlrStatistics(TypedDict):
    """Exact bounded likelihood statistics; sign convention remains the producer's log P(0)/P(1)."""

    count: int
    minimum: float | None
    maximum: float | None
    mean: float | None
    histogram: list[int]
    histogram_limit: float


class FullLoopCellDecisions(TypedDict):
    """Bounded physical decisions and statistics over explicit actual selected-cell soft data."""

    selection: FullLoopCellSelection
    rows: list[FullLoopCellDecisionRow]
    llr_first_selected_cell: int
    llr_selected_cells: int
    llr_statistics: LlrStatistics


class FullLoopInputSummary(TypedDict):
    """Bounded original input identity summary; measured provenance stays separate from outcomes."""

    profile_id: int
    key: ScenarioKey
    profile_sources: list[CaptureProvenance]
    measurement_sources: list[CaptureProvenance]
    channel_source: CaptureProvenance | None
    source_kind: str
    source_sha256: str | None


class PayloadRecovery(TypedDict):
    """Whole-run payload counts separating decoder rejection, source mismatches and unfinished words."""

    generated: int
    recovered: int
    rejected: int
    mismatched: int
    unrecovered: int


class FullLoopStageRetention(TypedDict):
    """One finite stage and actual-phase selection; no source or reconstructed values are requested."""

    stage: TestPointId
    max_events: int
    observation_only: bool


class FullLoopObservationInput(TypedDict):
    """Editable bounded policy, frozen by FullLoopObservationPolicy before attaching to a request."""

    stages: list[FullLoopStageRetention]
    max_events: int
    max_elements_per_event: int
    max_total_elements: int
    max_retained_bytes: int


class FullLoopSweepInfo(TypedDict):
    """Constant-size policy totals plus finite original/selected identity inventories."""

    selection: str
    source_profile_ids: list[int]
    selected_profile_ids: list[int]
    total_profile_assignments: int
    requested_observation_duration_ms: int
    maximum_sequential_runtime_ms: int
    maximum_retained_word_details: int


class FullLoopReceiverArchiveInput(TypedDict):
    """Reducible application-history caps; zero omits that role/event without fabricating data."""

    payload_cells: int
    ncp_cells: int
    protected_cells_per_stream: int
    decoder_llrs: int
    max_retained_bytes: int


class ConfiguredRxmerSnapshot(TypedDict):
    """Configured upstream RxMER over the complete physical FFT, before receiver execution."""

    configuration_generation: int
    source_ids: list[int]
    policy: RxmerPlaybackPolicy
    symbol: int
    symbol_count: int
    source_index: int | None
    readings_db: list[MerDecibels | None]
    frequencies_hz: list[CarrierFrequencyHz] | None
    contributors: list[PlaybackContribution]


class PreEqOrigin(TypedDict):
    """Provenance of the exact admitted PNM file or multipart source envelope."""

    sha256: str
    octets: int
    captured_messages: int | None


class SourceProvenance(TypedDict):
    """Immutable full-file identity; original bytes are owned once by the application."""

    name: str
    sha256: str
    byte_length: int
    capture_time: int | None
    file_kind: str
    format_major: int
    format_minor: int


class ChannelFrame(TypedDict):
    """None preserves an excluded/unavailable carrier, never a fabricated unity response."""

    key: ScenarioKey
    source: SourceProvenance
    capture_time: int
    iq: list[IqCoordinates | None]


# Supported downstream spacing; determines FFT size rather than duplicating it.
SubcarrierSpacing: TypeAlias = Literal[
    "25000",
    "50000",
]


class TransmissionSettings(TypedDict):
    """Pilot/control roles are separate."""

    occupied_bandwidth_hz: ChannelBandwidthHz
    subcarrier_spacing: SubcarrierSpacing
    cyclic_prefix_samples: int
    roll_off_samples: int
    time_interleaver_depth: int


# How compatible per-carrier residual observations condition the simulated channel.
PlaybackMode: TypeAlias = Literal[
    "single",
    "average",
    "hold",
    "interpolate",
]


class MeasurementSequenceInfo(TypedDict):
    """Accepted clock metadata; durations use the existing integer sample cadence."""

    mode: PlaybackMode
    source_count: int
    interval_symbols: int
    interval_milliseconds: float
    last_transition_symbol: int
    last_transition_milliseconds: float


class MeasurementContribution(TypedDict):
    """One actual contributor to an immutable residual snapshot."""

    index: int
    weight: float
    provenance: CaptureProvenance


class MeasurementResidual(TypedDict):
    """One equivalent residual query; no fabricated combined capture epoch."""

    symbol: int
    normalized_power: list[float | None]
    contributors: list[MeasurementContribution]


class MeasurementSequencePreview(TypedDict):
    """Bounded equivalent RxMER view, distinct from a captured RxMER observation."""

    view: MeasurementView
    grid: FrequencyGrid
    symbol: int
    contributors: list[MeasurementContribution]


class ConfiguredResponsePreview(TypedDict):
    """Configured synthetic response on an original source grid; never a measured capture."""

    profile_id: int
    grid: FrequencyGrid
    view: MeasurementView
    projection: str
    reference_plane: str


class CapturedProfile(TypedDict):
    """One decoded captured profile, retaining source and exact frequency grid."""

    key: ScenarioKey
    source: SourceProvenance
    capture_time: int
    profile_id: int
    assignments: list[CarrierAssignment]


class ProfileCaptureHeader(TypedDict):
    """Exact supported source header, distinct from a simulated control message."""

    file_type: str
    file_type_version: int
    major_version: int
    minor_version: int
    capture_time: int


# Original representation, distinct from decoded intermediate JSON.
CaptureKind: TypeAlias = Literal[
    "BinaryPnm",
    "DecodedJson",
]


class ProfileCaptureInfo(TypedDict):
    """Small original header/catalog snapshot; compact schemes have a separate bounded query."""

    header: ProfileCaptureHeader
    key: ScenarioKey
    profile_ids: list[int]
    source_profile_order: list[int]
    original_kind: CaptureKind


# Application classification of the assignment roles identified by OSSI.
CarrierType: TypeAlias = Literal[
    "data",
    "zero_bit_loaded",
    "continuous_pilot",
    "exclusion",
    "plc",
    "reserved",
    "unknown",
]


class CarrierLayoutSettings(TypedDict):
    """Downstream active, excluded, pilot and PLC bins in increasing physical frequency order."""

    zero_frequency_hz: CarrierFrequencyHz
    first_active_bin: PhysicalCarrierIndex
    active_end_exclusive: PhysicalCarrierIndex
    plc_first_bin: PhysicalCarrierIndex
    excluded_bins: list[PhysicalCarrierIndex]
    additional_continuous_pilots: list[PhysicalCarrierIndex]


class TransmitterPreviewInfo(TypedDict):
    """Scalar scientific metadata; source/loading remain separate from actual samples."""

    reference_plane: str
    key: ScenarioKey
    profile_id: int
    sources: list[CaptureProvenance]
    settings: TransmissionSettings
    layout: CarrierLayoutSettings
    source_kind: str
    source_sha256: str | None
    sample_count: int
    first_sample: int
    generated_source_bits: int
    warmup_symbols: int
    source_exhausted: bool


class TransmitterSpectrumBucket(TypedDict):
    """Exact original FFT bin span and extrema in dB re one normalized unit squared/Hz."""

    first_bin: int
    last_bin: int
    minimum_db: float | None
    maximum_db: float | None


class TransmitterSpectrum(TypedDict):
    """Actual centered Welch PSD extrema; frequency axes use original grid metadata."""

    reference_plane: str
    density_units: str
    sample_rate_hz: SampleRateHz
    zero_frequency_hz: CarrierFrequencyHz
    spacing_hz: FftBinSpacingHz
    fft_samples: int
    averages: int
    equivalent_noise_bandwidth_hz: NoiseBandwidthHz
    buckets: list[TransmitterSpectrumBucket]


class WindowAcquisition(TypedDict):
    """Parameters used for a bandwidth-selected acquisition on actual time samples."""

    settings: SpectrumSettings
    calibration: WindowCalibration
    window: SpectrumWindowLabel
    window_samples: int
    requested_rbw_hz: ResolutionBandwidthHz


class ChannelPower(TypedDict):
    """Integrated linear PSD over a fixed inclusive physical FFT-bin band."""

    normalized_power: float
    dbmv: float | None
    equivalent_dbmv_per_6mhz: float | None
    bandwidth_hz: IntegrationBandwidthHz
    first_bin: int
    last_bin: int


class ChannelSpectrumBucket(TypedDict):
    """One bounded original-bin PSD bucket; its parent declares the logarithmic reference."""

    first_bin: int
    last_bin: int
    minimum_db: float | None
    maximum_db: float | None


class _ChannelSpectrumFields(TypedDict):
    """Existing PSD with explicit electrical units and full-band power independent of viewport."""

    reference_plane: str
    density_units: str
    bucket_units: str
    millivolts_squared_per_unit: float | None
    sample_rate_hz: SampleRateHz
    zero_frequency_hz: CarrierFrequencyHz
    spacing_hz: FftBinSpacingHz
    fft_samples: int
    averages: int
    equivalent_noise_bandwidth_hz: NoiseBandwidthHz
    channel_power: ChannelPower
    normalized_power_db: float | None
    buckets: list[ChannelSpectrumBucket]


class ChannelSpectrum(_ChannelSpectrumFields, total=False):
    """Existing PSD with explicit electrical units and full-band power independent of viewport."""

    acquisition: WindowAcquisition




class MceSettings(TypedDict):
    """Numerical receiver policies, independent of the applied channel and noise powers."""

    minimum_variance: float
    averaging_symbols: int


class ConstellationSelection(TypedDict):
    """Profile and optional inclusive physical carrier-center bounds."""

    requested_pairs: int
    profile_id: int
    start_hz: CarrierFrequencyHz | None
    stop_hz: CarrierFrequencyHz | None
    capture_ncp: bool


class ProtectedCaptureSelection(TypedDict):
    """Finite opt-in capture of all four protected streams."""

    pairs_per_stream: int
    first_channel_symbol: int
    end_channel_symbol_exclusive: int


class _FullLoopOptionSettingsFields(TypedDict):
    """Typed editable execution/detail policy; a request freezes an independently validated copy."""

    duration_ms: int
    max_iterations: int
    max_runtime_ms: int
    max_retained_words: int
    noise_seed: int
    receiver_mode: ReceiverModeName
    mce: MceSettings
    constellation: ConstellationSelection | None
    protected_constellation: ProtectedCaptureSelection | None


class FullLoopOptionSettings(_FullLoopOptionSettingsFields, total=False):
    """Typed editable execution/detail policy; a request freezes an independently validated copy."""

    execution_policy: ExecutionPolicy


# Scope explicitly shared by default FEC and profile summaries.
MetricScope: TypeAlias = Literal[
    "ObservationWindow",
    "AllCompleted",
    "ObservationCells",
]


class FecCounters(TypedDict):
    """Serialize snapshots for adapters; updates accept completed decoder outcomes only."""

    total_cw: int
    ccw: int
    ufec: int
    clean_cw: int
    undetected_errors: int


class FecReport(TypedDict):
    """Decoder outcome counters derived from actual hard-decision changes and acceptance."""

    scope: MetricScope
    counters: FecCounters


class FullLoopStageInfo(TypedDict):
    """Actual retained availability; absence is never filled with ideal/generated placeholders."""

    stage: TestPointId
    snapshots: int
    retained_elements: int


# Run interval; startup/drain observations are never automatically payload truth.
RunPhase: TypeAlias = Literal[
    "warmup",
    "observation",
    "drain",
]


class SoftHistogramBin(TypedDict):
    """One original fixed interval; interior lower bounds are inclusive, upper bounds exclusive."""

    low: float
    high: float
    count: int


class SoftHistogram(TypedDict):
    """Equal-width histogram with explicit open outer endpoints and original total count."""

    half_width: float
    total_values: int
    shown_values: int
    bins: list[SoftHistogramBin]


class SoftEnvelope(TypedDict):
    """Exact extrema of one contiguous original-index group, never a sampled or interpolated trace."""

    first: int
    last: int
    minimum: float
    maximum: float


class SoftValueView(TypedDict):
    """Actual finite soft values summarized for display, without probability or BER inference."""

    sign_convention: str
    statistics: LlrStatistics
    full: SoftHistogram
    near_zero: SoftHistogram
    negative_limit_count: int
    positive_limit_count: int
    sequence_abs_limit: float
    sequence: list[SoftEnvelope]


class FullLoopCellSoftView(TypedDict):
    """Explicit selected physical-cell soft sequence, separate from coding-order decoder inputs."""

    selection: FullLoopCellSelection
    source_plane: str
    view: SoftValueView

class NoSignalReference(TypedDict):
    """Signal event with no applicable amplitude reference."""

    kind: Literal["not_applicable"]


class SubcarrierRmsReference(TypedDict):
    """RMS amplitude of an ordinary subcarrier used for normalization."""

    kind: Literal["other_subcarrier_rms"]
    rms: float


# Describes the amplitude basis of an observed signal event.
SignalReference: TypeAlias = NoSignalReference | SubcarrierRmsReference


class ProfileRoleCount(TypedDict):
    """Original source-role count, using the established presentation order."""

    kind: CarrierType
    count: int


class ProfileSummary(TypedDict):
    """Uncoded useful-symbol summary; no FEC/CP/MAC or measured-throughput inference."""

    profile_id: int
    origin: ProfileOrigin
    capture_time: int
    carrier_count: int
    role_counts: list[ProfileRoleCount]
    data_bits_per_useful_symbol: int
    uncoded_data_capacity_bps: int
    capacity_complete: bool


class ProfileCoordinate(TypedDict):
    """Exact original coordinate, without FFT-grid normalization or resampling."""

    offset: int
    physical_carrier: int
    frequency_hz: CarrierFrequencyHz


class ProfileRoleBucket(TypedDict):
    """One selected role's actual support and loading extrema inside an original bucket."""

    kind: CarrierType
    first: ProfileCoordinate
    last: ProfileCoordinate
    count: int
    minimum_bit_loading: int | None
    maximum_bit_loading: int | None


class ProfileMetricBucket(TypedDict):
    """Raw scientific extrema and explicit gaps; pixel transforms remain presentation work."""

    start: int
    count: int
    first_value: ProfileCoordinate | None
    minimum: float | None
    maximum: float | None
    gap: bool
    roles: list[ProfileRoleBucket]


class ProfileSeriesView(TypedDict):
    """One selected original profile's bounded metric/role view."""

    profile_id: int
    buckets: list[ProfileMetricBucket]


class ProfileInspection(TypedDict):
    """Owned multi-profile observation, retaining original provenance without a hidden run."""

    key: ScenarioKey
    sources: list[CaptureProvenance]
    metric: ProfileMetric
    start: int
    count: int
    first_frequency_hz: CarrierFrequencyHz
    last_frequency_hz: CarrierFrequencyHz
    profiles: list[ProfileSummary]
    selected_role_counts: list[ProfileRoleCount]
    series: list[ProfileSeriesView]


class ModulationParameters(TypedDict):
    """Physical modulation parameters, distinct from the OSSI assignment role."""

    constellation: str
    bit_loading: BitsPerCell
    shannon_minimum_mer_db: float


class ProfileSchemeInfo(TypedDict):
    """One original compact range with authoritative coordinates and assignment interpretation."""

    source_index: int
    first_offset: int
    count: int
    first_physical_carrier: int
    last_physical_carrier: int
    first_frequency_hz: CarrierFrequencyHz
    last_frequency_hz: CarrierFrequencyHz
    modulation_order_code: int
    modulation_order: str
    carrier_type: CarrierType
    bit_loading: BitsPerCell | None
    display_label: str
    constellation: str | None
    ideal_shannon_snr_db: float | None
    preamble: ModulationParameters | None


class ProfileSchemeWindow(TypedDict):
    """Bounded page of original compact scheme records, never reconstructed source ranges."""

    profile_id: int
    start: int
    total: int
    schemes: list[ProfileSchemeInfo]


class PlcProbeGrid(TypedDict):
    """Full PLC block geometry; event element_start/shape identify a selected flat window."""

    spacing: SubcarrierSpacing
    symbols: int
    subcarriers_per_symbol: int


class PhysicalProbeGrid(TypedDict):
    """Full physical frequency coordinates retained on selected observation windows."""

    spacing: SubcarrierSpacing
    zero_frequency_hz: CarrierFrequencyHz


class WaveformGeometry(TypedDict):
    """Per-run snapshot; changing prefix or roll-off requires constructing new stages."""

    settings: TransmissionSettings


class WaveformProbeGrid(TypedDict):
    """Full waveform numerology retained even when only a few samples/bins are selected."""

    geometry: WaveformGeometry
    sample_rate_hz: SampleRateHz


class InterleaverSettings(TypedDict):
    """Immutable validated settings; no physical PLC/CP/excluded bins in this domain."""

    spacing: SubcarrierSpacing
    cells: int
    depth: int


# Uniform positive-bit-loaded NCP profile; no zero-loaded NCP cells in this mode.
NcpModulation: TypeAlias = Literal[
    "qpsk",
    "qam16",
    "qam64",
]


class CellProbeGrid(TypedDict):
    """Complete cell-domain geometry and explicit synchronized-session origin."""

    settings: InterleaverSettings
    origin_symbol: int
    ncp_modulation: NcpModulation


# Diagnostic source-cell role from the actual TX packing plan; never an RX input.
TransmitCellRole: TypeAlias = Literal[
    "data",
    "ncp",
    "filler",
    "pilot",
]


class _ProbeContextFields(TypedDict):
    """Caller-assigned run/config identities and optional stage-specific time metadata."""

    run_id: str
    configuration_id: str
    phase: RunPhase
    source_symbol_index: int | None
    channel_symbol_index: int | None
    sample_start_index: int | None
    codeword_index: int | None
    profile_id: int | None
    plc_phase: int | None
    reference: SignalReference
    plc_grid: PlcProbeGrid | None
    physical_grid: PhysicalProbeGrid | None
    waveform_grid: WaveformProbeGrid | None
    cell_grid: CellProbeGrid | None


class ProbeContext(_ProbeContextFields, total=False):
    """Caller-assigned run/config identities and optional stage-specific time metadata."""

    transmit_cell_roles: list[TransmitCellRole]


class FullLoopSpectrum(TypedDict):
    """Actual original sample accounting and normalized PSD over one contiguous retained span."""

    stage: TestPointId
    context: ProbeContext
    first_sample: int
    available_samples: int
    used_samples: int
    snapshots_used: int
    power: TransmitterSpectrum


class FullLoopChannelSpectrum(TypedDict):
    """Full-band electrical PSD with original source context and explicit scalar derivation."""

    stage: TestPointId
    context: ProbeContext
    source_reference_plane: str
    derived_amplitude: float
    first_sample: int
    available_samples: int
    used_samples: int
    snapshots_used: int
    power: ChannelSpectrum


class FullLoopPhysicalBin(TypedDict):
    """Original complex bin and instantaneous squared magnitude; missing and zero stay distinct."""

    physical_bin: int
    iq: IqCoordinates | None
    linear_power: float | None
    power_db: float | None


class FullLoopPhysicalBins(TypedDict):
    """Bounded actual bin window with original observation context and phase-specific layout."""

    stage: TestPointId
    retained_index: int
    context: ProbeContext
    element_start: int
    total_elements: int
    retained_elements: int
    power_units: str
    layout: PhysicalLayoutView
    bins: list[FullLoopPhysicalBin]


class FullLoopAmplifierBins(TypedDict):
    """Original TX bin observation plus an explicitly identified amplifier-only projection."""

    boundary: AmplifierBoundary
    reference_plane: str
    amplitude: float
    observation: FullLoopPhysicalBins


class FullLoopLlrObservation(TypedDict):
    """Actual retained coding-order LDPC soft-value statistics, separate from all-word totals."""

    context: ProbeContext
    element_start: int
    total_elements: int
    sign_convention: str
    statistics: LlrStatistics


class FullLoopDecoderSoftView(TypedDict):
    """Actual retained payload LDPC input with original coding-order context and element extent."""

    stage: TestPointId
    context: ProbeContext
    element_start: int
    total_elements: int
    view: SoftValueView


class FullLoopReceiverArchiveInfo(TypedDict):
    """Actual copied counts/budget and original decoder identity; absent observations stay absent."""

    policy: FullLoopReceiverArchiveInput
    receiver_mode: ReceiverModeName
    retained_bytes: int
    payload_cells: int
    ncp_cells: int
    plc_data_cells: int
    plc_preamble_cells: int
    continuous_pilot_cells: int
    scattered_pilot_cells: int
    decoder_llrs: int
    decoder_snapshot_index: int | None
    decoder_context: ProbeContext | None
    decoder_element_start: int | None
    decoder_total_elements: int | None


class _ControllerSlot(TypedDict):
    """Index of a Rust-owned object within its original downstream controller scope."""

    scope: int
    slot: int


class RxMerSourceIdentity(_ControllerSlot):
    """Controller and slot of an admitted downstream RxMER measurement."""


class ChannelEstimateIdentity(_ControllerSlot):
    """Controller and slot of an admitted downstream channel estimate."""


class ExperimentIdentity(_ControllerSlot):
    """Controller and slot of a prepared downstream experiment."""


class RxMerSelectionIndividual(TypedDict):
    """Use the RxMER capture selected by its controller-assigned identity."""

    Individual: RxMerSourceIdentity


class RxMerSelectionInterpolateAt(TypedDict):
    """Interpolate the admitted RxMER captures at the requested capture time."""

    InterpolateAt: int


# Static RxMER preparation policy; independent experiments are not playback.
RxMerSelection: TypeAlias = (
    Literal["Each"]
    | RxMerSelectionIndividual
    | Literal["AverageAll"]
    | RxMerSelectionInterpolateAt
)


class ChannelSelectionExplicit(TypedDict):
    """Use the channel estimate selected by its controller-assigned identity."""

    Explicit: ChannelEstimateIdentity


class ChannelSelectionNearestWithin(TypedDict):
    """Select the closest channel estimate within the allowed time difference."""

    NearestWithin: int


# Explicit response policy; no omitted-policy unity fallback.
ChannelSelection: TypeAlias = (
    Literal["Unity"]
    | ChannelSelectionExplicit
    | ChannelSelectionNearestWithin
)


class MeasurementSources(TypedDict):
    """Selected contributors and original provenance, including explicit response reuse."""

    rxmer: list[RxMerSourceIdentity]
    epochs: list[int]
    weights: list[float]
    operation: RxMerSelection
    target_epoch: int | None
    channel: ChannelEstimateIdentity | None
    channel_policy: ChannelSelection
    rxmer_sources: list[CaptureProvenance]
    channel_source: CaptureProvenance | None
    missing_policy: str


class ExportSummary(TypedDict):
    """Conversion summary computed from full-resolution input, never the viewport."""

    captures: int
    samples: int
    missing: int
    rounded: int
    clipped: int
    maximum_rounding_db: float
    maximum_change_db: float
    bytes: int


class RxMerDesignLimits(TypedDict):
    """Existing input/resource limits, separate from measured observations or PHY requirements."""

    minimum_mer_db: float
    maximum_mer_db: float
    maximum_captures: int
    maximum_values: int
    maximum_value_edits: int
    maximum_random_standard_deviation_db: float
    maximum_absolute_tilt_db: float
    maximum_ripple_peak_to_peak_db: float
    maximum_notch_depth_db: float
    minimum_echo_distance_metres: float
    maximum_echo_distance_metres: float


class RandomVariation(TypedDict):
    """Independent Gaussian dB offsets, applied before all frequency effects."""

    standard_deviation_db: float
    seed: int


class CaptureScopeAll(TypedDict):
    """Apply the edit to every capture in the baseline collection."""

    mode: Literal["all"]


class CaptureScopeRange(TypedDict):
    """Apply the edit from the first through last capture, using one-based inclusive positions."""

    mode: Literal["range"]
    first: int
    last: int


# One-based inclusive capture selection, independent of subcarrier coordinates.
CaptureScope: TypeAlias = (
    CaptureScopeAll
    | CaptureScopeRange
)


class Tilt(TypedDict):
    """Signed high-edge minus low-edge MER change, low edge anchored at zero change."""

    scope: CaptureScope
    tilt_db: float


class RippleSpacingFrequency(TypedDict):
    """Set the separation between successive ripple peaks in hertz."""

    mode: Literal["frequency"]
    spacing_hz: RippleSpacingHz


class RippleSpacingEchoDistance(TypedDict):
    """Derive ripple spacing from echo path length and propagation velocity factor."""

    mode: Literal["echo_distance"]
    distance_metres: float
    velocity_factor: float


# Physical interpretation used only to suggest crest spacing; no phase is inferred.
RippleSpacing: TypeAlias = (
    RippleSpacingFrequency
    | RippleSpacingEchoDistance
)


class Ripple(TypedDict):
    """Cosine-shaped MER edit; peak-to-peak depth is independent of physical echo strength."""

    scope: CaptureScope
    peak_to_peak_db: float
    spacing: RippleSpacing


class Notch(TypedDict):
    """Lowered MER over a frequency band with optional raised-cosine edge transitions."""

    scope: CaptureScope
    center_hz: CarrierFrequencyHz
    bandwidth_hz: ChannelBandwidthHz
    depth_db: float
    edge_hz: ChannelBandwidthHz


class ValueEdit(TypedDict):
    """Explicit final value replacement on exact carrier centers; missing values persist."""

    scope: CaptureScope
    first_hz: CarrierFrequencyHz
    last_hz: CarrierFrequencyHz
    value_db: float


class RxmerRecipe(TypedDict):
    """Version-neutral typed edit recipe. File/WB schema versioning belongs to adapters."""

    random_variation: RandomVariation | None
    tilt: Tilt | None
    ripple: Ripple | None
    notch: Notch | None
    edits: list[ValueEdit]


# Pinned attenuation dataset, independent of velocity-only echo presets.
CableModel: TypeAlias = Literal[
    "belden1694a_v1",
]


# Cable-distance entry units; the serialized value retains the user's selection.
LengthUnit: TypeAlias = Literal[
    "feet",
    "metres",
]


class AdditionalLossOff(TypedDict):
    """Apply no additional loss to the response."""

    mode: Literal["off"]


class AdditionalLossManual(TypedDict):
    """Apply the specified tilt in decibels."""

    mode: Literal["manual"]
    tilt_db: float


class AdditionalLossCable(TypedDict):
    """Calculate loss from the selected cable model and length."""

    mode: Literal["cable"]
    cable: CableModel
    length: float
    unit: LengthUnit


# Additional response configuration; Off preserves the original numerical path.
AdditionalLoss: TypeAlias = (
    AdditionalLossOff
    | AdditionalLossManual
    | AdditionalLossCable
)


class CarrierMer(TypedDict):
    """Owned same-bin MER diagnostic sums, never decoder inputs."""

    subcarrier: PhysicalCarrierIndex
    scope: MetricScope
    samples: int
    signal_power: float
    error_power: float
    mer: MerDecibels | None


class FullLoopCarrierPerformance(TypedDict):
    """One original source carrier with actual diagnostic MER and independent ideal capacity."""

    source_offset: int
    frequency_hz: CarrierFrequencyHz
    role: CarrierType
    measurement: CarrierMer
    ideal_shannon_mer_db: MerDecibels | None


class FullLoopProfilePerformance(TypedDict):
    """Owned complete-source-grid performance; scientific result and source scopes stay explicit."""

    profile_id: int
    key: ScenarioKey
    status: ChannelJobStatus
    fec: FecReport
    ber: float | None
    unrecovered_generated_payloads: int
    points: list[FullLoopCarrierPerformance]
    error: str | None
    reference_plane: str


# Transmission direction, distinct from source/channel time identity.
SignalDirection: TypeAlias = Literal[
    "transmit",
    "receive",
]


# Index domain of observed values; sparse pilot records retain their own bin IDs.
SignalDomain: TypeAlias = Literal[
    "physical_fft_bin",
    "reduced_carrier",
    "codeword_bit",
    "message_byte",
    "control_message",
    "codeword_cell",
    "plc_cell",
    "time_sample",
    "parameter",
    "cell_bit",
]


# Units of the payload; typed records carry separately named amplitude/power fields.
ProbeUnits: TypeAlias = Literal[
    "binary",
    "octet",
    "normalized_iq",
    "dimensionless_gain",
    "typed_record",
    "qam_label",
    "log_likelihood",
]


class TransportCellPilotPlaceholder(TypedDict):
    """Reserve a transport cell for pilot insertion."""

    kind: Literal["pilot_placeholder"]


class TransportCellSample(TypedDict):
    """Carry the complex sample assigned to this transport cell."""

    kind: Literal["sample"]
    iq: IqCoordinates


# Interleaver value; outer None represents unavailable history, not a pilot.
TransportCell: TypeAlias = (
    TransportCellPilotPlaceholder
    | TransportCellSample
)


class StageSequenceSegment(TypedDict):
    """One contributing original frame interval and its explicit diagnostic sequence coordinates."""

    retained_index: int
    channel_symbol_index: int
    original_sample_start: int
    element_start: int
    total_elements: int
    retained_elements: int
    sequence_start: int
    sample_count: int
    analyzed_samples: int


# Explicit termination of finite diagnostic collection; no missing samples are synthesized.
StageSequenceStop: TypeAlias = Literal[
    "end_of_retained_history",
    "work_limit",
    "frame_limit",
    "incompatible_context",
    "channel_symbol_gap",
    "original_stride_mismatch",
    "missing_frame_prefix",
    "incomplete_frame",
]


class FullLoopSequenceSpectrum(TypedDict):
    """Normalized stage-sequence PSD, distinct from a physically continuous waveform observation."""

    stage: TestPointId
    sampling_basis: str
    context: ProbeContext
    physical_stride_samples: int
    physically_contiguous: bool
    available_samples: int
    used_samples: int
    segments: list[StageSequenceSegment]
    stop: StageSequenceStop
    power: TransmitterSpectrum


class FullLoopCalibratedSequenceSpectrum(TypedDict):
    """Two unit projections of one ordered-frame estimate; calibration never changes sampling basis."""

    sequence: FullLoopSequenceSpectrum
    power: ChannelSpectrum


class FullLoopResponseSourceConfigured(TypedDict):
    """Inspect the frequency response supplied to the channel model."""

    kind: Literal["configured"]


class FullLoopResponseSourceReceiverEstimate(TypedDict):
    """Inspect the receiver estimate retained at the selected snapshot."""

    kind: Literal["receiver_estimate"]
    snapshot: int


# Explicit response source; absence of H-hat never selects configured H implicitly.
FullLoopResponseSource: TypeAlias = (
    FullLoopResponseSourceConfigured
    | FullLoopResponseSourceReceiverEstimate
)


class ResponseDiagnostics(TypedDict):
    """Response curves and centered band-limited impulse power on the fixed sample clock."""

    gain_db: list[float | None]
    phase_degrees: list[float | None]
    real: list[float | None]
    imaginary: list[float | None]
    delay_microseconds: list[float]
    impulse_db_relative_peak: list[float]
    peak_delay_microseconds: float
    peak_extra_path_feet: float
    peak_two_way_spacing_feet: float
    available_bins: int


class FullLoopResponse(TypedDict):
    """Full original bounded 4K/8K response curves and band-limited impulse diagnostics."""

    source: FullLoopResponseSource
    reference_plane: str
    channel_symbol_index: int | None
    zero_frequency_hz: CarrierFrequencyHz
    spacing_hz: CarrierSpacingHz
    velocity_factor: float
    diagnostics: ResponseDiagnostics


class DescriptorMeaningNumerology(TypedDict):
    """FFT length in samples and the spacing between adjacent subcarriers in hertz."""

    kind: Literal["numerology"]
    fft_samples: int
    spacing_hz: CarrierSpacingHz


class DescriptorMeaningCyclicPrefix(TypedDict):
    """Length of the cyclic prefix in samples."""

    kind: Literal["cyclic_prefix"]
    samples: int


class DescriptorMeaningRollOff(TypedDict):
    """Length of the window rolloff in samples."""

    kind: Literal["roll_off"]
    samples: int


class DescriptorMeaningSubcarrierZeroFrequency(TypedDict):
    """Absolute center frequency of physical subcarrier zero in hertz."""

    kind: Literal["subcarrier_zero_frequency"]
    frequency_hz: CarrierFrequencyHz


class DescriptorMeaningInterleaverDepth(TypedDict):
    """Number of symbols spanned by the interleaver."""

    kind: Literal["interleaver_depth"]
    symbols: int


class DescriptorMeaningPrimaryCapability(TypedDict):
    """Indicate whether the descriptor enables primary capability."""

    kind: Literal["primary_capability"]
    enabled: bool


class DescriptorMeaningPhysicalAssignment(TypedDict):
    """Assign a physical carrier role over the indicated range."""

    kind: Literal["physical_assignment"]
    role: PhysicalCarrierRole
    first: int
    last: int


class DescriptorMeaningProfileAssignment(TypedDict):
    """Describe the bit loading and assignment of carriers in a profile."""

    kind: Literal["profile_assignment"]
    default: bool
    bits_per_carrier: int
    modulation_order: ConstellationOrder | None
    first: int
    last: int


# Accepted fixed-subset meanings, separate from display labels and endpoint capabilities.
DescriptorMeaning: TypeAlias = (
    DescriptorMeaningNumerology
    | DescriptorMeaningCyclicPrefix
    | DescriptorMeaningRollOff
    | DescriptorMeaningSubcarrierZeroFrequency
    | DescriptorMeaningInterleaverDepth
    | DescriptorMeaningPrimaryCapability
    | DescriptorMeaningPhysicalAssignment
    | DescriptorMeaningProfileAssignment
)


class DescriptorField(TypedDict):
    """Exact wire TLV and offset plus semantic values supplied by the descriptor owner."""

    kind: int
    offset: int
    value: list[int]
    meaning: DescriptorMeaning


class DescriptorInspection(TypedDict):
    """Owned decoded identity/fields from a CRC-validated actual management packet."""

    channel_id: int
    profile_id: int | None
    change_count: int
    fields: list[DescriptorField]


class FullLoopPlcMessage(TypedDict):
    """One CRC-validated actual TX packet and decoded fixed descriptor, never a received MAC claim."""

    message_type: int
    source_address: list[int]
    packet_bytes: list[int]
    descriptor: DescriptorInspection
    last_frame_context: ProbeContext
    last_frame_end_sample: int
    completely_transmitted: bool


class FullLoopTransmitCell(TypedDict):
    """Original typed transport value; unknown role and unavailable delay history remain distinct."""

    cell_index: int
    value: TransportCell | None
    role: TransmitCellRole | None


class FullLoopTransmitCells(TypedDict):
    """Bounded original transmitted-cell window; role projection never changes producer state."""

    stage: TestPointId
    retained_index: int
    context: ProbeContext
    element_start: int
    total_elements: int
    retained_elements: int
    role_source: str
    cells: list[FullLoopTransmitCell]


# Batch lifecycle, independent of FEC success.
BatchStatus: TypeAlias = Literal[
    "Complete",
    "CompletedWithErrors",
    "Cancelled",
]


# Per-experiment lifecycle; complete does not mean zero errors.
RunStatus: TypeAlias = Literal[
    "Complete",
    "Cancelled",
    "RuntimeExceeded",
    "Failed",
    "NotStarted",
]


class EchoPath(TypedDict):
    """Complex path gain at an integer sample delay; no inferred physical cable length."""

    delay_samples: int
    gain: IqCoordinates


class ChannelFilterSettingsDiagonal(TypedDict):
    """Apply the channel response independently to each frequency bin."""

    mode: Literal["diagonal"]


class ChannelFilterSettingsEchoes(TypedDict):
    """Specify the propagation paths contributing to the channel impulse response."""

    mode: Literal["echoes"]
    paths: list[EchoPath]


class ChannelFilterSettingsCapturedFir(TypedDict):
    """Use captured filter coefficients with bounded delay and causal shift."""

    mode: Literal["captured_fir"]
    max_delay_samples: int
    causal_shift_samples: int
    maximum_rms_error: float
    maximum_bin_error: float


# Explicit channel-model selection, independent of receiver correction mode.
ChannelFilterSettings: TypeAlias = (
    ChannelFilterSettingsDiagonal
    | ChannelFilterSettingsEchoes
    | ChannelFilterSettingsCapturedFir
)


class PowerConditioning(TypedDict):
    """Downstream amplifier gain, attenuation and optional calibration of data and receiver noise levels."""

    amplifier_gain_db: float
    attenuation_db: float
    input_data_level_dbmv_per_6mhz: float | None
    amplifier_target_dbmv_per_6mhz: float | None
    receiver_noise_dbmv_hz: float | None


class ProcessingOptions(TypedDict):
    """Downstream receiver and channel processing options applied to the selected measurements."""

    mce: MceSettings
    channel_filter: ChannelFilterSettings
    additional_loss: AdditionalLoss
    power: PowerConditioning


class ConfiguredPhysicalLayout(TypedDict):
    """Configured full-FFT geometry with unchanged original source identity and capture grid."""

    reference_plane: str
    profile_id: int
    key: ScenarioKey
    sources: list[CaptureProvenance]
    layout: PhysicalLayoutView


class ChannelConfigurationInput(TypedDict):
    """Existing directional channel settings; defaults retain unity/relative/diagonal behavior."""

    additional_loss: AdditionalLoss
    power: PowerConditioning
    filter: ChannelFilterSettings


class PilotValue(TypedDict):
    """One actual pilot signal at a physical FFT bin, in increasing-bin output order."""

    bin: PhysicalCarrierIndex
    sequence_bit: int
    iq: IqCoordinates


class FullLoopStageDataBits(TypedDict):
    """Individual bits observed at the selected processing stage."""

    kind: Literal["bits"]
    values: list[int]


class FullLoopStageDataBytes(TypedDict):
    """Octets retained at the selected processing stage."""

    kind: Literal["bytes"]
    values: list[int]


class FullLoopStageDataIq(TypedDict):
    """In-phase and quadrature samples in stage order."""

    kind: Literal["iq"]
    values: list[IqCoordinates]


class FullLoopStageDataOptionalIq(TypedDict):
    """Complex samples in stage order with missing samples represented by None."""

    kind: Literal["optional_iq"]
    values: list[IqCoordinates | None]


class FullLoopStageDataQamLabels(TypedDict):
    """Constellation symbol labels in the order supplied to the mapper."""

    kind: Literal["qam_labels"]
    values: list[int]


class FullLoopStageDataTransportCells(TypedDict):
    """Transport cell values and unoccupied positions in their original order."""

    kind: Literal["transport_cells"]
    values: list[TransportCell | None]


class FullLoopStageDataPilots(TypedDict):
    """Pilot values retained at the selected stage."""

    kind: Literal["pilots"]
    values: list[PilotValue]


class FullLoopStageDataLlrs(TypedDict):
    """Soft bit log-likelihood ratios in decoder input order."""

    kind: Literal["llrs"]
    values: list[float]


# Actual selected values on the original stage domain, including explicit unavailable cells.
FullLoopStageData: TypeAlias = (
    FullLoopStageDataBits
    | FullLoopStageDataBytes
    | FullLoopStageDataIq
    | FullLoopStageDataOptionalIq
    | FullLoopStageDataQamLabels
    | FullLoopStageDataTransportCells
    | FullLoopStageDataPilots
    | FullLoopStageDataLlrs
)


class FullLoopStageSnapshot(TypedDict):
    """Actual retained event, or an owned bounded contiguous window of that event."""

    stage: TestPointId
    retained_index: int
    direction: SignalDirection
    context: ProbeContext
    domain: SignalDomain
    units: ProbeUnits
    element_start: int
    total_elements: int
    data: FullLoopStageData


# Stable error category independent of diagnostic wording.
ErrorCode: TypeAlias = Literal[
    "InvalidInput",
    "UnsupportedFormat",
    "UnsupportedDecoderContract",
    "UnsupportedCapability",
    "MissingSetting",
    "IncompatibleGrid",
    "IncompatibleRoles",
    "InvalidIdentifier",
    "AssociationFailed",
    "AmbiguousTimestamp",
    "MissingCoverage",
    "ResourceLimit",
    "Io",
    "Busy",
    "Engine",
]


class EngineErrorRecord(TypedDict):
    """Domain failure independent of filesystem, Qt and transport diagnostics."""

    code: str
    message: str


class NativeErrorRecord(TypedDict):
    """Structured preflight/import failure with optional original engine diagnostic."""

    code: ErrorCode
    message: str
    engine: EngineErrorRecord | None


class FullLoopMessageIssue(TypedDict):
    """First missing/invalid retained frame; earlier complete packets remain available."""

    retained_frame: int
    error: NativeErrorRecord


class FullLoopPlcMessages(TypedDict):
    """Bounded actual construction-message report with explicit reassembly and transmission coverage."""

    reference_plane: str
    retained_frames: int
    processed_frames: int
    pending_bytes: int
    packet_limit_reached: bool
    frame_limit_reached: bool
    messages: list[FullLoopPlcMessage]
    issue: FullLoopMessageIssue | None


class ReceiverReliability(TypedDict):
    """Bounded receiver-derived status; channel truth is never an input."""

    channel_symbol_index: int
    tracking: bool
    compared_pilots: int
    raw_noise_power: float

class ResolvedInteger(TypedDict):
    """An admitted integral setting and the source from which Rust obtained it."""

    value: int
    origin: Literal["Explicit", "Derived", "Defaulted"]


class ResolvedConfiguration(TypedDict):
    """Resolved downstream timing and bandwidth with original carrier grid and protected layout."""

    bandwidth: ResolvedInteger
    cyclic_prefix: ResolvedInteger
    roll_off: ResolvedInteger
    interleaver_depth: ResolvedInteger
    protocol: Literal["docsis31", "docsis40_fdd"]
    grid: FrequencyGrid
    layout: CarrierLayoutSettings


class CarrierEnergyTotals(TypedDict):
    """Energy and matched-pair totals accumulated over one bin in the observation window."""

    samples: int
    signal_power: ReferenceIqEnergy
    error_power: ErrorIqEnergy


class OcdRecord(TypedDict):
    """Immutable validated OCD with explicit/derived/defaulted origins."""

    key: ScenarioKey
    transmission: TransmissionSettings
    layout: CarrierLayoutSettings
    configuration: ResolvedConfiguration


class PrbsFill(TypedDict):
    """Explicit finite fill policy, independent of channel noise and duration."""

    target_bits: int
    seed: int


class FilePayload(TypedDict):
    """Raw bytes are deliberately absent from JSON metadata."""

    original_bytes: int
    target_bits: int
    fill: PrbsFill | None


class PayloadSourceConfigPrbs15(TypedDict):
    """Use the continuous PRBS15 sequence as the source."""

    kind: Literal["prbs15"]


class PayloadSourceConfigFile(TypedDict):
    """Use the admitted file bytes and their payload metadata as the source."""

    kind: Literal["file"]
    payload: FilePayload


# Immutable shared source configuration; raw file bytes never enter JSON output.
PayloadSourceConfig: TypeAlias = (
    PayloadSourceConfigPrbs15
    | PayloadSourceConfigFile
)


class RecoveredFile(TypedDict):
    """Original-file output only; JSON contains metadata, never the raw bytes."""

    original_bytes: int
    recovered_bits: int
    complete: bool


class DpdRecord(TypedDict):
    """Profile identity, original carrier assignments and accepted downstream capture provenance."""

    profile_id: int
    profile_ids: list[int]
    grid: FrequencyGrid
    carriers: list[CarrierAssignment]
    origin: ProfileOrigin
    sources: list[CaptureProvenance]
    established_bandwidth_hz: ChannelBandwidthHz | None


class RunLimits(TypedDict):
    """Finite execution/detail limits copied atomically by set_options."""

    runtime: int
    retained_words: int
    iterations: int


class DownstreamEvaluationSettings(TypedDict):
    """Mutable request; the controller takes an independent validated copy."""

    rxmer_selection: RxMerSelection
    channel_selection: ChannelSelection | None
    receiver_mode: ReceiverModeName
    processing: ProcessingOptions
    observation: int
    noise_seed: int
    prbs_seed: int
    profile_tolerance: int
    limits: RunLimits


class ProfilePerformance(TypedDict):
    """Observation-window source comparison; rates are payload information, not goodput."""

    scope: MetricScope
    profile_id: int
    compared_bits: int
    bit_errors: int
    post_fec_ber: float | None
    payload_rate: float | None


class RxMerFrame(TypedDict):
    """One measured RxMER frame, before any averaging or chart decimation."""

    key: ScenarioKey
    source: SourceProvenance
    capture_time: int
    mer_db: list[float | None]


class NoiseModelNoiseless(TypedDict):
    """Run the channel without injecting additive noise."""

    mode: Literal["noiseless"]


class NoiseModelAwgn(TypedDict):
    """Inject white Gaussian noise with the supplied sample power."""

    mode: Literal["awgn"]
    sample_power: float


class NoiseModelRxmer(TypedDict):
    """Derive carrier impairment from the supplied RxMER measurement frame."""

    mode: Literal["rxmer"]
    frame: RxMerFrame


# Exclusive residual source: no implicit thermal floor and no AWGN+RxMER sum.
NoiseModel: TypeAlias = (
    NoiseModelNoiseless
    | NoiseModelAwgn
    | NoiseModelRxmer
)


class ChannelImpairments(TypedDict):
    """Scientific settings without files, bindings or runtime state."""

    seed: int
    noise: NoiseModel
    response: ChannelFrame | None
    additional_loss: AdditionalLoss
    power: PowerConditioning


class ImpairmentEpoch(TypedDict):
    """A physical channel change relative to the first payload-observation symbol."""

    first_observation_symbol: int
    capture_time: int
    impairments: ChannelImpairments


class PlaybackConfiguration(TypedDict):
    """Frozen measurement inputs and explicit synthetic playback clock for a channel run."""

    profile: CapturedProfile
    frames: list[RxMerFrame]
    mode: PlaybackMode
    interval_symbols: int
    tolerance_seconds: int


class PilotEstimate(TypedDict):
    """One least-squares pilot estimate and its pre-update independent prediction."""

    bin: PhysicalCarrierIndex
    scattered: bool
    reference: IqCoordinates
    received: IqCoordinates
    response: IqCoordinates
    prior_prediction: IqCoordinates | None


class ChannelEstimate(TypedDict):
    """Finite CH-EST-RX output at one physical symbol; coefficients retain actual gain."""

    channel_symbol_index: int
    ready: bool
    observed_bins: int
    maximum_age_symbols: int
    phase_slope_radians_per_bin: float
    pilots: list[PilotEstimate]
    response: list[IqCoordinates]


# Capture completion is independent of the enclosing scientific job/FEC status.
ConstellationStatus: TypeAlias = Literal[
    "unavailable",
    "partial",
    "complete",
]


class _ProtectedPairFields(TypedDict):
    """One actual protected carrier, before/after correction, never payload-filtered."""

    physical_bin: PhysicalCarrierIndex
    frequency_hz: CarrierFrequencyHz
    channel_symbol_index: int
    plc_phase: int
    before_equalization: IqCoordinates
    after_equalization: IqCoordinates
    receiver_estimate_ready: bool
    used_in_current_fit: bool
    prior_channel_prediction: IqCoordinates | None
    pilot_reference: IqCoordinates | None


class ProtectedPair(_ProtectedPairFields, total=False):
    """One actual protected carrier, before/after correction, never payload-filtered."""

    reference_iq: IqCoordinates


class ProtectedStream(TypedDict):
    """Actual count/status per modulation/role; no sample repetition to fill a target."""

    modulation: str
    status: ConstellationStatus
    collected_pairs: int
    pairs: list[ProtectedPair]


class ProtectedConstellation(TypedDict):
    """Shared Rust/CLI result; includes acquisition and any later decoding failures."""

    schema_version: int
    selection: ProtectedCaptureSelection
    receiver_mode: ReceiverModeName
    continuous_pilots: ProtectedStream
    scattered_pilots: ProtectedStream
    plc_data: ProtectedStream
    plc_preamble: ProtectedStream


class _ConstellationPairFields(TypedDict):
    """Actual receive-stage samples for the same physical cell, before any display normalization."""

    channel_symbol_index: int
    source_symbol_index: int
    physical_bin: PhysicalCarrierIndex
    frequency_hz: CarrierFrequencyHz
    data_position: int
    profile_id: int
    modulation_order: ConstellationOrder
    before_equalization: IqCoordinates
    after_equalization: IqCoordinates
    llrs: list[float]


class ConstellationPair(_ConstellationPairFields, total=False):
    """Actual receive-stage samples for the same physical cell, before any display normalization."""

    reference_iq: IqCoordinates


class _NcpConstellationPairFields(TypedDict):
    """One CRC-classified NCP cell with matched physical receive coordinates."""

    channel_symbol_index: int
    source_symbol_index: int
    physical_bin: PhysicalCarrierIndex
    frequency_hz: CarrierFrequencyHz
    data_position: int
    modulation_order: ConstellationOrder
    before_equalization: IqCoordinates
    after_equalization: IqCoordinates
    llrs: list[float]


class NcpConstellationPair(_NcpConstellationPairFields, total=False):
    """One CRC-classified NCP cell with matched physical receive coordinates."""

    reference_iq: IqCoordinates


class _ConstellationResultFields(TypedDict):
    """Bounded paired data plus its selection and explicit scientific reference plane."""

    schema_version: int
    selection: ConstellationSelection
    status: ConstellationStatus
    collected_pairs: int
    reference: str
    channel_coefficients: str
    pairs: list[ConstellationPair]


class ConstellationResult(_ConstellationResultFields, total=False):
    """Bounded paired data plus its selection and explicit scientific reference plane."""

    ncp_pairs: list[NcpConstellationPair]

class Duration(TypedDict):
    """Physical or elapsed interval in whole seconds plus subsecond nanoseconds."""

    secs: int
    nanos: int


class DownstreamPerformanceRecord(TypedDict):
    """Executed experiment snapshot, retaining the complete existing job diagnostics."""

    status: RunStatus
    sources: MeasurementSources
    ocd: OcdRecord
    dpd: DpdRecord
    options: DownstreamEvaluationSettings
    fec: FecReport | None
    profile: ProfilePerformance | None
    all_completed_fec: FecReport
    carrier_mer: list[CarrierMer]
    assumptions: list[str]
    construction_error: NativeErrorRecord | None
    diagnostics: "DownstreamDiagnostics | None"


class DownstreamExperimentRecord(TypedDict):
    """Requested experiment, including not-started entries after cancellation."""

    id: ExperimentIdentity
    profile_id: int
    status: RunStatus
    sources: MeasurementSources
    report: DownstreamPerformanceRecord | None


class DownstreamBatchRecord(TypedDict):
    """Owned batch snapshot with stable schema identity and one entry per request."""

    schema_version: int
    status: BatchStatus
    entries: list[DownstreamExperimentRecord]


class _ChannelRunSettingsFields(TypedDict):
    """Independent settings snapshot; callers may edit it before creating a session."""

    source: PayloadSourceConfig
    data_bit_loading: list[int] | None
    impairment_timeline: list[ImpairmentEpoch]
    playback: PlaybackConfiguration | None
    protected_constellation: ProtectedCaptureSelection | None
    receiver_mode: ReceiverModeName
    channel_filter: ChannelFilterSettings
    mce: MceSettings
    impairments: ChannelImpairments
    transmission: TransmissionSettings
    layout: CarrierLayoutSettings
    duration: Duration
    ncp_modulation: NcpModulation
    prbs_seed: int
    llr_variance: float
    max_iterations: int
    receive_block_samples: int


class ChannelRunSettings(_ChannelRunSettingsFields, total=False):
    """Independent settings snapshot; callers may edit it before creating a session."""

    execution_policy: ExecutionPolicy
    constellation: ConstellationSelection


class ChannelJobLimits(TypedDict):
    """Work/output policy independent of the simulated observation duration."""

    max_runtime_ms: int
    max_retained_words: int


class PrbsComparison(TypedDict):
    """One comparison window, preserving absolute identity and actual mismatch count."""

    first_bit: int
    bits_tested: int
    bit_errors: int
    first_error_bit: int | None


class FileSourceSummary(TypedDict):
    """Separate meaningful segments and completion; no coding padding enters BER."""

    original_bytes: int
    target_bits: int
    generated_bits: int
    coding_padding_bits: int
    file: PrbsComparison
    fill: PrbsComparison
    file_ber: float | None
    fill_ber: float | None
    fully_generated: bool
    file_fully_compared: bool
    fully_compared: bool


class ObservationWindow(TypedDict):
    """Half-open source-symbol and sample observation coordinates, not host time."""

    first_source_symbol: int
    end_source_symbol: int
    first_sample: int
    end_sample: int
    symbol_period_samples: int


class WindowTotals(TypedDict):
    """Constant-size source-window totals; no inferred fractional information-bit attribution."""

    fec: FecCounters
    coordinates: ObservationWindow
    contained_words: int
    crossing_start_words: int
    crossing_end_words: int
    crossing_both_words: int
    outside_words: int
    announced_starts_within: int
    completed_starts_within: int
    incomplete_starts_within: int
    contained_words_recovered_during_drain: int
    compared_bits: int
    bit_errors: int
    excluded_recovered_bits: int
    ber: float | None
    payload_rate_bps: float | None


class _ChannelSummaryFields(TypedDict):
    """Constant-size totals; completed words belong to returned steps, not this history."""

    execution: ExecutionProgress
    fec: FecCounters
    measured_mer_db: float | None
    compared_data_carriers: int
    window: WindowTotals | None
    phase: ChannelPhase
    timing: DurationTiming
    prbs_seed: int
    payload_origin_symbol: int | None
    acquisition_symbols: int
    observation_symbols: int
    completion_symbols: int
    interleaver_drain_symbols: int
    waveform_tail_samples: int
    channel_filter_tail_samples: int
    total_transmitted_samples: int
    rx_warmup_symbols: int
    generated_payloads: int
    recovered_payloads: int
    pending_payload_bits: int
    comparison: PrbsComparison
    payload_ber: float | None
    payload_codeword_errors: int
    payload_ldpc_failures: int
    payload_bch_failures: int
    payload_mean_ldpc_iterations: float | None
    payload_ldpc_iteration_sum: int
    payload_ldpc_iterations: list[int]
    bch_corrected_bits: int
    accepted_ncp_fields: int
    ncp_ldpc_iterations: int
    plc_frames: int
    plc_bit_errors: int
    plc_ldpc_iterations: int
    maximum_bin_error: float


class ChannelSummary(_ChannelSummaryFields, total=False):
    """Constant-size totals; completed words belong to returned steps, not this history."""

    file_source: FileSourceSummary


# Relationship of the complete codeword's source-symbol span to observation.
WordPlacement: TypeAlias = Literal[
    "contained",
    "crosses_start",
    "crosses_end",
    "crosses_both",
    "outside",
]


class ChannelWordResult(TypedDict):
    """Actual received word and post-decoding source comparison; no TX identifier enters RX."""

    placement: WordPlacement
    first_source_sample: int
    end_source_sample: int
    recovered_during_drain: bool
    receive_sequence: int
    first_source_symbol: int
    last_source_symbol: int
    comparison: PrbsComparison
    ldpc_success: bool
    ldpc_iterations: int
    bch_success: bool
    bch_corrected_bits: int
    ldpc_hard_decision_changes: int


class ProbeStats(TypedDict):
    """Counts calls and selected elements, including callbacks that returned errors."""

    dispatched_events: int
    dispatched_elements: int
    callback_errors: int


class _ChannelObservationFields(TypedDict):
    """Shared typed result for complete and partial runs; no calculations belong in adapters."""

    carrier_mer: list[CarrierEnergyTotals]
    schema_version: int
    status: ChannelJobStatus
    elapsed_ms: int
    limits: ChannelJobLimits
    summary: ChannelSummary
    retained_words: list[ChannelWordResult]
    omitted_word_details: int
    unrecovered_generated_payloads: int
    probe_stats: ProbeStats
    error: EngineErrorRecord | None


class _OptionalChannelObservations(_ChannelObservationFields, total=False):
    """Shared typed result for complete and partial runs; no calculations belong in adapters."""

    channel_filter: FilterDiagnostics
    receiver_reliability: ReceiverReliability
    recovered_file: RecoveredFile
    channel_estimate: ChannelEstimate
    protected_constellation: ProtectedConstellation
    constellation: ConstellationResult


class ChannelJobResult(_OptionalChannelObservations):
    """Native downstream full-loop outcome, including the admitted run settings."""

    settings: ChannelRunSettings


class DownstreamDiagnostics(_OptionalChannelObservations):
    """Downstream experiment diagnostics with explicit decoder and carrier-MER populations."""

    decoder_scope: Literal["AllCompleted"]
    carrier_mer_scope: Literal["ObservationCells"]


class PerformanceEnvelope(TypedDict):
    """Schema version and serialized result of a single downstream experiment."""

    schema_version: int
    report: DownstreamPerformanceRecord
