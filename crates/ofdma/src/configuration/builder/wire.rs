/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Shallow, bounded admission of object members and arrays before model expansion.
use super::{BasicOfdmaError as Error, Result};
use crate::api::ErrorCode;
use serde::{
    de::{DeserializeOwned, MapAccess, Visitor},
    Deserializer,
};
use serde_json::value::RawValue;
use std::{collections::BTreeMap, fmt};

pub(super) fn child(path: &str, key: &str) -> String {
    format!("{path}/{}", key.replace('~', "~0").replace('/', "~1"))
}

pub(super) fn decode<T: DeserializeOwned>(
    raw: &RawValue,
    pointer: &str,
    field: &'static str,
) -> Result<T> {
    serde_json::from_str(raw.get()).map_err(|cause| {
        let mut error = Error::invalid(field, pointer);
        error.cause = Some(cause.to_string());
        error
    })
}

pub(super) fn rows<'a, const MAX: usize>(
    raw: &'a RawValue,
    pointer: &str,
) -> Result<Vec<&'a RawValue>> {
    let mut decoder = serde_json::Deserializer::from_str(raw.get());
    crate::configuration::serde_limits::bounded_vec::<_, &RawValue, MAX>(&mut decoder).map_err(
        |cause| {
            let category = if cause
                .to_string()
                .starts_with("sequence exceeds resource limit")
            {
                ErrorCode::ResourceLimit
            } else {
                ErrorCode::InvalidInput
            };
            let mut error = Error::new(category, "document.array", pointer);
            error.cause = Some(cause.to_string());
            error
        },
    )
}

/// Indexes admitted JSON fields by name while preserving their source path.
pub(super) struct Fields<'a> {
    path: String,
    members: BTreeMap<&'static str, &'a RawValue>,
}

impl<'a> Fields<'a> {
    pub(super) fn read(
        raw: &'a RawValue,
        path: &str,
        allowed: &'static [&'static str],
    ) -> Result<Self> {
        /// Reads named fields and reports disallowed or duplicate members at the owning path.
        struct Members<'p> {
            path: &'p str,
            allowed: &'static [&'static str],
            failure: &'p mut Option<Error>,
        }
        impl<'de> Visitor<'de> for Members<'_> {
            /// The admitted field names and their borrowed original JSON values.
            type Value = BTreeMap<&'static str, &'de RawValue>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a Basic v1 object")
            }
            fn visit_map<A: MapAccess<'de>>(
                self,
                mut map: A,
            ) -> std::result::Result<Self::Value, A::Error> {
                use serde::de::Error as _;
                let mut values = BTreeMap::new();
                while let Some(key) = map.next_key::<String>()? {
                    let Some(&known) = self.allowed.iter().find(|&&name| name == key) else {
                        *self.failure = Some(Error::invalid(
                            "document.unknown_field",
                            child(self.path, &key),
                        ));
                        return Err(A::Error::custom("unknown field"));
                    };
                    if values.contains_key(known) {
                        *self.failure = Some(Error::invalid(
                            "document.duplicate_field",
                            child(self.path, known),
                        ));
                        return Err(A::Error::custom("duplicate field"));
                    }
                    values.insert(known, map.next_value()?);
                }
                Ok(values)
            }
        }
        let mut failure = None;
        let members = serde_json::Deserializer::from_str(raw.get())
            .deserialize_map(Members {
                path,
                allowed,
                failure: &mut failure,
            })
            .map_err(|cause| {
                failure.unwrap_or_else(|| {
                    let mut error = Error::invalid("document.object", path);
                    error.cause = Some(cause.to_string());
                    error
                })
            })?;
        Ok(Self {
            path: path.to_owned(),
            members,
        })
    }

    pub(super) fn path(&self, key: &str) -> String {
        child(&self.path, key)
    }
    pub(super) fn member(&self, key: &str) -> Option<&'a RawValue> {
        self.members.get(key).copied()
    }
    pub(super) fn required(&self, key: &str) -> Result<&'a RawValue> {
        self.member(key)
            .ok_or_else(|| Error::invalid("document.missing_field", self.path(key)))
    }
    pub(super) fn value<T: DeserializeOwned>(&self, key: &str, field: &'static str) -> Result<T> {
        decode(self.required(key)?, &self.path(key), field)
    }
    pub(super) fn optional<T: DeserializeOwned>(
        &self,
        key: &str,
        field: &'static str,
    ) -> Result<Option<T>> {
        self.member(key)
            .map(|raw| decode(raw, &self.path(key), field))
            .transpose()
    }
    pub(super) fn array<const MAX: usize>(&self, key: &str) -> Result<Vec<&'a RawValue>> {
        self.member(key)
            .map(|raw| rows::<MAX>(raw, &self.path(key)))
            .transpose()
            .map(Option::unwrap_or_default)
    }
}

impl Fields<'_> {
    pub(super) fn optional_object(
        &self,
        key: &str,
        allowed: &'static [&'static str],
    ) -> Result<Self> {
        let path = self.path(key);
        match self.member(key) {
            Some(raw) => Self::read(raw, &path, allowed),
            None => Ok(Self {
                path,
                members: BTreeMap::new(),
            }),
        }
    }
}

/// RawValue's shallow scanner skips nested data iteratively. Apply the default
/// serde_json structural nesting limit before borrowing any raw subtrees.
pub(super) fn check_depth(text: &str) -> Result<()> {
    const MAX_JSON_DEPTH: usize = 128;
    let mut depth = 0usize;
    let mut quoted = false;
    let mut escape = false;
    for byte in text.bytes() {
        if quoted {
            if escape {
                escape = false;
            } else if byte == b'\\' {
                escape = true;
            } else if byte == b'"' {
                quoted = false;
            }
            continue;
        }
        match byte {
            b'"' => quoted = true,
            b'[' | b'{' => {
                depth += 1;
                if depth >= MAX_JSON_DEPTH {
                    return Err(Error::new(ErrorCode::ResourceLimit, "document.nesting", ""));
                }
            }
            b']' | b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn has_basic_format(bytes: &[u8]) -> bool {
    /// Checks for the identifying members of a configuration envelope during deserialization.
    struct Probe<'a>(&'a mut bool);
    impl<'de> Visitor<'de> for Probe<'_> {
        /// Unit after inspecting the envelope without retaining its members.
        type Value = ();
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("configuration envelope")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> std::result::Result<(), A::Error> {
            while let Some(key) = map.next_key::<String>()? {
                if key == "format" {
                    *self.0 = map.next_value::<String>()? == super::BASIC_OFDMA_FORMAT;
                    break;
                }
                map.next_value::<serde::de::IgnoredAny>()?;
            }
            Ok(())
        }
    }
    let length = bytes
        .len()
        .min(crate::common::constants::MAX_CONFIGURATION_DOCUMENT_BYTES);
    let mut found = false;
    let _ =
        serde_json::Deserializer::from_slice(&bytes[..length]).deserialize_map(Probe(&mut found));
    found
}
