# Copyright 2026 MERLIN contributors
# SPDX-License-Identifier: Apache-2.0
"""Ordered public export groups shared by the root and downstream compatibility namespaces."""

DOWNSTREAM_CORE = (
    'qam_decision_boundaries', 'qam_display_segments',
    '__version__', 'ErrorCode',
    'ApiError', 'ProfileId',
    'CaptureTime', 'AssociationTolerance',
    'ObservationDuration', 'RuntimeLimit',
    'NoiseSeed', 'PrbsSeed',
    'IterationLimit', 'RetainedWordLimit',
    'FrequencyHz', 'BandwidthHz',
    'CyclicPrefixSamples', 'RollOffSamples',
    'InterleaverDepth', 'SubcarrierIndex',
    'CarrierCount', 'MerDb',
    'Weight', 'OcdConfiguration',
    'ComplexResponse', 'ProtocolScope',
    'DataModulation', 'DPD', 'DesignedChannel',
    'RxMer', 'ChannelEstimate',
    'OcdOverrides', 'OCD',
    'CarrierRange', 'ReceiverMode',
    'RxMerId', 'ChannelEstimateId',
    'RxMerSelection', 'ChannelSelection',
    'RunLimits', 'EvaluationOptions',
    'ResponseReal', 'ResponseImaginary',
    'ExperimentId', 'BatchStatus',
    'RunStatus', 'BatchReport',
    'ExperimentEntry', 'PerformanceReport',
    'FecReport', 'ProfilePerformance',
    'CarrierMer', 'CodewordCount',
    'BitCount', 'SampleCount',
    'ElapsedTime', 'BitErrorRatio',
    'PayloadRate', 'LinearPower',
    'RunControl', 'Simulation',
    'Merlin', 'Workbench',
)

WORKBENCH_SETTINGS = (
    'FileFillPolicy', 'SourceInput',
    'TransmissionConfiguration', 'MeasurementSequence',
    'MeasurementSequenceOptions', 'RxMerDesign',
    'RxMerDesignPosition', 'ProfileCapture',
    'ProfileViewRequest', 'ChannelConfiguration', 'ChannelEstimateDesign',
)

DOWNSTREAM_RUN = (
    'TransmitterPreviewRequest', 'TransmitterPreviewControl',
    'TransmitterPreview', 'FullLoopSweepPlan',
    'FullLoopOptions', 'FullLoopControl',
    'FullLoopRequest', 'FullLoopResult',
    'FullLoopObservationPolicy', 'FullLoopCellQuery',
    'FullLoopReceiverArchivePolicy', 'FullLoopReceiverArchive',
)
