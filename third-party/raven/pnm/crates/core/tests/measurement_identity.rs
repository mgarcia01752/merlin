/*
 * Copyright 2026 RAVEN contributors
 * SPDX-License-Identifier: Apache-2.0
 */
//! Independent expected RF/source classifications for the central registry.
use pnm::pnm::parser::{
    measurement_identity::{CollectionPoint, RfDirection},
    pnm_file_type::{identify, FILE_TYPES},
};

#[test]
fn directions_and_collection_points_are_independent() {
    for (tag, direction, source) in [
        ("PNN2", RfDirection::Downstream, CollectionPoint::Cm),
        ("PNN3", RfDirection::Downstream, CollectionPoint::Cm),
        ("PNN4", RfDirection::Downstream, CollectionPoint::Cm),
        ("PNN5", RfDirection::Downstream, CollectionPoint::Cm),
        ("PNN6", RfDirection::Upstream, CollectionPoint::Cm),
        ("PNN7", RfDirection::Upstream, CollectionPoint::Cm),
        ("PNN8", RfDirection::Downstream, CollectionPoint::Cm),
        ("PNN9", RfDirection::Neutral, CollectionPoint::Cm),
        ("PNN10", RfDirection::Downstream, CollectionPoint::Cm),
        ("PNN105", RfDirection::Upstream, CollectionPoint::Cmts),
    ] {
        let descriptor = FILE_TYPES.iter().find(|value| value.tag == tag).unwrap();
        let actual = descriptor.measurement_identity();
        assert_eq!(
            (actual.direction, actual.source, actual.tag),
            (direction, source, tag)
        );
    }
}

#[test]
fn unsupported_layouts_and_unknown_signatures_do_not_gain_a_direction() {
    for tag in ["PNM105", "PNN1"] {
        let actual = FILE_TYPES
            .iter()
            .find(|value| value.tag == tag)
            .unwrap()
            .measurement_identity();
        assert_eq!(actual.direction, RfDirection::Neutral);
        assert_eq!(actual.source, CollectionPoint::Unspecified);
    }
    assert!(identify(*b"????").is_none());
}
