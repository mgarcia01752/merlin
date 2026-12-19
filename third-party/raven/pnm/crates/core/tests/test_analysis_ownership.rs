/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Public compatibility paths refer to the same scientific types, not copied models.
use pnm::pnm::analysis::{self as legacy, common, downstream, upstream};
use std::any::TypeId;

macro_rules! same_type {
    ($legacy:ty, $owner:ty) => {
        assert_eq!(TypeId::of::<$legacy>(), TypeId::of::<$owner>())
    };
}

#[test]
fn downstream_legacy_paths_preserve_nominal_types_and_nested_modules() {
    same_type!(
        legacy::rxmer::RxMerAnalysisRequest,
        downstream::rxmer::RxMerAnalysisRequest
    );
    same_type!(
        legacy::rxmer::aggregate::RxMerAggregate,
        downstream::rxmer::aggregate::RxMerAggregate
    );
    same_type!(
        legacy::channel_estimation::ChannelEstimateAggregate,
        downstream::channel_estimation::ChannelEstimateAggregate
    );
    same_type!(
        legacy::constellation::ConstellationAnalysis,
        downstream::constellation::ConstellationAnalysis
    );
    same_type!(
        legacy::constellation::mer::MerResult,
        downstream::constellation::mer::MerResult
    );
    same_type!(
        legacy::modulation_profile::ModulationProfileAnalysis,
        downstream::modulation_profile::ModulationProfileAnalysis
    );
}

#[test]
fn upstream_legacy_paths_preserve_current_last_update_and_probe_results() {
    same_type!(
        legacy::upstream_pre_equalization::PreEqualizationAnalysis,
        upstream::pre_equalization::PreEqualizationAnalysis
    );
    same_type!(
        legacy::upstream_pre_equalization::comparison::PreEqComparison,
        upstream::pre_equalization::comparison::PreEqComparison
    );
    same_type!(
        legacy::cmts_upstream_rxmer::RxMerStatistics,
        upstream::rxmer::RxMerStatistics
    );
}

#[test]
fn shared_spectrum_and_rxmer_provenance_have_one_type_owner() {
    same_type!(
        legacy::spectrum::SpectrumAggregate,
        common::spectrum::SpectrumAggregate
    );
    same_type!(legacy::rxmer::aggregate::Source, common::rxmer::Source);
    same_type!(
        legacy::rxmer::aggregate::AggregatePoint,
        common::rxmer::AggregatePoint
    );
}
