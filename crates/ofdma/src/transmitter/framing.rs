/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 * Adapted for MERLIN from revision
 * 69b38071cd3ebebc4eb96849f82b7871ab8da5ec.
 * Changes: local crate ownership and shared DSP/FEC imports.
 */
//! TX-01/02: source fill, exact shortening and ordered grant bit roles.
use crate::{
    error::invalid,
    grant::{select, GrantCodecs, GrantPlan},
    PhyResult,
};
use fec_codec::upstream_ldpc::LdpcSettings;

/// Encodes exact meaningful `source` according to a verified pure `plan`.
///
/// Returns ordered transmitted words plus zero grant pad, without BCH/puncture.
/// Information residue is one-valued. Rejects altered plans, length/nonbinary
/// input and codec errors; borrowed data and source generators are unchanged.
pub fn encode_grant(plan: &GrantPlan, source: &[u8]) -> PhyResult<Vec<u8>> {
    if source.len() != plan.source_bits {
        return Err(invalid("transmitter.plan_or_source"));
    }
    encode_prefix(plan, source, &mut GrantCodecs::default(), 1)
}

/// Frames the exact user prefix and fills the unused byte-aligned transport region.
/// # Arguments
/// * `plan` - Independently validated grant dimensions and PHY bit roles.
/// * `source` - Actual meaningful bits generated for this grant.
/// # Returns
/// Systematic transport zero padding, normative information fill, FEC and grant pad
/// stay in their separate ordered regions. No random source is advanced here.
/// # Errors
/// Invalid plan, nonbinary data, oversized prefix or codec rejection.
pub(super) fn encode_prefix(
    plan: &GrantPlan,
    source: &[u8],
    codecs: &mut GrantCodecs,
    limit: usize,
) -> PhyResult<Vec<u8>> {
    if *plan != select(plan.capacity_bits)?
        || source.len() > plan.source_bits
        || source.iter().any(|bit| *bit > 1)
    {
        return Err(invalid("transmitter.plan_or_source"));
    }
    if !plan.transmit {
        return Ok(Vec::new());
    }
    let mut information = source.to_vec();
    information.resize(plan.source_bits, 0);
    information.extend(std::iter::repeat_n(1, plan.information_fill_bits));
    let mut encoded = Vec::with_capacity(plan.capacity_bits);
    for word in &plan.codewords {
        let codec = codecs.get(LdpcSettings::new(word.code, word.information_bits, limit)?)?;
        encoded.extend(codec.encode(
            &information[word.information_offset..word.information_offset + word.information_bits],
        )?);
    }
    encoded.resize(plan.capacity_bits, 0);
    Ok(encoded)
}
