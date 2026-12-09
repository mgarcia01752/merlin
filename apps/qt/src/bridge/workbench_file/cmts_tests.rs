/*
 * Copyright 2026 MERLIN contributors
 * SPDX-License-Identifier: GPL-3.0-only
 */
//! Real downstream project fixture, detached editing and byte-exact input preservation.
use super::*;
use crate::downstream::workbench::project_file;
use merlin::downstream::{CmtsDesign, TransmissionSettings};

const SINGLE: &[u8] =
    include_bytes!("../../../../../examples/workbench/downstream/single/workbench.merlin.json");
#[test]
fn compatible_originals_selective_removal_and_reopen_on_real_project() {
    let original: Project = serde_json::from_slice(SINGLE).unwrap();
    let info = packet(&original).unwrap();
    let profile = info["inputs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["kind"] == "Profile")
        .unwrap();
    let measured: CmtsDesign = CmtsDesign {
        coverage: Some(serde_json::from_value(profile["grid"].clone()).unwrap()),
        zero_hz: profile["grid"]["zero_frequency_hz"].as_u64().unwrap() as u32,
        mac_address: serde_json::from_value(profile["mac"].clone()).unwrap(),
        channel_id: profile["channel"].as_u64().unwrap() as u8,
        epoch: profile["epoch"].as_u64().unwrap() as u32,
        ..Default::default()
    };
    for remove_rx in [false, true] {
        for remove_response in [false, true] {
            let mut project: Project = serde_json::from_slice(SINGLE).unwrap();
            let mut draft = Draft {
                design: measured.clone(),
                settings: project.transmission.clone(),
                remove: vec![],
                confirmed: false,
            };
            let channel = draft.design.build(&draft.settings).unwrap();
            assert!(prepare(&mut project, &draft, &channel)
                .unwrap_err()
                .contains("Stage removal"));
            for row in info["inputs"].as_array().unwrap() {
                if row["kind"] == "Profile"
                    || (remove_rx && row["kind"] == "DownstreamRxmer")
                    || (remove_response && row["kind"] == "ChannelEstimate")
                {
                    draft
                        .remove
                        .push(row["sha256"].as_str().unwrap().to_owned());
                }
            }
            let mut conflict = draft.design.clone();
            conflict.channel_id = measured.channel_id.wrapping_add(1);
            if !remove_response || !remove_rx {
                let conflict = conflict.build(&draft.settings).unwrap();
                let saved = serde_json::to_value(&project).unwrap();
                assert!(prepare(&mut project, &draft, &conflict)
                    .unwrap_err()
                    .contains("channel_id"));
                assert_eq!(serde_json::to_value(&project).unwrap(), saved);
            }
            prepare(&mut project, &draft, &channel).unwrap();
            let loaded: Project =
                serde_json::from_slice(&serde_json::to_vec(&project).unwrap()).unwrap();
            assert_eq!(loaded.sections["source"], original.sections["source"]);
            for (key, removed) in [("rxmer", remove_rx), ("response", remove_response)] {
                if removed {
                    let value = &loaded.sections["measurements"][key];
                    assert!(value.is_null() || value.as_array().is_some_and(Vec::is_empty));
                } else {
                    assert_eq!(
                        loaded.sections["measurements"][key],
                        original.sections["measurements"][key]
                    );
                }
            }
            let restored = packet(&loaded).unwrap();
            assert!(restored["editing"].as_bool().unwrap());
            assert_eq!(restored["design"]["mac_address"], profile["mac"]);
            assert_eq!(restored["design"]["epoch"], profile["epoch"]);
            loaded.validate().unwrap();
            let (name, bytes) = project_file::decode(&loaded.sections["profile"]["file"]).unwrap();
            let mut fresh: Project = serde_json::from_value(json!({
                "schema_version":2,"application":"MERLIN","transmission":draft.settings,
                "sections":{},"receiver":null,"comparison_enabled":false,"dark":true
            }))
            .unwrap();
            fresh.sections.insert("profile".into(),json!({"file":project_file::encode(&name,&bytes),"profile_id":draft.design.profile_id}));
            fresh.validate().unwrap();
            let wire = serde_json::to_vec(&fresh).unwrap();
            let reopened: Project = serde_json::from_slice(&wire).unwrap();
            reopened.validate().unwrap();
            assert_eq!(reopened.sections["profile"], fresh.sections["profile"]);
        }
    }
}
#[test]
fn rejected_identity_and_cancelled_draft_leave_real_session_untouched() {
    let mut owner = super::super::editor_tests::populated();
    let before = session::saved_sections(&owner.context);
    let options=json!({"settings":serde_json::to_string(&TransmissionSettings::default()).unwrap(),"receiver":"null","observations":"null","dark":true,"verified":false,"runnable":false}).to_string();
    let initial = owner.cmts("open", &options, "{}").unwrap();
    let hash = initial["inputs"][0]["sha256"].clone();
    let draft=json!({"settings":initial["settings"],"design":initial["design"],"remove":[hash],"confirmed":false}).to_string();
    assert!(owner.cmts("apply", &options, &draft).is_err());
    owner.cmts("open", &options, "{}").unwrap();
    assert_eq!(&*before, &*session::saved_sections(&owner.context));
}

#[test]
fn checks_are_detached_and_reject_invalid_synthetic_identities() {
    let mut owner = WorkbenchFileRust {
        context: session::Context::isolated(),
        ..Default::default()
    };
    let before = session::saved_sections(&owner.context);
    let options = json!({"settings":serde_json::to_string(&TransmissionSettings::default()).unwrap(),"receiver":"null","observations":"null","dark":true,"verified":false,"runnable":false}).to_string();
    let packet = owner.cmts("open", &options, "{}").unwrap();
    let mut draft = json!({"settings":packet["settings"],"design":packet["design"],"remove":[],"confirmed":false});
    let source = draft["design"]["mac_address"].as_array().unwrap();
    assert_eq!(source[0].as_u64().unwrap() & 3, 2);
    for action in [
        "inputs", "channel", "plc", "timing", "bands", "profiles", "review",
    ] {
        owner.cmts(action, &options, &draft.to_string()).unwrap();
    }
    let mut partial = draft.clone();
    partial["design"]["profile_id"] = Value::Null;
    partial["settings"]["cyclic_prefix_samples"] = Value::Null;
    for action in ["inputs", "channel", "plc"] {
        owner.cmts(action, &options, &partial.to_string()).unwrap();
    }
    partial["design"]["mac_address"] = Value::Null;
    owner
        .cmts("inputs", &options, &partial.to_string())
        .unwrap();
    let saved = draft["design"]["mac_address"].clone();
    draft["design"]["mac_address"] = json!([0, 0, 0, 0, 0, 0]);
    for action in ["channel", "profiles", "review", "apply", "export"] {
        assert!(owner
            .cmts(action, &options, &draft.to_string())
            .unwrap_err()
            .contains("all zeros"));
    }
    draft["design"]["mac_address"] = Value::Null;
    assert!(owner
        .cmts("channel", &options, &draft.to_string())
        .unwrap_err()
        .contains("six hexadecimal"));
    draft["design"]["mac_address"] = saved;
    draft["design"]["other_profiles"] = json!([{"profile_id":0,"base":"Qam64","spans":[]}]);
    owner.cmts("channel", &options, &draft.to_string()).unwrap();
    assert!(owner
        .cmts("review", &options, &draft.to_string())
        .unwrap_err()
        .contains("distinct"));
    assert_eq!(&*before, &*session::saved_sections(&owner.context));
}
