/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Repeatable fixture ordering, independent of physical-channel noise generation.

/// Shuffles encoded fixture samples using the existing xorshift/Fisher–Yates sequence.
///
/// # Arguments
/// * `samples` - Owned caller buffer reordered in place, with unchanged values/counts.
/// * `seed` - Deterministic 32-bit seed; zero retains a deterministic degenerate sequence.
/// # Returns
/// No allocation or I/O; this is not a cryptographic RNG or an I/Q noise model.
pub fn shuffle_samples(samples: &mut [u8], seed: u32) {
    let mut state = seed;
    for index in (1..samples.len()).rev() {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        samples.swap(index, state as usize % (index + 1));
    }
}
