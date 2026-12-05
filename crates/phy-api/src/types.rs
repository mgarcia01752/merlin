/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Identities and timestamps carried between capture and PHY owners.

/// Six octets of a device MAC address in the order encoded on the wire.
pub type MacAddress = [u8; 6];
/// Six original octets identifying a remote PHY device, including integrated-CCAP zeros.
pub type RpdIdentifier = [u8; 6];
/// Original unsigned Unix epoch seconds reported by the capture source.
pub type CaptureTime = u32;
/// Revision selecting the interpretation of fields within a particular serialized document format.
pub type SchemaVersion = u32;
