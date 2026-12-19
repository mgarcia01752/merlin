/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! RAVEN's bounded DOCSIS PNM decoding, analysis and lossless codec.
//!
//! Start with [`pnm::parser::pnm_file::PnmFile`] to inspect a borrowed capture and
//! dispatch to a typed measurement. [`pnm::analysis`] groups scientific operations;
//! [`pnm::codec::CodecDocument`] retains the fields needed for binary reconstruction.
//! The caller owns file I/O and keeps the input bytes alive while borrowing a measurement.
//!
//! ```
//! use pnm::pnm::parser::{parse_limits::ParseLimits, pnm_file::PnmFile};
//!
//! let bytes = b"short";
//! let capture = PnmFile::from_bytes(bytes);
//! assert_eq!(capture.bytes(), bytes);
//! assert!(capture.decode(ParseLimits::default()).is_err());
//! ```
#![forbid(unsafe_code)]
pub mod common;
pub mod diagnostic;
pub mod pnm;
